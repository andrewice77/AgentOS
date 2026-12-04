//! Morning briefing: memory highlights (+ optional LLM polish).

use crate::config::AppConfig;
use crate::db::Db;
use crate::llm::{self, ChatMessage};
use crate::memory;
use chrono::{Local, Timelike};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MorningBriefing {
    pub title: String,
    pub date_label: String,
    pub greeting: String,
    pub memory_highlights: Vec<String>,
    pub narrative: String,
    pub speakable: String,
}

pub fn should_offer_now(cfg: &AppConfig) -> bool {
    if !cfg.briefing.enabled {
        return false;
    }
    let now = Local::now();
    let hour = now.hour();
    let start = cfg.briefing.hour.min(23);
    // Soft window: briefing hour ± 3h morning feel, or always if hour==0 (any time)
    if start == 0 {
        return true;
    }
    hour >= start && hour < start.saturating_add(4).min(24)
}

pub async fn build_briefing(cfg: &AppConfig, db: &Db) -> Result<MorningBriefing, String> {
    let now = Local::now();
    let date_label = now.format("%A %d %B %Y").to_string();
    let hour = now.hour();
    let greeting = if hour < 12 {
        "Buongiorno"
    } else if hour < 18 {
        "Buon pomeriggio"
    } else {
        "Buonasera"
    };

    let snap = memory::snapshot(db, &cfg.memory)?;
    let mut memory_highlights = Vec::new();
    for e in snap.user.iter().chain(snap.memory.iter()).take(5) {
        let line: String = e.content.chars().take(120).collect();
        memory_highlights.push(line);
    }

    let mut narrative = String::new();
    narrative.push_str(&format!("{greeting}. Oggi è {date_label}.\n"));
    if memory_highlights.is_empty() {
        narrative.push_str("Nessun ricordo salvato in memoria.\n");
    } else {
        narrative.push_str(&format!(
            "Dalla memoria: {}.\n",
            memory_highlights
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }

    // Optional LLM polish when briefing.llm_polish is on
    if cfg.briefing.llm_polish {
        let messages = vec![
            ChatMessage {
                role: "system".into(),
                content: "Riscrivi un briefing mattutino breve (max 80 parole) in italiano, \
                          caldo e pratico. Niente markdown. Usa solo i fatti forniti."
                    .into(),
            },
            ChatMessage {
                role: "user".into(),
                content: format!(
                    "Bozza:\n{narrative}\n\nMemoria:\n{}",
                    memory_highlights.join("\n")
                ),
            },
        ];
        if let Ok(polished) = llm::complete(cfg, &messages).await {
            let p = polished.trim().to_string();
            if !p.is_empty() {
                narrative = p;
            }
        }
    }

    let speakable = narrative.clone();
    Ok(MorningBriefing {
        title: "Briefing".into(),
        date_label,
        greeting: greeting.into(),
        memory_highlights,
        narrative,
        speakable,
    })
}
