use crate::gita::{
    fetch_gita_chapter, fetch_gita_chapters, GitaBookmark, GitaChapterCache, GitaChapterMeta,
    GitaPrefs,
};
use crate::i18n::Lang;
use crate::panchang::{fetch_year_moments, MomentsCache};
use crate::prayers::{fetch_bhajans, fetch_prayers, BhajanTrack, PrayerItem};
use crate::storage::{load_state, CityInfo, StoredState};
#[cfg(target_arch = "wasm32")]
use crate::storage::save_state;
use leptos::prelude::*;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Home,
    Calendar,
    Gita,
    Devotional,
    Jathagam,
}

impl Tab {
    pub fn index(self) -> usize {
        match self {
            Tab::Home => 0,
            Tab::Calendar => 1,
            Tab::Gita => 2,
            Tab::Devotional => 3,
            Tab::Jathagam => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfileField {
    City,
    Raasi,
    Nakshatra,
    Lagnam,
    Settings,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub name: RwSignal<String>,
    pub city: RwSignal<Option<CityInfo>>,
    pub raasi: RwSignal<Option<String>>,
    pub nakshatra: RwSignal<Option<String>>,
    pub lagnam: RwSignal<Option<String>>,
    pub onboarded: RwSignal<bool>,
    pub lang: RwSignal<Lang>,
    pub dark_mode: RwSignal<bool>,
    pub lang_anim_seq: RwSignal<u32>,
    pub city_anim_seq: RwSignal<u32>,
    pub raasi_anim_seq: RwSignal<u32>,
    pub nakshatra_anim_seq: RwSignal<u32>,
    pub lagnam_anim_seq: RwSignal<u32>,
    pub home_reveal: RwSignal<bool>,
    pub launch_splash: RwSignal<bool>,
    pub active_tab: RwSignal<Tab>,
    pub active_picker: RwSignal<Option<ProfileField>>,
    pub last_gita_chapter: RwSignal<u8>,
    pub last_gita_verse: RwSignal<u8>,
    pub gita_bookmarks: RwSignal<Vec<GitaBookmark>>,
    pub gita_prefs: RwSignal<GitaPrefs>,
    pub gita_chapters: RwSignal<Option<Vec<GitaChapterMeta>>>,
    pub gita_chapters_loading: RwSignal<bool>,
    pub gita_cache: RwSignal<GitaChapterCache>,
    pub gita_loading_chapters: RwSignal<HashSet<u8>>,
    pub japa_count: RwSignal<u16>,
    pub japa_rounds: RwSignal<u32>,
    pub japa_mantra: RwSignal<String>,
    pub japa_sound: RwSignal<bool>,
    pub active_prayer_id: RwSignal<String>,
    pub prayers_data: RwSignal<Option<Vec<PrayerItem>>>,
    pub prayers_loading: RwSignal<bool>,
    pub bhajans_data: RwSignal<Option<Vec<BhajanTrack>>>,
    pub bhajans_loading: RwSignal<bool>,
    pub birth_date: RwSignal<Option<String>>,
    pub birth_time: RwSignal<Option<String>>,
    pub birth_city: RwSignal<Option<CityInfo>>,
    pub moments_cache: RwSignal<MomentsCache>,
    pub loading_years: RwSignal<HashSet<i32>>,
}

impl AppState {
    pub fn from_stored(saved: StoredState) -> Self {
        let state = Self {
            name: RwSignal::new(saved.name.clone()),
            city: RwSignal::new(saved.city.clone()),
            raasi: RwSignal::new(saved.raasi.clone()),
            nakshatra: RwSignal::new(saved.nakshatra.clone()),
            lagnam: RwSignal::new(saved.lagnam.clone()),
            onboarded: RwSignal::new(saved.onboarded),
            lang: RwSignal::new(saved.lang()),
            dark_mode: RwSignal::new(saved.dark_mode),
            lang_anim_seq: RwSignal::new(0),
            city_anim_seq: RwSignal::new(0),
            raasi_anim_seq: RwSignal::new(0),
            nakshatra_anim_seq: RwSignal::new(0),
            lagnam_anim_seq: RwSignal::new(0),
            home_reveal: RwSignal::new(false),
            launch_splash: RwSignal::new(saved.onboarded),
            active_tab: RwSignal::new(Tab::Home),
            active_picker: RwSignal::new(None),
            last_gita_chapter: RwSignal::new(saved.last_gita_chapter.clamp(1, 18)),
            last_gita_verse: RwSignal::new(saved.last_gita_verse.max(1)),
            gita_bookmarks: RwSignal::new(saved.gita_bookmarks.clone()),
            gita_prefs: RwSignal::new(saved.gita_prefs.clone()),
            gita_chapters: RwSignal::new(None),
            gita_chapters_loading: RwSignal::new(false),
            gita_cache: RwSignal::new(GitaChapterCache::new()),
            gita_loading_chapters: RwSignal::new(HashSet::new()),
            japa_count: RwSignal::new(saved.japa_count.min(108)),
            japa_rounds: RwSignal::new(saved.japa_rounds),
            japa_mantra: RwSignal::new(saved.japa_mantra.clone()),
            japa_sound: RwSignal::new(saved.japa_sound),
            active_prayer_id: RwSignal::new(saved.active_prayer_id.clone()),
            prayers_data: RwSignal::new(None),
            prayers_loading: RwSignal::new(false),
            bhajans_data: RwSignal::new(None),
            bhajans_loading: RwSignal::new(false),
            birth_date: RwSignal::new(saved.birth_date.clone()),
            birth_time: RwSignal::new(saved.birth_time.clone()),
            birth_city: RwSignal::new(saved.birth_city.clone()),
            moments_cache: RwSignal::new(MomentsCache::new()),
            loading_years: RwSignal::new(HashSet::new()),
        };
        // Keep Deep Leaf DOM chrome during either onboarding or initial reload morph splash
        apply_dom_theme(saved.dark_mode, false);
        state
    }

    pub fn init() -> Self {
        Self::from_stored(load_state())
    }

    pub fn ensure_year_loaded(&self, year: i32) {
        if self.moments_cache.with_untracked(|c| c.contains_key(&year)) {
            return;
        }
        if self.loading_years.with_untracked(|s| s.contains(&year)) {
            return;
        }
        self.loading_years.update(|s| {
            s.insert(year);
        });
        let cache = self.moments_cache;
        let loading = self.loading_years;
        leptos::task::spawn_local(async move {
            if let Ok(data) = fetch_year_moments(year).await {
                cache.update(|c| {
                    c.insert(year, data);
                });
            }
            loading.update(|s| {
                s.remove(&year);
            });
        });
    }

    pub fn ensure_gita_index_loaded(&self) {
        if self.gita_chapters.with_untracked(|c| c.is_some()) || self.gita_chapters_loading.get_untracked() {
            return;
        }
        self.gita_chapters_loading.set(true);
        let chapters_sig = self.gita_chapters;
        let loading_sig = self.gita_chapters_loading;
        leptos::task::spawn_local(async move {
            if let Ok(list) = fetch_gita_chapters().await {
                chapters_sig.set(Some(list));
            }
            loading_sig.set(false);
        });
    }

    pub fn ensure_gita_chapter_loaded(&self, ch: u8) {
        let ch = ch.clamp(1, 18);
        if self.gita_cache.with_untracked(|c| c.contains_key(&ch)) {
            return;
        }
        if self.gita_loading_chapters.with_untracked(|s| s.contains(&ch)) {
            return;
        }
        self.gita_loading_chapters.update(|s| {
            s.insert(ch);
        });
        let cache = self.gita_cache;
        let loading = self.gita_loading_chapters;
        leptos::task::spawn_local(async move {
            if let Ok(data) = fetch_gita_chapter(ch).await {
                cache.update(|c| {
                    c.insert(ch, data);
                });
            }
            loading.update(|s| {
                s.remove(&ch);
            });
        });
    }

    pub fn ensure_prayers_loaded(&self) {
        if self.prayers_data.with_untracked(|p| p.is_some()) || self.prayers_loading.get_untracked() {
            return;
        }
        self.prayers_loading.set(true);
        let data_sig = self.prayers_data;
        let load_sig = self.prayers_loading;
        leptos::task::spawn_local(async move {
            if let Ok(items) = fetch_prayers().await {
                data_sig.set(Some(items));
            }
            load_sig.set(false);
        });
    }

    pub fn ensure_bhajans_loaded(&self) {
        if self.bhajans_data.with_untracked(|b| b.is_some()) || self.bhajans_loading.get_untracked() {
            return;
        }
        self.bhajans_loading.set(true);
        let data_sig = self.bhajans_data;
        let load_sig = self.bhajans_loading;
        leptos::task::spawn_local(async move {
            if let Ok(tracks) = fetch_bhajans().await {
                data_sig.set(Some(tracks));
            }
            load_sig.set(false);
        });
    }

    pub fn tap_japa_bead(&self) -> bool {
        let cur = self.japa_count.get_untracked();
        let next = if cur >= 108 { 1 } else { cur + 1 };
        let completed = next == 108;
        self.japa_count.set(next);
        if completed {
            self.japa_rounds.update(|r| *r = r.saturating_add(1));
        }
        self.persist();
        completed
    }

    pub fn undo_japa_bead(&self) {
        self.japa_count.update(|c| *c = c.saturating_sub(1));
        self.persist();
    }

    pub fn reset_japa_round(&self) {
        self.japa_count.set(0);
        self.persist();
    }

    pub fn select_japa_mantra(&self, val: String) {
        self.japa_mantra.set(val);
        self.persist();
    }

    pub fn toggle_japa_sound(&self) {
        self.japa_sound.update(|s| *s = !*s);
        self.persist();
    }

    pub fn set_active_prayer(&self, id: String) {
        self.active_prayer_id.set(id);
        self.persist();
    }

    pub fn persist(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            let snapshot = StoredState {
                name: self.name.get_untracked(),
                city: self.city.get_untracked(),
                raasi: self.raasi.get_untracked(),
                nakshatra: self.nakshatra.get_untracked(),
                lagnam: self.lagnam.get_untracked(),
                onboarded: self.onboarded.get_untracked(),
                lang_code: self.lang.get_untracked().code().to_string(),
                dark_mode: self.dark_mode.get_untracked(),
                last_gita_chapter: self.last_gita_chapter.get_untracked(),
                last_gita_verse: self.last_gita_verse.get_untracked(),
                japa_count: self.japa_count.get_untracked(),
                japa_rounds: self.japa_rounds.get_untracked(),
                japa_mantra: self.japa_mantra.get_untracked(),
                japa_sound: self.japa_sound.get_untracked(),
                active_prayer_id: self.active_prayer_id.get_untracked(),
                gita_bookmarks: self.gita_bookmarks.get_untracked(),
                gita_prefs: self.gita_prefs.get_untracked(),
                birth_date: self.birth_date.get_untracked(),
                birth_time: self.birth_time.get_untracked(),
                birth_city: self.birth_city.get_untracked(),
            };
            save_state(&snapshot);
        }
    }

    pub fn set_gita_position(&self, ch: u8, v: u8) {
        let ch = ch.clamp(1, 18);
        let v = v.max(1);
        if self.last_gita_chapter.get_untracked() != ch {
            self.last_gita_chapter.set(ch);
        }
        if self.last_gita_verse.get_untracked() != v {
            self.last_gita_verse.set(v);
        }
        self.persist();
    }

    pub fn toggle_gita_bookmark(&self, ch: u8, v: u8) {
        let bm = GitaBookmark { ch: ch.clamp(1, 18), v: v.max(1) };
        self.gita_bookmarks.update(|list| {
            if let Some(pos) = list.iter().position(|x| *x == bm) {
                list.remove(pos);
            } else {
                list.push(bm);
                list.sort_by_key(|x| (x.ch, x.v));
            }
        });
        self.persist();
    }

    pub fn update_gita_prefs(&self, f: impl FnOnce(&mut GitaPrefs)) {
        self.gita_prefs.update(f);
        self.persist();
    }

    pub fn set_birth_details(
        &self,
        date: Option<String>,
        time: Option<String>,
        city: Option<CityInfo>,
    ) {
        self.birth_date.set(date);
        self.birth_time.set(time);
        self.birth_city.set(city);
        self.persist();
    }

    pub fn toggle_lang(&self) {
        self.lang.update(|l| *l = l.toggle());
        self.lang_anim_seq.update(|n| *n = n.wrapping_add(1));
        self.persist();
    }

    pub fn toggle_dark_mode(&self) {
        let next = !self.dark_mode.get_untracked();
        self.dark_mode.set(next);
        let in_shell = self.onboarded.get_untracked() && !self.launch_splash.get_untracked();
        apply_dom_theme(next, in_shell);
        self.persist();
    }

    pub fn set_name(&self, val: String) {
        self.name.set(val);
        self.persist();
    }

    pub fn set_city(&self, val: Option<CityInfo>) {
        self.city.set(val);
        self.city_anim_seq.update(|n| *n = n.wrapping_add(1));
        self.persist();
    }

    pub fn set_raasi(&self, val: Option<String>) {
        self.raasi.set(val);
        self.raasi_anim_seq.update(|n| *n = n.wrapping_add(1));
        self.persist();
    }

    pub fn set_nakshatra(&self, val: Option<String>) {
        self.nakshatra.set(val);
        self.nakshatra_anim_seq.update(|n| *n = n.wrapping_add(1));
        self.persist();
    }

    pub fn set_lagnam(&self, val: Option<String>) {
        self.lagnam.set(val);
        self.lagnam_anim_seq.update(|n| *n = n.wrapping_add(1));
        self.persist();
    }

    pub fn finish_onboarding(&self) {
        self.launch_splash.set(false);
        self.home_reveal.set(true);
        self.onboarded.set(true);
        self.active_tab.set(Tab::Home);
        self.active_picker.set(None);
        apply_dom_theme(self.dark_mode.get_untracked(), true);
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(win) = web_sys::window() {
                win.scroll_to_with_x_and_y(0.0, 0.0);
            }
            let reveal_sig = self.home_reveal;
            gloo_timers::callback::Timeout::new(1150, move || {
                reveal_sig.set(false);
            })
            .forget();
        }
        self.persist();
    }

    pub fn finish_launch_splash(&self) {
        self.launch_splash.set(false);
        self.home_reveal.set(true);
        apply_dom_theme(self.dark_mode.get_untracked(), true);
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(win) = web_sys::window() {
                win.scroll_to_with_x_and_y(0.0, 0.0);
            }
            let reveal_sig = self.home_reveal;
            gloo_timers::callback::Timeout::new(1150, move || {
                reveal_sig.set(false);
            })
            .forget();
        }
    }

