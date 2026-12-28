use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{ui, Lang};
use crate::prayers::{
    build_synced_lines_for_track, format_mm_ss, japa_ring_dashoffset, word_start_sec,
    word_state_at_time, PlaybackWordState, JAPA_MANTRA_PRESETS,
    JAPA_RING_CIRCUMFERENCE, JAPA_RING_RADIUS,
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
        let _ = js_sys::Function::new_with_args(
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
        );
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

fn ensure_yt_player(video_id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_sys::Function::new_with_args(
            "vid",
            r#"
            try {
              if (!window.__hhYtCtl) {
                window.__hhYtCtl = {
                  player: null,
                  ready: false,
                  videoId: '',
                  pendingId: '',
                  cur: 0,
                  dur: 0,
                  playing: false,
                  apiRequested: false,
                  ensureMount: function(id) {
                    const mount = document.getElementById('hh-bhajan-yt-mount');
                    if (!mount || !id) return;
                    const slot = document.getElementById('hh-bhajan-yt-slot');
                    if (this.player && this.ready && slot && mount.contains(slot)) {
                      if (this.videoId !== id) {
                        this.videoId = id;
                        this.cur = 0;
                        this.playing = false;
                        try { this.player.cueVideoById(id); } catch (_) {}
                      }
                      return;
                    }
                    this.pendingId = id;
                    if (window.YT && typeof window.YT.Player === 'function') {
                      this.createPlayer(mount, id);
                    } else if (!this.apiRequested) {
                      this.apiRequested = true;
                      const prevCb = window.onYouTubeIframeAPIReady;
                      window.onYouTubeIframeAPIReady = () => {
                        if (typeof prevCb === 'function') { try { prevCb(); } catch (_) {} }
                        const m = document.getElementById('hh-bhajan-yt-mount');
                        if (m && this.pendingId) this.createPlayer(m, this.pendingId);
                      };
                      const sc = document.createElement('script');
                      sc.src = 'https://www.youtube.com/iframe_api';
                      sc.async = true;
                      document.head.appendChild(sc);
                    }
                  },
                  createPlayer: function(mount, id) {
                    try {
                      if (this.player && typeof this.player.destroy === 'function') {
                        try { this.player.destroy(); } catch (_) {}
                      }
                      mount.innerHTML = '<div id="hh-bhajan-yt-slot"></div>';
                      this.ready = false;
                      this.videoId = id;
                      this.cur = 0;
                      this.playing = false;
                      const cfg = {
                        width: '100%',
                        height: '100%',
                        videoId: id,
                        host: 'https://www.youtube.com',
                        playerVars: {
                          playsinline: 1,
                          rel: 0,
                          enablejsapi: 1
                        },
                        events: {
                          onReady: (ev) => {
                            this.ready = true;
                            try {
                              const d = ev.target.getDuration();
                              if (Number.isFinite(d) && d > 0) this.dur = d;
                              if (this.pendingId && this.pendingId !== this.videoId) {
                                const nextId = this.pendingId;
                                this.videoId = nextId;
                                ev.target.cueVideoById(nextId);
                              }
                            } catch (_) {}
                          },
                          onStateChange: (ev) => {
                            this.playing = (ev.data === 1);
                            try {
                              const c = ev.target.getCurrentTime();
                              if (Number.isFinite(c)) this.cur = c;
                              const d = ev.target.getDuration();
                              if (Number.isFinite(d) && d > 0) this.dur = d;
                            } catch (_) {}
                          }
                        }
                      };
                      if (window.location && /^https?:/.test(window.location.origin || '')) {
                        cfg.playerVars.origin = window.location.origin;
                      }
                      this.player = new window.YT.Player('hh-bhajan-yt-slot', cfg);
                    } catch (_) {}
                  }
                };
              }
              window.__hhYtCtl.ensureMount(vid);
            } catch (_) {}
            "#,
        )
        .call1(&wasm_bindgen::JsValue::NULL, &wasm_bindgen::JsValue::from_str(video_id));
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = video_id;
}

fn destroy_yt_player() {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_sys::Function::new_no_args(
            r#"
            try {
              const ctl = window.__hhYtCtl;
              if (ctl) {
                if (ctl.player && typeof ctl.player.destroy === 'function') {
                  try { ctl.player.destroy(); } catch (_) {}
                }
                ctl.player = null;
                ctl.ready = false;
                ctl.videoId = '';
                ctl.cur = 0;
                ctl.dur = 0;
                ctl.playing = false;
              }
            } catch (_) {}
            "#,
        )
        .call0(&wasm_bindgen::JsValue::NULL);
    }
}

