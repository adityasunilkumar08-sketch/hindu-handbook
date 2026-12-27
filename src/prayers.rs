use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrayerVerse {
    pub num: u16,
    pub tamil: String,
    pub iast: String,
    pub simple: String,
    pub meaning_en: Option<String>,
    pub meaning_ta: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrayerItem {
    pub id: String,
    pub title_en: String,
    pub title_ta: String,
    pub tradition_en: String,
    pub tradition_ta: String,
    pub japa_default_name: String,
    pub source_label: String,
    pub license: String,
    pub verses: Vec<PrayerVerse>,
}

#[derive(Clone, Debug, Deserialize)]
struct PrayersEnvelope {
    pub prayers: Vec<PrayerItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BhajanTrack {
    pub id: String,
    pub title_en: String,
    pub title_ta: String,
    pub artist_en: String,
    pub artist_ta: String,
    pub duration: String,
    pub prayer_id: Option<String>,
    pub audio_url: Option<String>,
    pub youtube_id: Option<String>,
    pub license: String,
}

#[derive(Clone, Debug, Deserialize)]
struct BhajansEnvelope {
    pub tracks: Vec<BhajanTrack>,
}

pub const JAPA_MANTRA_PRESETS: &[(&str, &str)] = &[
    ("Om Namah Shivaya", "ஓம் நம சிவாய"),
    ("Om Namo Narayanaya", "ஓம் நமோ நாராயணாய"),
    ("Om Saravana Bhava", "ஓம் சரவண பவ"),
    ("Gayatri Mantra", "காயத்ரி மந்திரம்"),
    ("Om Gam Ganapataye Namah", "ஓம் கம் கணபதயே நமஹ"),
    ("Sri Ram Jai Ram Jai Jai Ram", "ஸ்ரீ ராம் ஜெய் ராம் ஜெய் ஜெய் ராம்"),
];

pub const JAPA_RING_RADIUS: f64 = 84.0;
pub const JAPA_RING_CIRCUMFERENCE: f64 = 2.0 * PI * JAPA_RING_RADIUS;

pub fn japa_ring_dashoffset(count: u16) -> f64 {
    let clamped = count.min(108) as f64;
    let frac = clamped / 108.0;
    JAPA_RING_CIRCUMFERENCE * (1.0 - frac)
}

pub async fn fetch_prayers() -> Result<Vec<PrayerItem>, String> {
    let resp = Request::get("./assets/data/prayers.json")
        .send()
        .await
        .map_err(|e| format!("Network error loading prayers: {}", e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading prayers", resp.status()));
    }
    let env = resp
        .json::<PrayersEnvelope>()
        .await
        .map_err(|e| format!("JSON error loading prayers: {}", e))?;
    Ok(env.prayers)
}

pub async fn fetch_bhajans() -> Result<Vec<BhajanTrack>, String> {
    let resp = Request::get("./assets/data/bhajans.json")
        .send()
        .await
        .map_err(|e| format!("Network error loading bhajans: {}", e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading bhajans", resp.status()));
    }
    let env = resp
        .json::<BhajansEnvelope>()
        .await
        .map_err(|e| format!("JSON error loading bhajans: {}", e))?;
    Ok(env.tracks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_prayers_and_bhajans_parse_without_devanagari() {
        let env: PrayersEnvelope =
            serde_json::from_str(include_str!("../assets/data/prayers.json")).unwrap();
        assert_eq!(env.prayers.len(), 7);
        assert!(env.prayers.iter().any(|p| p.id == "gayatri"));
        assert!(env.prayers.iter().any(|p| p.id == "lingashtakam"));
        assert!(env.prayers.iter().any(|p| p.id == "hanuman-chalisa"));
        assert!(env.prayers.iter().any(|p| p.id == "kanda-sashti-kavacham"));
        assert!(env.prayers.iter().any(|p| p.id == "thiruppavai"));

        for p in &env.prayers {
            assert!(!p.verses.is_empty(), "empty verses for {}", p.id);
            for v in &p.verses {
                assert!(!v.tamil.is_empty());
                assert!(!v.iast.is_empty());
                assert!(!v.simple.is_empty());
                // Enforce Sanskrit always appears in English letters / Tamil (no Devanagari block U+0900..U+097F)
                let has_devanagari = v
                    .tamil
                    .chars()
                    .chain(v.iast.chars())
                    .chain(v.simple.chars())
                    .any(|c| ('\u{0900}'..='\u{097F}').contains(&c));
                assert!(!has_devanagari, "unexpected Devanagari in {}", p.id);
            }
        }

        let b_env: BhajansEnvelope =
            serde_json::from_str(include_str!("../assets/data/bhajans.json")).unwrap();
        assert!(b_env.tracks.len() >= 8);
        for tr in &b_env.tracks {
            assert!(
                tr.audio_url.is_some() || tr.youtube_id.is_some(),
                "track {} has neither audio_url nor youtube_id",
                tr.id
            );
        }

        // Japa ring math
        assert!((japa_ring_dashoffset(0) - JAPA_RING_CIRCUMFERENCE).abs() < 1e-6);
        assert!(japa_ring_dashoffset(108).abs() < 1e-6);
    }
}
