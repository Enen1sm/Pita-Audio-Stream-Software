//! Search page backed by `GET /api/search?q=...` across tracks, albums, artists, and playlists.
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use pita_shared::model::{ProviderId, SearchResponse};
use pita_shared::validation::encode_query_component;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::icons::{SearchIcon, TapeSpoolIcon};
use crate::components::track_list::TrackList;

const SOURCE_FILTERS: [(&str, &str); 6] = [
    ("all", "Semua"),
    ("local", "Lokal"),
    ("audius", "Audius"),
    ("jamendo", "Jamendo"),
    ("internet_archive", "Archive"),
    ("youtube", "YouTube"),
];

async fn fetch_search(
    query: String,
    source_filter: String,
    include_youtube: bool,
) -> Result<SearchResponse, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(SearchResponse {
            query: String::new(),
            tracks: Vec::new(),
            albums: Vec::new(),
            artists: Vec::new(),
            playlists: Vec::new(),
            provider_statuses: Vec::new(),
        });
    }
    let encoded = encode_query_component(trimmed);
    let url = format!(
        "/api/search?q={encoded}&sources={source_filter}&include_youtube={include_youtube}"
    );
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|_| "Gagal menghubungi layanan pencarian katalog.".to_string())?;
    if !resp.ok() {
        return Err("Layanan pencarian sedang tidak tersedia.".to_string());
    }
    resp.json::<SearchResponse>()
        .await
        .map_err(|_| "Hasil pencarian tidak dapat dibaca.".to_string())
}