fn poll_playback_state() -> (f64, f64, bool, bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(res) = js_sys::Function::new_no_args(
            r#"
            try {
              const a = document.getElementById('hh-bhajan-audio');
              if (a) {
                return [
                  Number.isFinite(a.currentTime) ? a.currentTime : 0,
                  Number.isFinite(a.duration) ? a.duration : 0,
                  !a.paused && !a.ended,
                  true
                ];
              }
              const ctl = window.__hhYtCtl;
              if (ctl && ctl.player && ctl.ready) {
                let c = ctl.cur;
                let d = ctl.dur;
                let st = ctl.playing ? 1 : 2;
                try {
                  if (typeof ctl.player.getCurrentTime === 'function') {
                    const tc = ctl.player.getCurrentTime();
                    if (Number.isFinite(tc)) c = tc;
                  }
                  if (typeof ctl.player.getDuration === 'function') {
                    const td = ctl.player.getDuration();
                    if (Number.isFinite(td) && td > 0) d = td;
                  }
                  if (typeof ctl.player.getPlayerState === 'function') {
                    st = ctl.player.getPlayerState();
                  }
                } catch (_) {}
                ctl.cur = c;
                ctl.dur = d;
                ctl.playing = (st === 1);
                return [c || 0, d || 0, st === 1, true];
              }
            } catch (_) {}
            return [0, 0, false, false];
            "#,
        )
        .call0(&wasm_bindgen::JsValue::NULL)
        {
            let arr = js_sys::Array::from(&res);
            let c = arr.get(0).as_f64().unwrap_or(0.0);
            let d = arr.get(1).as_f64().unwrap_or(0.0);
            let p = arr.get(2).as_bool().unwrap_or(false);
            let has_live = arr.get(3).as_bool().unwrap_or(false);
            return (c, d, p, has_live);
        }
    }
    (0.0, 0.0, false, false)
}

fn toggle_media_playback() {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_sys::Function::new_no_args(
            r#"
            try {
              const a = document.getElementById('hh-bhajan-audio');
              if (a) {
                if (a.paused || a.ended) { a.play().catch(() => {}); } else { a.pause(); }
                return;
              }
              const ctl = window.__hhYtCtl;
              if (ctl && ctl.player && ctl.ready) {
                let st = ctl.playing ? 1 : 2;
                try {
                  if (typeof ctl.player.getPlayerState === 'function') st = ctl.player.getPlayerState();
                } catch (_) {}
                if (st === 1) {
                  if (typeof ctl.player.pauseVideo === 'function') ctl.player.pauseVideo();
                } else {
                  if (typeof ctl.player.playVideo === 'function') ctl.player.playVideo();
                }
              }
            } catch (_) {}
            "#,
        )
        .call0(&wasm_bindgen::JsValue::NULL);
    }
}

