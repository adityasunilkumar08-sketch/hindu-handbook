use crate::components::city_picker::CityPicker;
use crate::components::lagnam_calc::LagnamPicker;
use crate::components::{anim_lang_class, AnimText};
use crate::i18n::{find_nakshatra, find_raasi, ui, Lang, NAKSHATRAS, RAASIS};
use crate::panchang::{default_city_chennai, parse_tz, today_in_tz};
use crate::state::{prefers_reduced_motion, AppState, ProfileField};
use chrono::Datelike;
use gloo_timers::callback::{Interval, Timeout};
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Intro,
    AskName,
    WelcomeOrbit,
    TellUs,
    PreparingHome,
}

fn clip_behind(d: f64) -> String {
    if d <= 0.0 {
        "polygon(0% 0%, 0% 0%, 0% 0%)".to_string()
    } else if d <= 1.0 {
        let p = d * 100.0;
        format!("polygon(0% 0%, {p:.2}% 0%, 0% {p:.2}%)")
    } else if d < 2.0 {
        let p = (d - 1.0) * 100.0;
        format!("polygon(0% 0%, 100% 0%, 100% {p:.2}%, {p:.2}% 100%, 0% 100%)")
    } else {
        "polygon(0% 0%, 100% 0%, 100% 100%, 0% 100%)".to_string()
    }
}

fn clip_ahead(d: f64) -> String {
    if d <= 0.0 {
        "polygon(0% 0%, 100% 0%, 100% 100%, 0% 100%)".to_string()
    } else if d <= 1.0 {
        let p = d * 100.0;
        format!("polygon({p:.2}% 0%, 100% 0%, 100% 100%, 0% 100%, 0% {p:.2}%)")
    } else if d < 2.0 {
        let p = (d - 1.0) * 100.0;
        format!("polygon(100% {p:.2}%, 100% 100%, {p:.2}% 100%)")
    } else {
        "polygon(100% 100%, 100% 100%, 100% 100%)".to_string()
    }
}

/// Break multi-word or long names into centered lines and compute a balanced font size.
fn format_name_lines(full_name: &str) -> (Vec<String>, u32) {
    let words: Vec<&str> = full_name.split_whitespace().collect();
    if words.is_empty() {
        return (vec!["Friend!".to_string()], 44);
    }

    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for w in words {
        if current.is_empty() {
            current.push_str(w);
        } else if current.chars().count() + 1 + w.chars().count() <= 11 {
            current.push(' ');
            current.push_str(w);
        } else {
            lines.push(current);
            current = w.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if let Some(last) = lines.last_mut() {
        last.push('!');
    }

    let max_len = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1) as f64;
    let mut size = if max_len > 7.0 {
        (330.0 / max_len).round().max(20.0) as u32
    } else {
        44
    };
    if lines.len() >= 2 {
        size = size.min(32);
    }
    (lines, size)
}

#[derive(Default)]
struct AnimHandles {
    timeouts: Vec<Timeout>,
    interval: Option<Interval>,
    raf_id: Option<i32>,
    raf_cb: Option<Closure<dyn FnMut(f64)>>,
}

impl AnimHandles {
    fn clear(&mut self) {
        self.timeouts.clear();
        self.interval.take();
        if let Some(id) = self.raf_id.take() {
            if let Some(w) = web_sys::window() {
                let _ = w.cancel_animation_frame(id);
            }
        }
        self.raf_cb.take();
    }
}

fn start_wipe_raf(
    handles: StoredValue<RefCell<AnimHandles>, LocalStorage>,
    duration_ms: f64,
    on_step: impl Fn(f64) + 'static,
    on_done: impl Fn() + 'static,
) {
    let Some(win) = web_sys::window() else {
        on_done();
        return;
    };
    let start_ms: Rc<RefCell<Option<f64>>> = Rc::new(RefCell::new(None));
    let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let cb_clone = cb.clone();

    *cb.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
        let s = {
            let mut opt = start_ms.borrow_mut();
            *opt.get_or_insert(now)
        };
        let raw = ((now - s) / duration_ms).clamp(0.0, 1.0);
        let eased = if raw < 0.5 {
            2.0 * raw * raw
        } else {
            1.0 - (-2.0 * raw + 2.0).powi(2) / 2.0
        };
        on_step(eased);

        if raw < 1.0 {
            if let Some(w) = web_sys::window() {
                if let Some(ref c) = *cb_clone.borrow() {
                    if let Ok(next_id) = w.request_animation_frame(c.as_ref().unchecked_ref()) {
                        let _ = handles.try_with_value(|h| {
                            h.borrow_mut().raf_id = Some(next_id);
                        });
                    }
                }
            }
        } else {
            on_done();
            *cb_clone.borrow_mut() = None;
        }
    }) as Box<dyn FnMut(f64)>));

    if let Some(ref c) = *cb.borrow() {
        if let Ok(id) = win.request_animation_frame(c.as_ref().unchecked_ref()) {
            let _ = handles.try_with_value(|h| {
                h.borrow_mut().raf_id = Some(id);
            });
        }
    };
}

