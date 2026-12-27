use crate::components::{bubble_anim_class, AnimText};
use crate::gita::{
    has_meaningful_spirit, wisdom_quotes_verse_url, GitaBookmark, GitaChapterMeta, GitaPrefs,
    GitaVerse,
};
use crate::i18n::{ui, Lang};
use crate::state::AppState;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BooksSheet {
    Contents,
    Customize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContentsTab {
    Chapters,
    Bookmarks,
}

fn paper_theme_class(theme: &str, dark_mode: bool) -> &'static str {
    match theme {
        "mist" => "books-paper-mist",
        "paper" => "books-paper-paper",
        "sepia" => "books-paper-sepia",
        "leaf" => "books-paper-leaf",
        _ => {
            if dark_mode {
                "books-paper-leaf"
            } else {
                "books-paper-mist"
            }
        }
    }
}

fn line_height_val(spacing: &str) -> &'static str {
    match spacing {
        "calm" => "1.42",
        "airy" => "1.78",
        _ => "1.6",
    }
}

fn spacing_index(spacing: &str) -> usize {
    match spacing {
        "calm" => 0,
        "airy" => 2,
        _ => 1,
    }
}

fn meaning_index(mode: &str) -> usize {
    match mode {
        "ta" => 1,
        "en" => 2,
        _ => 0,
    }
}

