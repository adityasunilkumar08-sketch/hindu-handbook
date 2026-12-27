pub mod calendar;
pub mod city_picker;
pub mod gita;
pub mod home;
pub mod jathagam;
pub mod lagnam_calc;
pub mod onboarding;
pub mod prayers;
pub mod profile_bar;
pub mod tabs;

use crate::state::AppState;
use leptos::prelude::*;

pub fn anim_lang_class(seq: u32) -> &'static str {
    if seq == 0 {
        ""
    } else if seq % 2 == 1 {
        "lang-swap-a"
    } else {
        "lang-swap-b"
    }
}

pub fn bubble_anim_class(seq: u32) -> &'static str {
    if seq == 0 {
        "animate-glass-pop"
    } else if seq % 2 == 1 {
        "glass-bubble-a"
    } else {
        "glass-bubble-b"
    }
}

/// Helper span that replays the button-style spring slide transition on language or field changes.
#[component]
pub fn AnimText<F>(
    text: F,
    #[prop(optional)] trigger: Option<RwSignal<u32>>,
) -> impl IntoView
where
    F: Fn() -> String + Send + Sync + 'static,
{
    let state = expect_context::<AppState>();
    let seq = state.lang_anim_seq;

    view! {
        <span
            class=move || {
                let extra = trigger.map(|s| s.get()).unwrap_or(0);
                anim_lang_class(seq.get().wrapping_add(extra))
            }
            style="display: inline-block;"
        >
            {text}
        </span>
    }
}