#[component]
pub fn OnboardingFlow() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let seq = state.lang_anim_seq;

    let stage = RwSignal::new(Stage::Intro);
    let name_draft = RwSignal::new(state.name.get_untracked());
    let name_error = RwSignal::new(false);
    let setup_picker = RwSignal::new(None::<ProfileField>);

    // Stage 1 shimmer wipe signals
    let hero_tamil = RwSignal::new(false);
    let hero_beam = RwSignal::new("-40%".to_string());
    let hero_en_clip = RwSignal::new(clip_behind(2.0));
    let hero_ta_clip = RwSignal::new(clip_behind(0.0));

    // Stage 3 orbit + handwriting + delayed Continue button signals
    let greet_tamil = RwSignal::new(false);
    let greet_beam = RwSignal::new("-40%".to_string());
    let greet_en_clip = RwSignal::new("none".to_string());
    let greet_ta_clip = RwSignal::new(clip_behind(0.0));
    let show_continue_btn = RwSignal::new(false);
    let icons_landed = RwSignal::new(false);
    let icons_orbiting = RwSignal::new(false);
    // (cut_pct, nib_visible, nib_left_pct, nib_bob_y, finished)
    let line_cuts = RwSignal::new(Vec::<(f64, bool, f64, f64, bool)>::new());

    // Signal shared only when Stage::PreparingHome is fading its topbar out
    let prep_fading = RwSignal::new(false);

    let anim_handles = StoredValue::new_local(RefCell::new(AnimHandles::default()));
    on_cleanup(move || {
        let _ = anim_handles.try_with_value(|h| h.borrow_mut().clear());
    });

    // Manage Stage 1 4-second shimmer wipe & Stage 3 handwriting + orbit choreography
    Effect::new(move |_| {
        let current = stage.get();
        let reduced = prefers_reduced_motion();
        let _ = anim_handles.try_with_value(|h| h.borrow_mut().clear());

        match current {
            Stage::Intro => {
                let start_ta = lang.get_untracked() == Lang::Ta;
                hero_tamil.set(start_ta);
                hero_en_clip.set(clip_behind(if start_ta { 0.0 } else { 2.0 }));
                hero_ta_clip.set(clip_behind(if start_ta { 2.0 } else { 0.0 }));
                hero_beam.set("-40%".to_string());

                if !reduced {
                    let interval = Interval::new(4000, move || {
                        let to_ta = !hero_tamil.get_untracked();
                        start_wipe_raf(
                            anim_handles,
                            1250.0,
                            move |eased| {
                                let d = -0.15 + eased * 2.3;
                                hero_beam.set(format!("{:.2}%", d * 50.0));
                                if to_ta {
                                    hero_ta_clip.set(clip_behind(d));
                                    hero_en_clip.set(clip_ahead(d));
                                } else {
                                    hero_en_clip.set(clip_behind(d));
                                    hero_ta_clip.set(clip_ahead(d));
                                }
                            },
                            move || {
                                hero_tamil.set(to_ta);
                                hero_en_clip.set(clip_behind(if to_ta { 0.0 } else { 2.0 }));
                                hero_ta_clip.set(clip_behind(if to_ta { 2.0 } else { 0.0 }));
                                hero_beam.set("-40%".to_string());
                            },
                        );
                    });
                    let _ = anim_handles.try_with_value(|h| h.borrow_mut().interval = Some(interval));
                }
            }
            Stage::WelcomeOrbit => {
                let start_ta = lang.get_untracked() == Lang::Ta;
                greet_tamil.set(start_ta);
                greet_en_clip.set(if start_ta { clip_behind(0.0) } else { "none".to_string() });
                greet_ta_clip.set(if start_ta { "none".to_string() } else { clip_behind(0.0) });
                greet_beam.set("-40%".to_string());

                let (lines, _) = format_name_lines(&state.name.get_untracked());
                let line_count = lines.len();
                let total_chars: usize = lines.iter().map(|l| l.chars().count()).sum();
                let write_ms = (500.0 + (total_chars as f64) * 90.0).clamp(850.0, 2000.0);

                if reduced {
                    line_cuts.set(vec![(0.0, false, 100.0, 0.0, true); line_count]);
                    icons_landed.set(true);
                    icons_orbiting.set(false);
                    show_continue_btn.set(true);
                } else {
                    line_cuts.set(vec![(100.0, false, 0.0, 0.0, false); line_count]);
                    icons_landed.set(false);
                    icons_orbiting.set(false);
                    show_continue_btn.set(false);

                    // Continue button pops in at 1.5s
                    let t_btn = Timeout::new(1500, move || {
                        show_continue_btn.set(true);
                    });

                    // Handwriting starts after "Welcome" rises from bottom (540ms)
                    let mut cum_segments = Vec::with_capacity(line_count);
                    let mut acc = 0.0;
                    for l in &lines {
                        let span = (l.chars().count().max(1) as f64) / (total_chars.max(1) as f64);
                        cum_segments.push((acc, span, l.chars().count()));
                        acc += span;
                    }

                    let t_write = Timeout::new(540, move || {
                        start_wipe_raf(
                            anim_handles,
                            write_ms,
                            move |t| {
                                let mut next = Vec::with_capacity(cum_segments.len());
                                for &(seg_start, seg_span, chars_len) in &cum_segments {
                                    let local = ((t - seg_start) / seg_span).clamp(0.0, 1.0);
                                    let eased = if local < 0.5 {
                                        2.0 * local * local
                                    } else {
                                        1.0 - (-2.0 * local + 2.0).powi(2) / 2.0
                                    };
                                    let pct = eased * 100.0;
                                    let cut = 100.0 - pct;
                                    let bob = (eased * std::f64::consts::PI * (chars_len.max(3) as f64)).sin() * 3.5;
                                    let writing = local > 0.01 && local < 0.99 && t < 0.98;
                                    next.push((cut, writing, pct, bob, local >= 1.0));
                                }
                                line_cuts.set(next);
                            },
                            move || {
                                line_cuts.set(vec![(0.0, false, 100.0, 0.0, true); line_count]);
                            },
                        );
                    });

                    // Out-of-bounds icons fly in after handwriting, then start slow rotation
                    let fly_start = (540.0 + write_ms - 140.0).max(600.0) as u32;
                    let t_fly = Timeout::new(fly_start, move || {
                        icons_landed.set(true);
                    });
                    let t_orbit = Timeout::new(fly_start + 920, move || {
                        icons_orbiting.set(true);
                    });

                    let interval = Interval::new(4000, move || {
                        let to_ta = !greet_tamil.get_untracked();
                        start_wipe_raf(
                            anim_handles,
                            1250.0,
                            move |eased| {
                                let d = -0.15 + eased * 2.3;
                                greet_beam.set(format!("{:.2}%", d * 50.0));
                                if to_ta {
                                    greet_ta_clip.set(clip_behind(d));
                                    greet_en_clip.set(clip_ahead(d));
                                } else {
                                    greet_en_clip.set(clip_behind(d));
                                    greet_ta_clip.set(clip_ahead(d));
                                }
                            },
                            move || {
                                greet_tamil.set(to_ta);
                                greet_en_clip.set(if to_ta { clip_behind(0.0) } else { "none".to_string() });
                                greet_ta_clip.set(if to_ta { "none".to_string() } else { clip_behind(0.0) });
                                greet_beam.set("-40%".to_string());
                            },
                        );
                    });

                    let _ = anim_handles.try_with_value(|handles_cell| {
                        let mut h = handles_cell.borrow_mut();
                        h.timeouts.push(t_btn);
                        h.timeouts.push(t_write);
                        h.timeouts.push(t_fly);
                        h.timeouts.push(t_orbit);
                        h.interval = Some(interval);
                    });
                }
            }
            Stage::PreparingHome => {
                prep_fading.set(false);
            }
            _ => {}
        }
    });

    // Sync Stage 3 / Stage 1 active language immediately if user clicks language toggle
    let on_toggle_lang = move |_| {
        state.toggle_lang();
        let is_ta = state.lang.get_untracked() == Lang::Ta;
        if stage.get_untracked() == Stage::Intro {
            hero_tamil.set(is_ta);
            hero_en_clip.set(clip_behind(if is_ta { 0.0 } else { 2.0 }));
            hero_ta_clip.set(clip_behind(if is_ta { 2.0 } else { 0.0 }));
        } else if stage.get_untracked() == Stage::WelcomeOrbit {
            greet_tamil.set(is_ta);
            greet_en_clip.set(if is_ta { clip_behind(0.0) } else { "none".to_string() });
            greet_ta_clip.set(if is_ta { "none".to_string() } else { clip_behind(0.0) });
        }
    };

    let submit_name = move || {
        let trimmed = name_draft.get_untracked().trim().to_string();
        if trimmed.is_empty() {
            name_error.set(true);
        } else {
            name_error.set(false);
            state.set_name(trimmed);
            stage.set(Stage::WelcomeOrbit);
        }
    };

    view! {
        <div class="onboarding-root animate-glass-pop">
            <div class="onboarding-inner">
                <div class=move || if stage.get() == Stage::PreparingHome && prep_fading.get() { "onboarding-top prep-fade-top" } else { "onboarding-top" }>
                    <button
                        type="button"
                        class="liquid-glass-pill slide-interactive pill-btn"
                        style="border-radius: 9999px; font-size: 16px;"
                        on:click=on_toggle_lang
                    >
                        <AnimText text=move || ui(lang.get()).lang_switch_label.to_string() />
                    </button>
                </div>

                {move || match stage.get() {
                    Stage::Intro => view! {
                        <div class="onboarding-center">
                            <h1
                                class="hello-title-stack"
                                style=move || format!("--beam: {};", hero_beam.get())
                                aria-label="Hindu Handbook"
                            >
                                <span
                                    class="hello-glass-title hello-script hello-lang-layer"
                                    style=move || format!("font-size: 64px; clip-path: {};", hero_en_clip.get())
                                >
                                    <span style="display:block;">"Hindu"</span>
                                    <span style="display:block;margin-top:-6px;">"Handbook"</span>
                                </span>
                                <span
                                    class="hello-glass-title hello-lang-layer"
                                    style=move || format!("font-size: 50px; font-weight: 700; clip-path: {};", hero_ta_clip.get())
                                >
                                    <span style="display:block;">"இந்து"</span>
                                    <span style="display:block;">"கையேடு"</span>
                                </span>
                            </h1>
                            <p style="font-size: 20px; font-weight: 500; margin: 0;">
                                <AnimText text=move || ui(lang.get()).welcome_prompt.to_string() />
                            </p>
                        </div>
                        <div style="padding-top: 16px;">
                            <button
                                type="button"
                                class="liquid-glass-pill slide-interactive cta-btn"
                                on:click=move |_| stage.set(Stage::AskName)
                            >
                                <AnimText text=move || ui(lang.get()).get_started.to_string() />
                            </button>
                        </div>
                    }.into_any(),

                    Stage::AskName => view! {
                        <div class="onboarding-center animate-panel-enter">
                            <div
                                class=move || {
                                    let base = if lang.get() == Lang::En {
                                        "hello-glass-title hello-script"
                                    } else {
                                        "hello-glass-title"
                                    };
                                    format!("{} {}", base, anim_lang_class(seq.get()))
                                }
                                style=move || if lang.get() == Lang::En {
                                    "font-size: 52px; line-height: 1.35;"
                                } else {
                                    "font-size: 42px; font-weight: 700; line-height: 1.2;"
                                }
                            >
                                {move || ui(lang.get()).ask_name_title}
                            </div>
                            <input
                                type="text"
                                class="liquid-glass-pill name-input"
                                prop:value=move || name_draft.get()
                                placeholder=move || ui(lang.get()).name_placeholder
                                on:input=move |ev| {
                                    name_draft.set(event_target_value(&ev));
                                    name_error.set(false);
                                }
                                on:keydown=move |ev| {
                                    if ev.key() == "Enter" {
                                        submit_name();
                                    }
                                }
                            />
                            <Show when=move || name_error.get()>
                                <p style="font-size: 16px; color: #F2DFDC; margin: 0;">
                                    <AnimText text=move || ui(lang.get()).name_required.to_string() />
                                </p>
                            </Show>
                        </div>
                        <div style="padding-top: 16px;">
                            <button
                                type="button"
                                class="liquid-glass-pill slide-interactive cta-btn"
                                on:click=move |_| submit_name()
                            >
                                <AnimText text=move || ui(lang.get()).next_btn.to_string() />
                            </button>
                        </div>
                    }.into_any(),

                    Stage::WelcomeOrbit => {
                        let (lines, font_size) = format_name_lines(&state.name.get_untracked());
                        let word_size = if lines.len() >= 2 { 34 } else { 40 };

                        let emblems = [
                            ("./assets/img/trishul.png", "Shiva Trishul", "orbit-pos-top", "-200px", "-230px"),
                            ("./assets/img/chakra.png", "Sudarshana Chakra", "orbit-pos-right", "220px", "-190px"),
                            ("./assets/img/vel.png", "Murugan Vel", "orbit-pos-bottom", "200px", "230px"),
                            ("./assets/img/ganesha.png", "Lord Ganesha", "orbit-pos-left", "-220px", "190px"),
                        ];

                        view! {
                            <div class="onboarding-center" style="margin: auto -12px;">
                                <div class="welcome-orbit-scene">
                                    <div
                                        class=move || if icons_orbiting.get() { "welcome-orbit-ring is-orbiting" } else { "welcome-orbit-ring" }
                                        aria-hidden="true"
                                    >
                                        {emblems.into_iter().map(|(src, alt, pos_cls, fx, fy)| {
                                            view! {
                                                <div class=format!("orbit-emblem-slot {}", pos_cls)>
                                                    <div
                                                        class=move || if icons_landed.get() { "orbit-fly-in has-landed" } else { "orbit-fly-in" }
                                                        style=format!("--from-x: {}; --from-y: {};", fx, fy)
                                                    >
                                                        <img src=src alt=alt class="orbit-emblem-img" />
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>

                                    <div
                                        class="welcome-float-stack"
                                        style=move || format!("--beam: {};", greet_beam.get())
                                    >
                                        <div
                                            class="welcome-greet-layer"
                                            style=move || format!("clip-path: {};", greet_en_clip.get())
                                        >
                                            <div
                                                class=move || format!("flat-shimmer-text welcome-rise-word {}", anim_lang_class(seq.get()))
                                                style=format!("font-size: {}px; font-weight: 700; line-height: 1.15; letter-spacing: 0.015em; padding: 2px 10px;", word_size)
                                            >
                                                "Welcome"
                                            </div>
                                            <div class="greet-name-lines">
                                                {lines.iter().cloned().enumerate().map(|(idx, line_txt)| {
                                                    let clip_style = move || {
                                                        let cuts = line_cuts.get();
                                                        let (cut, _, _, _, done) = cuts.get(idx).copied().unwrap_or((0.0, false, 100.0, 0.0, true));
                                                        if done {
                                                            "clip-path: none;".to_string()
                                                        } else {
                                                            format!("clip-path: inset(-30% {:.2}% -35% -15%);", cut)
                                                        }
                                                    };
                                                    let nib_style = move || {
                                                        let cuts = line_cuts.get();
                                                        let (_, vis, left, bob, _) = cuts.get(idx).copied().unwrap_or((0.0, false, 100.0, 0.0, true));
                                                        format!(
                                                            "opacity: {}; left: {:.2}%; transform: translateY({:.1}px);",
                                                            if vis { "0.95" } else { "0" },
                                                            left,
                                                            bob
                                                        )
                                                    };
                                                    view! {
                                                        <div class="handwrite-wrap">
                                                            <span class="handwrite-clip" style=clip_style>
                                                                <span
                                                                    class="flat-shimmer-text hello-script"
                                                                    style=format!("font-size: {}px; line-height: 1.5; padding: 0.14em 0.35em 0.38em;", font_size)
                                                                >
                                                                    {line_txt}
                                                                </span>
                                                            </span>
                                                            <span class="handwrite-nib" style=nib_style aria-hidden="true"></span>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>

                                        <div
                                            class="welcome-greet-layer"
                                            style=move || format!("clip-path: {};", greet_ta_clip.get())
                                        >
                                            <div
                                                class=move || format!("flat-shimmer-text welcome-rise-word {}", anim_lang_class(seq.get()))
                                                style=format!("font-size: {}px; font-weight: 700; line-height: 1.15; padding: 2px 10px;", word_size)
                                            >
                                                "நல்வரவு"
                                            </div>
                                            <div class="greet-name-lines">
                                                {lines.iter().cloned().enumerate().map(|(idx, line_txt)| {
                                                    let clip_style = move || {
                                                        let cuts = line_cuts.get();
                                                        let (cut, _, _, _, done) = cuts.get(idx).copied().unwrap_or((0.0, false, 100.0, 0.0, true));
                                                        if done {
                                                            "clip-path: none;".to_string()
                                                        } else {
                                                            format!("clip-path: inset(-30% {:.2}% -35% -15%);", cut)
                                                        }
                                                    };
                                                    let nib_style = move || {
                                                        let cuts = line_cuts.get();
                                                        let (_, vis, left, bob, _) = cuts.get(idx).copied().unwrap_or((0.0, false, 100.0, 0.0, true));
                                                        format!(
                                                            "opacity: {}; left: {:.2}%; transform: translateY({:.1}px);",
                                                            if vis { "0.95" } else { "0" },
                                                            left,
                                                            bob
                                                        )
                                                    };
                                                    view! {
                                                        <div class="handwrite-wrap">
                                                            <span class="handwrite-clip" style=clip_style>
                                                                <span
                                                                    class="flat-shimmer-text hello-script"
                                                                    style=format!("font-size: {}px; line-height: 1.5; padding: 0.14em 0.35em 0.38em;", font_size)
                                                                >
                                                                    {line_txt}
                                                                </span>
                                                            </span>
                                                            <span class="handwrite-nib" style=nib_style aria-hidden="true"></span>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div style="min-height: 54px; padding-top: 12px;">
                                <Show when=move || show_continue_btn.get()>
                                    <button
                                        type="button"
                                        class="liquid-glass-pill slide-interactive animate-panel-enter cta-btn"
                                        on:click=move |_| stage.set(Stage::TellUs)
                                    >
                                        <AnimText text=move || ui(lang.get()).continue_btn.to_string() />
                                    </button>
                                </Show>
                            </div>
                        }.into_any()
                    }

                    Stage::TellUs => view! {
                        <div class="onboarding-center animate-glass-pop" style="width:100%;">
                            <div class="liquid-glass-pill setup-card">
                                <div>
                                    <div style="font-size: 22px; font-weight: 700;">
                                        <AnimText text=move || ui(lang.get()).setup_title.to_string() />
                                    </div>
                                    <div style="font-size: 15px; color: var(--leaf-muted);">
                                        <AnimText text=move || ui(lang.get()).setup_subtitle.to_string() />
                                    </div>
                                </div>

                                // City (blank by default, autofill search e.g. "Fra" -> "Frankfurt")
                                <button
                                    type="button"
                                    class="liquid-glass-pill slide-interactive setup-row"
                                    on:click=move |_| {
                                        let next = if setup_picker.get_untracked() == Some(ProfileField::City) { None } else { Some(ProfileField::City) };
                                        setup_picker.set(next);
                                    }
                                >
                                    <span>
                                        <AnimText
                                            text=move || {
                                                let t = ui(lang.get());
                                                match state.city.get() {
                                                    Some(c) => format!("{}: {}", t.city_label, c.display_label()),
                                                    None => format!("{}: {}", t.city_label, t.not_set),
                                                }
                                            }
                                            trigger=state.city_anim_seq
                                        />
                                    </span>
                                    <span>"›"</span>
                                </button>
                                <Show when=move || setup_picker.get() == Some(ProfileField::City)>
                                    <div class="tellus-drawer animate-glass-pop">
                                        <Show when=move || state.city.get().is_some()>
                                            <div style="display:flex;justify-content:flex-end;">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="min-height:48px;font-size:15px;"
                                                    on:click=move |_| {
                                                        state.set_city(None);
                                                        setup_picker.set(None);
                                                    }
                                                >
                                                    <AnimText text=move || ui(lang.get()).clear_choice.to_string() />
                                                </button>
                                            </div>
                                        </Show>
                                        <CityPicker on_pick=Callback::new(move |city| {
                                            state.set_city(Some(city));
                                            setup_picker.set(None);
                                        }) />
                                    </div>
                                </Show>

                                // Raasi
                                <button
                                    type="button"
                                    class="liquid-glass-pill slide-interactive setup-row"
                                    on:click=move |_| {
                                        let next = if setup_picker.get_untracked() == Some(ProfileField::Raasi) { None } else { Some(ProfileField::Raasi) };
                                        setup_picker.set(next);
                                    }
                                >
                                    <span>
                                        <AnimText
                                            text=move || {
                                                let t = ui(lang.get());
                                                let val = state.raasi.get()
                                                    .and_then(|id| find_raasi(&id))
                                                    .map(|r| r.label(lang.get()).to_string())
                                                    .unwrap_or_else(|| t.not_set.to_string());
                                                format!("{}: {}", t.raasi_label, val)
                                            }
                                            trigger=state.raasi_anim_seq
                                        />
                                    </span>
                                    <span>"›"</span>
                                </button>
                                <Show when=move || setup_picker.get() == Some(ProfileField::Raasi)>
                                    <div class="tellus-drawer animate-glass-pop">
                                        <Show when=move || state.raasi.get().is_some()>
                                            <div style="display:flex;justify-content:flex-end;">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="min-height:48px;font-size:15px;"
                                                    on:click=move |_| {
                                                        state.set_raasi(None);
                                                        setup_picker.set(None);
                                                    }
                                                >
                                                    <AnimText text=move || ui(lang.get()).clear_choice.to_string() />
                                                </button>
                                            </div>
                                        </Show>
                                        <div class="picker-grid">
                                            {RAASIS.iter().copied().map(|item| {
                                                let id = item.id;
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=move || if state.raasi.get().as_deref() == Some(id) { "picker-option is-selected liquid-glass-pill slide-interactive" } else { "picker-option slide-interactive" }
                                                        on:click=move |_| {
                                                            state.set_raasi(Some(id.to_string()));
                                                            setup_picker.set(None);
                                                        }
                                                    >
                                                        <span>{item.ta}</span>
                                                        <span class="picker-sub">{item.en}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </Show>

                                // Nakshatra
                                <button
                                    type="button"
                                    class="liquid-glass-pill slide-interactive setup-row"
                                    on:click=move |_| {
                                        let next = if setup_picker.get_untracked() == Some(ProfileField::Nakshatra) { None } else { Some(ProfileField::Nakshatra) };
                                        setup_picker.set(next);
                                    }
                                >
                                    <span>
                                        <AnimText
                                            text=move || {
                                                let t = ui(lang.get());
                                                let val = state.nakshatra.get()
                                                    .and_then(|id| find_nakshatra(&id))
                                                    .map(|n| n.label(lang.get()).to_string())
                                                    .unwrap_or_else(|| t.not_set.to_string());
                                                format!("{}: {}", t.nakshatra_label, val)
                                            }
                                            trigger=state.nakshatra_anim_seq
                                        />
                                    </span>
                                    <span>"›"</span>
                                </button>
                                <Show when=move || setup_picker.get() == Some(ProfileField::Nakshatra)>
                                    <div class="tellus-drawer animate-glass-pop">
                                        <Show when=move || state.nakshatra.get().is_some()>
                                            <div style="display:flex;justify-content:flex-end;">
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="min-height:48px;font-size:15px;"
                                                    on:click=move |_| {
                                                        state.set_nakshatra(None);
                                                        setup_picker.set(None);
                                                    }
                                                >
                                                    <AnimText text=move || ui(lang.get()).clear_choice.to_string() />
                                                </button>
                                            </div>
                                        </Show>
                                        <div class="picker-grid">
                                            {NAKSHATRAS.iter().copied().map(|item| {
                                                let id = item.id;
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=move || if state.nakshatra.get().as_deref() == Some(id) { "picker-option is-selected liquid-glass-pill slide-interactive" } else { "picker-option slide-interactive" }
                                                        on:click=move |_| {
                                                            state.set_nakshatra(Some(id.to_string()));
                                                            setup_picker.set(None);
                                                        }
                                                    >
                                                        <span>{item.ta}</span>
                                                        <span class="picker-sub">{item.en}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </Show>

                                // Lagnam
                                <button
                                    type="button"
                                    class="liquid-glass-pill slide-interactive setup-row"
                                    on:click=move |_| {
                                        let next = if setup_picker.get_untracked() == Some(ProfileField::Lagnam) { None } else { Some(ProfileField::Lagnam) };
                                        setup_picker.set(next);
                                    }
                                >
                                    <span>
                                        <AnimText
                                            text=move || {
                                                let t = ui(lang.get());
                                                let val = state.lagnam.get()
                                                    .and_then(|id| find_raasi(&id))
                                                    .map(|r| r.label(lang.get()).to_string())
                                                    .unwrap_or_else(|| t.not_set.to_string());
                                                format!("{}: {}", t.lagnam_label, val)
                                            }
                                            trigger=state.lagnam_anim_seq
                                        />
                                    </span>
                                    <span>"›"</span>
                                </button>
                                <Show when=move || setup_picker.get() == Some(ProfileField::Lagnam)>
                                    <div class="tellus-drawer animate-glass-pop">
                                        <LagnamPicker on_selected=Callback::new(move |val: Option<String>| {
                                            state.set_lagnam(val);
                                            setup_picker.set(None);
                                        }) />
                                    </div>
                                </Show>
                            </div>
                        </div>

                        <div style="padding-top: 16px;">
                            <button
                                type="button"
                                class="liquid-glass-pill slide-interactive cta-btn"
                                on:click=move |_| {
                                    if let Some(win) = web_sys::window() {
                                        win.scroll_to_with_x_and_y(0.0, 0.0);
                                    }
                                    stage.set(Stage::PreparingHome);
                                }
                            >
                                <AnimText text=move || ui(lang.get()).continue_home.to_string() />
                            </button>
                        </div>
                    }.into_any(),

                    Stage::PreparingHome => view! {
                        <PreparingStageBody
                            show_caption=true
                            prep_fading=prep_fading
                            on_done=Callback::new(move |_| state.finish_onboarding())
                        />
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

/// Shared Deep Leaf sage morph wheel -> "Hindu Handbook" wordmark -> top-to-bottom fade stage.
/// When `show_caption` is false (subsequent reloads), only the morph is visible on the page.
#[component]
pub fn PreparingStageBody(
    show_caption: bool,
    prep_fading: RwSignal<bool>,
    on_done: Callback<()>,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let seq = state.lang_anim_seq;

    let prep_morphed = RwSignal::new(false);
    let anim_handles = StoredValue::new_local(RefCell::new(AnimHandles::default()));
    on_cleanup(move || {
        let _ = anim_handles.try_with_value(|h| h.borrow_mut().clear());
    });

    Effect::new(move |_| {
        let _ = anim_handles.try_with_value(|h| h.borrow_mut().clear());
        let city = state.city.get_untracked().unwrap_or_else(default_city_chennai);
        let today = today_in_tz(parse_tz(&city.tz));
        state.ensure_year_loaded(today.year());
        if today.month() == 12 {
            state.ensure_year_loaded(today.year() + 1);
        }

        prep_morphed.set(false);
        prep_fading.set(false);

        if prefers_reduced_motion() {
            prep_morphed.set(true);
            let t_done = Timeout::new(450, move || {
                on_done.run(());
            });
            let _ = anim_handles.try_with_value(|h| h.borrow_mut().timeouts.push(t_done));
        } else {
            // ~1.75 turns of the 8-petal sage wheel -> morph into "Hindu Handbook"
            let t_morph = Timeout::new(2250, move || {
                prep_morphed.set(true);
            });
            // Begin gentle top-to-bottom dissolve
            let t_fade = Timeout::new(3550, move || {
                prep_fading.set(true);
            });
            // Reveal Home screen from top to bottom
            let t_finish = Timeout::new(4150, move || {
                on_done.run(());
            });
            let _ = anim_handles.try_with_value(|handles_cell| {
                let mut h = handles_cell.borrow_mut();
                h.timeouts.push(t_morph);
                h.timeouts.push(t_fade);
                h.timeouts.push(t_finish);
            });
        }
    });

    view! {
        <>
            <div class="onboarding-center animate-glass-pop">
                <div class=move || if prep_fading.get() { "prep-stage prep-fade-mid" } else { "prep-stage" }>
                    // 8-petal Jitter-modeled sage morphing wheel
                    <div class=move || if prep_morphed.get() { "sage-morph-wheel is-morphed" } else { "sage-morph-wheel" } aria-hidden="true">
                        {(0..8).map(|i| {
                            let deg = i * 45;
                            view! {
                                <div class="morph-spoke" style=format!("transform: rotate({deg}deg);")>
                                    <span class="morph-petal"></span>
                                </div>
                            }
                        }).collect_view()}
                    </div>

                    // Morphs cleanly into "Hindu Handbook" / "இந்து கையேடு" in the exact intro font
                    <div class=move || if prep_morphed.get() { "prep-wordmark is-visible" } else { "prep-wordmark" }>
                        <div
                            class=move || {
                                let base = if lang.get() == Lang::En {
                                    "hello-glass-title hello-script"
                                } else {
                                    "hello-glass-title"
                                };
                                format!("{} {}", base, anim_lang_class(seq.get()))
                            }
                            style=move || if lang.get() == Lang::En {
                                "font-size: 64px;"
                            } else {
                                "font-size: 50px; font-weight: 700;"
                            }
                        >
                            {move || if lang.get() == Lang::En {
                                view! {
                                    <>
                                        <span style="display:block;">"Hindu"</span>
                                        <span style="display:block;margin-top:-6px;">"Handbook"</span>
                                    </>
                                }.into_any()
                            } else {
                                view! {
                                    <>
                                        <span style="display:block;">"இந்து"</span>
                                        <span style="display:block;">"கையேடு"</span>
                                    </>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </div>

                <Show when=move || show_caption>
                    <p
                        class=move || {
                            let base = if lang.get() == Lang::En {
                                "flat-shimmer-text hello-script prep-caption"
                            } else {
                                "flat-shimmer-text prep-caption"
                            };
                            let fade_cls = if prep_fading.get() { "prep-fade-bot" } else { "" };
                            format!("{} {} {}", base, anim_lang_class(seq.get()), fade_cls)
                        }
                        style=move || if lang.get() == Lang::En {
                            "font-size: 30px; line-height: 1.4; padding: 4px 12px; margin: 0;"
                        } else {
                            "font-size: 24px; font-weight: 700; line-height: 1.35; padding: 4px 12px; margin: 0;"
                        }
                    >
                        {move || ui(lang.get()).preparing_ready}
                    </p>
                </Show>
            </div>
            <div style="min-height: 54px;"></div>
        </>
    }
}

/// Morph-only reload splash overlay shown on subsequent app opens (no caption, no header chrome).
#[component]
pub fn ReloadSplashOverlay() -> impl IntoView {
    let state = expect_context::<AppState>();
    let prep_fading = RwSignal::new(false);

    view! {
        <div class="onboarding-root animate-glass-pop">
            <div class="onboarding-inner">
                <div class="onboarding-top"></div>
                <PreparingStageBody
                    show_caption=false
                    prep_fading=prep_fading
                    on_done=Callback::new(move |_| state.finish_launch_splash())
                />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::format_name_lines;

    #[test]
    fn long_multi_word_name_wraps_and_scales() {
        let (lines, size) = format_name_lines("Vidyalakshmi Sunilkumar");
        assert_eq!(lines, vec!["Vidyalakshmi", "Sunilkumar!"]);
        assert!(size <= 32 && size >= 20);
    }

    #[test]
    fn short_name_stays_single_line() {
        let (lines, size) = format_name_lines("Vidya");
        assert_eq!(lines, vec!["Vidya!"]);
        assert_eq!(size, 44);
    }
}