#[component]
pub fn GitaReaderView() -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;

    let open_sheet = RwSignal::new(None::<BooksSheet>);
    let contents_tab = RwSignal::new(ContentsTab::Chapters);
    let show_summary = RwSignal::new(false);
    let page_anim_seq = RwSignal::new(0u32);

    // Ensure chapter index & current reading chapter are loaded immediately
    Effect::new(move |_| {
        state.ensure_gita_index_loaded();
        let ch = state.last_gita_chapter.get();
        state.ensure_gita_chapter_loaded(ch);
    });

    let toggle_sheet = move |target: BooksSheet| {
        if open_sheet.get_untracked() == Some(target) {
            open_sheet.set(None);
        } else {
            open_sheet.set(Some(target));
        }
    };

    let jump_to = move |ch: u8, v: u8| {
        state.ensure_gita_chapter_loaded(ch);
        state.set_gita_position(ch, v);
        page_anim_seq.update(|n| *n = n.wrapping_add(1));
        open_sheet.set(None);
    };

    let step_verse = move |delta: i32| {
        let ch = state.last_gita_chapter.get_untracked();
        let v = state.last_gita_verse.get_untracked();
        let ch_count = state
            .gita_cache
            .with_untracked(|c| c.get(&ch).map(|d| d.verses.len() as u8))
            .unwrap_or(1);

        if delta > 0 {
            if v < ch_count {
                state.set_gita_position(ch, v + 1);
                page_anim_seq.update(|n| *n = n.wrapping_add(1));
            } else if ch < 18 {
                let next_ch = ch + 1;
                state.ensure_gita_chapter_loaded(next_ch);
                state.set_gita_position(next_ch, 1);
                page_anim_seq.update(|n| *n = n.wrapping_add(1));
            }
        } else if delta < 0 {
            if v > 1 {
                state.set_gita_position(ch, v - 1);
                page_anim_seq.update(|n| *n = n.wrapping_add(1));
            } else if ch > 1 {
                let prev_ch = ch - 1;
                state.ensure_gita_chapter_loaded(prev_ch);
                let prev_len = state
                    .gita_chapters
                    .with_untracked(|list| {
                        list.as_ref()
                            .and_then(|chs| chs.iter().find(|m| m.ch == prev_ch).map(|m| m.verses_count))
                    })
                    .unwrap_or(1);
                state.set_gita_position(prev_ch, prev_len);
                page_anim_seq.update(|n| *n = n.wrapping_add(1));
            }
        }
    };

    view! {
        <div class="animate-glass-pop books-root">
            // Floating Apple Books Reader Toolbar
            <div class="books-toolbar liquid-glass-pill">
                <button
                    type="button"
                    class=move || if open_sheet.get() == Some(BooksSheet::Contents) { "pill-btn is-active-pill liquid-glass-pill slide-interactive" } else { "pill-btn liquid-glass-pill slide-interactive" }
                    on:click=move |_| toggle_sheet(BooksSheet::Contents)
                >
                    <AnimText text=move || ui(lang.get()).gita_contents_btn.to_string() />
                </button>

                <button
                    type="button"
                    class="books-pos-pill slide-interactive"
                    on:click=move |_| toggle_sheet(BooksSheet::Contents)
                >
                    {move || {
                        let ch = state.last_gita_chapter.get();
                        let v = state.last_gita_verse.get();
                        let total = state
                            .gita_cache
                            .with(|c| c.get(&ch).map(|d| d.verses.len()))
                            .or_else(|| {
                                state.gita_chapters.with(|list| {
                                    list.as_ref()
                                        .and_then(|chs| chs.iter().find(|m| m.ch == ch).map(|m| m.verses_count as usize))
                                })
                            })
                            .unwrap_or(0);
                        let ch_short = if lang.get() == Lang::Ta { "அத்" } else { "Ch" };
                        if total > 0 {
                            format!("{} {} · {}/{}", ch_short, ch, v, total)
                        } else {
                            format!("{} {} · {}", ch_short, ch, v)
                        }
                    }}
                </button>

                <div style="display:flex;gap:6px;align-items:center;">
                    <button
                        type="button"
                        class=move || {
                            let ch = state.last_gita_chapter.get();
                            let v = state.last_gita_verse.get();
                            let saved = state.gita_bookmarks.with(|b| b.contains(&GitaBookmark { ch, v }));
                            if saved {
                                "pill-btn icon-btn is-bookmarked liquid-glass-pill slide-interactive"
                            } else {
                                "pill-btn icon-btn liquid-glass-pill slide-interactive"
                            }
                        }
                        aria-label=move || ui(lang.get()).gita_bookmark_save
                        on:click=move |_| {
                            let ch = state.last_gita_chapter.get_untracked();
                            let v = state.last_gita_verse.get_untracked();
                            state.toggle_gita_bookmark(ch, v);
                        }
                    >
                        {move || {
                            let ch = state.last_gita_chapter.get();
                            let v = state.last_gita_verse.get();
                            let saved = state.gita_bookmarks.with(|b| b.contains(&GitaBookmark { ch, v }));
                            view! {
                                <svg width="20" height="20" viewBox="0 0 24 24" fill=if saved { "currentColor" } else { "none" } stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"></path>
                                </svg>
                            }
                        }}
                    </button>

                    <button
                        type="button"
                        class=move || if open_sheet.get() == Some(BooksSheet::Customize) { "pill-btn is-active-pill liquid-glass-pill slide-interactive" } else { "pill-btn liquid-glass-pill slide-interactive" }
                        style="font-weight:700;"
                        on:click=move |_| toggle_sheet(BooksSheet::Customize)
                    >
                        <AnimText text=move || ui(lang.get()).gita_customize_btn.to_string() />
                    </button>
                </div>
            </div>

            // Expandable Apple Books Sheets: Contents/Bookmarks OR Aa Customize
            {move || match open_sheet.get() {
                None => view! { <div></div> }.into_any(),
                Some(BooksSheet::Contents) => {
                    let slider_tx = move || match contents_tab.get() {
                        ContentsTab::Chapters => "translateX(0px)",
                        ContentsTab::Bookmarks => "translateX(calc(100% + 4px))",
                    };
                    view! {
                        <div class="books-sheet liquid-glass-pill animate-glass-pop">
                            <div class="drawer-head">
                                <div class="seg-track" style="flex:1;" role="tablist">
                                    <div class="seg-slider liquid-glass-pill" style:transform=slider_tx></div>
                                    <button
                                        type="button"
                                        class=move || if contents_tab.get() == ContentsTab::Chapters { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                                        on:click=move |_| contents_tab.set(ContentsTab::Chapters)
                                    >
                                        <AnimText text=move || ui(lang.get()).gita_chapters_tab.to_string() />
                                    </button>
                                    <button
                                        type="button"
                                        class=move || if contents_tab.get() == ContentsTab::Bookmarks { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" }
                                        on:click=move |_| contents_tab.set(ContentsTab::Bookmarks)
                                    >
                                        <AnimText text=move || format!("{} ({})", ui(lang.get()).gita_bookmarks_tab, state.gita_bookmarks.with(|b| b.len())) />
                                    </button>
                                </div>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| open_sheet.set(None)>
                                    {move || ui(lang.get()).close_btn}
                                </button>
                            </div>

                            {move || match contents_tab.get() {
                                ContentsTab::Chapters => {
                                    let list = state.gita_chapters.get().unwrap_or_default();
                                    let cur_ch = state.last_gita_chapter.get();
                                    let l = lang.get();
                                    view! {
                                        <div class="books-toc-list">
                                            {list.into_iter().map(|meta: GitaChapterMeta| {
                                                let ch = meta.ch;
                                                let is_cur = ch == cur_ch;
                                                let primary = if l == Lang::Ta { meta.name_ta.clone() } else { meta.name_en.clone() };
                                                let secondary = if l == Lang::Ta {
                                                    format!("{} · {}", meta.sub_ta, meta.name_en)
                                                } else {
                                                    meta.name_meaning.clone()
                                                };
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=if is_cur { "books-toc-item is-selected liquid-glass-pill slide-interactive" } else { "books-toc-item slide-interactive" }
                                                        on:click=move |_| jump_to(ch, 1)
                                                    >
                                                        <div style="min-width:0;">
                                                            <div style="font-weight:700;">{format!("{}. {}", ch, primary)}</div>
                                                            <div class="picker-sub">{secondary}</div>
                                                        </div>
                                                        <span class="cell-label">{format!("{} v", meta.verses_count)}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }
                                ContentsTab::Bookmarks => {
                                    let bms = state.gita_bookmarks.get();
                                    let t = ui(lang.get());
                                    if bms.is_empty() {
                                        view! { <div class="preview-note">{t.gita_no_bookmarks}</div> }.into_any()
                                    } else {
                                        view! {
                                            <div class="books-toc-list">
                                                {bms.into_iter().map(|bm| {
                                                    let ch = bm.ch;
                                                    let v = bm.v;
                                                    let snippet = state.gita_cache.with(|cache| {
                                                        cache.get(&ch).and_then(|d| d.verses.iter().find(|x| x.v == v)).map(|vs| {
                                                            let line = vs.iast.lines().next().unwrap_or("");
                                                            line.to_string()
                                                        })
                                                    });
                                                    view! {
                                                        <div style="display:flex;gap:8px;align-items:center;">
                                                            <button
                                                                type="button"
                                                                class="books-toc-item slide-interactive"
                                                                style="flex:1;"
                                                                on:click=move |_| jump_to(ch, v)
                                                            >
                                                                <div style="min-width:0;">
                                                                    <div style="font-weight:700;">{format!("{} {} · {} {}", t.gita_chapter_word, ch, t.gita_verse_word, v)}</div>
                                                                    {snippet.map(|s| view! { <div class="picker-sub" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">{s}</div> })}
                                                                </div>
                                                                <span>"›"</span>
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="pill-btn liquid-glass-pill slide-interactive"
                                                                on:click=move |_| state.toggle_gita_bookmark(ch, v)
                                                            >
                                                                {t.clear_choice}
                                                            </button>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }
                                }
                            }}
                        </div>
                    }.into_any()
                }
                Some(BooksSheet::Customize) => {
                    let prefs = move || state.gita_prefs.get();
                    let l = lang.get();
                    let t = ui(l);
                    let themes = [
                        ("auto", t.gita_theme_auto, "swatch-auto"),
                        ("mist", t.gita_theme_mist, "swatch-mist"),
                        ("paper", t.gita_theme_paper, "swatch-paper"),
                        ("sepia", t.gita_theme_sepia, "swatch-sepia"),
                        ("leaf", t.gita_theme_leaf, "swatch-leaf"),
                    ];
                    view! {
                        <div class="books-sheet liquid-glass-pill animate-glass-pop">
                            <div class="drawer-head">
                                <span class="drawer-title">{t.gita_customize_btn}</span>
                                <button type="button" class="pill-btn liquid-glass-pill slide-interactive" on:click=move |_| open_sheet.set(None)>
                                    {t.close_btn}
                                </button>
                            </div>

                            // Paper Theme Swatches
                            <div class="cell-label">{t.gita_theme_label}</div>
                            <div class="books-swatch-row">
                                {themes.into_iter().map(|(id, lbl, cls)| {
                                    let id_s = id.to_string();
                                    let id_cmp = id_s.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class=move || if prefs().theme == id_cmp { "books-swatch-btn is-selected slide-interactive" } else { "books-swatch-btn slide-interactive" }
                                            on:click=move |_| state.update_gita_prefs(|p| p.theme = id_s.clone())
                                        >
                                            <span class=format!("swatch-dot {}", cls)></span>
                                            <span style="font-size:12px;">{lbl}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>

                            // Font Size Stepper
                            <div class="cell-label">{t.gita_text_size_label}</div>
                            <div style="display:flex;align-items:center;gap:8px;">
                                <button
                                    type="button"
                                    class="pill-btn liquid-glass-pill slide-interactive"
                                    style="flex:1;font-weight:700;"
                                    on:click=move |_| state.update_gita_prefs(|p| p.font_size = p.font_size.saturating_sub(1).max(19))
                                >
                                    "− A"
                                </button>
                                <span style="min-width:64px;text-align:center;font-weight:700;">
                                    {move || format!("{} px", prefs().font_size)}
                                </span>
                                <button
                                    type="button"
                                    class="pill-btn liquid-glass-pill slide-interactive"
                                    style="flex:1;font-weight:700;"
                                    on:click=move |_| state.update_gita_prefs(|p| p.font_size = (p.font_size + 1).min(28))
                                >
                                    "+ A"
                                </button>
                            </div>

                            // Line Spacing (3-way sliding liquid-glass toggle)
                            <div class="cell-label">{t.gita_spacing_label}</div>
                            <div class="seg-track seg-track-3">
                                <div class="seg-slider seg-slider-3 liquid-glass-pill" style:transform=move || { let i = spacing_index(&prefs().line_height); format!("translateX(calc({}% + {}px))", i * 100, i * 4) }></div>
                                <button type="button" class=move || if prefs().line_height == "calm" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.line_height = "calm".to_string())>{t.gita_spacing_calm}</button>
                                <button type="button" class=move || if prefs().line_height == "relaxed" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.line_height = "relaxed".to_string())>{t.gita_spacing_relaxed}</button>
                                <button type="button" class=move || if prefs().line_height == "airy" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.line_height = "airy".to_string())>{t.gita_spacing_airy}</button>
                            </div>

                            // Transliteration (IAST / Simple)
                            <div class="cell-label">{if l == Lang::Ta { "ஒலிபெயர்ப்பு" } else { "Sanskrit Script" }}</div>
                            <div class="seg-track">
                                <div class="seg-slider liquid-glass-pill" style:transform=move || if prefs().simple_script { "translateX(calc(100% + 4px))" } else { "translateX(0px)" }></div>
                                <button type="button" class=move || if !prefs().simple_script { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.simple_script = false)>{t.gita_iast_label}</button>
                                <button type="button" class=move || if prefs().simple_script { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.simple_script = true)>{t.gita_simple_label}</button>
                            </div>

                            // Meaning Language (Both / Tamil / English)
                            <div class="cell-label">{t.gita_meaning_label}</div>
                            <div class="seg-track seg-track-3">
                                <div class="seg-slider seg-slider-3 liquid-glass-pill" style:transform=move || { let i = meaning_index(&prefs().meaning_mode); format!("translateX(calc({}% + {}px))", i * 100, i * 4) }></div>
                                <button type="button" class=move || if prefs().meaning_mode == "both" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.meaning_mode = "both".to_string())>{t.gita_meaning_both}</button>
                                <button type="button" class=move || if prefs().meaning_mode == "ta" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.meaning_mode = "ta".to_string())>{t.gita_meaning_ta}</button>
                                <button type="button" class=move || if prefs().meaning_mode == "en" { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.meaning_mode = "en".to_string())>{t.gita_meaning_en}</button>
                            </div>

                            // Reading Layout (Single Verse Page / Full Chapter Scroll)
                            <div class="cell-label">{t.gita_layout_label}</div>
                            <div class="seg-track">
                                <div class="seg-slider liquid-glass-pill" style:transform=move || if prefs().continuous_scroll { "translateX(calc(100% + 4px))" } else { "translateX(0px)" }></div>
                                <button type="button" class=move || if !prefs().continuous_scroll { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.continuous_scroll = false)>{t.gita_layout_page}</button>
                                <button type="button" class=move || if prefs().continuous_scroll { "seg-btn is-active slide-interactive" } else { "seg-btn slide-interactive" } on:click=move |_| state.update_gita_prefs(|p| p.continuous_scroll = true)>{t.gita_layout_scroll}</button>
                            </div>
                        </div>
                    }.into_any()
                }
            }}

            // Apple Books-Style Reading Canvas
            {move || {
                let ch = state.last_gita_chapter.get();
                let v = state.last_gita_verse.get();
                let prefs: GitaPrefs = state.gita_prefs.get();
                let l = lang.get();
                let t = ui(l);
                let paper_cls = paper_theme_class(&prefs.theme, state.dark_mode.get());
                let lh = line_height_val(&prefs.line_height);
                let meaning_px = (prefs.font_size.saturating_sub(3)).max(18);
                let canvas_style = format!("--gita-verse-size: {}px; --gita-meaning-size: {}px; --gita-lh: {};", prefs.font_size, meaning_px, lh);

                let meta_opt = state.gita_chapters.with(|list| {
                    list.as_ref().and_then(|chs| chs.iter().find(|m| m.ch == ch).cloned())
                });
                let ch_data_opt = state.gita_cache.with(|cache| cache.get(&ch).cloned());

                view! {
                    <section class=format!("books-canvas {}", paper_cls) style=canvas_style>
                        // Chapter Heading
                        {meta_opt.clone().map(|meta| {
                            let ch_title = if l == Lang::Ta { meta.name_ta.clone() } else { meta.name_en.clone() };
                            let ch_sub = if l == Lang::Ta { meta.sub_ta.clone() } else { meta.name_meaning.clone() };
                            let summary = meta.summary_en.clone();
                            view! {
                                <div class="books-chapter-head">
                                    <div class="books-ch-kicker">{format!("{} {}", t.gita_chapter_word, ch)}</div>
                                    <h2 class="books-ch-title">{ch_title}</h2>
                                    <div class="books-ch-sub">{ch_sub}</div>
                                    <button
                                        type="button"
                                        class="pill-btn liquid-glass-pill slide-interactive"
                                        style="margin-top:8px;min-height:48px;font-size:14px;"
                                        on:click=move |_| show_summary.update(|s| *s = !*s)
                                    >
                                        {move || if show_summary.get() { format!("{} ▴", t.gita_summary_label) } else { format!("{} ▾", t.gita_summary_label) }}
                                    </button>
                                    <Show when=move || show_summary.get()>
                                        <p class="books-summary animate-glass-pop">{summary.clone()}</p>
                                    </Show>
                                </div>
                            }
                        })}

                        {match ch_data_opt {
                            None => view! {
                                <div class="preview-note" style="padding:24px 0;text-align:center;">{t.gita_loading}</div>
                            }.into_any(),
                            Some(ch_data) => {
                                let total = ch_data.verses.len();
                                if !prefs.continuous_scroll {
                                    // Apple Books Single Verse Page View
                                    let verse = ch_data
                                        .verses
                                        .iter()
                                        .find(|x| x.v == v)
                                        .or_else(|| ch_data.verses.first())
                                        .cloned();

                                    match verse {
                                        None => view! { <div></div> }.into_any(),
                                        Some(vs) => {
                                            let cur_v = vs.v;
                                            let sanskrit = if prefs.simple_script { vs.simple.clone() } else { vs.iast.clone() };
                                            let show_ta = prefs.meaning_mode == "both" || prefs.meaning_mode == "ta";
                                            let show_en = prefs.meaning_mode == "both" || prefs.meaning_mode == "en";
                                            let spirit_txt = vs.spirit.clone();
                                            let has_spirit = has_meaningful_spirit(&spirit_txt);
                                            let wq_url = wisdom_quotes_verse_url(ch, cur_v);

                                            view! {
                                                <div class=move || format!("books-page {}", bubble_anim_class(page_anim_seq.get()))>
                                                    <div class="books-verse-meta">
                                                        <span class="books-verse-badge">{format!("{}.{}", ch, cur_v)}</span>
                                                        <button
                                                            type="button"
                                                            class="books-script-chip slide-interactive"
                                                            on:click=move |_| state.update_gita_prefs(|p| p.simple_script = !p.simple_script)
                                                        >
                                                            {if prefs.simple_script { t.gita_simple_label } else { t.gita_iast_label }}
                                                        </button>
                                                    </div>

                                                    <div class="verse-text books-verse">{sanskrit}</div>

                                                    <div class="books-rule"></div>

                                                    <Show when=move || show_ta>
                                                        <div class="books-meaning-block">
                                                            <div class="books-meaning-label">{if l == Lang::Ta { "தமிழ் பொருள் (பாரதியார்)" } else { "Tamil (Subramania Bharatiyar)" }}</div>
                                                            <p class="books-meaning-text">{vs.ta.clone()}</p>
                                                        </div>
                                                    </Show>

                                                    <Show when=move || show_en>
                                                        <div class="books-meaning-block">
                                                            <div class="books-meaning-label">{if l == Lang::Ta { "ஆங்கிலப் பொருள் (புரோஹித் சுவாமி)" } else { "English (Shri Purohit Swami)" }}</div>
                                                            <p class="books-meaning-text">{vs.en.clone()}</p>
                                                        </div>
                                                    </Show>

                                                    <Show when=move || show_en && has_spirit>
                                                        <div class="books-meaning-block">
                                                            <div class="books-meaning-label">{t.spiritual_meaning_label}</div>
                                                            <p class="books-meaning-text">{spirit_txt.clone()}</p>
                                                        </div>
                                                    </Show>

                                                    <div class="books-ext-row">
                                                        <a
                                                            class="pill-btn liquid-glass-pill slide-interactive"
                                                            style="display:inline-flex;align-items:center;justify-content:center;text-decoration:none;width:100%;"
                                                            href=wq_url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                        >
                                                            {t.gita_open_wisdomquotes}
                                                        </a>
                                                    </div>

                                                    // Apple Books Bottom Page Scrubber & Prev/Next
                                                    <div class="books-pager">
                                                        <button
                                                            type="button"
                                                            class="pill-btn liquid-glass-pill slide-interactive"
                                                            on:click=move |_| step_verse(-1)
                                                        >
                                                            {t.gita_prev_verse}
                                                        </button>
                                                        <div class="books-scrubber-wrap">
                                                            <input
                                                                type="range"
                                                                min="1"
                                                                max=total.to_string()
                                                                prop:value=cur_v.to_string()
                                                                class="books-scrubber"
                                                                aria-label="Verse scrubber"
                                                                on:input=move |ev| {
                                                                    if let Ok(nv) = event_target_value(&ev).parse::<u8>() {
                                                                        state.set_gita_position(ch, nv);
                                                                    }
                                                                }
                                                            />
                                                            <div class="books-page-count">{format!("{} {} / {}", t.gita_verse_word, cur_v, total)}</div>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="pill-btn liquid-glass-pill slide-interactive"
                                                            on:click=move |_| step_verse(1)
                                                        >
                                                            {t.gita_next_verse}
                                                        </button>
                                                    </div>
                                                </div>
                                            }.into_any()
                                        }
                                    }
                                } else {
                                    // Full Chapter Continuous Scroll Mode
                                    let show_ta = prefs.meaning_mode == "both" || prefs.meaning_mode == "ta";
                                    let show_en = prefs.meaning_mode == "both" || prefs.meaning_mode == "en";
                                    view! {
                                        <div class="books-scroll-list">
                                            {ch_data.verses.into_iter().map(|vs: GitaVerse| {
                                                let vv = vs.v;
                                                let is_cur = vv == v;
                                                let sanskrit = if prefs.simple_script { vs.simple } else { vs.iast };
                                                let ta_txt = vs.ta;
                                                let en_txt = vs.en;
                                                let wq_url = wisdom_quotes_verse_url(ch, vv);
                                                view! {
                                                    <article
                                                        class=if is_cur { "books-scroll-verse is-current" } else { "books-scroll-verse" }
                                                        on:click=move |_| state.set_gita_position(ch, vv)
                                                    >
                                                        <div class="books-verse-meta">
                                                            <span class="books-verse-badge">{format!("{}.{}", ch, vv)}</span>
                                                            <div style="display:flex;gap:6px;align-items:center;">
                                                                <a
                                                                    class="books-script-chip slide-interactive"
                                                                    style="text-decoration:none;"
                                                                    href=wq_url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                >
                                                                    "WisdomQuotes ↗"
                                                                </a>
                                                                <button
                                                                    type="button"
                                                                    class="books-script-chip slide-interactive"
                                                                    on:click=move |ev| {
                                                                        ev.stop_propagation();
                                                                        state.toggle_gita_bookmark(ch, vv);
                                                                    }
                                                                >
                                                                    {move || if state.gita_bookmarks.with(|b| b.contains(&GitaBookmark { ch, v: vv })) { "★" } else { "☆" }}
                                                                </button>
                                                            </div>
                                                        </div>
                                                        <div class="verse-text books-verse">{sanskrit}</div>
                                                        <Show when=move || show_ta>
                                                            <p class="books-meaning-text" style="margin-top:8px;">{ta_txt.clone()}</p>
                                                        </Show>
                                                        <Show when=move || show_en>
                                                            <p class="books-meaning-text" style="margin-top:6px;opacity:0.9;">{en_txt.clone()}</p>
                                                        </Show>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }
                            }
                        }}
                    </section>
                }.into_any()
            }}
        </div>
    }
}
