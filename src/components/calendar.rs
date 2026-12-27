use crate::components::{bubble_anim_class, AnimText};
use crate::i18n::{ui, Lang};
use crate::panchang::{
    compute_day_panchang, compute_month_days, default_city_chennai, drik_panchang_url,
    format_time_12h, nakshatra_name, parse_tz, raasi_short_name, samvatsara_name,
    tamil_month_name, tithi_name, today_in_tz, DayPanchang, DayTag,
};
use crate::state::AppState;
use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalMode {
    Month,
    Day,
}

fn tamil_month_short(month_idx: usize, lang: Lang) -> &'static str {
    const EN_SHORT: [&str; 12] = [
        "Chit", "Vaik", "Aani", "Aadi", "Aav", "Pura",
        "Aipp", "Kart", "Marg", "Thai", "Maas", "Pang",
    ];
    const TA_SHORT: [&str; 12] = [
        "சித்", "வை", "ஆனி", "ஆடி", "ஆவ", "புர",
        "ஐப்", "கார்", "மார்", "தை", "மாசி", "பங்",
    ];
    match lang {
        Lang::En => EN_SHORT[month_idx % 12],
        Lang::Ta => TA_SHORT[month_idx % 12],
    }
}

fn month_name_en(m: u32) -> &'static str {
    match m {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

fn month_name_ta(m: u32) -> &'static str {
    match m {
        1 => "ஜனவரி",
        2 => "பிப்ரவரி",
        3 => "மார்ச்",
        4 => "ஏப்ரல்",
        5 => "மே",
        6 => "ஜூன்",
        7 => "ஜூலை",
        8 => "ஆகஸ்ட்",
        9 => "செப்டம்பர்",
        10 => "அக்டோபர்",
        11 => "நவம்பர்",
        12 => "டிசம்பர்",
        _ => "",
    }
}

fn tag_marker(tags: &[DayTag]) -> Option<&'static str> {
    if tags.iter().any(|t| matches!(t, DayTag::Amavasai | DayTag::AadiAmavasai | DayTag::MahalayaAmavasai)) {
        Some("●")
    } else if tags.iter().any(|t| matches!(t, DayTag::Pournami | DayTag::ChitraPournami | DayTag::KarthigaiDeepam | DayTag::ThaiPoosam | DayTag::PanguniUthiram)) {
        Some("○")
    } else if tags.iter().any(|t| matches!(t, DayTag::Ekadasi | DayTag::VaikuntaEkadasi)) {
        Some("E")
    } else if tags.contains(&DayTag::Pradosham) {
        Some("Pr")
    } else if !tags.is_empty() {
        Some("★")
    } else {
        None
    }
}

