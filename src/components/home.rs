use crate::components::AnimText;
use crate::gita::{daily_gita_coords, has_meaningful_spirit, wisdom_quotes_verse_url};
use crate::i18n::{ui, Lang};
use crate::panchang::{
    compute_day_panchang, compute_day_summary, default_city_chennai, format_time_12h,
    nakshatra_name, now_utc_sec, parse_tz, samvatsara_name, tamil_month_name, tithi_name,
    today_in_tz, DayTag,
};
use crate::state::{AppState, Tab};
use chrono::{Datelike, Duration};
use leptos::prelude::*;

fn pct_of_day(t_utc: i64, sunrise: i64, sunset: i64) -> f64 {
    let span = (sunset - sunrise).max(1) as f64;
    (((t_utc - sunrise) as f64) / span * 100.0).clamp(0.0, 100.0)
}

/// Home tab stopping cleanly at the Calendar widget:
/// 1. Today + Sunrise-to-Sunset Day Band
/// 2. Daily Bhagavad Gita Verse & Meanings
/// 3. Continue Reading (Gita)
/// 4. Calendar live widget
#[component]
pub fn HomeView() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let active_tab = state.active_tab;

    Effect::new(move |_| {
        let city = state.city.get().unwrap_or_else(default_city_chennai);
        let today = today_in_tz(parse_tz(&city.tz));
        state.ensure_year_loaded(today.year());
        if today.month() == 12 {
            state.ensure_year_loaded(today.year() + 1);
        }
        state.ensure_gita_index_loaded();
        state.ensure_gita_chapter_loaded(state.last_gita_chapter.get());
        let (daily_ch, _) = state
            .gita_chapters
            .with(|chs| daily_gita_coords(today, chs.as_deref().unwrap_or(&[])));
        state.ensure_gita_chapter_loaded(daily_ch);
    });

    let reveal = state.home_reveal;

    view! {
        <div class=move || if reveal.get() { "" } else { "animate-panel-enter" } style="display:flex;flex-direction:column;gap:16px;">
            // 1. Today + Signature Day Band
            {move || {
                let l = lang.get();
                let t = ui(l);
                let city = state.city.get().unwrap_or_else(default_city_chennai);
                let tz = parse_tz(&city.tz);
                let today = today_in_tz(tz);
                let moments_opt = state.moments_cache.with(|c| c.get(&today.year()).cloned());

                match moments_opt {
                    None => view! {
                        <section class="card">
                            <div class="preview-note" style="font-size:18px;margin:0;">{t.loading_calendar}</div>
                        </section>
                    }.into_any(),
                    Some(mom) => {
                        let dp = compute_day_panchang(today, &city, &mom);
                        let now_u = now_utc_sec();
                        let tamil_date_str = format!(
                            "{} {} · {}",
                            tamil_month_name(dp.tamil.month_idx, l),
                            dp.tamil.day,
                            samvatsara_name(dp.tamil.year_idx, l)
                        );
                        let greg_str = today.format("%A, %d %B %Y").to_string();
                        let day_type_str = dp
                            .tags
                            .iter()
                            .find(|tag| tag.is_major())
                            .or_else(|| dp.tags.first())
                            .map(|tag| tag.label(l).to_string())
                            .unwrap_or_else(|| t.ordinary_day.to_string());

                        let now_status = if now_u >= dp.rahu.start_utc && now_u <= dp.rahu.end_utc {
                            t.rahu_kalam
                        } else if now_u >= dp.yama.start_utc && now_u <= dp.yama.end_utc {
                            t.yamagandam
                        } else if dp.nalla_neram.iter().any(|n| now_u >= n.start_utc && now_u <= n.end_utc) {
                            t.nalla_neram
                        } else if now_u >= dp.kuligai.start_utc && now_u <= dp.kuligai.end_utc {
                            t.kuligai
                        } else {
                            ""
                        };
                        let now_label_str = if now_status.is_empty() {
                            format!("{} {}", t.now_label, format_time_12h(now_u, tz))
                        } else {
                            format!("{} {} · {}", t.now_label, format_time_12h(now_u, tz), now_status)
                        };

                        let k_l = pct_of_day(dp.kuligai.start_utc, dp.sunrise_utc, dp.sunset_utc);
                        let k_w = (pct_of_day(dp.kuligai.end_utc, dp.sunrise_utc, dp.sunset_utc) - k_l).max(2.0);
                        let r_l = pct_of_day(dp.rahu.start_utc, dp.sunrise_utc, dp.sunset_utc);
                        let r_w = (pct_of_day(dp.rahu.end_utc, dp.sunrise_utc, dp.sunset_utc) - r_l).max(2.0);
                        let y_l = pct_of_day(dp.yama.start_utc, dp.sunrise_utc, dp.sunset_utc);
                        let y_w = (pct_of_day(dp.yama.end_utc, dp.sunrise_utc, dp.sunset_utc) - y_l).max(2.0);
                        let now_pct = pct_of_day(now_u, dp.sunrise_utc, dp.sunset_utc);
                        let show_now = now_u >= dp.sunrise_utc && now_u <= dp.sunset_utc;

                        let nalla_summary = dp
                            .nalla_neram
                            .iter()
                            .map(|n| format!("{}–{}", format_time_12h(n.start_utc, tz), format_time_12h(n.end_utc, tz)))
                            .collect::<Vec<_>>()
                            .join(", ");

                        // Upcoming milestones for Calendar live widget
                        let mut milestones: Vec<String> = Vec::new();
                        for offset in 1..=35 {
                            if milestones.len() >= 2 {
                                break;
                            }
                            let cand = today + Duration::days(offset);
                            let cand_mom = state.moments_cache.with(|c| c.get(&cand.year()).cloned());
                            if let Some(cm) = cand_mom {
                                let cdp = compute_day_summary(cand, &city, &cm);
                                if let Some(tag) = cdp.tags.iter().find(|tg| {
                                    matches!(
                                        tg,
                                        DayTag::Ekadasi
                                            | DayTag::Pradosham
                                            | DayTag::Amavasai
                                            | DayTag::Pournami
                                            | DayTag::VaikuntaEkadasi
                                            | DayTag::ThaiPongal
                                            | DayTag::MahaShivaratri
                                            | DayTag::TamilPuthandu
                                            | DayTag::VinayakaChaturthi
                                            | DayTag::Deepavali
                                    )
                                }) {
                                    milestones.push(format!("{} · {}", tag.label(l), cand.format("%a %d %b")));
                                }
                            }
                        }

                        view! {
                            <div style="display:flex;flex-direction:column;gap:16px;">
                                <Show when=move || state.city.get().is_none()>
                                    <div class="preview-note" style="margin:0;">{t.sample_city_note}</div>
                                </Show>

                                <section class=move || if reveal.get() { "card home-reveal-2" } else { "card" }>
                                    <div class="today-top">
                                        <div>
                                            <div class="today-tamil">
                                                <AnimText text=move || tamil_date_str.clone() />
                                            </div>
                                            <div class="today-greg">{greg_str}</div>
                                        </div>
                                        <span class="day-badge">
                                            <AnimText text=move || day_type_str.clone() />
                                        </span>
                                    </div>

                                    <div class="today-pair">
                                        <div class="today-cell">
                                            <div class="cell-label">{t.tithi_label}</div>
                                            <div class="cell-value">{tithi_name(dp.tithi_idx, l)}</div>
                                        </div>
                                        <div class="today-cell">
                                            <div class="cell-label">{t.nakshatra_today_label}</div>
                                            <div class="cell-value">{nakshatra_name(dp.nakshatra_idx, l)}</div>
                                        </div>
                                    </div>

                                    <div class="day-band-wrap">
                                        <div class="band-times">
                                            <span>{format!("{} {}", t.sunrise_label, format_time_12h(dp.sunrise_utc, tz))}</span>
                                            <span>{format!("{} {}", t.sunset_label, format_time_12h(dp.sunset_utc, tz))}</span>
                                        </div>
                                        <div class="band-now-row">
                                            <span class="band-now-text">{now_label_str}</span>
                                        </div>

                                        <div class="day-band" role="img" aria-label="Sunrise to sunset devotional timings">
                                            {dp.nalla_neram.iter().map(|nn| {
                                                let nl = pct_of_day(nn.start_utc, dp.sunrise_utc, dp.sunset_utc);
                                                let nw = (pct_of_day(nn.end_utc, dp.sunrise_utc, dp.sunset_utc) - nl).max(2.0);
                                                view! {
                                                    <div class="band-seg band-good" style=format!("left:{:.2}%;width:{:.2}%;", nl, nw) title=t.nalla_neram>"+"</div>
                                                }
                                            }).collect_view()}
                                            <div class="band-seg band-kuli" style=format!("left:{:.2}%;width:{:.2}%;", k_l, k_w) title=t.kuligai>"K"</div>
                                            <div class="band-seg band-avoid" style=format!("left:{:.2}%;width:{:.2}%;", r_l, r_w) title=t.rahu_kalam>"R"</div>
                                            <div class="band-seg band-avoid" style=format!("left:{:.2}%;width:{:.2}%;", y_l, y_w) title=t.yamagandam>"Y"</div>
                                            <Show when=move || show_now>
                                                <div class="band-now-marker" style=format!("left:{:.2}%;", now_pct)>
                                                    <div class="band-now-dot"></div>
                                                </div>
                                            </Show>
                                        </div>

                                        <div class="band-legend">
                                            <div class="legend-item">
                                                <span class="legend-key band-good">"+"</span>
                                                <span>{format!("{} {}", t.nalla_neram, nalla_summary)}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span class="legend-key band-avoid">"R"</span>
                                                <span>{format!("{} {}–{}", t.rahu_kalam, format_time_12h(dp.rahu.start_utc, tz), format_time_12h(dp.rahu.end_utc, tz))}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span class="legend-key band-avoid">"Y"</span>
                                                <span>{format!("{} {}–{}", t.yamagandam, format_time_12h(dp.yama.start_utc, tz), format_time_12h(dp.yama.end_utc, tz))}</span>
                                            </div>
                                            <div class="legend-item">
                                                <span class="legend-key band-kuli">"K"</span>
                                                <span>{format!("{} {}–{}", t.kuligai, format_time_12h(dp.kuligai.start_utc, tz), format_time_12h(dp.kuligai.end_utc, tz))}</span>
                                            </div>
                                        </div>
                                    </div>
                                </section>

                                // 2. Daily Gita Verse & Meanings (above Continue Reading)
                                {move || {
                                    let (daily_ch, daily_v) = state
                                        .gita_chapters
                                        .with(|chs| daily_gita_coords(today, chs.as_deref().unwrap_or(&[])));
                                    let simple = state.gita_prefs.with(|p| p.simple_script);
                                    let verse_opt = state.gita_cache.with(|cache| {
                                        cache
                                            .get(&daily_ch)
                                            .and_then(|d| d.verses.iter().find(|x| x.v == daily_v).cloned())
                                    });

                                    view! {
                                        <section class=move || if reveal.get() { "card home-reveal-3" } else { "card" } style="display:flex;flex-direction:column;gap:10px;">
                                            <div class="header-row">
                                                <div>
                                                    <div class="cell-label">{t.daily_gita_title}</div>
                                                    <div class="today-tamil">{format!("{} {}.{}", t.gita_chapter_word, daily_ch, daily_v)}</div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="pill-btn liquid-glass-pill slide-interactive"
                                                    on:click=move |_| {
                                                        state.home_reveal.set(false);
                                                        state.ensure_gita_chapter_loaded(daily_ch);
                                                        state.set_gita_position(daily_ch, daily_v);
                                                        active_tab.set(Tab::Gita);
                                                        if let Some(win) = web_sys::window() {
                                                            win.scroll_to_with_x_and_y(0.0, 0.0);
                                                        }
                                                    }
                                                >
                                                    {t.daily_gita_read_btn}
                                                </button>
                                            </div>

                                            {match verse_opt {
                                                None => view! {
                                                    <div class="preview-note" style="margin:0;">{t.gita_loading}</div>
                                                }.into_any(),
                                                Some(vs) => {
                                                    let translit = if simple { vs.simple } else { vs.iast };
                                                    let en_meaning = vs.en.clone();
                                                    let spirit_meaning = vs.spirit.clone();
                                                    let has_spirit = has_meaningful_spirit(&spirit_meaning);
                                                    let wq_url = wisdom_quotes_verse_url(daily_ch, daily_v);
                                                    view! {
                                                        <div style="display:flex;flex-direction:column;gap:10px;">
                                                            <div class="verse-text" style="white-space:pre-line;line-height:1.55;">{translit}</div>
                                                            <div class="books-rule"></div>
                                                            <div class="books-meaning-block">
                                                                <p style="margin:0;font-size:18px;line-height:1.55;">{en_meaning}</p>
                                                            </div>
                                                            <Show when=move || has_spirit>
                                                                <div class="books-meaning-block" style="background-color:var(--bg-mist);padding:10px 12px;border-radius:12px;">
                                                                    <div class="books-meaning-label">{t.spiritual_meaning_label}</div>
                                                                    <p style="margin:0;font-size:18px;line-height:1.55;">{spirit_meaning.clone()}</p>
                                                                </div>
                                                            </Show>
                                                            <a
                                                                class="cell-label"
                                                                style="text-decoration:underline;text-underline-offset:3px;align-self:flex-start;"
                                                                href=wq_url
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                            >
                                                                {t.gita_open_wisdomquotes}
                                                            </a>
                                                        </div>
                                                    }.into_any()
                                                }
                                            }}
                                        </section>
                                    }
                                }}

                                // 3. Continue Reading (live position & preview line)
                                <button
                                    type="button"
                                    class=move || if reveal.get() { "card-resume slide-interactive home-reveal-4" } else { "card-resume slide-interactive" }
                                    on:click=move |_| {
                                        state.home_reveal.set(false);
                                        active_tab.set(Tab::Gita);
                                        if let Some(win) = web_sys::window() {
                                            win.scroll_to_with_x_and_y(0.0, 0.0);
                                        }
                                    }
                                >
                                    <div style="min-width:0;">
                                        <div class="cell-label">{t.continue_reading}</div>
                                        <div class="today-tamil">
                                            {move || {
                                                let ch = state.last_gita_chapter.get();
                                                let v = state.last_gita_verse.get();
                                                let ch_title = state.gita_chapters.with(|list| {
                                                    list.as_ref().and_then(|chs| chs.iter().find(|m| m.ch == ch)).map(|m| {
                                                        if l == Lang::Ta { m.name_ta.clone() } else { m.name_en.clone() }
                                                    })
                                                });
                                                match ch_title {
                                                    Some(name) => format!("{} {} ({}) · {} {}", t.gita_chapter_word, ch, name, t.gita_verse_word, v),
                                                    None => format!("{} {} · {} {}", t.gita_chapter_word, ch, t.gita_verse_word, v),
                                                }
                                            }}
                                        </div>
                                        <div class="verse-text" style="color: var(--leaf-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">
                                            {move || {
                                                let ch = state.last_gita_chapter.get();
                                                let v = state.last_gita_verse.get();
                                                let simple = state.gita_prefs.with(|p| p.simple_script);
                                                state.gita_cache.with(|cache| {
                                                    cache.get(&ch)
                                                        .and_then(|d| d.verses.iter().find(|x| x.v == v))
                                                        .map(|vs| {
                                                            let raw = if simple { &vs.simple } else { &vs.iast };
                                                            raw.lines().next().unwrap_or("").to_string()
                                                        })
                                                }).unwrap_or_else(|| t.gita_preview_line.to_string())
                                            }}
                                        </div>
                                    </div>
                                    <span class="pill-btn liquid-glass-pill" style="display:inline-flex;align-items:center;flex-shrink:0;">
                                        {t.resume_btn}
                                    </span>
                                </button>

                                // 4. Calendar Widget (Home stops cleanly here)
                                <button
                                    type="button"
                                    class=move || if reveal.get() { "card card-btn slide-interactive home-reveal-5" } else { "card card-btn slide-interactive" }
                                    on:click=move |_| active_tab.set(Tab::Calendar)
                                >
                                    <div class="header-row">
                                        <span class="today-tamil">{t.calendar_title}</span>
                                        <span class="cell-label">{t.calendar_open_hint}</span>
                                    </div>
                                    <div class="popular-chips" style="margin-top:10px;">
                                        {milestones.into_iter().map(|m| {
                                            view! {
                                                <span class="popular-chip" style="display:inline-flex;align-items:center;">{m}</span>
                                            }
                                        }).collect_view()}
                                    </div>
                                </button>
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}
