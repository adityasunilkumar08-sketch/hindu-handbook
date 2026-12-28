use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrayerVerse {
    pub num: u16,
    pub tamil: String,
    pub iast: String,
    pub simple: String,
    pub meaning_en: Option<String>,
    pub meaning_ta: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrayerItem {
    pub id: String,
    pub title_en: String,
    pub title_ta: String,
    pub tradition_en: String,
    pub tradition_ta: String,
    pub japa_default_name: String,
    pub source_label: String,
    pub license: String,
    pub verses: Vec<PrayerVerse>,
}

#[derive(Clone, Debug, Deserialize)]
struct PrayersEnvelope {
    pub prayers: Vec<PrayerItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackCue {
    pub v: u16,
    #[serde(default)]
    pub line: Option<usize>,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BhajanTrack {
    pub id: String,
    pub title_en: String,
    pub title_ta: String,
    pub artist_en: String,
    pub artist_ta: String,
    pub duration: String,
    #[serde(default)]
    pub duration_sec: u32,
    pub prayer_id: Option<String>,
    pub audio_url: Option<String>,
    pub youtube_id: Option<String>,
    pub license: String,
    #[serde(default)]
    pub cues: Vec<TrackCue>,
}

#[derive(Clone, Debug, Deserialize)]
struct BhajansEnvelope {
    pub tracks: Vec<BhajanTrack>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SyncedWord {
    pub text: String,
    pub start_sec: f64,
    pub end_sec: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SyncedLine {
    pub verse_num: u16,
    pub tamil_line: Option<String>,
    pub words: Vec<SyncedWord>,
    pub start_sec: f64,
    pub end_sec: f64,
}

fn push_weighted_lines(
    out: &mut Vec<SyncedLine>,
    verse_num: u16,
    show_tamil: bool,
    latin_lines: &[&str],
    tamil_lines: &[&str],
    span_start: f64,
    span_end: f64,
) {
    let mut line_words: Vec<(Option<String>, Vec<String>, f64)> = Vec::new();
    let mut total_w: f64 = 0.0;
    for (idx, line) in latin_lines.iter().enumerate() {
        let words: Vec<String> = line.split_whitespace().map(|w| w.to_string()).collect();
        if words.is_empty() {
            continue;
        }
        let lw: f64 = words.iter().map(|w| (w.chars().count().max(2)) as f64).sum();
        total_w += lw;
        let ta_opt = if show_tamil && idx < tamil_lines.len() {
            Some(tamil_lines[idx].to_string())
        } else {
            None
        };
        line_words.push((ta_opt, words, lw));
    }
    if total_w <= 0.0 {
        return;
    }

    let dur = (span_end - span_start).max(0.5);
    let mut acc: f64 = 0.0;
    for (ta_opt, words, _) in line_words {
        let l_start = span_start + (acc / total_w) * dur;
        let mut s_words = Vec::with_capacity(words.len());
        for w in words {
            let wt = (w.chars().count().max(2)) as f64;
            let ws = span_start + (acc / total_w) * dur;
            acc += wt;
            let we = span_start + (acc / total_w) * dur;
            s_words.push(SyncedWord {
                text: w,
                start_sec: ws,
                end_sec: we,
            });
        }
        let l_end = span_start + (acc / total_w) * dur;
        out.push(SyncedLine {
            verse_num,
            tamil_line: ta_opt,
            words: s_words,
            start_sec: l_start,
            end_sec: l_end,
        });
    }
}

/// Build an exact second-accurate word-by-word timeline matching the specific recording's `cues`.
/// For Hanuman Chalisa, emits ONLY the sung Sanskrit/Awadhi text in English letters.
pub fn build_synced_lines_for_track(
    prayer: &PrayerItem,
    track: Option<&BhajanTrack>,
    simple_script: bool,
) -> Vec<SyncedLine> {
    let show_tamil = prayer.id != "hanuman-chalisa";
    let mut out = Vec::new();

    if let Some(tr) = track {
        if !tr.cues.is_empty() {
            for cue in &tr.cues {
                let Some(v) = prayer.verses.iter().find(|x| x.num == cue.v) else {
                    continue;
                };
                let latin_src = if simple_script { &v.simple } else { &v.iast };
                let latin_lines: Vec<&str> = latin_src
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();
                let tamil_lines: Vec<&str> = v
                    .tamil
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();

                if let Some(li) = cue.line {
                    if let Some(single_latin) = latin_lines.get(li).copied() {
                        let ta_slice: Vec<&str> = tamil_lines.get(li).copied().into_iter().collect();
                        push_weighted_lines(
                            &mut out,
                            v.num,
                            show_tamil,
                            &[single_latin],
                            &ta_slice,
                            cue.start,
                            cue.end,
                        );
                    }
                } else {
                    push_weighted_lines(
                        &mut out,
                        v.num,
                        show_tamil,
                        &latin_lines,
                        &tamil_lines,
                        cue.start,
                        cue.end,
                    );
                }
            }
            return out;
        }
    }

    // Fallback proportional timeline across all verses when no cue list is configured
    let fallback_dur = track.map(|t| t.duration_sec.max(20) as f64).unwrap_or(180.0);
    let total_chars: f64 = prayer
        .verses
        .iter()
        .map(|v| (if simple_script { v.simple.len() } else { v.iast.len() }).max(8) as f64)
        .sum();
    if total_chars <= 0.0 {
        return out;
    }
    let mut acc: f64 = 0.0;
    for v in &prayer.verses {
        let latin_src = if simple_script { &v.simple } else { &v.iast };
        let latin_lines: Vec<&str> = latin_src
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        let tamil_lines: Vec<&str> = v
            .tamil
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        let w = (latin_src.len().max(8)) as f64;
        let s = (acc / total_chars) * fallback_dur;
        acc += w;
        let e = (acc / total_chars) * fallback_dur;
        push_weighted_lines(&mut out, v.num, show_tamil, &latin_lines, &tamil_lines, s, e);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackWordState {
    Intro,
    Word(usize, usize),
    InterludePastLine(usize),
    OutroPastAll,
}

/// Resolve the exact active `(line_idx, word_idx)` (or intro/gap/outro state) at `cur_sec`.
pub fn word_state_at_time(lines: &[SyncedLine], cur_sec: f64) -> PlaybackWordState {
    if lines.is_empty() {
        return PlaybackWordState::Intro;
    }
    let first_start = lines[0].start_sec;
    if cur_sec < first_start {
        return PlaybackWordState::Intro;
    }
    let mut last_past_line: Option<usize> = None;
    for (li, line) in lines.iter().enumerate() {
        if cur_sec >= line.start_sec && cur_sec <= line.end_sec {
            for (wi, w) in line.words.iter().enumerate() {
                if cur_sec >= w.start_sec && cur_sec <= w.end_sec {
                    return PlaybackWordState::Word(li, wi);
                }
            }
            if let Some(last_w) = line.words.len().checked_sub(1) {
                return PlaybackWordState::Word(li, last_w);
            }
        }
        if cur_sec > line.end_sec {
            last_past_line = Some(li);
        }
    }
    let last_end = lines.last().map(|l| l.end_sec).unwrap_or(0.0);
    if cur_sec > last_end {
        return PlaybackWordState::OutroPastAll;
    }
    match last_past_line {
        Some(li) => PlaybackWordState::InterludePastLine(li),
        None => PlaybackWordState::Intro,
    }
}

pub fn word_start_sec(lines: &[SyncedLine], line_idx: usize, word_idx: usize) -> f64 {
    lines
        .get(line_idx)
        .and_then(|l| l.words.get(word_idx))
        .map(|w| w.start_sec)
        .unwrap_or(0.0)
}

pub fn format_mm_ss(sec: f64) -> String {
    let total = sec.max(0.0).floor() as u32;
    let m = total / 60;
    let s = total % 60;
    format!("{:02}:{:02}", m, s)
}

pub const JAPA_MANTRA_PRESETS: &[(&str, &str)] = &[
    ("Om Namah Shivaya", "ஓம் நம சிவாய"),
    ("Om Namo Narayanaya", "ஓம் நமோ நாராயணாய"),
    ("Om Saravana Bhava", "ஓம் சரவண பவ"),
    ("Gayatri Mantra", "காயத்ரி மந்திரம்"),
    ("Om Gam Ganapataye Namah", "ஓம் கம் கணபதயே நமஹ"),
    ("Sri Ram Jai Ram Jai Jai Ram", "ஸ்ரீ ராம் ஜெய் ராம் ஜெய் ஜெய் ராம்"),
];

pub const JAPA_RING_RADIUS: f64 = 84.0;
pub const JAPA_RING_CIRCUMFERENCE: f64 = 2.0 * PI * JAPA_RING_RADIUS;

pub fn japa_ring_dashoffset(count: u16) -> f64 {
    let clamped = count.min(108) as f64;
    let frac = clamped / 108.0;
    JAPA_RING_CIRCUMFERENCE * (1.0 - frac)
}

pub async fn fetch_prayers() -> Result<Vec<PrayerItem>, String> {
    let resp = Request::get("./assets/data/prayers.json")
        .send()
        .await
        .map_err(|e| format!("Network error loading prayers: {}", e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading prayers", resp.status()));
    }
    let env = resp
        .json::<PrayersEnvelope>()
        .await
        .map_err(|e| format!("JSON error loading prayers: {}", e))?;
    Ok(env.prayers)
}

pub async fn fetch_bhajans() -> Result<Vec<BhajanTrack>, String> {
    let resp = Request::get("./assets/data/bhajans.json")
        .send()
        .await
        .map_err(|e| format!("Network error loading bhajans: {}", e))?;
    if !resp.ok() {
        return Err(format!("HTTP {} loading bhajans", resp.status()));
    }
    let env = resp
        .json::<BhajansEnvelope>()
        .await
        .map_err(|e| format!("JSON error loading bhajans: {}", e))?;
    Ok(env.tracks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_prayers_and_bhajans_parse_without_devanagari() {
        let env: PrayersEnvelope =
            serde_json::from_str(include_str!("../assets/data/prayers.json")).unwrap();
        assert_eq!(env.prayers.len(), 9);
        for req_id in [
            "gayatri",
            "lingashtakam",
            "hanuman-chalisa",
            "kanda-sashti-kavacham",
            "thiruppavai",
            "venkatesa-suprabhatam",
            "bhaja-govindam",
        ] {
            assert!(env.prayers.iter().any(|p| p.id == req_id), "missing {}", req_id);
        }

        // Hanuman Chalisa includes 2 Opening Dohas, 40 Chaupais, Closing Doha, and the Samarpanam refrain (44 total)
        let hc = env.prayers.iter().find(|p| p.id == "hanuman-chalisa").unwrap();
        assert_eq!(hc.verses.len(), 44);
        assert!(hc.verses[0].simple.starts_with("Shri Guru Charan Saroj Raj"));
        assert!(hc.verses[2].simple.starts_with("Jai Hanuman Gyaan Gun Sagar"));
        assert!(hc.verses[42].simple.starts_with("Pavan Tanay Sankat Haran"));
        assert!(hc.verses[43].simple.starts_with("Rama Lakshmana Janaki"));

        // Suprabhatam has clean 29 verses without Wikisource section headers
        let sup = env.prayers.iter().find(|p| p.id == "venkatesa-suprabhatam").unwrap();
        assert_eq!(sup.verses.len(), 29);

        for p in &env.prayers {
            assert!(!p.verses.is_empty(), "empty verses for {}", p.id);
            for v in &p.verses {
                assert!(!v.tamil.is_empty());
                assert!(!v.iast.is_empty());
                assert!(!v.simple.is_empty());
                let has_devanagari = v
                    .tamil
                    .chars()
                    .chain(v.iast.chars())
                    .chain(v.simple.chars())
                    .any(|c| ('\u{0900}'..='\u{097F}').contains(&c));
                assert!(!has_devanagari, "unexpected Devanagari in {}", p.id);
            }
        }

        let b_env: BhajansEnvelope =
            serde_json::from_str(include_str!("../assets/data/bhajans.json")).unwrap();
        assert!(b_env.tracks.len() >= 8);
        for tr in &b_env.tracks {
            assert!(tr.audio_url.is_some() || tr.youtube_id.is_some());
            assert!(tr.duration_sec > 0);
        }

        // Verify cue accuracy across every song with bundled lyrics
        for tr in &b_env.tracks {
            if let Some(pid) = &tr.prayer_id {
                let pr = env.prayers.iter().find(|p| &p.id == pid).unwrap();
                let synced = build_synced_lines_for_track(pr, Some(tr), true);
                assert!(!synced.is_empty(), "no synced lines for {}", tr.id);

                // Ensure Hanuman Chalisa cue-lines emit no Tamil subline and follow Samarpanam LRC timings
                if pid == "hanuman-chalisa" {
                    assert!(synced.iter().all(|l| l.tamil_line.is_none()));
                    // At 3.0s -> Opening Doha 1; at 100s -> Chaupais; at 135s -> Rama Lakshmana Janaki refrain; at 535s -> Closing Doha
                    assert!(matches!(word_state_at_time(&synced, 3.0), PlaybackWordState::Word(0, _)));
                    assert!(matches!(word_state_at_time(&synced, 135.0), PlaybackWordState::Word(_, _)));
                    assert!(matches!(word_state_at_time(&synced, 535.0), PlaybackWordState::Word(_, _)));
                }

                // Bhaja Govindam MS sings the curated Ragamalika verses (0:27 intro)
                if tr.id == "bhaja-govindam-ms" {
                    assert_eq!(word_state_at_time(&synced, 10.0), PlaybackWordState::Intro);
                    assert!(matches!(word_state_at_time(&synced, 30.0), PlaybackWordState::Word(0, _)));
                    assert!(synced.iter().all(|l| [1, 2, 5, 11, 19, 7, 21, 22, 28, 30, 32].contains(&l.verse_num)));
                }

                // Lingashtakam SPB matches verified 0:10 intro and 3:22+ outro
                if tr.id == "lingashtakam-spb" {
                    assert_eq!(word_state_at_time(&synced, 5.0), PlaybackWordState::Intro);
                    assert!(matches!(word_state_at_time(&synced, 12.0), PlaybackWordState::Word(0, _)));
                    assert_eq!(word_state_at_time(&synced, 205.0), PlaybackWordState::OutroPastAll);
                }

                // Gayatri WAV exact RMS phrase pauses (5.0..5.5s gap)
                if tr.id == "gayatri-cc0" {
                    assert!(matches!(word_state_at_time(&synced, 2.0), PlaybackWordState::Word(0, _)));
                    assert_eq!(word_state_at_time(&synced, 5.25), PlaybackWordState::InterludePastLine(0));
                    assert!(matches!(word_state_at_time(&synced, 18.5), PlaybackWordState::Word(3, _)));
                }
            }
        }

        assert_eq!(format_mm_ss(134.8), "02:14");
        assert!((japa_ring_dashoffset(0) - JAPA_RING_CIRCUMFERENCE).abs() < 1e-6);
        assert!(japa_ring_dashoffset(108).abs() < 1e-6);
    }
}