    pub fn replay_intro(&self) {
        self.launch_splash.set(false);
        self.home_reveal.set(false);
        self.onboarded.set(false);
        self.active_picker.set(None);
        apply_dom_theme(self.dark_mode.get_untracked(), false);
        #[cfg(target_arch = "wasm32")]
        if let Some(win) = web_sys::window() {
            win.scroll_to_with_x_and_y(0.0, 0.0);
        }
        self.persist();
    }
}

fn apply_dom_theme(dark: bool, onboarded: bool) {
    #[cfg(target_arch = "wasm32")]
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("data-theme", if dark { "dark" } else { "light" });
                let _ = root.set_attribute("data-onboarded", if onboarded { "true" } else { "false" });
            }
            if let Ok(Some(meta)) = doc.query_selector("meta[name=\"theme-color\"]") {
                let color = if !onboarded {
                    "#1D2A20"
                } else if dark {
                    "#233226"
                } else {
                    "#F7F9F4"
                };
                let _ = meta.set_attribute("content", color);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (dark, onboarded);
}

pub fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::AppState;
    use crate::storage::StoredState;
    use leptos::prelude::GetUntracked;

    #[test]
    fn reload_splash_and_intro_state_transitions() {
        // First launch starts un-onboarded with reload splash disabled
        let first_launch = AppState::from_stored(StoredState::default());
        assert!(!first_launch.onboarded.get_untracked());
        assert!(!first_launch.launch_splash.get_untracked());

        // Completing onboarding shows Home with top-to-bottom reveal active
        first_launch.finish_onboarding();
        assert!(first_launch.onboarded.get_untracked());
        assert!(!first_launch.launch_splash.get_untracked());
        assert!(first_launch.home_reveal.get_untracked());

        // Subsequent reloads (onboarded=true) show morph-only reload splash first
        let reload_launch = AppState::from_stored(StoredState {
            onboarded: true,
            ..StoredState::default()
        });
        assert!(reload_launch.onboarded.get_untracked());
        assert!(reload_launch.launch_splash.get_untracked());

        // Finishing reload splash reveals Home top-to-bottom
        reload_launch.finish_launch_splash();
        assert!(!reload_launch.launch_splash.get_untracked());
        assert!(reload_launch.home_reveal.get_untracked());

        // Replaying intro clears onboarded & reload splash so full intro runs
        reload_launch.replay_intro();
        assert!(!reload_launch.onboarded.get_untracked());
        assert!(!reload_launch.launch_splash.get_untracked());
        assert!(!reload_launch.home_reveal.get_untracked());
    }

    #[test]
    fn japa_108_counter_increments_and_completes_mala() {
        let app = AppState::from_stored(StoredState::default());
        assert_eq!(app.japa_count.get_untracked(), 0);
        assert_eq!(app.japa_rounds.get_untracked(), 0);
        for _ in 0..107 {
            assert!(!app.tap_japa_bead());
        }
        assert_eq!(app.japa_count.get_untracked(), 107);
        assert!(app.tap_japa_bead());
        assert_eq!(app.japa_count.get_untracked(), 108);
        assert_eq!(app.japa_rounds.get_untracked(), 1);
        // Next tap starts round 2 cleanly at bead 1
        assert!(!app.tap_japa_bead());
        assert_eq!(app.japa_count.get_untracked(), 1);
        app.undo_japa_bead();
        assert_eq!(app.japa_count.get_untracked(), 0);
    }
}
