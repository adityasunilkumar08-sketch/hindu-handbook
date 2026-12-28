use crate::components::city_picker::CityPicker;
use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{find_nakshatra, find_raasi, ui, Lang, NAKSHATRAS, RAASIS};
use crate::panchang::{calculate_full_jathagam, tithi_name, FullJathagamResult};
use crate::state::{AppState, ProfileField, Tab};
use crate::storage::CityInfo;
use chrono::{NaiveDate, NaiveTime};
use leptos::prelude::*;

fn rasi_attributes(id: &str, lang: Lang) -> (&'static str, &'static str, &'static str) {
    match (id, lang) {
        ("mesham", Lang::Ta) => ("செவ்வாய்", "நெருப்பு", "சர ராசி"),
        ("mesham", Lang::En) => ("Mars", "Fire", "Movable (Chara)"),
        ("rishabam", Lang::Ta) => ("சுக்கிரன்", "நிலம்", "ஸ்திர ராசி"),
        ("rishabam", Lang::En) => ("Venus", "Earth", "Fixed (Sthira)"),
        ("mithunam", Lang::Ta) => ("புதன்", "காற்று", "உபய ராசி"),
        ("mithunam", Lang::En) => ("Mercury", "Air", "Dual (Dwiswabhava)"),
        ("kadagam", Lang::Ta) => ("சந்திரன்", "நீர்", "சர ராசி"),
        ("kadagam", Lang::En) => ("Moon", "Water", "Movable (Chara)"),
        ("simham", Lang::Ta) => ("சூரியன்", "நெருப்பு", "ஸ்திர ராசி"),
        ("simham", Lang::En) => ("Sun", "Fire", "Fixed (Sthira)"),
        ("kanni", Lang::Ta) => ("புதன்", "நிலம்", "உபய ராசி"),
        ("kanni", Lang::En) => ("Mercury", "Earth", "Dual (Dwiswabhava)"),
        ("thulaam", Lang::Ta) => ("சுக்கிரன்", "காற்று", "சர ராசி"),
        ("thulaam", Lang::En) => ("Venus", "Air", "Movable (Chara)"),
        ("viruchigam", Lang::Ta) => ("செவ்வாய்", "நீர்", "ஸ்திர ராசி"),
        ("viruchigam", Lang::En) => ("Mars", "Water", "Fixed (Sthira)"),
        ("dhanusu", Lang::Ta) => ("குரு", "நெருப்பு", "உபய ராசி"),
        ("dhanusu", Lang::En) => ("Jupiter", "Fire", "Dual (Dwiswabhava)"),
        ("makaram", Lang::Ta) => ("சனி", "நிலம்", "சர ராசி"),
        ("makaram", Lang::En) => ("Saturn", "Earth", "Movable (Chara)"),
        ("kumbam", Lang::Ta) => ("சனி", "காற்று", "ஸ்திர ராசி"),
        ("kumbam", Lang::En) => ("Saturn", "Air", "Fixed (Sthira)"),
        ("meenam", Lang::Ta) => ("குரு", "நீர்", "உபய ராசி"),
        ("meenam", Lang::En) => ("Jupiter", "Water", "Dual (Dwiswabhava)"),
        (_, Lang::Ta) => ("—", "—", "—"),
        (_, Lang::En) => ("—", "—", "—"),
    }
}

