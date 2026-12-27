use crate::components::city_picker::CityPicker;
use crate::components::lagnam_calc::LagnamPicker;
use crate::components::AnimText;
use crate::i18n::{find_nakshatra, find_raasi, ui, NAKSHATRAS, RAASIS};
use crate::state::{AppState, ProfileField, Tab};
use leptos::prelude::*;

#[component]
pub fn ProfileHeader() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let dark_mode = state.dark_mode;
    let active_picker = state.active_picker;
    let name_edit = RwSignal::new(state.name.get_untracked());

    let toggle_field = move |field: ProfileField| {
        if active_picker.get_untracked() == Some(field) {
            active_picker.set(None);
        } else {
            if field == ProfileField::Settings {
                name_edit.set(state.name.get_untracked());
            }
            active_picker.set(Some(field));
        }
    };

    let go_home = move |_| {
        state.home_reveal.set(false);
        active_picker.set(None);
        state.active_tab.set(Tab::Home);
        if let Some(win) = web_sys::window() {
            win.scroll_to_with_x_and_y(0.0, 0.0);
        }
    };

    view! {
        <header class=move || {
            let mut cls = String::from("app-header");
            if active_picker.get().is_some() {
                cls.push_str(" has-picker");
            }
            if state.home_reveal.get() {
                cls.push_str(" home-reveal-1");
            }
            cls
        }>
            <div class="header-row">
                <button
                    type="button"
                    class="header-brand-btn slide-interactive"
                    aria-label="Hindu Handbook Home"
                    on:click=go_home
                >
                    <div class="header-title">
                        <AnimText text=move || ui(lang.get()).app_title.to_string() />
                    </div>
                    <div class="header-greeting">
                        <AnimText text=move || {
                            let t = ui(lang.get());
                            let n = state.name.get();
                            if n.trim().is_empty() {
                                t.offline_ready.to_string()
                            } else {
                                format!("{}, {}", t.vanakkam, n)
                            }
                        } />
                    </div>
                </button>
                <div class="header-actions">
                    <button
                        type="button"
                        class="pill-btn liquid-glass-pill slide-interactive"
                        on:click=move |_| state.toggle_lang()
                    >
                        <AnimText text=move || ui(lang.get()).lang_switch_label.to_string() />
                    </button>
                    <button
                        type="button"
                        class="pill-btn liquid-glass-pill slide-interactive"
                        on:click=move |_| state.toggle_dark_mode()
                    >
                        <AnimText text=move || {
                            let t = ui(lang.get());
                            if dark_mode.get() { t.theme_light.to_string() } else { t.theme_dark.to_string() }
                        } />
                    </button>
                    <button
                        type="button"
                        class="pill-btn liquid-glass-pill icon-btn slide-interactive"
                        aria-label="Settings"
                        on:click=move |_| toggle_field(ProfileField::Settings)
                    >
                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="12" cy="12" r="3"></circle>
                            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.78 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"></path>
                        </svg>
                    </button>
                </div>
            </div>

            // Small inline profile line + always-visible pinned Jathagam button
            <div class="profile-bar-row">
                <div class="profile-line">
                <button
                    type="button"
                    class=move || if state.city.get().is_none() { "profile-chip is-unset slide-interactive" } else { "profile-chip slide-interactive" }
                    on:click=move |_| toggle_field(ProfileField::City)
                >
                    <AnimText
                        text=move || {
                            let t = ui(lang.get());
                            state.city.get().map(|c| c.name).unwrap_or_else(|| t.city_unset.to_string())
                        }
                        trigger=state.city_anim_seq
                    />
                </button>
                <span aria-hidden="true">"·"</span>
                <button
                    type="button"
                    class=move || if state.raasi.get().is_none() { "profile-chip is-unset slide-interactive" } else { "profile-chip slide-interactive" }
                    on:click=move |_| toggle_field(ProfileField::Raasi)
                >
                    <AnimText
                        text=move || {
                            let t = ui(lang.get());
                            state.raasi.get()
                                .and_then(|id| find_raasi(&id))
                                .map(|item| item.short_label(lang.get()).to_string())
                                .unwrap_or_else(|| t.raasi_label.to_string())
                        }
                        trigger=state.raasi_anim_seq
                    />
                </button>
                <span aria-hidden="true">"·"</span>
                <button
                    type="button"
                    class=move || if state.nakshatra.get().is_none() { "profile-chip is-unset slide-interactive" } else { "profile-chip slide-interactive" }
                    on:click=move |_| toggle_field(ProfileField::Nakshatra)
                >
                    <AnimText
                        text=move || {
                            let t = ui(lang.get());
                            state.nakshatra.get()
                                .and_then(|id| find_nakshatra(&id))
                                .map(|item| item.short_label(lang.get()).to_string())
                                .unwrap_or_else(|| t.nakshatra_label.to_string())
                        }
                        trigger=state.nakshatra_anim_seq
                    />
                </button>
                <span aria-hidden="true">"·"</span>
                <button
                    type="button"
                    class=move || if state.lagnam.get().is_none() { "profile-chip is-unset slide-interactive" } else { "profile-chip slide-interactive" }
                    on:click=move |_| toggle_field(ProfileField::Lagnam)
                >
                    <AnimText
                        text=move || {
                            let t = ui(lang.get());
                            state.lagnam.get()
                                .and_then(|id| find_raasi(&id))
                                .map(|item| item.short_label(lang.get()).to_string())
                                .unwrap_or_else(|| t.lagnam_label.to_string())
                        }
                        trigger=state.lagnam_anim_seq
                    />
                </button>
                </div>
                <button
                    type="button"
                    class=move || if state.active_tab.get() == crate::state::Tab::Jathagam { "profile-chip is-jathagam-chip is-active slide-interactive" } else { "profile-chip is-jathagam-chip slide-interactive" }
                    on:click=move |_| {
                        active_picker.set(None);
                        state.home_reveal.set(false);
                        let next_tab = if state.active_tab.get_untracked() == crate::state::Tab::Jathagam {
                            crate::state::Tab::Home
                        } else {
                            crate::state::Tab::Jathagam
                        };
                        state.active_tab.set(next_tab);
                        if let Some(win) = web_sys::window() {
                            win.scroll_to_with_x_and_y(0.0, 0.0);
                        }
                    }
                >
                    <AnimText text=move || ui(lang.get()).jathagam_btn.to_string() />
                </button>
            </div>

            // Quick inline 2-tap picker drawer
            {move || match active_picker.get() {
                None => view! { <div></div> }.into_any(),
                Some(ProfileField::City) => view! {
                    <div class="profile-drawer animate-glass-pop">
                        <div class="drawer-head">
                            <span class="drawer-title">{move || ui(lang.get()).city_label}</span>
                            <div style="display:flex;gap:8px;">
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| { state.set_city(None); active_picker.set(None); }>
                                    {move || ui(lang.get()).clear_choice}
                                </button>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| active_picker.set(None)>
                                    {move || ui(lang.get()).close_btn}
                                </button>
                            </div>
                        </div>
                        <CityPicker on_pick=Callback::new(move |city| {
                            state.set_city(Some(city));
                            active_picker.set(None);
                        }) />
                    </div>
                }.into_any(),
                Some(ProfileField::Raasi) => view! {
                    <div class="profile-drawer animate-glass-pop">
                        <div class="drawer-head">
                            <span class="drawer-title">{move || ui(lang.get()).raasi_label}</span>
                            <div style="display:flex;gap:8px;">
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| { state.set_raasi(None); active_picker.set(None); }>
                                    {move || ui(lang.get()).clear_choice}
                                </button>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| active_picker.set(None)>
                                    {move || ui(lang.get()).close_btn}
                                </button>
                            </div>
                        </div>
                        <div class="picker-grid">
                            {RAASIS.iter().copied().map(|item| {
                                let id = item.id;
                                view! {
                                    <button
                                        type="button"
                                        class=move || if state.raasi.get().as_deref() == Some(id) { "picker-option is-selected liquid-glass-pill slide-interactive" } else { "picker-option slide-interactive" }
                                        on:click=move |_| {
                                            state.set_raasi(Some(id.to_string()));
                                            active_picker.set(None);
                                        }
                                    >
                                        <span>{item.ta}</span>
                                        <span class="picker-sub">{item.en}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any(),
                Some(ProfileField::Nakshatra) => view! {
                    <div class="profile-drawer animate-glass-pop">
                        <div class="drawer-head">
                            <span class="drawer-title">{move || ui(lang.get()).nakshatra_label}</span>
                            <div style="display:flex;gap:8px;">
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| { state.set_nakshatra(None); active_picker.set(None); }>
                                    {move || ui(lang.get()).clear_choice}
                                </button>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| active_picker.set(None)>
                                    {move || ui(lang.get()).close_btn}
                                </button>
                            </div>
                        </div>
                        <div class="picker-grid">
                            {NAKSHATRAS.iter().copied().map(|item| {
                                let id = item.id;
                                view! {
                                    <button
                                        type="button"
                                        class=move || if state.nakshatra.get().as_deref() == Some(id) { "picker-option is-selected liquid-glass-pill slide-interactive" } else { "picker-option slide-interactive" }
                                        on:click=move |_| {
                                            state.set_nakshatra(Some(id.to_string()));
                                            active_picker.set(None);
                                        }
                                    >
                                        <span>{item.ta}</span>
                                        <span class="picker-sub">{item.en}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any(),
                Some(ProfileField::Lagnam) => view! {
                    <div class="profile-drawer animate-glass-pop">
                        <div class="drawer-head">
                            <span class="drawer-title">{move || ui(lang.get()).lagnam_label}</span>
                            <div style="display:flex;gap:8px;">
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| { state.set_lagnam(None); active_picker.set(None); }>
                                    {move || ui(lang.get()).clear_choice}
                                </button>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| active_picker.set(None)>
                                    {move || ui(lang.get()).close_btn}
                                </button>
                            </div>
                        </div>
                        <LagnamPicker on_selected=Callback::new(move |val: Option<String>| {
                            state.set_lagnam(val);
                            active_picker.set(None);
                        }) />
                    </div>
                }.into_any(),
                Some(ProfileField::Settings) => view! {
                    <div class="profile-drawer animate-glass-pop">
                        <div class="drawer-head">
                            <span class="drawer-title">{move || ui(lang.get()).settings_title}</span>
                            <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| active_picker.set(None)>
                                {move || ui(lang.get()).close_btn}
                            </button>
                        </div>
                        <div style="display:flex;flex-direction:column;gap:8px;">
                            <label class="cell-label" for="settings-name-input">{move || ui(lang.get()).your_name_label}</label>
                            <div style="display:flex;gap:8px;">
                                <input
                                    id="settings-name-input"
                                    type="text"
                                    class="city-input"
                                    prop:value=move || name_edit.get()
                                    on:input=move |ev| name_edit.set(event_target_value(&ev))
                                />
                                <button
                                    type="button"
                                    class="pill-btn liquid-glass-pill slide-interactive"
                                    style="background-color:var(--sage-soft);border-color:var(--sage);"
                                    on:click=move |_| {
                                        let trimmed = name_edit.get_untracked().trim().to_string();
                                        if !trimmed.is_empty() {
                                            state.set_name(trimmed);
                                            active_picker.set(None);
                                        }
                                    }
                                >
                                    {move || ui(lang.get()).save_name_btn}
                                </button>
                            </div>
                        </div>
                        <div class="picker-grid">
                            <button type="button" class="picker-option slide-interactive" on:click=move |_| active_picker.set(Some(ProfileField::City))>
                                <span>{move || ui(lang.get()).city_label}</span>
                                <span class="picker-sub">
                                    <AnimText
                                        text=move || state.city.get().map(|c| c.display_label()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())
                                        trigger=state.city_anim_seq
                                    />
                                </span>
                            </button>
                            <button type="button" class="picker-option slide-interactive" on:click=move |_| active_picker.set(Some(ProfileField::Raasi))>
                                <span>{move || ui(lang.get()).raasi_label}</span>
                                <span class="picker-sub">
                                    <AnimText
                                        text=move || state.raasi.get().and_then(|id| find_raasi(&id)).map(|r| r.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())
                                        trigger=state.raasi_anim_seq
                                    />
                                </span>
                            </button>
                            <button type="button" class="picker-option slide-interactive" on:click=move |_| active_picker.set(Some(ProfileField::Nakshatra))>
                                <span>{move || ui(lang.get()).nakshatra_label}</span>
                                <span class="picker-sub">
                                    <AnimText
                                        text=move || state.nakshatra.get().and_then(|id| find_nakshatra(&id)).map(|n| n.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())
                                        trigger=state.nakshatra_anim_seq
                                    />
                                </span>
                            </button>
                            <button type="button" class="picker-option slide-interactive" on:click=move |_| active_picker.set(Some(ProfileField::Lagnam))>
                                <span>{move || ui(lang.get()).lagnam_label}</span>
                                <span class="picker-sub">
                                    <AnimText
                                        text=move || state.lagnam.get().and_then(|id| find_raasi(&id)).map(|r| r.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())
                                        trigger=state.lagnam_anim_seq
                                    />
                                </span>
                            </button>
                        </div>
                        <button
                            type="button"
                            class="pill-btn liquid-glass-pill slide-interactive"
                            style="width:100%;"
                            on:click=move |_| state.replay_intro()
                        >
                            {move || ui(lang.get()).replay_intro_btn}
                        </button>
                    </div>
                }.into_any(),
            }}
        </header>
    }
}