#[component]
pub fn SearchPage() -> impl IntoView {
    let query_map = use_query_map();
    let navigate = use_navigate();
    let keyword = RwSignal::new(String::new());
    let active_query = RwSignal::new(String::new());
    let selected_source = RwSignal::new("all".to_string());
    let include_youtube = RwSignal::new(false);
    let debounce_seq = RwSignal::new(0_u64);

    Effect::new(move || {
        let q = query_map.get().get("q").unwrap_or_default();
        keyword.set(q.clone());
        active_query.set(q);
    });

    let search_res = LocalResource::new(move || {
        let q = active_query.get();
        let src = selected_source.get();
        let inc_yt = include_youtube.get();
        fetch_search(q, src, inc_yt)
    });

    let nav_for_clear = navigate.clone();
    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let raw = keyword.get_untracked();
        let trimmed = raw.trim().to_string();
        debounce_seq.update(|n| *n += 1);
        include_youtube.set(true);
        active_query.set(trimmed.clone());
        if trimmed.is_empty() {
            navigate("/cari", Default::default());
        } else {
            let encoded = encode_query_component(&trimmed);
            navigate(&format!("/cari?q={encoded}"), Default::default());
        }
    };

    let clear_search = Callback::new(move |_| {
        keyword.set(String::new());
        active_query.set(String::new());
        include_youtube.set(false);
        nav_for_clear("/cari", Default::default());
    });

    view! {
        <section aria-labelledby="search-title">
            <div class="page-header">
                <div>
                    <h1 id="search-title" class="page-title">"Pencarian Katalog"</h1>
                    <p class="page-subtitle">
                        "Temukan lagu, album, artis, dan playlist berdasarkan judul atau lisensi."
                    </p>
                </div>
            </div>

            <form class="form-stack" role="search" on:submit=on_submit>
                <div class="field-group">
                    <label class="field-label" for="catalog-search-input">"Kata kunci"</label>
                    <div class="inline-action-row">
                        <div class="search-input-wrap search-input-wrap--grow">
                            <SearchIcon class="search-input-icon" />
                            <input
                                id="catalog-search-input"
                                class="text-input text-input--with-icon"
                                type="search"
                                placeholder="Ketik judul lagu, nama artis, album, atau CC0…"
                                prop:value=move || keyword.get()
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    keyword.set(val.clone());
                                    include_youtube.set(false);
                                    if val.trim().is_empty() {
                                        debounce_seq.update(|n| *n += 1);
                                        active_query.set(String::new());
                                        return;
                                    }
                                    let next_seq = debounce_seq.get_untracked().wrapping_add(1);
                                    debounce_seq.set(next_seq);
                                    if let Some(window) = web_sys::window() {
                                        let val_delayed = val;
                                        let cb = Closure::once_into_js(move || {
                                            if debounce_seq.get_untracked() == next_seq {
                                                active_query.set(val_delayed);
                                            }
                                        });
                                        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                                            cb.unchecked_ref(),
                                            250,
                                        );
                                    } else {
                                        active_query.set(val);
                                    }
                                }
                            />
                        </div>
                        <button type="submit" class="btn btn--primary">"Cari"</button>
                    </div>
                </div>
                <div class="source-chip-rail" role="group" aria-label="Filter sumber audio">
                    {SOURCE_FILTERS.into_iter().map(|(key, label)| {
                        let key_cmp = key.to_string();
                        let key_set = key.to_string();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if selected_source.get() == key_cmp {
                                        "source-chip source-chip--active"
                                    } else {
                                        "source-chip"
                                    }
                                }
                                aria-pressed=move || if selected_source.get() == key { "true" } else { "false" }
                                on:click=move |_| {
                                    if key_set == "youtube" {
                                        include_youtube.set(true);
                                    }
                                    selected_source.set(key_set.clone());
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>

                {move || (!keyword.get().is_empty()).then(|| view! {
                    <div class="state-panel__actions">
                        <button
                            type="button"
                            class="btn btn--secondary btn--sm"
                            on:click=move |_| clear_search.run(())
                        >
                            "Bersihkan kata kunci"
                        </button>
                    </div>
                })}
            </form>

            <div class="section-block">
                {move || {
                    let q = active_query.get();
                    if q.trim().is_empty() {
                        return view! {
                            <div class="state-panel">
                                <h2 class="state-panel__title">"Masukkan kata kunci untuk mencari"</h2>
                                <p class="state-panel__desc">
                                    "Cari berdasarkan judul lagu, nama artis, judul album, playlist, atau nama lisensi seperti CC0."
                                </p>
                            </div>
                        }.into_any();
                    }

                    match search_res.get() {
                        None => view! {
                            <div class="skeleton-stack" aria-busy="true" aria-label="Mencari katalog">
                                <div class="skeleton-row"></div>
                                <div class="skeleton-row"></div>
                            </div>
                        }.into_any(),
                        Some(Err(err)) => view! {
                            <div class="state-panel" role="alert">
                                <h2 class="state-panel__title">"Pencarian gagal"</h2>
                                <p class="state-panel__desc">{err}</p>
                            </div>
                        }.into_any(),
                        Some(Ok(data)) => {
                            let status_items = data
                                .provider_statuses
                                .iter()
                                .filter(|s| !s.ok || (s.provider == ProviderId::Youtube && s.message.is_some()))
                                .cloned()
                                .collect::<Vec<_>>();
                            let no_results = data.tracks.is_empty()
                                && data.albums.is_empty()
                                && data.artists.is_empty()
                                && data.playlists.is_empty();

                            if no_results {
                                view! {
                                    <>
                                        {(!status_items.is_empty()).then(|| view! {
                                            <ul class="provider-status-list" aria-label="Status sumber audio">
                                                {status_items.into_iter().map(|st| view! {
                                                    <li class="provider-status-item">
                                                        <strong>{st.provider.display_label()}</strong>
                                                        <span>": "</span>
                                                        <span>{st.message.unwrap_or_default()}</span>
                                                    </li>
                                                }).collect_view()}
                                            </ul>
                                        })}
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">{format!("Tidak ada hasil untuk \"{}\"", data.query)}</h2>
                                        <p class="state-panel__desc">
                                            "Coba kata kunci lain atau periksa ejaan judul lagu dan artis."
                                        </p>
                                    </div>
                                    </>
                                }.into_any()
                            } else {
                                let tracks = data.tracks.clone();
                                let albums = data.albums.clone();
                                let artists = data.artists.clone();
                                let playlists = data.playlists.clone();
                                let total = tracks.len() + albums.len() + artists.len() + playlists.len();

                                view! {
                                    <div>
                                        <p class="search-summary tabular-nums" role="status">
                                            {format!("Ditemukan {total} hasil untuk \"{}\"", data.query)}
                                        </p>

                                        {(!tracks.is_empty()).then(|| view! {
                                            <div class="section-block">
                                                <h2 class="section-heading">"Lagu"</h2>
                                                <TrackList tracks=tracks />
                                            </div>
                                        })}

                                        {(!albums.is_empty()).then(|| view! {
                                            <div class="section-block">
                                                <h2 class="section-heading">"Album"</h2>
                                                <div class="sleeve-grid">
                                                    {albums.into_iter().map(|album| {
                                                        let href = format!("/album/{}", album.id);
                                                        view! {
                                                            <A href=href attr:class="sleeve-item">
                                                                <div class="sleeve-art"><TapeSpoolIcon /></div>
                                                                <div class="sleeve-body">
                                                                    <span class="sleeve-title">{album.title}</span>
                                                                    <span class="sleeve-meta">{album.artist_name}</span>
                                                                </div>
                                                            </A>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        })}

                                        {(!artists.is_empty()).then(|| view! {
                                            <div class="section-block">
                                                <h2 class="section-heading">"Artis"</h2>
                                                <div class="sleeve-grid">
                                                    {artists.into_iter().map(|artist| {
                                                        let href = format!("/artis/{}", artist.id);
                                                        view! {
                                                            <A href=href attr:class="sleeve-item">
                                                                <div class="sleeve-art"><TapeSpoolIcon /></div>
                                                                <div class="sleeve-body">
                                                                    <span class="sleeve-title">{artist.name}</span>
                                                                    <span class="sleeve-meta tabular-nums">{format!("{} lagu", artist.track_count)}</span>
                                                                </div>
                                                            </A>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        })}

                                        {(!playlists.is_empty()).then(|| view! {
                                            <div class="section-block">
                                                <h2 class="section-heading">"Playlist"</h2>
                                                <div class="sleeve-grid">
                                                    {playlists.into_iter().map(|pl| {
                                                        let href = format!("/playlist/{}", pl.id);
                                                        view! {
                                                            <A href=href attr:class="sleeve-item">
                                                                <div class="sleeve-art"><TapeSpoolIcon /></div>
                                                                <div class="sleeve-body">
                                                                    <span class="sleeve-title">{pl.title}</span>
                                                                    <span class="sleeve-meta tabular-nums">{format!("{} lagu", pl.track_count)}</span>
                                                                </div>
                                                            </A>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        })}
                                    </div>
                                }.into_any()
                            }
                        }
                    }
                }}
            </div>
        </section>
    }
}
