use crate::components::city_picker::CityPicker;
use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{ui, RAASIS};
use crate::panchang::{calculate_birth_lagnam, BirthLagnamResult};
use crate::state::AppState;
use crate::storage::CityInfo;
use chrono::{NaiveDate, NaiveTime};
use leptos::prelude::*;

/// Lagnam selector supporting both direct jathagam pick and exact birth-details calculation.
#[component]
pub fn LagnamPicker(on_selected: Callback<Option<String>>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;

    let calc_mode = RwSignal::new(false);
    let mode_anim_seq = RwSignal::new(0u32);
    let calc_anim_seq = RwSignal::new(0u32);
    let birth_city_anim_seq = RwSignal::new(0u32);
    let birth_date_str = RwSignal::new(String::new());
    let birth_time_str = RwSignal::new(String::new());
    let birth_city = RwSignal::new(state.city.get_untracked());
    let show_place_search = RwSignal::new(false);
    let calc_result = RwSignal::new(None::<Result<BirthLagnamResult, &'static str>>);

    let set_mode = move |is_calc: bool| {
        if calc_mode.get_untracked() != is_calc {
            calc_mode.set(is_calc);
            mode_anim_seq.update(|n| *n = n.wrapping_add(1));
        }
    };

    let run_calc = move |_| {
        let d = NaiveDate::parse_from_str(birth_date_str.get_untracked().trim(), "%Y-%m-%d").ok();
        let t_raw = birth_time_str.get_untracked();
        let t = if t_raw.trim().is_empty() {
            None
        } else {
            NaiveTime::parse_from_str(t_raw.trim(), "%H:%M")
                .or_else(|_| NaiveTime::parse_from_str(t_raw.trim(), "%H:%M:%S"))
                .ok()
        };
        let c = birth_city.get_untracked();

        calc_anim_seq.update(|n| *n = n.wrapping_add(1));
        match (d, t, c) {
            (Some(date), Some(time), Some(city)) => {
                calc_result.set(Some(calculate_birth_lagnam(date, Some(time), &city)));
            }
            (_, None, _) => {
                calc_result.set(Some(Err("missing_time")));
            }
            _ => {
                calc_result.set(Some(Err("missing_fields")));
            }
        }
    };

    let slider_transform = move || {
        if calc_mode.get() {
            "translateX(calc(100% + 4px))"
        } else {
            "translateX(0px)"
        }
    };

    view! {
        <div style="display:flex;flex-direction:column;gap:10px;width:100%;min-width:0;max-width:100%;">
            <div class="seg-track" role="tablist">
                <div class="seg-slider liquid-glass-pill" style:transform=slider_transform></div>
                <button
                    type="button"
                    class=move || if !calc_mode.get() { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                    on:click=move |_| set_mode(false)
                >
                    <AnimText text=move || ui(lang.get()).pick_from_jathagam.to_string() />
                </button>
                <button
                    type="button"
                    class=move || if calc_mode.get() { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                    on:click=move |_| set_mode(true)
                >
                    <AnimText text=move || ui(lang.get()).calc_from_birth.to_string() />
                </button>
            </div>

            {move || if !calc_mode.get() {
                view! {
                    <div class=move || format!("picker-grid {}", bubble_anim_class(mode_anim_seq.get()))>
                        {RAASIS.iter().copied().map(|item| {
                            let id = item.id;
                            view! {
                                <button
                                    type="button"
                                    class=move || if state.lagnam.get().as_deref() == Some(id) { "picker-option is-selected liquid-glass-pill slide-interactive" } else { "picker-option slide-interactive" }
                                    on:click=move |_| {
                                        on_selected.run(Some(id.to_string()));
                                    }
                                >
                                    <span>{item.ta}</span>
                                    <span class="picker-sub">{item.en}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class=move || format!("birth-form {}", bubble_anim_class(mode_anim_seq.get()))>
                        <div class="preview-note" style="margin-top:0;">
                            <AnimText text=move || ui(lang.get()).birth_privacy_note.to_string() />
                        </div>

                        <label class="cell-label">{move || ui(lang.get()).birth_date_label}</label>
                        <input
                            type="date"
                            class="city-input"
                            prop:value=move || birth_date_str.get()
                            on:input=move |ev| {
                                birth_date_str.set(event_target_value(&ev));
                                calc_result.set(None);
                            }
                        />

                        <label class="cell-label">{move || ui(lang.get()).birth_time_label}</label>
                        <input
                            type="time"
                            class="city-input"
                            prop:value=move || birth_time_str.get()
                            on:input=move |ev| {
                                birth_time_str.set(event_target_value(&ev));
                                calc_result.set(None);
                            }
                        />

                        <label class="cell-label">{move || ui(lang.get()).birth_place_label}</label>
                        <button
                            type="button"
                            class="picker-option liquid-glass-pill slide-interactive"
                            on:click=move |_| show_place_search.update(|v| *v = !*v)
                        >
                            <AnimText
                                text=move || birth_city.get().map(|c| c.full_label()).unwrap_or_else(|| ui(lang.get()).city_unset.to_string())
                                trigger=birth_city_anim_seq
                            />
                        </button>
                        <Show when=move || show_place_search.get()>
                            <div class="animate-glass-pop">
                                <CityPicker on_pick=Callback::new(move |c: CityInfo| {
                                    birth_city.set(Some(c));
                                    birth_city_anim_seq.update(|n| *n = n.wrapping_add(1));
                                    show_place_search.set(false);
                                    calc_result.set(None);
                                }) />
                            </div>
                        </Show>

                        <div style="display:flex;gap:8px;">
                            <button
                                type="button"
                                class="pill-btn liquid-glass-pill slide-interactive"
                                style="background-color:var(--sage-soft);border-color:var(--sage);flex:1;"
                                on:click=run_calc
                            >
                                <AnimText text=move || ui(lang.get()).calculate_btn.to_string() />
                            </button>
                            <button
                                type="button"
                                class="pill-btn liquid-glass-pill slide-interactive"
                                on:click=move |_| {
                                    birth_date_str.set(String::new());
                                    birth_time_str.set(String::new());
                                    birth_city.set(None);
                                    birth_city_anim_seq.update(|n| *n = n.wrapping_add(1));
                                    calc_result.set(None);
                                    on_selected.run(None);
                                }
                            >
                                <AnimText text=move || ui(lang.get()).clear_choice.to_string() />
                            </button>
                        </div>

                        {move || match calc_result.get() {
                            None => view! { <div></div> }.into_any(),
                            Some(Err("missing_time")) => view! {
                                <div class=move || format!("preview-note {}", bubble_anim_class(calc_anim_seq.get())) style="color:var(--kumkum);">
                                    {move || ui(lang.get()).birth_time_required}
                                </div>
                            }.into_any(),
                            Some(Err("invalid_dst_time")) => view! {
                                <div class=move || format!("preview-note {}", bubble_anim_class(calc_anim_seq.get())) style="color:var(--kumkum);">
                                    {move || ui(lang.get()).birth_dst_invalid}
                                </div>
                            }.into_any(),
                            Some(Err(_)) => view! {
                                <div class=move || format!("preview-note {}", bubble_anim_class(calc_anim_seq.get())) style="color:var(--kumkum);">
                                    {move || ui(lang.get()).birth_time_required}
                                </div>
                            }.into_any(),
                            Some(Ok(res)) => {
                                let item = RAASIS[res.lagnam_idx % 12];
                                let id = item.id.to_string();
                                let deg = res.deg_in_sign.floor() as u32;
                                let min = ((res.deg_in_sign - deg as f64) * 60.0).round() as u32;
                                view! {
                                    <div class=move || format!("card liquid-glass-pill {}", bubble_anim_class(calc_anim_seq.get())) style="display:flex;flex-direction:column;gap:8px;">
                                        <div style="font-size:19px;font-weight:700;">
                                            {move || format!("{} ({}°{:02}')", item.label(lang.get()), deg, min)}
                                        </div>
                                        <Show when=move || res.near_boundary>
                                            <div class="preview-note" style="color:var(--kumkum);margin-top:0;">
                                                {move || ui(lang.get()).birth_near_boundary}
                                            </div>
                                        </Show>
                                        <Show when=move || res.dst_ambiguous>
                                            <div class="preview-note" style="margin-top:0;">
                                                {move || ui(lang.get()).birth_dst_ambiguous}
                                            </div>
                                        </Show>
                                        <button
                                            type="button"
                                            class="pill-btn liquid-glass-pill slide-interactive"
                                            style="background-color:var(--sage-soft);border-color:var(--sage);width:100%;"
                                            on:click=move |_| on_selected.run(Some(id.clone()))
                                        >
                                            <AnimText text=move || ui(lang.get()).use_lagnam_btn.to_string() />
                                        </button>
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                }.into_any()
            }}
        </div>
    }
}
