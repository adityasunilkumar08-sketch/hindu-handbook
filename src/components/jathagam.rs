use crate::components::city_picker::CityPicker;
use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{find_nakshatra, find_raasi, ui, NAKSHATRAS, RAASIS};
use crate::panchang::{calculate_full_jathagam, tithi_name, FullJathagamResult};
use crate::state::{AppState, ProfileField, Tab};
use crate::storage::CityInfo;
use chrono::{NaiveDate, NaiveTime};
use leptos::prelude::*;

fn raasi_to_indastro_slug(raasi_id: &str) -> &'static str {
    match raasi_id {
        "mesham" => "aries",
        "rishabam" => "taurus",
        "mithunam" => "gemini",
        "kadagam" => "cancer",
        "simham" => "leo",
        "kanni" => "virgo",
        "thulaam" => "libra",
        "viruchigam" => "scorpio",
        "dhanusu" => "sagittarius",
        "makaram" => "capricorn",
        "kumbam" => "aquarius",
        "meenam" => "pisces",
        _ => "aries",
    }
}

#[component]
pub fn JathagamView() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;

    let birth_date_str = RwSignal::new(state.birth_date.get_untracked().unwrap_or_default());
    let birth_time_str = RwSignal::new(state.birth_time.get_untracked().unwrap_or_default());
    let birth_city = RwSignal::new(state.birth_city.get_untracked().or_else(|| state.city.get_untracked()));
    let show_place_search = RwSignal::new(false);
    let place_anim_seq = RwSignal::new(0u32);
    let calc_anim_seq = RwSignal::new(0u32);
    let calc_result = RwSignal::new(None::<Result<FullJathagamResult, &'static str>>);
    let saved_profile_flag = RwSignal::new(false);
    let show_embed = RwSignal::new(false);

    // Auto-calculate on open if complete birth details are already saved
    Effect::new(move |_| {
        let d_raw = birth_date_str.get_untracked();
        let t_raw = birth_time_str.get_untracked();
        let c_opt = birth_city.get_untracked();
        if let (Ok(d), Some(c)) = (NaiveDate::parse_from_str(d_raw.trim(), "%Y-%m-%d"), c_opt) {
            if let Ok(t) = NaiveTime::parse_from_str(t_raw.trim(), "%H:%M")
                .or_else(|_| NaiveTime::parse_from_str(t_raw.trim(), "%H:%M:%S"))
            {
                if calc_result.with_untracked(|r| r.is_none()) {
                    calc_result.set(Some(calculate_full_jathagam(d, Some(t), &c)));
                }
            }
        }
    });

    let persist_inputs = move || {
        let d = birth_date_str.get_untracked().trim().to_string();
        let t = birth_time_str.get_untracked().trim().to_string();
        state.set_birth_details(
            if d.is_empty() { None } else { Some(d) },
            if t.is_empty() { None } else { Some(t) },
            birth_city.get_untracked(),
        );
    };

    let run_calc = move |_| {
        persist_inputs();
        saved_profile_flag.set(false);
        calc_anim_seq.update(|n| *n = n.wrapping_add(1));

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

        match (d, t, c) {
            (Some(date), Some(time), Some(city)) => {
                calc_result.set(Some(calculate_full_jathagam(date, Some(time), &city)));
            }
            (_, None, _) => {
                calc_result.set(Some(Err("missing_time")));
            }
            _ => {
                calc_result.set(Some(Err("missing_fields")));
            }
        }
    };

    view! {
        <div class="animate-glass-pop" style="display:flex;flex-direction:column;gap:14px;">
            <div class="header-row">
                <button
                    type="button"
                    class="pill-btn liquid-glass-pill slide-interactive"
                    on:click=move |_| state.active_tab.set(Tab::Home)
                >
                    <AnimText text=move || ui(lang.get()).back_btn.to_string() />
                </button>
                <div style="text-align:right;">
                    <div class="today-tamil">
                        <AnimText text=move || ui(lang.get()).jathagam_title.to_string() />
                    </div>
                    <div class="cell-label">
                        <AnimText text=move || ui(lang.get()).jathagam_subtitle.to_string() />
                    </div>
                </div>
            </div>

            // Current Profile Aspects Summary
            <section class="card">
                <div class="today-pair" style="margin-top:0;">
                    <button type="button" class="today-cell slide-interactive" style="border:1px solid var(--border-ink);text-align:left;cursor:pointer;" on:click=move |_| state.active_picker.set(Some(ProfileField::City))>
                        <div class="cell-label">{move || ui(lang.get()).city_label}</div>
                        <div class="cell-value">{move || state.city.get().map(|c| c.name).unwrap_or_else(|| ui(lang.get()).not_set.to_string())}</div>
                    </button>
                    <button type="button" class="today-cell slide-interactive" style="border:1px solid var(--border-ink);text-align:left;cursor:pointer;" on:click=move |_| state.active_picker.set(Some(ProfileField::Raasi))>
                        <div class="cell-label">{move || ui(lang.get()).raasi_label}</div>
                        <div class="cell-value">{move || state.raasi.get().and_then(|id| find_raasi(&id)).map(|r| r.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())}</div>
                    </button>
                    <button type="button" class="today-cell slide-interactive" style="border:1px solid var(--border-ink);text-align:left;cursor:pointer;" on:click=move |_| state.active_picker.set(Some(ProfileField::Nakshatra))>
                        <div class="cell-label">{move || ui(lang.get()).nakshatra_label}</div>
                        <div class="cell-value">{move || state.nakshatra.get().and_then(|id| find_nakshatra(&id)).map(|n| n.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())}</div>
                    </button>
                    <button type="button" class="today-cell slide-interactive" style="border:1px solid var(--border-ink);text-align:left;cursor:pointer;" on:click=move |_| state.active_picker.set(Some(ProfileField::Lagnam))>
                        <div class="cell-label">{move || ui(lang.get()).lagnam_label}</div>
                        <div class="cell-value">{move || state.lagnam.get().and_then(|id| find_raasi(&id)).map(|r| r.label(lang.get()).to_string()).unwrap_or_else(|| ui(lang.get()).not_set.to_string())}</div>
                    </button>
                </div>
            </section>

            // Exact Birth Details & On-Device Astronomical Calculation
            <section class="card birth-form">
                <div class="today-tamil">{move || ui(lang.get()).calc_from_birth}</div>
                <div class="preview-note" style="margin-top:0;">{move || ui(lang.get()).birth_privacy_note}</div>

                <label class="cell-label">{move || ui(lang.get()).birth_date_label}</label>
                <input
                    type="date"
                    class="city-input"
                    prop:value=move || birth_date_str.get()
                    on:input=move |ev| {
                        birth_date_str.set(event_target_value(&ev));
                        calc_result.set(None);
                        saved_profile_flag.set(false);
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
                        saved_profile_flag.set(false);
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
                        trigger=place_anim_seq
                    />
                </button>
                <Show when=move || show_place_search.get()>
                    <div class="animate-glass-pop">
                        <CityPicker on_pick=Callback::new(move |c: CityInfo| {
                            birth_city.set(Some(c));
                            place_anim_seq.update(|n| *n = n.wrapping_add(1));
                            show_place_search.set(false);
                            calc_result.set(None);
                            saved_profile_flag.set(false);
                        }) />
                    </div>
                </Show>

                <button
                    type="button"
                    class="pill-btn liquid-glass-pill slide-interactive"
                    style="background-color:var(--sage-soft);border-color:var(--sage);width:100%;"
                    on:click=run_calc
                >
                    <AnimText text=move || ui(lang.get()).jathagam_calc_btn.to_string() />
                </button>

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
                        let l = lang.get();
                        let t = ui(l);
                        let lagna_item = RAASIS[res.lagnam.lagnam_idx % 12];
                        let raasi_item = RAASIS[res.raasi_idx % 12];
                        let sun_item = RAASIS[res.sun_rasi_idx % 12];
                        let nak_item = NAKSHATRAS[res.nakshatra_idx % 27];
                        let l_deg = res.lagnam.deg_in_sign.floor() as u32;
                        let l_min = ((res.lagnam.deg_in_sign - l_deg as f64) * 60.0).round() as u32;
                        let m_deg = res.moon_deg_in_sign.floor() as u32;
                        let m_min = ((res.moon_deg_in_sign - m_deg as f64) * 60.0).round() as u32;

                        let r_id = raasi_item.id.to_string();
                        let n_id = nak_item.id.to_string();
                        let l_id = lagna_item.id.to_string();

                        view! {
                            <div class=move || format!("today-cell {}", bubble_anim_class(calc_anim_seq.get())) style="display:flex;flex-direction:column;gap:8px;margin-top:4px;">
                                <div class="today-pair" style="margin-top:0;">
                                    <div>
                                        <div class="cell-label">{t.lagnam_label}</div>
                                        <div class="cell-value">{format!("{} ({}°{:02}')", lagna_item.label(l), l_deg, l_min)}</div>
                                    </div>
                                    <div>
                                        <div class="cell-label">{t.raasi_label}</div>
                                        <div class="cell-value">{format!("{} ({}°{:02}')", raasi_item.label(l), m_deg, m_min)}</div>
                                    </div>
                                    <div>
                                        <div class="cell-label">{t.nakshatra_label}</div>
                                        <div class="cell-value">{format!("{} · {} {}", nak_item.label(l), t.pada_label, res.pada)}</div>
                                    </div>
                                    <div>
                                        <div class="cell-label">{t.sun_sign_label}</div>
                                        <div class="cell-value">{sun_item.label(l)}</div>
                                    </div>
                                </div>
                                <div>
                                    <span class="cell-label">{format!("{}: ", t.birth_tithi_label)}</span>
                                    <span style="font-weight:600;">{tithi_name(res.tithi_idx, l)}</span>
                                </div>
                                <Show when=move || res.lagnam.near_boundary>
                                    <div class="preview-note" style="color:var(--kumkum);margin-top:0;">
                                        {t.birth_near_boundary}
                                    </div>
                                </Show>
                                <Show when=move || res.lagnam.dst_ambiguous>
                                    <div class="preview-note" style="margin-top:0;">
                                        {t.birth_dst_ambiguous}
                                    </div>
                                </Show>
                                <button
                                    type="button"
                                    class="pill-btn liquid-glass-pill slide-interactive"
                                    style="background-color:var(--sage-soft);border-color:var(--sage);width:100%;"
                                    on:click=move |_| {
                                        state.set_raasi(Some(r_id.clone()));
                                        state.set_nakshatra(Some(n_id.clone()));
                                        state.set_lagnam(Some(l_id.clone()));
                                        saved_profile_flag.set(true);
                                    }
                                >
                                    {t.jathagam_apply_btn}
                                </button>
                                <Show when=move || saved_profile_flag.get()>
                                    <div class="preview-note" style="margin-top:0;font-weight:600;">{t.jathagam_saved_note}</div>
                                </Show>
                            </div>
                        }.into_any()
                    }
                }}
            </section>

            // Horoscope Reading from user-supplied Indastro.com
            {move || {
                let l = lang.get();
                let t = ui(l);
                let active_raasi_id = state.raasi.get();
                let raasi_display = active_raasi_id
                    .as_deref()
                    .and_then(find_raasi)
                    .map(|r| r.label(l).to_string());

                let (daily_url, pred_url) = match active_raasi_id.as_deref() {
                    Some(id) => {
                        let slug = raasi_to_indastro_slug(id);
                        (
                            format!("https://www.indastro.com/horoscope/{}-daily-horoscope.html", slug),
                            format!("https://www.indastro.com/{}/{}-horoscope-predictions.html", slug, slug),
                        )
                    }
                    None => (
                        "https://www.indastro.com/horoscope/daily-horoscope.php".to_string(),
                        "https://www.indastro.com/indianastrology/free-horoscope.php".to_string(),
                    ),
                };
                let daily_embed = daily_url.clone();

                view! {
                    <section class="card" style="display:flex;flex-direction:column;gap:10px;">
                        <div class="header-row">
                            <div>
                                <div class="today-tamil">{t.jathagam_reading_title}</div>
                                {raasi_display.map(|lbl| view! { <div class="cell-label">{lbl}</div> })}
                            </div>
                        </div>
                        <div class="preview-note" style="margin-top:0;">{t.jathagam_reading_note}</div>

                        <button
                            type="button"
                            class="pill-btn liquid-glass-pill slide-interactive"
                            style="background-color:var(--sage-soft);border-color:var(--sage);width:100%;"
                            on:click=move |_| show_embed.update(|v| *v = !*v)
                        >
                            {move || if show_embed.get() { t.indastro_embed_hide } else { t.indastro_embed_show }}
                        </button>

                        <Show when=move || show_embed.get()>
                            <div class="animate-glass-pop">
                                <iframe
                                    src=daily_embed.clone()
                                    class="indastro-frame"
                                    title="Indastro Horoscope"
                                ></iframe>
                            </div>
                        </Show>

                        <a
                            class="pill-btn liquid-glass-pill slide-interactive"
                            style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                            href=daily_url
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            {t.indastro_daily_btn}
                        </a>
                        <a
                            class="pill-btn liquid-glass-pill slide-interactive"
                            style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                            href=pred_url
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            {t.indastro_pred_btn}
                        </a>
                        <a
                            class="pill-btn liquid-glass-pill slide-interactive"
                            style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                            href="https://www.indastro.com/indianastrology/free-horoscope.php"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            {t.indastro_kundali_btn}
                        </a>
                    </section>
                }
            }}
        </div>
    }
}
