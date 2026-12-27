use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{ui, Lang};
use crate::prayers::{
    japa_ring_dashoffset, BhajanTrack, PrayerItem, JAPA_MANTRA_PRESETS, JAPA_RING_CIRCUMFERENCE,
    JAPA_RING_RADIUS,
};
use crate::state::AppState;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrayersTab {
    Mantras,
    Japa,
    Bhajans,
}

impl PrayersTab {
    fn index(self) -> usize {
        match self {
            PrayersTab::Mantras => 0,
            PrayersTab::Japa => 1,
            PrayersTab::Bhajans => 2,
        }
    }
}

fn trigger_japa_feedback(is_complete: bool, play_sound: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(fn_handle) = js_sys::Function::new_with_args(
            "complete, soundOn",
            r#"
            try {
              if (navigator && typeof navigator.vibrate === 'function') {
                navigator.vibrate(complete ? [25, 45, 25] : 8);
              }
              if (!soundOn) return;
              const Ctx = window.AudioContext || window.webkitAudioContext;
              if (!Ctx) return;
              if (!window.__hhAudioCtx) window.__hhAudioCtx = new Ctx();
              const ctx = window.__hhAudioCtx;
              if (ctx.state === 'suspended') ctx.resume();
              const now = ctx.currentTime;
              const osc = ctx.createOscillator();
              const gain = ctx.createGain();
              osc.type = 'sine';
              osc.frequency.setValueAtTime(complete ? 528 : 432, now);
              gain.gain.setValueAtTime(0.001, now);
              gain.gain.exponentialRampToValueAtTime(complete ? 0.14 : 0.06, now + 0.02);
              gain.gain.exponentialRampToValueAtTime(0.0008, now + (complete ? 0.75 : 0.22));
              osc.connect(gain);
              gain.connect(ctx.destination);
              osc.start(now);
              osc.stop(now + (complete ? 0.78 : 0.24));
            } catch (_) {}
            "#,
        )
        .call2(
            &wasm_bindgen::JsValue::NULL,
            &wasm_bindgen::JsValue::from_bool(is_complete),
            &wasm_bindgen::JsValue::from_bool(play_sound),
        ) {
            let _ = fn_handle;
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (is_complete, play_sound);
}

fn is_browser_online() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .map(|w| w.navigator().on_line())
            .unwrap_or(true)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

#[component]
pub fn PrayersSection(
    sub_tab: RwSignal<PrayersTab>,
    track_idx: RwSignal<usize>,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let tab_anim_seq = RwSignal::new(0u32);
    let bead_pulse_seq = RwSignal::new(0u32);

    let slider_transform = move || {
        let idx = sub_tab.get().index();
        format!("translateX(calc({}% + {}px))", idx * 100, idx * 4)
    };

    let select_sub = move |t: PrayersTab| {
        if sub_tab.get_untracked() != t {
            sub_tab.set(t);
            tab_anim_seq.update(|n| *n = n.wrapping_add(1));
        }
    };

    view! {
        <section class="card prayers-card" style="display:flex;flex-direction:column;gap:12px;">
            <div class="header-row">
                <div>
                    <div class="today-tamil">
                        <AnimText text=move || ui(lang.get()).prayers_title.to_string() />
                    </div>
                    <div class="preview-note" style="margin-top:2px;">
                        <AnimText text=move || ui(lang.get()).prayers_live.to_string() />
                    </div>
                </div>
            </div>

            // 3-way Liquid-Glass Toggle: Mantras | 108 Japa | Bhajan Player
            <div class="seg-track is-3" role="tablist" aria-label="Prayers sections">
                <div class="seg-slider liquid-glass-pill" style:transform=slider_transform></div>
                <button
                    type="button"
                    class=move || if sub_tab.get() == PrayersTab::Mantras { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                    on:click=move |_| select_sub(PrayersTab::Mantras)
                >
                    <AnimText text=move || ui(lang.get()).prayers_tab_mantras.to_string() />
                </button>
                <button
                    type="button"
                    class=move || if sub_tab.get() == PrayersTab::Japa { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                    on:click=move |_| select_sub(PrayersTab::Japa)
                >
                    <AnimText text=move || ui(lang.get()).prayers_tab_japa.to_string() />
                </button>
                <button
                    type="button"
                    class=move || if sub_tab.get() == PrayersTab::Bhajans { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                    on:click=move |_| select_sub(PrayersTab::Bhajans)
                >
                    <AnimText text=move || ui(lang.get()).prayers_tab_bhajans.to_string() />
                </button>
            </div>

            // Active sub-tab panel
            {move || {
                let l = lang.get();
                let t = ui(l);
                let panel_cls = bubble_anim_class(tab_anim_seq.get());

                match sub_tab.get() {
                    PrayersTab::Mantras => {
                        let prayers_opt = state.prayers_data.get();
                        let active_id = state.active_prayer_id.get();
                        match prayers_opt {
                            None => view! {
                                <div class="preview-note">{t.prayers_loading_note}</div>
                            }.into_any(),
                            Some(items) => {
                                let selected: PrayerItem = items
                                    .iter()
                                    .find(|p| p.id == active_id)
                                    .cloned()
                                    .unwrap_or_else(|| items[0].clone());
                                let sel_id = selected.id.clone();
                                let sel_japa = selected.japa_default_name.clone();
                                let simple_script = state.gita_prefs.with(|p| p.simple_script);

                                // Check if bhajans playlist has a track linked to this prayer
                                let linked_track_idx = state.bhajans_data.with(|b| {
                                    b.as_ref().and_then(|list| {
                                        list.iter().position(|tr| tr.prayer_id.as_deref() == Some(sel_id.as_str()))
                                    })
                                });

                                let title = if l == Lang::Ta { selected.title_ta.clone() } else { selected.title_en.clone() };
                                let subtitle = if l == Lang::Ta { selected.tradition_ta.clone() } else { selected.tradition_en.clone() };

                                view! {
                                    <div class=panel_cls style="display:flex;flex-direction:column;gap:12px;">
                                        // Prayer picker pills
                                        <div class="prayer-pills" role="list">
                                            {items.iter().map(|p| {
                                                let pid = p.id.clone();
                                                let pid_cmp = pid.clone();
                                                let lbl = if l == Lang::Ta { p.title_ta.clone() } else { p.title_en.clone() };
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=move || if state.active_prayer_id.get() == pid_cmp { "prayer-pill is-selected liquid-glass-pill slide-interactive" } else { "prayer-pill slide-interactive" }
                                                        on:click=move |_| state.set_active_prayer(pid.clone())
                                                    >
                                                        {lbl}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        // Selected prayer header + IAST/Simple + actions
                                        <div class="prayer-head-box">
                                            <div class="header-row" style="align-items:flex-start;">
                                                <div style="min-width:0;">
                                                    <div style="font-size:20px;font-weight:700;line-height:1.25;">{title}</div>
                                                    <div class="cell-label">{subtitle}</div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="books-script-chip slide-interactive"
                                                    on:click=move |_| state.update_gita_prefs(|p| p.simple_script = !p.simple_script)
                                                >
                                                    {if simple_script { t.gita_simple_label } else { t.gita_iast_label }}
                                                </button>
                                            </div>

                                            <div class="prayer-action-row">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex:1;"
                                                    on:click=move |_| {
                                                        state.select_japa_mantra(sel_japa.clone());
                                                        select_sub(PrayersTab::Japa);
                                                    }
                                                >
                                                    {t.prayers_chant_japa_btn}
                                                </button>
                                                {linked_track_idx.map(|ti| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="pill-btn liquid-glass-pill slide-interactive"
                                                            style="flex:1;background-color:var(--sage-soft);border-color:var(--sage);"
                                                            on:click=move |_| {
                                                                track_idx.set(ti);
                                                                select_sub(PrayersTab::Bhajans);
                                                            }
                                                        >
                                                            {t.prayers_listen_btn}
                                                        </button>
                                                    }
                                                })}
                                            </div>
                                        </div>

                                        // Verses (Tamil + Transliteration + Meaning / Honest Placeholder)
                                        <div class="prayer-verse-list">
                                            {selected.verses.into_iter().map(|vs| {
                                                let translit = if simple_script { vs.simple } else { vs.iast };
                                                view! {
                                                    <article class="prayer-verse-card">
                                                        <div class="books-verse-meta">
                                                            <span class="books-verse-badge">{format!("{}", vs.num)}</span>
                                                        </div>
                                                        <div class="prayer-tamil-text">{vs.tamil}</div>
                                                        <div class="verse-text prayer-translit-text">{translit}</div>
                                                        {match vs.meaning_en {
                                                            Some(m) if !m.trim().is_empty() => view! {
                                                                <p class="prayer-meaning-text">{m}</p>
                                                            }.into_any(),
                                                            _ => view! {
                                                                <div class="prayer-placeholder-note">{t.prayers_meaning_placeholder}</div>
                                                            }.into_any(),
                                                        }}
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </div>

                                        <div class="preview-note" style="margin:0;">
                                            {format!("{}: {} · {}", t.prayers_source_prefix, selected.source_label, selected.license)}
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }
                    }

                    PrayersTab::Japa => {
                        let count = state.japa_count.get();
                        let rounds = state.japa_rounds.get();
                        let active_mantra = state.japa_mantra.get();
                        let sound_on = state.japa_sound.get();
                        let is_complete = count == 108;
                        let dashoffset = japa_ring_dashoffset(count);

                        view! {
                            <div class=panel_cls style="display:flex;flex-direction:column;gap:14px;">
                                // Mantra preset selector
                                <div class="prayer-pills">
                                    {JAPA_MANTRA_PRESETS.iter().copied().map(|(en_m, ta_m)| {
                                        let m_id = en_m.to_string();
                                        let m_cmp = m_id.clone();
                                        let label = if l == Lang::Ta { ta_m } else { en_m };
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if state.japa_mantra.get() == m_cmp { "prayer-pill is-selected liquid-glass-pill slide-interactive" } else { "prayer-pill slide-interactive" }
                                                on:click=move |_| state.select_japa_mantra(m_id.clone())
                                            >
                                                {label}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>

                                <input
                                    type="text"
                                    class="city-input"
                                    prop:value=active_mantra
                                    placeholder=t.japa_custom_placeholder
                                    on:input=move |ev| state.select_japa_mantra(event_target_value(&ev))
                                />

                                // 108 Mala Ring
                                <div class="japa-center-stage">
                                    <div class="japa-ring-wrap">
                                        <svg class="japa-ring-svg" viewBox="0 0 200 200" aria-hidden="true">
                                            <circle
                                                class="japa-ring-bg"
                                                cx="100"
                                                cy="100"
                                                r=JAPA_RING_RADIUS.to_string()
                                            />
                                            <circle
                                                class=if is_complete { "japa-ring-fg is-complete" } else { "japa-ring-fg" }
                                                cx="100"
                                                cy="100"
                                                r=JAPA_RING_RADIUS.to_string()
                                                stroke-dasharray=format!("{:.2}", JAPA_RING_CIRCUMFERENCE)
                                                stroke-dashoffset=format!("{:.2}", dashoffset)
                                            />
                                        </svg>
                                        <div class="japa-ring-center">
                                            <div class=move || {
                                                let _ = bead_pulse_seq.get();
                                                "japa-count-num"
                                            }>
                                                {count}
                                            </div>
                                            <div class="japa-count-sub">"/ 108"</div>
                                        </div>
                                    </div>

                                    <div class="japa-meta-row">
                                        <span class="pill-badge">
                                            {format!("{}: {}", t.japa_rounds_label, rounds)}
                                        </span>
                                        <Show when=move || state.japa_count.get() == 108>
                                            <span class="day-badge">{t.japa_complete_badge}</span>
                                        </Show>
                                    </div>
                                </div>

                                // Large 1-handed iPhone tap area
                                <button
                                    type="button"
                                    class=if is_complete { "japa-tap-btn is-complete liquid-glass-pill slide-interactive" } else { "japa-tap-btn liquid-glass-pill slide-interactive" }
                                    on:click=move |_| {
                                        let completed = state.tap_japa_bead();
                                        bead_pulse_seq.update(|n| *n = n.wrapping_add(1));
                                        trigger_japa_feedback(completed, state.japa_sound.get_untracked());
                                    }
                                >
                                    {t.japa_tap_btn}
                                </button>

                                // Secondary controls: Undo, Reset, Bell Sound
                                <div class="japa-controls-row">
                                    <button
                                        type="button"
                                        class="pill-btn liquid-glass-pill slide-interactive"
                                        on:click=move |_| state.undo_japa_bead()
                                    >
                                        {t.japa_undo_btn}
                                    </button>
                                    <button
                                        type="button"
                                        class="pill-btn liquid-glass-pill slide-interactive"
                                        on:click=move |_| state.reset_japa_round()
                                    >
                                        {t.japa_reset_btn}
                                    </button>
                                    <button
                                        type="button"
                                        class="pill-btn liquid-glass-pill slide-interactive"
                                        on:click=move |_| state.toggle_japa_sound()
                                    >
                                        {if sound_on { t.japa_sound_on } else { t.japa_sound_off }}
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    }

                    PrayersTab::Bhajans => {
                        let bhajans_opt = state.bhajans_data.get();
                        match bhajans_opt {
                            None => view! {
                                <div class="preview-note">{t.prayers_loading_note}</div>
                            }.into_any(),
                            Some(tracks) if tracks.is_empty() => view! {
                                <div class="preview-note">"No tracks configured in assets/data/bhajans.json."</div>
                            }.into_any(),
                            Some(tracks) => {
                                let len = tracks.len();
                                let cur_idx = track_idx.get().min(len - 1);
                                let cur: BhajanTrack = tracks[cur_idx].clone();
                                let cur_title = if l == Lang::Ta { cur.title_ta.clone() } else { cur.title_en.clone() };
                                let cur_artist = if l == Lang::Ta { cur.artist_ta.clone() } else { cur.artist_en.clone() };
                                let linked_prayer = cur.prayer_id.clone();
                                let online = is_browser_online();

                                view! {
                                    <div class=panel_cls style="display:flex;flex-direction:column;gap:12px;">
                                        // Now Playing Deck
                                        <div class="bhajan-now-card">
                                            <div class="header-row" style="align-items:flex-start;">
                                                <div style="min-width:0;">
                                                    <div style="font-size:19px;font-weight:700;line-height:1.25;">{cur_title}</div>
                                                    <div class="cell-label">{format!("{} · {}", cur_artist, cur.duration)}</div>
                                                </div>
                                                <span class="books-verse-badge">{format!("{}/{}", cur_idx + 1, len)}</span>
                                            </div>

                                            // Audio stream (open-licensed WAV/MP3) OR Official YouTube Embed (no audio download)
                                            {if let Some(audio_src) = cur.audio_url.clone() {
                                                view! {
                                                    <audio
                                                        controls
                                                        preload="none"
                                                        class="bhajan-audio-el"
                                                        src=audio_src
                                                    ></audio>
                                                }.into_any()
                                            } else if let Some(yt_id) = cur.youtube_id.clone() {
                                                let embed_url = format!("https://www.youtube-nocookie.com/embed/{}?playsinline=1&rel=0", yt_id);
                                                let watch_url = format!("https://www.youtube.com/watch?v={}", yt_id);
                                                if !online {
                                                    view! {
                                                        <div class="prayer-placeholder-note">
                                                            {t.bhajan_offline_note}
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <div style="display:flex;flex-direction:column;gap:8px;">
                                                            <div class="bhajan-embed-wrap">
                                                                <iframe
                                                                    src=embed_url
                                                                    title=cur.title_en.clone()
                                                                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                                                    allowfullscreen=true
                                                                ></iframe>
                                                            </div>
                                                            <a
                                                                class="pill-btn liquid-glass-pill slide-interactive"
                                                                style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                                                                href=watch_url
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                            >
                                                                {t.bhajan_open_yt}
                                                            </a>
                                                        </div>
                                                    }.into_any()
                                                }
                                            } else {
                                                view! { <div></div> }.into_any()
                                            }}

                                            // Transport controls + optional Jump to Lyrics
                                            <div class="prayer-action-row">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex:1;"
                                                    on:click=move |_| {
                                                        let prev = if cur_idx == 0 { len - 1 } else { cur_idx - 1 };
                                                        track_idx.set(prev);
                                                    }
                                                >
                                                    {t.bhajan_prev}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex:1;"
                                                    on:click=move |_| track_idx.set((cur_idx + 1) % len)
                                                >
                                                    {t.bhajan_next}
                                                </button>
                                                {linked_prayer.map(|pid| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="pill-btn liquid-glass-pill slide-interactive"
                                                            style="flex:1.2;background-color:var(--sage-soft);border-color:var(--sage);"
                                                            on:click=move |_| {
                                                                state.set_active_prayer(pid.clone());
                                                                select_sub(PrayersTab::Mantras);
                                                            }
                                                        >
                                                            {t.bhajan_lyrics_btn}
                                                        </button>
                                                    }
                                                })}
                                            </div>
                                            <div class="preview-note" style="margin:0;">{cur.license}</div>
                                        </div>

                                        // Playlist queue
                                        <div class="cell-label" style="font-weight:700;">{t.bhajan_playlist_title}</div>
                                        <div class="bhajan-queue-list">
                                            {tracks.into_iter().enumerate().map(|(idx, tr)| {
                                                let tr_title = if l == Lang::Ta { tr.title_ta } else { tr.title_en };
                                                let tr_artist = if l == Lang::Ta { tr.artist_ta } else { tr.artist_en };
                                                let is_cur = idx == cur_idx;
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=if is_cur { "bhajan-queue-item is-selected liquid-glass-pill slide-interactive" } else { "bhajan-queue-item slide-interactive" }
                                                        on:click=move |_| track_idx.set(idx)
                                                    >
                                                        <div style="min-width:0;">
                                                            <div style="font-weight:700;">{tr_title}</div>
                                                            <div class="picker-sub">{tr_artist}</div>
                                                        </div>
                                                        <span class="cell-label" style="white-space:nowrap;flex-shrink:0;">{tr.duration}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }
                    }
                }
            }}
        </section>
    }
}
