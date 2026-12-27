use crate::i18n::ui;
use crate::state::AppState;
use crate::storage::{search_cities, CityInfo, OFFLINE_CITIES};
use leptos::prelude::*;

/// Offline city autocomplete search input + quick suggestions + clickable autofill list.
#[component]
pub fn CityPicker(on_pick: Callback<CityInfo>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let lang = state.lang;
    let query = RwSignal::new(String::new());

    let matches = Memo::new(move |_| search_cities(&query.get(), 10));

    let quick_picks: Vec<CityInfo> = ["Richmond", "Glen Allen", "Chennai", "Frankfurt", "Austin", "San Jose"]
        .into_iter()
        .filter_map(|target| OFFLINE_CITIES.iter().find(|c| c.name == target).cloned())
        .collect();

    view! {
        <div class="city-search-wrap">
            <input
                type="text"
                class="city-input"
                prop:value=move || query.get()
                placeholder=move || ui(lang.get()).city_search_placeholder
                on:input=move |ev| {
                    query.set(event_target_value(&ev));
                }
            />
            {move || {
                let q = query.get();
                let list = matches.get();
                let t = ui(lang.get());
                if q.trim().is_empty() {
                    let qp = quick_picks.clone();
                    view! {
                        <div class="city-results" role="listbox">
                            {qp.into_iter().map(|city| {
                                let city_clone = city.clone();
                                let label = city.full_label();
                                let tz = city.tz.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="city-item liquid-glass-pill slide-interactive"
                                        on:click=move |_| {
                                            query.set(String::new());
                                            on_pick.run(city_clone.clone());
                                        }
                                    >
                                        <span class="city-item-name">{label}</span>
                                        <span class="picker-sub">{tz}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                } else if list.is_empty() {
                    view! {
                        <div class="preview-note">{t.city_no_match}</div>
                    }.into_any()
                } else {
                    view! {
                        <div class="city-results" role="listbox">
                            <For
                                each=move || matches.get()
                                key=|c| format!("{}-{}-{}", c.name, c.region, c.country)
                                children=move |city: CityInfo| {
                                    let city_clone = city.clone();
                                    let label = city.full_label();
                                    let tz = city.tz.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="city-item liquid-glass-pill slide-interactive"
                                            on:click=move |_| {
                                                query.set(String::new());
                                                on_pick.run(city_clone.clone());
                                            }
                                        >
                                            <span class="city-item-name">{label}</span>
                                            <span class="picker-sub">{tz}</span>
                                        </button>
                                    }
                                }
                            />
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
