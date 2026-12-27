use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitaChapterMeta {
    pub ch: u8,
    pub name_en: String,
    pub name_meaning: String,
    pub name_ta: String,
    pub sub_ta: String,
    pub verses_count: u8,
    pub summary_en: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GitaVerse {
    pub v: u8,
    pub sa: String,
    pub iast: String,
    pub simple: String,
    pub en: String,
    pub spirit: String,
    pub ta: String,
}

impl Default for GitaVerse {
    fn default() -> Self {
        Self {
            v: 1,
            sa: String::new(),
            iast: String::new(),
            simple: String::new(),
            en: String::new(),
            spirit: String::new(),
            ta: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitaChapterData {
    pub ch: u8,
    pub verses: Vec<GitaVerse>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GitaBookmark {
    pub ch: u8,
    pub v: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GitaPrefs {
    /// "auto" | "mist" | "paper" | "sepia" | "leaf"
    pub theme: String,
    /// Verse font size in px (19..=28, default 22)
    pub font_size: u8,
    /// "calm" | "relaxed" | "airy"
    pub line_height: String,
    /// false = IAST diacritics, true = Simple English letters
    pub simple_script: bool,
    /// "both" | "ta" | "en"
    pub meaning_mode: String,
    /// false = Apple Books Single Verse Page, true = Full Chapter Scroll
    pub continuous_scroll: bool,
}

impl Default for GitaPrefs {
    fn default() -> Self {
        Self {
            theme: "paper".to_string(),
            font_size: 22,
            line_height: "relaxed".to_string(),
            simple_script: false,
            meaning_mode: "both".to_string(),
            continuous_scroll: false,
        }
    }
}

pub type GitaChapterCache = HashMap<u8, GitaChapterData>;

pub async fn fetch_gita_chapters() -> Result<Vec<GitaChapterMeta>, String> {
    let resp = Request::get("./assets/data/gita/chapters.json")
        .send()
        .await
        .map_err(|e| format!("Network error loading chapters: {}", e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading gita chapters", resp.status()));
    }
    resp.json::<Vec<GitaChapterMeta>>()
        .await
        .map_err(|e| format!("JSON error loading gita chapters: {}", e))
}

pub async fn fetch_gita_chapter(ch: u8) -> Result<GitaChapterData, String> {
    let url = format!("./assets/data/gita/ch_{:02}.json", ch.clamp(1, 18));
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error loading chapter {}: {}", ch, e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading chapter {}", resp.status(), ch));
    }
    resp.json::<GitaChapterData>()
        .await
        .map_err(|e| format!("JSON error loading chapter {}: {}", ch, e))
}

pub fn wisdom_quotes_chapter_url(ch: u8) -> String {
    format!("https://wisdomquotes.in/gita/chapter/{}", ch.clamp(1, 18))
}

pub fn wisdom_quotes_verse_url(ch: u8, v: u8) -> String {
    format!(
        "https://wisdomquotes.in/gita/chapter/{}/verse/{}",
        ch.clamp(1, 18),
        v.max(1)
    )
}

/// Deterministic daily Bhagavad Gita (chapter, verse) for a given calendar date.
pub fn daily_gita_coords(date: chrono::NaiveDate, chapters: &[GitaChapterMeta]) -> (u8, u8) {
    let counts: Vec<u16> = if chapters.len() == 18 {
        chapters.iter().map(|c| c.verses_count.max(1) as u16).collect()
    } else {
        vec![47, 72, 43, 42, 29, 47, 30, 28, 34, 42, 55, 20, 35, 27, 20, 24, 28, 78]
    };
    let total: u32 = counts.iter().map(|&n| n as u32).sum();
    let epoch = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    // Start cycle right near beloved 2.47 on initial launch date, stepping through all 701 verses cleanly
    let days = (date - epoch).num_days().rem_euclid(total as i64) as u32;
    let mut idx = (days + 93) % total;
    for (i, &cnt) in counts.iter().enumerate() {
        if idx < cnt as u32 {
            return ((i + 1) as u8, (idx + 1) as u8);
        }
        idx -= cnt as u32;
    }
    (2, 47)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_gita_chapters_and_verses_parse_cleanly() {
        let meta: Vec<GitaChapterMeta> =
            serde_json::from_str(include_str!("../assets/data/gita/chapters.json")).unwrap();
        assert_eq!(meta.len(), 18);

        let ch2: GitaChapterData =
            serde_json::from_str(include_str!("../assets/data/gita/ch_02.json")).unwrap();
        assert_eq!(ch2.verses.len(), meta[1].verses_count as usize);
        let v47 = ch2.verses.iter().find(|v| v.v == 47).unwrap();
        assert!(!v47.sa.is_empty());
        assert!(v47.iast.contains("karmaṇy"));
        assert!(!v47.simple.contains('ṇ'));
        assert!(!v47.en.is_empty());
        assert!(!v47.spirit.is_empty());
        assert!(!v47.ta.is_empty());

        let ch18: GitaChapterData =
            serde_json::from_str(include_str!("../assets/data/gita/ch_18.json")).unwrap();
        assert_eq!(ch18.verses.len(), 78);
        assert_eq!(
            wisdom_quotes_verse_url(2, 47),
            "https://wisdomquotes.in/gita/chapter/2/verse/47"
        );
        assert_eq!(
            wisdom_quotes_chapter_url(12),
            "https://wisdomquotes.in/gita/chapter/12"
        );
    }
}