fn nakshatra_attributes(id: &str, lang: Lang) -> (&'static str, &'static str) {
    match (id, lang) {
        ("ashwini", Lang::Ta) => ("கேது", "அஸ்வினி குமாரர்கள்"),
        ("ashwini", Lang::En) => ("Ketu", "Ashwini Kumaras"),
        ("bharani", Lang::Ta) => ("சுக்கிரன்", "யமன் (தர்மம்)"),
        ("bharani", Lang::En) => ("Venus", "Yama (Dharma)"),
        ("karthigai", Lang::Ta) => ("சூரியன்", "அக்னி"),
        ("karthigai", Lang::En) => ("Sun", "Agni (Fire)"),
        ("rohini", Lang::Ta) => ("சந்திரன்", "பிரம்மா"),
        ("rohini", Lang::En) => ("Moon", "Brahma"),
        ("mrigashirsha", Lang::Ta) => ("செவ்வாய்", "சோமன்"),
        ("mrigashirsha", Lang::En) => ("Mars", "Soma"),
        ("thiruvathirai", Lang::Ta) => ("ராகு", "ருத்ரன் (சிவன்)"),
        ("thiruvathirai", Lang::En) => ("Rahu", "Rudra (Shiva)"),
        ("punarpoosam", Lang::Ta) => ("குரு", "அதிதி"),
        ("punarpoosam", Lang::En) => ("Jupiter", "Aditi"),
        ("poosam", Lang::Ta) => ("சனி", "பிரஹஸ்பதி"),
        ("poosam", Lang::En) => ("Saturn", "Brihaspati"),
        ("ayilyam", Lang::Ta) => ("புதன்", "நாகர்கள்"),
        ("ayilyam", Lang::En) => ("Mercury", "Nagas"),
        ("magam", Lang::Ta) => ("கேது", "பித்ருக்கள்"),
        ("magam", Lang::En) => ("Ketu", "Pitris (Ancestors)"),
        ("pooram", Lang::Ta) => ("சுக்கிரன்", "பகன்"),
        ("pooram", Lang::En) => ("Venus", "Bhaga (Fortune)"),
        ("uthiram", Lang::Ta) => ("சூரியன்", "அரியமன்"),
        ("uthiram", Lang::En) => ("Sun", "Aryaman"),
        ("hastham", Lang::Ta) => ("சந்திரன்", "சவிதா (சூரியன்)"),
        ("hastham", Lang::En) => ("Moon", "Savitar"),
        ("chithirai", Lang::Ta) => ("செவ்வாய்", "விஸ்வகர்மா"),
        ("chithirai", Lang::En) => ("Mars", "Vishwakarma"),
        ("swathi", Lang::Ta) => ("ராகு", "வாயு"),
        ("swathi", Lang::En) => ("Rahu", "Vayu (Wind)"),
        ("visakam", Lang::Ta) => ("குரு", "இந்திராக்னி"),
        ("visakam", Lang::En) => ("Jupiter", "Indra & Agni"),
        ("anusham", Lang::Ta) => ("சனி", "மித்ரன்"),
        ("anusham", Lang::En) => ("Saturn", "Mitra (Devotion)"),
        ("kettai", Lang::Ta) => ("புதன்", "இந்திரன்"),
        ("kettai", Lang::En) => ("Mercury", "Indra"),
        ("moolam", Lang::Ta) => ("கேது", "நிருதி"),
        ("moolam", Lang::En) => ("Ketu", "Nirriti"),
        ("pooradam", Lang::Ta) => ("சுக்கிரன்", "அபஸ் (நீர்)"),
        ("pooradam", Lang::En) => ("Venus", "Apas (Waters)"),
        ("uthiradam", Lang::Ta) => ("சூரியன்", "விஸ்வதேவர்கள்"),
        ("uthiradam", Lang::En) => ("Sun", "Vishvedevas"),
        ("thiruvonam", Lang::Ta) => ("சந்திரன்", "விஷ்ணு"),
        ("thiruvonam", Lang::En) => ("Moon", "Vishnu"),
        ("avittam", Lang::Ta) => ("செவ்வாய்", "அஷ்ட வசுக்கள்"),
        ("avittam", Lang::En) => ("Mars", "Eight Vasus"),
        ("sathayam", Lang::Ta) => ("ராகு", "வருணன்"),
        ("sathayam", Lang::En) => ("Rahu", "Varuna"),
        ("poorattathi", Lang::Ta) => ("குரு", "அஜ ஏகபாதர்"),
        ("poorattathi", Lang::En) => ("Jupiter", "Aja Ekapada"),
        ("uthirattathi", Lang::Ta) => ("சனி", "அஹிர்புத்ன்யன்"),
        ("uthirattathi", Lang::En) => ("Saturn", "Ahir Budhnya"),
        ("revathi", Lang::Ta) => ("புதன்", "பூஷன்"),
        ("revathi", Lang::En) => ("Mercury", "Pushan"),
        (_, Lang::Ta) => ("—", "—"),
        (_, Lang::En) => ("—", "—"),
    }
}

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

            // Compact Horoscope Reading from Indastro.com (green toggle button + optional live embed)
            {move || {
                let l = lang.get();
                let t = ui(l);
                let active_raasi_id = state.raasi.get();
                let raasi_display = active_raasi_id
                    .as_deref()
                    .and_then(find_raasi)
                    .map(|r| r.label(l).to_string());

                let daily_embed = match active_raasi_id.as_deref() {
                    Some(id) => {
                        let slug = raasi_to_indastro_slug(id);
                        format!("https://www.indastro.com/horoscope/{}-daily-horoscope.html", slug)
                    }
                    None => "https://www.indastro.com/horoscope/daily-horoscope.php".to_string(),
                };

                view! {
                    <section class="card" style="padding:12px 14px;display:flex;flex-direction:column;gap:8px;">
                        <div class="header-row">
                            <div>
                                <div class="today-tamil" style="font-size:18px;">{t.jathagam_reading_title}</div>
                                {raasi_display.map(|lbl| view! { <div class="cell-label">{lbl}</div> })}
                            </div>
                        </div>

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
                    </section>
                }
            }}

            // 13-Square South Indian Jathagam Rasi Chart (Rasi Kattam)
            {move || {
                let l = lang.get();
                let t = ui(l);
                let calc_ok = calc_result.get().and_then(|r| r.ok());
                let active_raasi_idx = state
                    .raasi
                    .get()
                    .and_then(|id| RAASIS.iter().position(|r| r.id == id));
                let active_lagnam_idx = state
                    .lagnam
                    .get()
                    .and_then(|id| RAASIS.iter().position(|r| r.id == id));

                // Canonical 12 outer squares (South Indian clockwise fixed-sign positions) + 13th 2x2 center box
                const OUTER_HOUSES: [(usize, u8, u8); 12] = [
                    (11, 1, 1), // Meenam
                    (0, 1, 2),  // Mesham
                    (1, 1, 3),  // Rishabam
                    (2, 1, 4),  // Mithunam
                    (10, 2, 1), // Kumbam
                    (3, 2, 4),  // Kadagam
                    (9, 3, 1),  // Makaram
                    (4, 3, 4),  // Simham
                    (8, 4, 1),  // Dhanusu
                    (7, 4, 2),  // Viruchigam
                    (6, 4, 3),  // Thulaam
                    (5, 4, 4),  // Kanni
                ];

                let mut buckets: [Vec<(&'static str, &'static str)>; 12] = std::array::from_fn(|_| Vec::new());
                let lagna_box_idx = if let Some(res) = &calc_ok {
                    Some(res.lagnam.lagnam_idx % 12)
                } else {
                    active_lagnam_idx
                };

                if let Some(res) = &calc_ok {
                    let sign_of = |deg: f64| ((deg / 30.0).floor() as usize) % 12;
                    let codes = if l == Lang::Ta {
                        ["லக்", "சூ", "சந்", "செ", "பு", "கு", "சு", "ச", "ரா", "கே"]
                    } else {
                        ["Asc", "Sun", "Moo", "Mar", "Mer", "Jup", "Ven", "Sat", "Rah", "Ket"]
                    };
                    buckets[res.lagnam.lagnam_idx % 12].push((codes[0], "is-lagnam"));
                    buckets[sign_of(res.planets.sun_deg)].push((codes[1], "is-sun"));
                    buckets[sign_of(res.planets.moon_deg)].push((codes[2], "is-moon"));
                    buckets[sign_of(res.planets.mars_deg)].push((codes[3], ""));
                    buckets[sign_of(res.planets.mercury_deg)].push((codes[4], ""));
                    buckets[sign_of(res.planets.jupiter_deg)].push((codes[5], ""));
                    buckets[sign_of(res.planets.venus_deg)].push((codes[6], ""));
                    buckets[sign_of(res.planets.saturn_deg)].push((codes[7], ""));
                    buckets[sign_of(res.planets.rahu_deg)].push((codes[8], ""));
                    buckets[sign_of(res.planets.ketu_deg)].push((codes[9], ""));
                } else {
                    let (asc_lbl, moo_lbl) = if l == Lang::Ta { ("லக்", "சந்") } else { ("Asc", "Moo") };
                    if let Some(li) = active_lagnam_idx {
                        buckets[li % 12].push((asc_lbl, "is-lagnam"));
                    }
                    if let Some(ri) = active_raasi_idx {
                        buckets[ri % 12].push((moo_lbl, "is-moon"));
                    }
                }

                let eff_lagna_name = lagna_box_idx
                    .map(|i| RAASIS[i % 12].short_label(l))
                    .unwrap_or(t.not_set);
                let eff_raasi_idx = calc_ok.as_ref().map(|r| r.raasi_idx).or(active_raasi_idx);
                let eff_raasi_name = eff_raasi_idx
                    .map(|i| RAASIS[i % 12].short_label(l))
                    .unwrap_or(t.not_set);

                view! {
                    <section class="card rasi-chart-card">
                        <div>
                            <div class="today-tamil">{t.rasi_chart_title}</div>
                            <div class="cell-label">{t.rasi_chart_subtitle}</div>
                        </div>

                        <div class="rasi-chart-grid" role="table" aria-label=t.rasi_chart_title>
                            {OUTER_HOUSES.into_iter().map(|(sign_idx, row, col)| {
                                let is_lagnam_box = lagna_box_idx == Some(sign_idx);
                                let sign_name = RAASIS[sign_idx].short_label(l);
                                let tokens = std::mem::take(&mut buckets[sign_idx]);
                                let cell_cls = if is_lagnam_box { "rasi-cell is-lagnam" } else { "rasi-cell" };
                                view! {
                                    <div
                                        class=cell_cls
                                        style=format!("grid-row:{};grid-column:{};", row, col)
                                    >
                                        <div class="rasi-sign-tag">{sign_name}</div>
                                        <div class="rasi-planet-list">
                                            {tokens.into_iter().map(|(lbl, kind)| {
                                                let cls = if kind.is_empty() {
                                                    "rasi-planet-pill".to_string()
                                                } else {
                                                    format!("rasi-planet-pill {}", kind)
                                                };
                                                view! { <span class=cls>{lbl}</span> }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}

                            // 13th Center Box (2x2)
                            <div class="rasi-cell-center">
                                <div class="rasi-center-title">{t.rasi_chart_center_sub}</div>
                                <div class="rasi-center-meta">
                                    {format!("{} · {}", t.lagnam_label, eff_lagna_name)}
                                </div>
                                <div class="rasi-center-meta">
                                    {format!("{} · {}", t.raasi_label, eff_raasi_name)}
                                </div>
                                {calc_ok.as_ref().map(|res| {
                                    let nak = NAKSHATRAS[res.nakshatra_idx % 27].label(l);
                                    view! {
                                        <div class="rasi-center-sub">{format!("{} ({} {})", nak, t.pada_label, res.pada)}</div>
                                    }
                                })}
                            </div>
                        </div>

                        <Show when=move || calc_ok.is_none()>
                            <div class="preview-note" style="margin-top:0;">{t.rasi_chart_hint_incomplete}</div>
                        </Show>
                        <div class="rasi-legend">{t.rasi_chart_legend_title}</div>
                    </section>
                }
            }}

            // What Your Jathagam Means (aspect-by-aspect explanation of inputted/calculated chart)
            {move || {
                let l = lang.get();
                let t = ui(l);
                let active_raasi = state.raasi.get().and_then(|id| find_raasi(&id));
                let active_nak = state.nakshatra.get().and_then(|id| find_nakshatra(&id));
                let active_lagnam = state.lagnam.get().and_then(|id| find_raasi(&id));
                let active_city = birth_city.get().or_else(|| state.city.get());
                let calc_ok = calc_result.get().and_then(|r| r.ok());

                let ruler_lbl = if l == Lang::Ta { "அதிபதி" } else { "Ruler" };
                let elem_lbl = if l == Lang::Ta { "தத்துவம்" } else { "Element" };
                let deity_lbl = if l == Lang::Ta { "அதிதேவதை" } else { "Deity" };

                view! {
                    <section class="card" style="display:flex;flex-direction:column;gap:10px;">
                        <div>
                            <div class="today-tamil">{t.jathagam_meaning_title}</div>
                            <div class="preview-note" style="margin-top:2px;">{t.jathagam_meaning_intro}</div>
                        </div>

                        <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                            <div class="cell-value">
                                {format!("{} · {}", t.raasi_label, active_raasi.map(|r| r.label(l)).unwrap_or(t.not_set))}
                            </div>
                            {active_raasi.map(|r| {
                                let (ruler, elem, qual) = rasi_attributes(r.id, l);
                                view! {
                                    <div class="cell-label" style="font-weight:600;color:var(--leaf);">
                                        {format!("{}: {} · {}: {} · {}", ruler_lbl, ruler, elem_lbl, elem, qual)}
                                    </div>
                                }
                            })}
                            <div class="preview-note" style="margin:0;">{t.jathagam_raasi_desc}</div>
                        </div>

                        <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                            <div class="cell-value">
                                {match (active_nak, calc_ok.as_ref()) {
                                    (Some(n), Some(res)) => format!("{} · {} ({} {})", t.nakshatra_label, n.label(l), t.pada_label, res.pada),
                                    (Some(n), None) => format!("{} · {}", t.nakshatra_label, n.label(l)),
                                    _ => format!("{} · {}", t.nakshatra_label, t.not_set),
                                }}
                            </div>
                            {active_nak.map(|n| {
                                let (ruler, deity) = nakshatra_attributes(n.id, l);
                                view! {
                                    <div class="cell-label" style="font-weight:600;color:var(--leaf);">
                                        {format!("{}: {} · {}: {}", ruler_lbl, ruler, deity_lbl, deity)}
                                    </div>
                                }
                            })}
                            <div class="preview-note" style="margin:0;">{t.jathagam_nakshatra_desc}</div>
                        </div>

                        <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                            <div class="cell-value">
                                {format!("{} · {}", t.lagnam_label, active_lagnam.map(|r| r.label(l)).unwrap_or(t.not_set))}
                            </div>
                            {active_lagnam.map(|r| {
                                let (ruler, elem, qual) = rasi_attributes(r.id, l);
                                view! {
                                    <div class="cell-label" style="font-weight:600;color:var(--leaf);">
                                        {format!("{}: {} · {}: {} · {}", ruler_lbl, ruler, elem_lbl, elem, qual)}
                                    </div>
                                }
                            })}
                            <div class="preview-note" style="margin:0;">{t.jathagam_lagnam_desc}</div>
                        </div>

                        <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                            <div class="cell-value">
                                {format!("{} · {}", t.birth_place_label, active_city.map(|c| c.full_label()).unwrap_or_else(|| t.not_set.to_string()))}
                            </div>
                            <div class="preview-note" style="margin:0;">{t.jathagam_city_desc}</div>
                        </div>

                        {calc_ok.as_ref().map(|res| {
                            let sun_item = RAASIS[res.sun_rasi_idx % 12];
                            let (s_ruler, s_elem, _) = rasi_attributes(sun_item.id, l);
                            view! {
                                <>
                                    <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                                        <div class="cell-value">{format!("{} · {}", t.sun_sign_label, sun_item.label(l))}</div>
                                        <div class="cell-label" style="font-weight:600;color:var(--leaf);">
                                            {format!("{}: {} · {}: {}", ruler_lbl, s_ruler, elem_lbl, s_elem)}
                                        </div>
                                        <div class="preview-note" style="margin:0;">{t.jathagam_surya_desc}</div>
                                    </div>
                                    <div class="today-cell" style="display:flex;flex-direction:column;gap:4px;">
                                        <div class="cell-value">{format!("{} · {}", t.birth_tithi_label, tithi_name(res.tithi_idx, l))}</div>
                                        <div class="preview-note" style="margin:0;">{t.jathagam_tithi_desc}</div>
                                    </div>
                                </>
                            }
                        })}
                    </section>
                }
            }}
        </div>
    }
}