#[component]
pub fn CalendarView() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;

    let initial_today = {
        let city = state.city.get_untracked().unwrap_or_else(default_city_chennai);
        today_in_tz(parse_tz(&city.tz))
    };

    let selected_date = RwSignal::new(initial_today);
    let view_year = RwSignal::new(initial_today.year());
    let view_month = RwSignal::new(initial_today.month());
    let mode = RwSignal::new(CalMode::Month);
    let cal_anim_seq = RwSignal::new(0u32);

    Effect::new(move |_| {
        let y = view_year.get();
        state.ensure_year_loaded(y);
        // Ensure next year also loads cleanly when viewing December
        if view_month.get() == 12 {
            state.ensure_year_loaded(y + 1);
        }
    });

    let active_city = move || state.city.get().unwrap_or_else(default_city_chennai);

    let set_cal_mode = move |next: CalMode| {
        if mode.get_untracked() != next {
            mode.set(next);
            cal_anim_seq.update(|n| *n = n.wrapping_add(1));
        }
    };

    let step_month = move |delta: i32| {
        let mut y = view_year.get_untracked();
        let mut m = view_month.get_untracked() as i32 + delta;
        if m < 1 {
            m = 12;
            y -= 1;
        } else if m > 12 {
            m = 1;
            y += 1;
        }
        // Keep within generated range 2026..2029
        if (2026..=2029).contains(&y) {
            view_year.set(y);
            view_month.set(m as u32);
            cal_anim_seq.update(|n| *n = n.wrapping_add(1));
        }
    };

    let jump_today = move |_| {
        let tz = parse_tz(&active_city().tz);
        let t = today_in_tz(tz);
        view_year.set(t.year());
        view_month.set(t.month());
        selected_date.set(t);
        cal_anim_seq.update(|n| *n = n.wrapping_add(1));
    };

    let mode_slider_transform = move || match mode.get() {
        CalMode::Month => "translateX(0px)",
        CalMode::Day => "translateX(calc(100% + 4px))",
    };

    view! {
        <div class="animate-glass-pop cal-wrap">
            <Show when=move || state.city.get().is_none()>
                <div class="preview-note" style="margin:0;">
                    <AnimText text=move || ui(lang.get()).sample_city_note.to_string() />
                </div>
            </Show>

            // Mode & Month Navigation Bar
            <section class="card cal-card">
                <div class="header-row">
                    <div class="seg-track cal-mode-track" role="tablist">
                        <div class="seg-slider liquid-glass-pill" style:transform=mode_slider_transform></div>
                        <button
                            type="button"
                            class=move || if mode.get() == CalMode::Month { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                            on:click=move |_| set_cal_mode(CalMode::Month)
                        >
                            <AnimText text=move || ui(lang.get()).month_view_btn.to_string() />
                        </button>
                        <button
                            type="button"
                            class=move || if mode.get() == CalMode::Day { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                            on:click=move |_| set_cal_mode(CalMode::Day)
                        >
                            <AnimText text=move || ui(lang.get()).day_view_btn.to_string() />
                        </button>
                    </div>
                    <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=jump_today>
                        <AnimText text=move || ui(lang.get()).today_btn.to_string() />
                    </button>
                </div>

                {move || match mode.get() {
                    CalMode::Month => {
                        let y = view_year.get();
                        let m = view_month.get();
                        let city = active_city();
                        let moments_opt = state.moments_cache.with(|c| c.get(&y).cloned());

                        let first_day = NaiveDate::from_ymd_opt(y, m, 1).unwrap();
                        let leading_blanks = first_day.weekday().num_days_from_sunday() as usize;
                        let month_days = moments_opt
                            .as_ref()
                            .map(|mom| compute_month_days(y, m, &city, mom));

                        let tamil_span_label = month_days.as_ref().and_then(|days| {
                            let first_t = days.first()?.tamil;
                            let last_t = days.last()?.tamil;
                            let l = lang.get();
                            Some(if first_t.month_idx == last_t.month_idx {
                                format!("{} · {}", tamil_month_name(first_t.month_idx, l), samvatsara_name(first_t.year_idx, l))
                            } else {
                                format!(
                                    "{} – {} · {}",
                                    tamil_month_name(first_t.month_idx, l),
                                    tamil_month_name(last_t.month_idx, l),
                                    samvatsara_name(last_t.year_idx, l)
                                )
                            })
                        });

                        let weekdays = if lang.get() == Lang::Ta {
                            ["ஞா", "தி", "செ", "பு", "வி", "வெ", "ச"]
                        } else {
                            ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
                        };

                        view! {
                            <div class=move || bubble_anim_class(cal_anim_seq.get()) style="display:flex;flex-direction:column;gap:10px;">
                                <div class="header-row">
                                    <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| step_month(-1)>
                                        {move || ui(lang.get()).prev_month}
                                    </button>
                                    <div style="text-align:center;">
                                        <div class="today-tamil">
                                            {move || format!("{} {}", if lang.get() == Lang::Ta { month_name_ta(m) } else { month_name_en(m) }, y)}
                                        </div>
                                        {tamil_span_label.map(|lbl| view! { <div class="cell-label">{lbl}</div> })}
                                    </div>
                                    <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| step_month(1)>
                                        {move || ui(lang.get()).next_month}
                                    </button>
                                </div>

                                {match month_days {
                                    None => view! {
                                        <div class="preview-note">{move || ui(lang.get()).loading_calendar}</div>
                                    }.into_any(),
                                    Some(days) => {
                                        let today = today_in_tz(parse_tz(&city.tz));
                                        let sel = selected_date.get();
                                        let l = lang.get();
                                        let cells = days.into_iter().map(|dp| {
                                            let d = dp.date;
                                            let marker = tag_marker(&dp.tags);
                                            let is_sel = d == sel;
                                            let is_today = d == today;
                                            let is_month_start = dp.tamil.day == 1;
                                            let tamil_sub = if is_month_start {
                                                format!("{} 1", tamil_month_short(dp.tamil.month_idx, l))
                                            } else {
                                                format!("{}", dp.tamil.day)
                                            };
                                            let sub_cls = if is_month_start {
                                                "cal-tamil is-month-start"
                                            } else {
                                                "cal-tamil"
                                            };
                                            let cls = if is_sel {
                                                "cal-cell is-selected liquid-glass-pill slide-interactive"
                                            } else if is_today {
                                                "cal-cell is-today liquid-glass-pill slide-interactive"
                                            } else {
                                                "cal-cell liquid-glass-pill slide-interactive"
                                            };
                                            view! {
                                                <button
                                                    type="button"
                                                    class=cls
                                                    on:click=move |_| {
                                                        selected_date.set(d);
                                                        mode.set(CalMode::Day);
                                                        cal_anim_seq.update(|n| *n = n.wrapping_add(1));
                                                    }
                                                >
                                                    <span class="cal-greg">{d.day()}</span>
                                                    <span class=sub_cls>{tamil_sub}</span>
                                                    <span class="cal-mark-slot">
                                                        {marker.map(|mk| view! { <span class="cal-mark">{mk}</span> })}
                                                    </span>
                                                </button>
                                            }
                                        }).collect_view();

                                        view! {
                                            <div>
                                                <div class="cal-weekdays">
                                                    {weekdays.into_iter().map(|w| view! { <div class="cal-wday">{w}</div> }).collect_view()}
                                                </div>
                                                <div class="cal-grid">
                                                    {(0..leading_blanks).map(|_| view! { <div class="cal-blank"></div> }).collect_view()}
                                                    {cells}
                                                </div>
                                                <div class="preview-note" style="margin-top:10px;">
                                                    {if l == Lang::Ta {
                                                        "E: ஏகாதசி · Pr: பிரதோஷம் · ● அமாவாசை · ○ பௌர்ணமி · ★ சிறப்பு நாள்"
                                                    } else {
                                                        "E: Ekadasi · Pr: Pradosham · ● Amavasai · ○ Pournami · ★ Festival"
                                                    }}
                                                </div>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        }.into_any()
                    }
                    CalMode::Day => {
                        let d = selected_date.get();
                        state.ensure_year_loaded(d.year());
                        let city = active_city();
                        let tz = parse_tz(&city.tz);
                        let l = lang.get();
                        let moments_opt = state.moments_cache.with(|c| c.get(&d.year()).cloned());

                        let step_day = move |delta: i64| {
                            let next = selected_date.get_untracked() + Duration::days(delta);
                            if (2026..=2029).contains(&next.year()) {
                                selected_date.set(next);
                                view_year.set(next.year());
                                view_month.set(next.month());
                                cal_anim_seq.update(|n| *n = n.wrapping_add(1));
                            }
                        };

                        view! {
                            <div class=move || bubble_anim_class(cal_anim_seq.get()) style="display:flex;flex-direction:column;gap:12px;">
                                <div class="header-row">
                                    <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| step_day(-1)>
                                        "‹"
                                    </button>
                                    <div style="text-align:center;">
                                        <div class="today-tamil">{d.format("%A, %d %B %Y").to_string()}</div>
                                        <div class="cell-label">{city.display_label()}</div>
                                    </div>
                                    <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| step_day(1)>
                                        "›"
                                    </button>
                                </div>

                                {match moments_opt {
                                    None => view! {
                                        <div class="preview-note">{move || ui(lang.get()).loading_calendar}</div>
                                    }.into_any(),
                                    Some(mom) => {
                                        let dp: DayPanchang = compute_day_panchang(d, &city, &mom);
                                        let t = ui(l);
                                        let tamil_full = format!(
                                            "{} {} · {}",
                                            tamil_month_name(dp.tamil.month_idx, l),
                                            dp.tamil.day,
                                            samvatsara_name(dp.tamil.year_idx, l)
                                        );
                                        let tithi_detail = match (dp.tithi_end_utc, dp.next_tithi_idx) {
                                            (Some(end_u), Some(nt)) => format!(
                                                "{} ({} {}, {} {})",
                                                tithi_name(dp.tithi_idx, l),
                                                t.upto_label,
                                                format_time_12h(end_u, tz),
                                                t.then_label,
                                                tithi_name(nt, l)
                                            ),
                                            _ => tithi_name(dp.tithi_idx, l),
                                        };
                                        let nak_detail = match (dp.nakshatra_end_utc, dp.next_nakshatra_idx) {
                                            (Some(end_u), Some(nn)) => format!(
                                                "{} ({} {}, {} {})",
                                                nakshatra_name(dp.nakshatra_idx, l),
                                                t.upto_label,
                                                format_time_12h(end_u, tz),
                                                t.then_label,
                                                nakshatra_name(nn, l)
                                            ),
                                            _ => nakshatra_name(dp.nakshatra_idx, l).to_string(),
                                        };

                                        let has_tags = !dp.tags.is_empty();
                                        let tag_badges = dp.tags.iter().copied().map(|tag| {
                                            view! { <span class="day-badge">{tag.label(l)}</span> }
                                        }).collect_view();

                                        view! {
                                            <div style="display:flex;flex-direction:column;gap:12px;">
                                                <div class="today-cell">
                                                    <div class="today-tamil">{tamil_full}</div>
                                                    <div class="cell-label">
                                                        {format!("{} {} · {} {}", t.sunrise_label, format_time_12h(dp.sunrise_utc, tz), t.sunset_label, format_time_12h(dp.sunset_utc, tz))}
                                                    </div>
                                                </div>

                                                <div class="today-cell">
                                                    <div class="cell-label">{t.tithi_label}</div>
                                                    <div class="cell-value">{tithi_detail}</div>
                                                </div>
                                                <div class="today-cell">
                                                    <div class="cell-label">{t.nakshatra_today_label}</div>
                                                    <div class="cell-value">{nak_detail}</div>
                                                </div>

                                                <Show when=move || has_tags>
                                                    <div class="today-cell">
                                                        <div class="cell-label">{t.festivals_vratam_title}</div>
                                                        <div class="popular-chips" style="margin-top:6px;">
                                                            {tag_badges.clone()}
                                                        </div>
                                                    </div>
                                                </Show>

                                                <div class="today-cell" style="display:flex;flex-direction:column;gap:6px;">
                                                    <div class="cell-label">{t.daily_timings_title}</div>
                                                    <div>{format!("{}: {} – {}", t.rahu_kalam, format_time_12h(dp.rahu.start_utc, tz), format_time_12h(dp.rahu.end_utc, tz))}</div>
                                                    <div>{format!("{}: {} – {}", t.yamagandam, format_time_12h(dp.yama.start_utc, tz), format_time_12h(dp.yama.end_utc, tz))}</div>
                                                    <div>{format!("{}: {} – {}", t.kuligai, format_time_12h(dp.kuligai.start_utc, tz), format_time_12h(dp.kuligai.end_utc, tz))}</div>
                                                    {dp.nalla_neram.iter().map(|nn| {
                                                        view! { <div>{format!("{}: {} – {}", t.nalla_neram, format_time_12h(nn.start_utc, tz), format_time_12h(nn.end_utc, tz))}</div> }
                                                    }).collect_view()}
                                                </div>

                                                <div class="today-cell" style="display:flex;flex-direction:column;gap:6px;">
                                                    <div class="cell-label">{t.lagnam_rising_title}</div>
                                                    <div class="lagna-list">
                                                        {dp.lagnas.iter().map(|lg| {
                                                            view! {
                                                                <div class="lagna-row">
                                                                    <span style="font-weight:600;">{raasi_short_name(lg.lagnam_idx, l)}</span>
                                                                    <span class="cell-label">{format!("{} – {}", format_time_12h(lg.start_utc, tz), format_time_12h(lg.end_utc, tz))}</span>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>

                                                <a
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;background-color:var(--sage-soft);border-color:var(--sage);"
                                                    href=drik_panchang_url(d)
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                >
                                                    {t.open_drik_panchang}
                                                </a>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        }.into_any()
                    }
                }}
            </section>
        </div>
    }
}
