mod components;
mod gita;
mod i18n;
mod panchang;
mod prayers;
mod state;
mod storage;

use components::home::HomeView;
use components::onboarding::{OnboardingFlow, ReloadSplashOverlay};
use components::profile_bar::ProfileHeader;
use components::tabs::{BottomNav, CalendarShell, DevotionalShell, GitaShell, JathagamShell};
use leptos::prelude::*;
use state::{AppState, Tab};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[component]
fn App() -> impl IntoView {
    let app_state = AppState::init();
    provide_context(app_state);

    let onboarded = app_state.onboarded;
    let launch_splash = app_state.launch_splash;
    let active_tab = app_state.active_tab;
    let is_scrolled = RwSignal::new(false);

    Effect::new(move |_| {
        let _ = onboarded.get();
        let _ = launch_splash.get();
        let _ = active_tab.get();
        is_scrolled.set(false);
    });

    Effect::new(move |_| {
        if let Some(win) = web_sys::window() {
            let win_check = win.clone();
            let cb = Closure::wrap(Box::new(move || {
                let y = win_check.scroll_y().unwrap_or(0.0);
                let next = y > 96.0;
                if is_scrolled.get_untracked() != next {
                    is_scrolled.set(next);
                }
            }) as Box<dyn FnMut()>);
            let _ = win.add_event_listener_with_callback("scroll", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    view! {
        <div class="app-root">
            <Show
                when=move || onboarded.get() && !launch_splash.get()
                fallback=move || {
                    if !onboarded.get() {
                        view! { <OnboardingFlow /> }.into_any()
                    } else {
                        view! { <ReloadSplashOverlay /> }.into_any()
                    }
                }
            >
                <div class=move || if is_scrolled.get() { "ios-safe-top is-visible" } else { "ios-safe-top" } aria-hidden="true"></div>
                <div class="app-shell">
                    <ProfileHeader />
                    <main class="app-main">
                        {move || match active_tab.get() {
                            Tab::Home => view! { <HomeView /> }.into_any(),
                            Tab::Calendar => view! { <CalendarShell /> }.into_any(),
                            Tab::Gita => view! { <GitaShell /> }.into_any(),
                            Tab::Devotional => view! { <DevotionalShell /> }.into_any(),
                            Tab::Jathagam => view! { <JathagamShell /> }.into_any(),
                        }}
                    </main>
                    <BottomNav />
                </div>
            </Show>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
