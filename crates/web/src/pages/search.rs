//! Search page with live query synchronization from topbar search.
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::components::icons::SearchIcon;

#[component]
pub fn SearchPage() -> impl IntoView {
    let query_map = use_query_map();
    let keyword = RwSignal::new(String::new());

    Effect::new(move || {
        let q = query_map.get().get("q").unwrap_or_default();
        keyword.set(q);
    });

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
    };

    view! {
        <section aria-labelledby="search-title">
            <div class="page-header">
                <div>
                    <h1 id="search-title" class="page-title">"Pencarian Katalog"</h1>
                    <p class="page-subtitle">
                        "Temukan lagu, album, artis, dan playlist berdasarkan judul atau atribusi lisensi."
                    </p>
                </div>
            </div>

            <form class="form-stack" role="search" on:submit=on_submit>
                <div class="field-group">
                    <label class="field-label" for="catalog-search-input">"Kata kunci"</label>
                    <div class="search-input-wrap">
                        <SearchIcon class="search-input-icon" />
                        <input
                            id="catalog-search-input"
                            class="text-input text-input--with-icon"
                            type="search"
                            placeholder="Ketik judul lagu, nama artis, atau CC BY…"
                            prop:value=move || keyword.get()
                            on:input=move |ev| keyword.set(event_target_value(&ev))
                        />
                    </div>
                    <p class="field-hint">"Pencarian langsung ke seluruh katalog sedang disiapkan."</p>
                </div>
                {move || (!keyword.get().is_empty()).then(|| view! {
                    <div class="state-panel__actions">
                        <button
                            type="button"
                            class="btn btn--secondary"
                            on:click=move |_| keyword.set(String::new())
                        >
                            "Bersihkan kata kunci"
                        </button>
                    </div>
                })}
            </form>

            <div class="section-block">
                <div class="state-panel">
                    <h2 class="state-panel__title">
                        {move || {
                            let q = keyword.get();
                            if q.trim().is_empty() {
                                "Masukkan kata kunci untuk mencari".to_string()
                            } else {
                                format!("Pencarian untuk \"{}\" belum terhubung", q.trim())
                            }
                        }}
                    </h2>
                    <p class="state-panel__desc">
                        "Daftar hasil lagu, album, artis, dan playlist berdasarkan kata kunci akan ditampilkan di sini segera setelah mesin pencarian katalog dibuka."
                    </p>
                </div>
            </div>
        </section>
    }
}