fn seek_media_player(target_sec: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_sys::Function::new_with_args(
            "sec",
            r#"
            try {
              const a = document.getElementById('hh-bhajan-audio');
              if (a) {
                a.currentTime = sec;
                if (a.paused) { a.play().catch(() => {}); }
              }
              const ctl = window.__hhYtCtl;
              if (ctl && ctl.player && ctl.ready) {
                ctl.cur = sec;
                if (typeof ctl.player.seekTo === 'function') {
                  ctl.player.seekTo(sec, true);
                }
                if (typeof ctl.player.playVideo === 'function') {
                  ctl.player.playVideo();
                }
              }
            } catch (_) {}
            "#,
        )
        .call1(
            &wasm_bindgen::JsValue::NULL,
            &wasm_bindgen::JsValue::from_f64(target_sec),
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = target_sec;
}

fn scroll_spotify_line(line_idx: usize) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_sys::Function::new_with_args(
            "idx",
            r#"
            try {
              const box = document.getElementById('spotify-lyrics-scroll');
              const el = document.getElementById('lyric-line-' + idx);
              if (box && el) {
                const boxRect = box.getBoundingClientRect();
                const elRect = el.getBoundingClientRect();
                const relTop = elRect.top - boxRect.top + box.scrollTop;
                const target = Math.max(0, relTop - box.clientHeight * 0.36);
                box.scrollTo({ top: target, behavior: 'smooth' });
              }
            } catch (_) {}
            "#,
        )
        .call1(
            &wasm_bindgen::JsValue::NULL,
            &wasm_bindgen::JsValue::from_f64(line_idx as f64),
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = line_idx;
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

    // Mantras starts collapsed so user can scroll smoothly past Prayers
    let opened_prayer = RwSignal::new(None::<String>);
    let show_meaning = RwSignal::new(false);

    // Spotify-style live synced lyrics state inside Bhajan Player
    let lyrics_open = RwSignal::new(false);
    let auto_follow = RwSignal::new(true);
    let cur_time_sec = RwSignal::new(0.0f64);
    let known_dur_sec = RwSignal::new(0.0f64);
    let player_is_playing = RwSignal::new(false);
    let offset_sec = RwSignal::new(0.0f64);
    let last_scrolled_line = RwSignal::new(None::<usize>);

    // Sync YT.Player cleanly only when sub_tab == Bhajans and track changes
    Effect::new(move |_| {
        let on_bhajans = sub_tab.get() == PrayersTab::Bhajans;
        let idx = track_idx.get();
        let yt_opt = state.bhajans_data.with(|opt| {
            opt.as_ref().and_then(|list| {
                if list.is_empty() {
                    None
                } else {
                    list[idx.min(list.len() - 1)].youtube_id.clone()
                }
            })
        });
        if on_bhajans && is_browser_online() {
            if let Some(vid) = yt_opt {
                #[cfg(target_arch = "wasm32")]
                {
                    use wasm_bindgen::JsCast;
                    let v = vid;
                    if let Some(win) = web_sys::window() {
                        let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                            ensure_yt_player(&v);
                        });
                        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
                    } else {
                        ensure_yt_player(&v);
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = vid;
            } else {
                destroy_yt_player();
            }
        } else {
            destroy_yt_player();
        }
    });

    // Authoritative 100ms live telemetry poll:
    // Self-heals mount if DOM changed, and mirrors real player play/pause state & time.
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(handle) = leptos::prelude::set_interval_with_handle(
            move || {
                if sub_tab.get_untracked() != PrayersTab::Bhajans {
                    return;
                }
                let expected_yt = state.bhajans_data.with_untracked(|opt| {
                    let idx = track_idx.get_untracked();
                    opt.as_ref().and_then(|list| {
                        list.get(idx.min(list.len().saturating_sub(1)))
                            .and_then(|tr| tr.youtube_id.clone())
                    })
                });
                if let Some(ref vid) = expected_yt {
                    if is_browser_online() {
                        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                            if doc.get_element_by_id("hh-bhajan-yt-mount").is_some()
                                && doc.get_element_by_id("hh-bhajan-yt-slot").is_none()
                            {
                                ensure_yt_player(vid);
                            }
                        }
                    }
                }
                let (live_cur, live_dur, is_playing, has_live) = poll_playback_state();
                if live_dur > 0.0 {
                    known_dur_sec.set(live_dur);
                }
                if has_live {
                    player_is_playing.set(is_playing);
                    let synced_t = (live_cur + offset_sec.get_untracked()).max(0.0);
                    if (cur_time_sec.get_untracked() - synced_t).abs() > 0.04 {
                        cur_time_sec.set(synced_t);
                    }
                } else {
                    player_is_playing.set(false);
                }
            },
            std::time::Duration::from_millis(100),
        ) {
            on_cleanup(move || handle.clear());
        }
    }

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

    let switch_track = move |next_idx: usize| {
        track_idx.set(next_idx);
        cur_time_sec.set(0.0);
        known_dur_sec.set(0.0);
        player_is_playing.set(false);
        offset_sec.set(0.0);
        last_scrolled_line.set(None);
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

            // Sub-tab 1: Mantras & Slokas
            <Show when=move || sub_tab.get() == PrayersTab::Mantras>
                {move || {
                    let l = lang.get();
                    let t = ui(l);
                    let panel_cls = bubble_anim_class(tab_anim_seq.get());
                    let prayers_opt = state.prayers_data.get();

                    match prayers_opt {
                        None => view! {
                            <div class="preview-note">{t.prayers_loading_note}</div>
                        }.into_any(),
                        Some(items) => {
                            let open_id = opened_prayer.get();
                            match open_id.and_then(|oid| items.iter().find(|p| p.id == oid).cloned()) {
                                None => view! {
                                    <div class=panel_cls style="display:flex;flex-direction:column;gap:10px;">
                                        <div class="preview-note" style="margin:0;">{t.prayers_pick_hint}</div>
                                        <div class="prayer-picker-grid">
                                            {items.into_iter().map(|p| {
                                                let pid = p.id.clone();
                                                let lbl = if l == Lang::Ta { p.title_ta } else { p.title_en };
                                                let cnt = p.verses.len();
                                                let cnt_lbl = if l == Lang::En && cnt == 1 {
                                                    "1 verse".to_string()
                                                } else {
                                                    format!("{} {}", cnt, t.prayers_verses_word)
                                                };
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="prayer-tile liquid-glass-pill slide-interactive"
                                                        on:click=move |_| {
                                                            show_meaning.set(false);
                                                            state.set_active_prayer(pid.clone());
                                                            opened_prayer.set(Some(pid.clone()));
                                                        }
                                                    >
                                                        <span class="prayer-tile-title">{lbl}</span>
                                                        <span class="picker-sub">{cnt_lbl}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_any(),
                                Some(selected) => {
                                    let sel_id = selected.id.clone();
                                    let is_hanuman = sel_id == "hanuman-chalisa";
                                    let sel_japa = selected.japa_default_name.clone();
                                    let simple_script = state.gita_prefs.with(|p| p.simple_script);
                                    let has_any_meaning = !is_hanuman
                                        && selected.verses.iter().any(|v| v.meaning_en.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false));

                                    let linked_track_idx = state.bhajans_data.with(|b| {
                                        b.as_ref().and_then(|list| {
                                            list.iter().position(|tr| tr.prayer_id.as_deref() == Some(sel_id.as_str()))
                                        })
                                    });
                                    let has_audio = linked_track_idx.is_some();

                                    let title = if l == Lang::Ta { selected.title_ta.clone() } else { selected.title_en.clone() };
                                    let subtitle = if l == Lang::Ta { selected.tradition_ta.clone() } else { selected.tradition_en.clone() };

                                    view! {
                                        <div class="prayer-single-box liquid-glass-pill animate-glass-pop">
                                            <div class="header-row" style="align-items:flex-start;">
                                                <div style="min-width:0;">
                                                    <div style="font-size:20px;font-weight:700;line-height:1.25;">{title}</div>
                                                    <div class="cell-label">{subtitle}</div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex-shrink:0;"
                                                    on:click=move |_| opened_prayer.set(None)
                                                >
                                                    {t.close_btn}
                                                </button>
                                            </div>

                                            // Utility chips row (clean separation, zero overlap)
                                            <div class="prayer-util-row">
                                                <button
                                                    type="button"
                                                    class="books-script-chip slide-interactive"
                                                    on:click=move |_| state.update_gita_prefs(|p| p.simple_script = !p.simple_script)
                                                >
                                                    {if simple_script { t.gita_simple_label } else { t.gita_iast_label }}
                                                </button>
                                                <Show when=move || has_any_meaning>
                                                    <button
                                                        type="button"
                                                        class="books-script-chip slide-interactive"
                                                        on:click=move |_| show_meaning.update(|m| *m = !*m)
                                                    >
                                                        {move || if show_meaning.get() { t.prayers_hide_meaning } else { t.prayers_show_meaning }}
                                                    </button>
                                                </Show>
                                            </div>

                                            // Primary actions in fixed equal grid (zero overlap or awkward wrapping)
                                            <div class=if has_audio { "prayer-primary-actions is-two" } else { "prayer-primary-actions" }>
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive prayer-cta-btn"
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
                                                            class="pill-btn liquid-glass-pill slide-interactive prayer-cta-btn is-accent"
                                                            on:click=move |_| {
                                                                switch_track(ti);
                                                                lyrics_open.set(true);
                                                                select_sub(PrayersTab::Bhajans);
                                                            }
                                                        >
                                                            {t.prayers_listen_btn}
                                                        </button>
                                                    }
                                                })}
                                            </div>

                                            // One unified flowing lyrics container
                                            <div class="prayer-single-flow">
                                                {selected.verses.into_iter().map(|vs| {
                                                    let translit = if simple_script { vs.simple } else { vs.iast };
                                                    let meaning_opt = vs.meaning_en.clone();
                                                    view! {
                                                        <div class="prayer-flow-stanza">
                                                            <span class="prayer-flow-num">{format!("{}.", vs.num)}</span>
                                                            <div style="min-width:0;flex:1;display:flex;flex-direction:column;gap:4px;">
                                                                <Show when=move || !is_hanuman>
                                                                    <div class="prayer-tamil-text">{vs.tamil.clone()}</div>
                                                                </Show>
                                                                <div class="verse-text prayer-translit-text">{translit}</div>
                                                                <Show when=move || show_meaning.get() && !is_hanuman>
                                                                    {meaning_opt.clone().map(|m| view! {
                                                                        <p class="prayer-meaning-text">{m}</p>
                                                                    })}
                                                                </Show>
                                                            </div>
                                                        </div>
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
                    }
                }}
            </Show>

            // Sub-tab 2: 108 Japa Counter
            <Show when=move || sub_tab.get() == PrayersTab::Japa>
                {move || {
                    let l = lang.get();
                    let t = ui(l);
                    let panel_cls = bubble_anim_class(tab_anim_seq.get());
                    let count = state.japa_count.get();
                    let rounds = state.japa_rounds.get();
                    let active_mantra = state.japa_mantra.get();
                    let sound_on = state.japa_sound.get();
                    let is_complete = count == 108;
                    let dashoffset = japa_ring_dashoffset(count);

                    view! {
                        <div class=panel_cls style="display:flex;flex-direction:column;gap:14px;">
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
                    }
                }}
            </Show>

            // Sub-tab 3: Spotify-style Bhajan Player (player deck stays persistently mounted!)
            <Show when=move || sub_tab.get() == PrayersTab::Bhajans>
                {move || {
                    let tracks_opt = state.bhajans_data.get();

                    match tracks_opt {
                        None => view! {
                            <div class="preview-note">{move || ui(lang.get()).prayers_loading_note}</div>
                        }.into_any(),
                        Some(tracks) if tracks.is_empty() => view! {
                            <div class="preview-note">"No tracks configured in assets/data/bhajans.json."</div>
                        }.into_any(),
                        Some(tracks) => {
                            let len = tracks.len();
                            let has_lyrics_sig = move || {
                                state.bhajans_data.with(|opt| {
                                    opt.as_ref()
                                        .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                        .and_then(|tr| tr.prayer_id.as_ref())
                                        .map(|pid| {
                                            state.prayers_data.with(|po| {
                                                po.as_ref()
                                                    .map(|list| list.iter().any(|p| &p.id == pid))
                                                    .unwrap_or(false)
                                            })
                                        })
                                        .unwrap_or(false)
                                })
                            };
                            let has_audio_sig = move || {
                                state.bhajans_data.with(|opt| {
                                    opt.as_ref()
                                        .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                        .map(|tr| tr.audio_url.is_some())
                                        .unwrap_or(false)
                                })
                            };
                            let has_yt_sig = move || {
                                state.bhajans_data.with(|opt| {
                                    opt.as_ref()
                                        .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                        .map(|tr| tr.audio_url.is_none() && tr.youtube_id.is_some())
                                        .unwrap_or(false)
                                })
                            };
                            let online = is_browser_online();

                            view! {
                                <div class="animate-glass-pop" style="display:flex;flex-direction:column;gap:12px;">
                                    // Keep .bhajan-now-card and #hh-bhajan-yt-mount NEVER unmounted when switching tracks or toggling Lyrics!
                                    <div class=move || if lyrics_open.get() && has_lyrics_sig() { "bhajan-spotify-split is-open" } else { "bhajan-spotify-split" }>
                                        <div class="bhajan-now-card">
                                            <div class="header-row" style="align-items:flex-start;">
                                                <div style="min-width:0;">
                                                    <div style="font-size:19px;font-weight:700;line-height:1.25;">
                                                        {move || {
                                                            state.bhajans_data.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                                                    .map(|tr| if lang.get() == Lang::Ta { tr.title_ta.clone() } else { tr.title_en.clone() })
                                                                    .unwrap_or_default()
                                                            })
                                                        }}
                                                    </div>
                                                    <div class="cell-label">
                                                        {move || {
                                                            state.bhajans_data.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                                                    .map(|tr| {
                                                                        let art = if lang.get() == Lang::Ta { &tr.artist_ta } else { &tr.artist_en };
                                                                        format!("{} · {}", art, tr.duration)
                                                                    })
                                                                    .unwrap_or_default()
                                                            })
                                                        }}
                                                    </div>
                                                </div>
                                                <span class="books-verse-badge">
                                                    {move || format!("{}/{}", track_idx.get().min(len - 1) + 1, len)}
                                                </span>
                                            </div>

                                            <Show when=has_audio_sig>
                                                <audio
                                                    id="hh-bhajan-audio"
                                                    controls
                                                    preload="metadata"
                                                    class="bhajan-audio-el"
                                                    src=move || {
                                                        state.bhajans_data.with(|opt| {
                                                            opt.as_ref()
                                                                .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                                                .and_then(|tr| tr.audio_url.clone())
                                                                .unwrap_or_default()
                                                        })
                                                    }
                                                    on:play=move |_| player_is_playing.set(true)
                                                    on:pause=move |_| player_is_playing.set(false)
                                                    on:ended=move |_| player_is_playing.set(false)
                                                    on:seeked=move |_| {
                                                        let (lc, ld, ip, hl) = poll_playback_state();
                                                        if ld > 0.0 { known_dur_sec.set(ld); }
                                                        if hl {
                                                            player_is_playing.set(ip);
                                                            cur_time_sec.set((lc + offset_sec.get_untracked()).max(0.0));
                                                        }
                                                    }
                                                ></audio>
                                            </Show>

                                            <Show when=move || has_yt_sig() && !online>
                                                <div class="prayer-placeholder-note">
                                                    {move || ui(lang.get()).bhajan_offline_note}
                                                </div>
                                            </Show>

                                            <Show when=move || has_yt_sig() && online>
                                                <div style="display:flex;flex-direction:column;gap:8px;">
                                                    <div class="bhajan-embed-wrap">
                                                        <div id="hh-bhajan-yt-mount" style="width:100%;height:100%;"></div>
                                                    </div>
                                                    <a
                                                        class="pill-btn liquid-glass-pill slide-interactive"
                                                        style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                                                        href=move || {
                                                            state.bhajans_data.with(|opt| {
                                                                opt.as_ref()
                                                                    .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                                                    .and_then(|tr| tr.youtube_id.as_ref())
                                                                    .map(|id| format!("https://www.youtube.com/watch?v={}", id))
                                                                    .unwrap_or_default()
                                                            })
                                                        }
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                    >
                                                        {move || ui(lang.get()).bhajan_open_yt}
                                                    </a>
                                                </div>
                                            </Show>

                                            <div class="prayer-action-row">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex:1;"
                                                    on:click=move |_| {
                                                        let ci = track_idx.get_untracked().min(len - 1);
                                                        let prev = if ci == 0 { len - 1 } else { ci - 1 };
                                                        switch_track(prev);
                                                    }
                                                >
                                                    {move || ui(lang.get()).bhajan_prev}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="flex:1;"
                                                    on:click=move |_| {
                                                        let ci = track_idx.get_untracked().min(len - 1);
                                                        switch_track((ci + 1) % len);
                                                    }
                                                >
                                                    {move || ui(lang.get()).bhajan_next}
                                                </button>
                                                <Show when=has_lyrics_sig>
                                                    <button
                                                        type="button"
                                                        class="pill-btn liquid-glass-pill slide-interactive"
                                                        style="flex:1.25;background-color:var(--sage-soft);border-color:var(--sage);"
                                                        on:click=move |_| {
                                                            let opening = !lyrics_open.get_untracked();
                                                            if opening {
                                                                let (lc, ld, ip, hl) = poll_playback_state();
                                                                if ld > 0.0 { known_dur_sec.set(ld); }
                                                                if hl {
                                                                    player_is_playing.set(ip);
                                                                    cur_time_sec.set((lc + offset_sec.get_untracked()).max(0.0));
                                                                }
                                                                last_scrolled_line.set(None);
                                                            }
                                                            lyrics_open.set(opening);
                                                        }
                                                    >
                                                        {move || {
                                                            let t = ui(lang.get());
                                                            if lyrics_open.get() { t.bhajan_close_lyrics } else { t.bhajan_lyrics_btn }
                                                        }}
                                                    </button>
                                                </Show>
                                            </div>
                                            <div class="preview-note" style="margin:0;">
                                                {move || {
                                                    state.bhajans_data.with(|opt| {
                                                        opt.as_ref()
                                                            .and_then(|l| l.get(track_idx.get().min(l.len().saturating_sub(1))))
                                                            .map(|tr| tr.license.clone())
                                                            .unwrap_or_default()
                                                    })
                                                }}
                                            </div>
                                        </div>

                                        // Right-hand (or stacked below on portrait phone) Spotify-style Lyrics Panel
                                        <Show when=move || lyrics_open.get() && has_lyrics_sig()>
                                            {move || {
                                                let l = lang.get();
                                                let t = ui(l);
                                                let active_tr_opt = state.bhajans_data.with(|b| {
                                                    b.as_ref().and_then(|list| list.get(track_idx.get().min(list.len().saturating_sub(1))).cloned())
                                                });
                                                let prayer_opt = active_tr_opt.as_ref().and_then(|tr| {
                                                    tr.prayer_id.as_ref().and_then(|pid| {
                                                        state.prayers_data.with(|opt| {
                                                            opt.as_ref().and_then(|list| list.iter().find(|p| &p.id == pid).cloned())
                                                        })
                                                    })
                                                });
                                                let (Some(track_for_lyrics), Some(prayer)) = (active_tr_opt, prayer_opt) else {
                                                    return view! { <div></div> }.into_any();
                                                };
                                                let fallback_dur = (track_for_lyrics.duration_sec.max(20)) as f64;
                                                let simple_script = state.gita_prefs.with(|p| p.simple_script);
                                                let synced_lines = build_synced_lines_for_track(
                                                    &prayer,
                                                    Some(&track_for_lyrics),
                                                    simple_script,
                                                );
                                                let p_title = if l == Lang::Ta { prayer.title_ta.clone() } else { prayer.title_en.clone() };
                                                let lines_for_memo = synced_lines.clone();
                                                let word_state = Memo::new(move |_| {
                                                    word_state_at_time(&lines_for_memo, cur_time_sec.get())
                                                });
                                                let lines_for_click = synced_lines.clone();

                                                // Scroll smoothly when active line advances (never inside a CSS closure)
                                                Effect::new(move |_| {
                                                    if !auto_follow.get() {
                                                        return;
                                                    }
                                                    match word_state.get() {
                                                        PlaybackWordState::Word(al, _) | PlaybackWordState::InterludePastLine(al) => {
                                                            if last_scrolled_line.get_untracked() != Some(al) {
                                                                last_scrolled_line.set(Some(al));
                                                                scroll_spotify_line(al);
                                                            }
                                                        }
                                                        _ => {}
                                                    }
                                                });

                                                // Immediate jump-scroll on Lyrics reopen if mid-song
                                                match word_state.get_untracked() {
                                                    PlaybackWordState::Word(li, _) | PlaybackWordState::InterludePastLine(li) => {
                                                        last_scrolled_line.set(Some(li));
                                                        scroll_spotify_line(li);
                                                    }
                                                    _ => {}
                                                }

                                                view! {
                                                    <div class="spotify-lyrics-card animate-glass-pop">
                                                        <div class="spotify-lyrics-head">
                                                            <div style="min-width:0;">
                                                                <div class="spotify-lyrics-title">{p_title}</div>
                                                                <div class="spotify-lyrics-sub">
                                                                    {move || {
                                                                        let kd = known_dur_sec.get();
                                                                        let eff_dur = if kd > 1.0 { kd } else { fallback_dur };
                                                                        let cur_s = cur_time_sec.get();
                                                                        let st = if player_is_playing.get() {
                                                                            match word_state.get() {
                                                                                PlaybackWordState::Intro => t.bhajan_status_intro,
                                                                                PlaybackWordState::OutroPastAll => t.bhajan_status_outro,
                                                                                _ => t.bhajan_status_playing,
                                                                            }
                                                                        } else {
                                                                            t.bhajan_status_paused
                                                                        };
                                                                        format!("{} · {} / {}", st, format_mm_ss(cur_s), format_mm_ss(eff_dur))
                                                                    }}
                                                                </div>
                                                            </div>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                on:click=move |_| lyrics_open.set(false)
                                                            >
                                                                {t.close_btn}
                                                            </button>
                                                        </div>

                                                        <div class="spotify-lyrics-controls">
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                style="background-color:rgba(126,148,107,0.34);border-color:rgba(182,197,178,0.58);"
                                                                on:click=move |_| toggle_media_playback()
                                                            >
                                                                {move || if player_is_playing.get() {
                                                                    if l == Lang::Ta { "நிறுத்து" } else { "Pause" }
                                                                } else {
                                                                    if l == Lang::Ta { "இயக்கு" } else { "Play" }
                                                                }}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                on:click=move |_| state.update_gita_prefs(|p| p.simple_script = !p.simple_script)
                                                            >
                                                                {if simple_script { t.gita_simple_label } else { t.gita_iast_label }}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                on:click=move |_| auto_follow.update(|a| *a = !*a)
                                                            >
                                                                {move || if auto_follow.get() { t.bhajan_sync_follow } else { t.bhajan_sync_paused }}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                on:click=move |_| offset_sec.update(|o| *o -= 2.0)
                                                            >
                                                                "−2s"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive spotify-ctrl-btn"
                                                                on:click=move |_| offset_sec.update(|o| *o += 2.0)
                                                            >
                                                                "+2s"
                                                            </button>
                                                        </div>

                                                        <div class="spotify-lyrics-sub" style="margin:-4px 0 0;">{t.bhajan_sync_tap_hint}</div>

                                                        <div id="spotify-lyrics-scroll" class="spotify-lyrics-scroll">
                                                            {synced_lines.iter().enumerate().map(|(li, line)| {
                                                                let lines_ref = lines_for_click.clone();
                                                                let words = line.words.clone();
                                                                let tamil_line = line.tamil_line.clone();

                                                                view! {
                                                                    <div id=format!("lyric-line-{}", li) class="spotify-lyric-line">
                                                                        {tamil_line.map(|tl| view! {
                                                                            <div class="spotify-tamil-sub">{tl}</div>
                                                                        })}
                                                                        <div class="spotify-words-wrap">
                                                                            {words.into_iter().enumerate().map(|(wi, w)| {
                                                                                let lines_tap = lines_ref.clone();
                                                                                view! {
                                                                                    <button
                                                                                        type="button"
                                                                                        class=move || {
                                                                                            match word_state.get() {
                                                                                                PlaybackWordState::Word(al, aw) => {
                                                                                                    if al == li && aw == wi {
                                                                                                        "lyric-word is-active"
                                                                                                    } else if al > li || (al == li && aw > wi) {
                                                                                                        "lyric-word is-past"
                                                                                                    } else {
                                                                                                        "lyric-word"
                                                                                                    }
                                                                                                }
                                                                                                PlaybackWordState::InterludePastLine(pl) => {
                                                                                                    if li <= pl { "lyric-word is-past" } else { "lyric-word" }
                                                                                                }
                                                                                                PlaybackWordState::OutroPastAll => "lyric-word is-past",
                                                                                                PlaybackWordState::Intro => "lyric-word",
                                                                                            }
                                                                                        }
                                                                                        on:click=move |_| {
                                                                                            let target = word_start_sec(&lines_tap, li, wi);
                                                                                            let seek_raw = (target - offset_sec.get_untracked()).max(0.0);
                                                                                            cur_time_sec.set(target);
                                                                                            auto_follow.set(true);
                                                                                            last_scrolled_line.set(Some(li));
                                                                                            seek_media_player(seek_raw);
                                                                                        }
                                                                                    >
                                                                                        <span class="lyric-word-text">{w.text}</span>
                                                                                    </button>
                                                                                }
                                                                            }).collect_view()}
                                                                        </div>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            }}
                                        </Show>
                                    </div>

                                    // Playlist queue
                                    <div class="cell-label" style="font-weight:700;">
                                        {move || ui(lang.get()).bhajan_playlist_title}
                                    </div>
                                    <div class="bhajan-queue-list">
                                        {move || {
                                            let l = lang.get();
                                            let cur_i = track_idx.get().min(len - 1);
                                            state.bhajans_data.with(|opt| {
                                                opt.as_ref().map(|list| {
                                                    list.iter().enumerate().map(|(idx, tr)| {
                                                        let tr_title = if l == Lang::Ta { tr.title_ta.clone() } else { tr.title_en.clone() };
                                                        let tr_artist = if l == Lang::Ta { tr.artist_ta.clone() } else { tr.artist_en.clone() };
                                                        let tr_dur = tr.duration.clone();
                                                        let is_cur = idx == cur_i;
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class=if is_cur { "bhajan-queue-item is-selected liquid-glass-pill slide-interactive" } else { "bhajan-queue-item slide-interactive" }
                                                                on:click=move |_| switch_track(idx)
                                                            >
                                                                <div style="min-width:0;">
                                                                    <div style="font-weight:700;">{tr_title}</div>
                                                                    <div class="picker-sub">{tr_artist}</div>
                                                                </div>
                                                                <span class="cell-label" style="white-space:nowrap;flex-shrink:0;">{tr_dur}</span>
                                                            </button>
                                                        }
                                                    }).collect_view()
                                                })
                                            })
                                        }}
                                    </div>
                                </div>
                            }.into_any()
                        }
                    }
                }}
            </Show>
        </section>
    }
}
