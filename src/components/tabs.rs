use crate::components::calendar::CalendarView;
use crate::components::gita::GitaReaderView;
use crate::components::jathagam::JathagamView;
use crate::components::prayers::{PrayersSection, PrayersTab};
use crate::components::AnimText;
use crate::i18n::{find_raasi, ui};
use crate::state::{AppState, Tab};
use leptos::prelude::*;

#[component]
pub fn BottomNav() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let active_tab = state.active_tab;

    let slider_transform = move || {
        let idx = active_tab.get().index();
        format!("translateX(calc({}% + {}px))", idx * 100, idx * 4)
    };

    let switch_tab = move |tab: Tab| {
        state.home_reveal.set(false);
        active_tab.set(tab);
        if let Some(win) = web_sys::window() {
            win.scroll_to_with_x_and_y(0.0, 0.0);
        }
    };

    view! {
        <nav class=move || if state.home_reveal.get() { "bottom-nav home-reveal-5" } else { "bottom-nav" } aria-label="Primary navigation">
            <div
                class="nav-slider liquid-glass-pill"
                style:transform=slider_transform
                style:opacity=move || if active_tab.get() == Tab::Jathagam { "0" } else { "1" }
            ></div>
            <button
                type="button"
                class=move || if active_tab.get() == Tab::Home { "nav-btn is-active slide-interactive" } else { "nav-btn slide-interactive" }
                on:click=move |_| switch_tab(Tab::Home)
            >
                <AnimText text=move || ui(lang.get()).tab_home.to_string() />
            </button>
            <button
                type="button"
                class=move || if active_tab.get() == Tab::Calendar { "nav-btn is-active slide-interactive" } else { "nav-btn slide-interactive" }
                on:click=move |_| switch_tab(Tab::Calendar)
            >
                <AnimText text=move || ui(lang.get()).tab_calendar.to_string() />
            </button>
            <button
                type="button"
                class=move || if active_tab.get() == Tab::Gita { "nav-btn is-active slide-interactive" } else { "nav-btn slide-interactive" }
                on:click=move |_| switch_tab(Tab::Gita)
            >
                <AnimText text=move || ui(lang.get()).tab_gita.to_string() />
            </button>
            <button
                type="button"
                class=move || if active_tab.get() == Tab::Devotional { "nav-btn is-active slide-interactive" } else { "nav-btn slide-interactive" }
                on:click=move |_| switch_tab(Tab::Devotional)
            >
                <AnimText text=move || ui(lang.get()).tab_devotional.to_string() />
            </button>
        </nav>
    }
}

#[component]
pub fn CalendarShell() -> impl IntoView {
    view! {
        <CalendarView />
    }
}

#[component]
pub fn GitaShell() -> impl IntoView {
    view! {
        <GitaReaderView />
    }
}

#[component]
pub fn JathagamShell() -> impl IntoView {
    view! {
        <JathagamView />
    }
}

#[component]
pub fn DevotionalShell() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let query = RwSignal::new(String::new());
    let prayers_sub_tab = RwSignal::new(PrayersTab::Mantras);
    let bhajan_track_idx = RwSignal::new(0usize);

    Effect::new(move |_| {
        state.ensure_prayers_loaded();
        state.ensure_bhajans_loaded();
    });

    let popular_items = [
        ("M.S. Subbulakshmi", "M.S. Subbulakshmi"),
        ("Hanuman Chalisa", "Hanuman Chalisa"),
        ("Gayatri Mantra", "Gayatri Mantra"),
        ("Lingashtakam", "Lingashtakam Stotram"),
        ("Tamil Devotional", "South Indian & Tamil Devotional"),
    ];

    let song_url = move || {
        let q = query.get();
        let trimmed = q.trim();
        let term = if trimmed.is_empty() {
            "M.S. Subbulakshmi devotional songs"
        } else {
            trimmed
        };
        let encoded = js_sys::encode_uri_component(term);
        format!("https://www.youtube.com/results?search_query={}", encoded)
    };

    let lyrics_url = move || {
        let q = query.get();
        let trimmed = q.trim();
        let term = if trimmed.is_empty() {
            "Lingashtakam lyrics Tamil English"
        } else {
            trimmed
        };
        let encoded = js_sys::encode_uri_component(&format!("{} lyrics", term));
        format!("https://duckduckgo.com/?q={}", encoded)
    };

    view! {
        <div class="animate-panel-enter" style="display:flex;flex-direction:column;gap:14px;">
            <section class="card" style="display:flex;flex-direction:column;gap:12px;">
                <div class="today-tamil">
                    <AnimText text=move || ui(lang.get()).devotional_search_title.to_string() />
                </div>
                <input
                    type="text"
                    class="city-input"
                    prop:value=move || query.get()
                    placeholder="M.S. Subbulakshmi, Hanuman Chalisa…"
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
                <div style="display:flex;flex-direction:column;gap:6px;">
                    <div class="cell-label" style="font-weight:700;">
                        <AnimText text=move || ui(lang.get()).devotional_popular.to_string() />
                    </div>
                    <div class="popular-row-scroll" role="list">
                        {popular_items.into_iter().map(|(short_lbl, search_val)| {
                            view! {
                                <button
                                    type="button"
                                    class="popular-chip popular-chip-compact slide-interactive"
                                    on:click=move |_| query.set(search_val.to_string())
                                >
                                    {short_lbl}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
                <div class="today-pair">
                    <a
                        class="pill-btn slide-interactive"
                        style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;background-color:var(--sage-soft);border-color:var(--sage);"
                        href=song_url
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        <AnimText text=move || ui(lang.get()).devotional_search_songs.to_string() />
                    </a>
                    <a
                        class="pill-btn slide-interactive"
                        style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;"
                        href=lyrics_url
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        <AnimText text=move || ui(lang.get()).devotional_search_lyrics.to_string() />
                    </a>
                </div>
            </section>

            <PrayersSection sub_tab=prayers_sub_tab track_idx=bhajan_track_idx />

            <div class="devo-grid">
                <section class="card col-5" style="background-color: var(--surface-alt);">
                    <div class="today-tamil">
                        <AnimText text=move || ui(lang.get()).raasi_palan_title.to_string() />
                    </div>
                    <div class="preview-note">
                        <AnimText text=move || {
                            let t = ui(lang.get());
                            state.raasi.get()
                                .and_then(|id| find_raasi(&id))
                                .map(|item| item.label(lang.get()).to_string())
                                .unwrap_or_else(|| t.not_set.to_string())
                        } />
                    </div>
                </section>

                <section class="card col-7">
                    <div class="today-tamil">
                        <AnimText text=move || ui(lang.get()).videos_title.to_string() />
                    </div>
                    <div class="preview-note">
                        <AnimText text=move || ui(lang.get()).videos_shell_desc.to_string() />
                    </div>
                </section>
            </div>
        </div>
    }
}
