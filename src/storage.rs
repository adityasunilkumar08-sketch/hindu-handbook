use crate::gita::{GitaBookmark, GitaPrefs};
use crate::i18n::Lang;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const STORAGE_KEY: &str = "hindu_handbook_state_v1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CityInfo {
    pub name: String,
    pub region: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    pub tz: String,
}

impl CityInfo {
    pub fn display_label(&self) -> String {
        format!("{}, {}", self.name, self.country)
    }

    pub fn full_label(&self) -> String {
        if self.region.is_empty() || self.region == self.name {
            format!("{}, {}", self.name, self.country)
        } else {
            format!("{}, {}, {}", self.name, self.region, self.country)
        }
    }
}

pub static OFFLINE_CITIES: LazyLock<Vec<CityInfo>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/data/cities.json")).unwrap_or_default()
});

/// Search bundled offline cities with multi-token matching (e.g. "Richmond, Virginia" or "Fra").
pub fn search_cities(query: &str, limit: usize) -> Vec<CityInfo> {
    let normalized = query.replace(',', " ").to_lowercase();
    let tokens: Vec<String> = normalized
        .split_whitespace()
        .map(|t| match t {
            "united" | "states" | "us" => "usa".to_string(),
            "va" => "virginia".to_string(),
            "ca" => "california".to_string(),
            "tx" => "texas".to_string(),
            "nj" => "jersey".to_string(),
            "ny" => "york".to_string(),
            "nc" => "carolina".to_string(),
            "ga" => "georgia".to_string(),
            "il" => "illinois".to_string(),
            "wa" => "washington".to_string(),
            "ma" => "massachusetts".to_string(),
            "pa" => "pennsylvania".to_string(),
            "fl" => "florida".to_string(),
            "tn" => "tamil".to_string(),
            other => other.to_string(),
        })
        .collect();

    if tokens.is_empty() {
        return Vec::new();
    }

    let mut prefix = Vec::new();
    let mut contains = Vec::new();

    for city in OFFLINE_CITIES.iter() {
        let name_l = city.name.to_lowercase();
        let hay = format!(
            "{} {} {}",
            name_l,
            city.region.to_lowercase(),
            city.country.to_lowercase()
        );

        let all_match = tokens.iter().all(|tok| hay.contains(tok.as_str()));
        if !all_match {
            continue;
        }

        if name_l.starts_with(&tokens[0]) {
            prefix.push(city.clone());
        } else {
            contains.push(city.clone());
        }
    }

    prefix.extend(contains);
    prefix.truncate(limit);
    prefix
}

fn default_japa_mantra() -> String {
    "Om Namah Shivaya".to_string()
}

fn default_active_prayer_id() -> String {
    "gayatri".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredState {
    pub name: String,
    pub city: Option<CityInfo>,
    pub raasi: Option<String>,
    pub nakshatra: Option<String>,
    pub lagnam: Option<String>,
    pub onboarded: bool,
    pub lang_code: String,
    pub dark_mode: bool,
    pub last_gita_chapter: u8,
    pub last_gita_verse: u8,
    pub japa_count: u16,
    pub japa_rounds: u32,
    #[serde(default = "default_japa_mantra")]
    pub japa_mantra: String,
    #[serde(default = "default_true")]
    pub japa_sound: bool,
    #[serde(default = "default_active_prayer_id")]
    pub active_prayer_id: String,
    pub gita_bookmarks: Vec<GitaBookmark>,
    pub gita_prefs: GitaPrefs,
    pub birth_date: Option<String>,
    pub birth_time: Option<String>,
    pub birth_city: Option<CityInfo>,
}

impl Default for StoredState {
    fn default() -> Self {
        Self {
            name: String::new(),
            city: None,
            raasi: None,
            nakshatra: None,
            lagnam: None,
            onboarded: false,
            lang_code: "en".to_string(),
            dark_mode: false,
            last_gita_chapter: 1,
            last_gita_verse: 1,
            japa_count: 0,
            japa_rounds: 0,
            japa_mantra: default_japa_mantra(),
            japa_sound: true,
            active_prayer_id: default_active_prayer_id(),
            gita_bookmarks: Vec::new(),
            gita_prefs: GitaPrefs::default(),
            birth_date: None,
            birth_time: None,
            birth_city: None,
        }
    }
}

impl StoredState {
    pub fn lang(&self) -> Lang {
        if self.lang_code == "ta" {
            Lang::Ta
        } else {
            Lang::En
        }
    }
}

pub fn load_state() -> StoredState {
    #[cfg(target_arch = "wasm32")]
    {
        let reset_requested = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .map(|s| s.split(&['?', '&'][..]).any(|p| p == "fresh=1"))
            .unwrap_or(false);
        if reset_requested {
            LocalStorage::delete(STORAGE_KEY);
            if let Some(w) = web_sys::window() {
                if let Ok(hist) = w.history() {
                    if let Ok(path) = w.location().pathname() {
                        let _ = hist.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&path));
                    }
                }
            }
            return StoredState::default();
        }
    }
    LocalStorage::get::<StoredState>(STORAGE_KEY).unwrap_or_default()
}

pub fn save_state(state: &StoredState) {
    let _ = LocalStorage::set(STORAGE_KEY, state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{NAKSHATRAS, RAASIS};

    #[test]
    fn default_city_starts_blank() {
        let s = StoredState::default();
        assert!(s.city.is_none());
        assert!(s.raasi.is_none());
        assert!(s.nakshatra.is_none());
        assert!(s.lagnam.is_none());
        assert!(!s.onboarded);
        assert_eq!(s.last_gita_chapter, 1);
        assert_eq!(s.last_gita_verse, 1);
    }

    #[test]
    fn city_autofill_finds_frankfurt_from_fra() {
        let results = search_cities("Fra", 8);
        assert!(!results.is_empty());
        assert_eq!(results[0].name, "Frankfurt");
        assert_eq!(results[0].country, "Germany");
    }

    #[test]
    fn city_autofill_includes_india_and_us() {
        let chennai = search_cities("Chen", 5);
        assert_eq!(chennai[0].name, "Chennai");
        let austin = search_cities("Aust", 5);
        assert_eq!(austin[0].name, "Austin");
        let richmond = search_cities("Richmond, United States", 5);
        assert_eq!(richmond[0].name, "Richmond");
        assert_eq!(richmond[0].region, "Virginia");
        let glen = search_cities("Glen Allen", 5);
        assert_eq!(glen[0].name, "Glen Allen");
        assert_eq!(glen[0].region, "Virginia");
    }

    #[test]
    fn raasi_and_nakshatra_counts_are_complete() {
        assert_eq!(RAASIS.len(), 12);
        assert_eq!(NAKSHATRAS.len(), 27);
    }
}
