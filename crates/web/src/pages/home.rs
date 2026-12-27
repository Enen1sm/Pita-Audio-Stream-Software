//! Home page displaying catalog status, WAI-ARIA tabs, catalog overview, and real loading/empty/error states.
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos_router::components::A;
use pita_shared::model::{CatalogOverviewResponse, HealthResponse};
use pita_shared::validation::format_duration_mmss;

use crate::components::icons::{PlayIcon, TapeSpoolIcon};
use crate::state::player::PlayerState;

async fn fetch_health() -> Result<HealthResponse, String> {
    let resp = Request::get("/api/health")
        .send()
        .await
        .map_err(|_| "Tidak dapat terhubung ke server Pita saat ini.".to_string())?;
    if !resp.ok() {
        return Err("Server belum siap merespons permintaan.".to_string());
    }
    resp.json::<HealthResponse>()
        .await
        .map_err(|_| "Format status server tidak dapat dibaca.".to_string())
}

async fn fetch_overview() -> Result<CatalogOverviewResponse, String> {
    let resp = Request::get("/api/catalog/overview")
        .send()
        .await
        .map_err(|_| "Koneksi ke katalog arsip terputus. Periksa jaringan Anda.".to_string())?;
    if !resp.ok() {
        return Err("Katalog sedang tidak dapat diakses.".to_string());
    }
    resp.json::<CatalogOverviewResponse>()
        .await
        .map_err(|_| "Data katalog tidak dapat diproses.".to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HomeTab {
    Semua,
    Lagu,
    Album,
    Playlist,
}

impl HomeTab {
    const ALL: [Self; 4] = [Self::Semua, Self::Lagu, Self::Album, Self::Playlist];

    fn id(self) -> &'static str {
        match self {
            Self::Semua => "home-tab-semua",
            Self::Lagu => "home-tab-terbaru",
            Self::Album => "home-tab-album",
            Self::Playlist => "home-tab-playlist",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Semua => "Semua",
            Self::Lagu => "Terbaru",
            Self::Album => "Album",
            Self::Playlist => "Playlist",
        }
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let player = expect_context::<PlayerState>();
    let reload_tick = RwSignal::new(0_u32);
    let active_tab = RwSignal::new(HomeTab::Semua);

    let health_res = LocalResource::new(move || {
        let _ = reload_tick.get();
        fetch_health()
    });
    let overview_res = LocalResource::new(move || {
        let _ = reload_tick.get();
        fetch_overview()
    });

    let on_tab_keydown = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        let current = active_tab.get_untracked();
        let idx = HomeTab::ALL.iter().position(|t| *t == current).unwrap_or(0);
        let next = match key.as_str() {
            "ArrowRight" => Some(HomeTab::ALL[(idx + 1) % HomeTab::ALL.len()]),
            "ArrowLeft" => Some(HomeTab::ALL[(idx + HomeTab::ALL.len() - 1) % HomeTab::ALL.len()]),
            "Home" => Some(HomeTab::Semua),
            "End" => Some(HomeTab::Playlist),
            _ => None,
        };
        if let Some(target) = next {
            ev.prevent_default();
            active_tab.set(target);
        }
    };

    view! {
        <section aria-labelledby="home-title">
            <div class="page-header">
                <div>
                    <h1 id="home-title" class="page-title">"Arsip Audio Pita"</h1>
                    <p class="page-subtitle">
                        "Pemutar mandiri untuk koleksi rekaman pribadi dan musik berlisensi Creative Commons."
                    </p>
                </div>
                <div class="status-pill" role="status" aria-live="polite">
                    {move || match health_res.get() {
                        Some(Ok(health)) => view! {
                            <span class="status-indicator status-indicator--ok" aria-hidden="true"></span>
                            <span>"Katalog siap"</span>
                            <span class="status-sep" aria-hidden="true">"|"</span>
                            <span class="tabular-nums">{format!("{} lagu", health.track_count)}</span>
                        }.into_any(),
                        Some(Err(_)) => view! {
                            <span class="status-indicator status-indicator--error" aria-hidden="true"></span>
                            <span>"Katalog tidak terjangkau"</span>
                            <button
                                type="button"
                                class="status-retry-btn"
                                on:click=move |_| reload_tick.update(|n| *n += 1)
                            >
                                "Muat ulang"
                            </button>
                        }.into_any(),
                        None => view! {
                            <span class="status-indicator" aria-hidden="true"></span>
                            <span>"Memeriksa arsip…"</span>
                        }.into_any(),
                    }}
                </div>
            </div>

            <div
                class="tab-rail"
                role="tablist"
                aria-label="Filter tampilan beranda"
                on:keydown=on_tab_keydown
            >
                {HomeTab::ALL.into_iter().map(|tab| {
                    let is_selected = move || active_tab.get() == tab;
                    view! {
                        <button
                            id=tab.id()
                            type="button"
                            role="tab"
                            class="tab-btn"
                            aria-controls="home-tabpanel"
                            aria-selected=move || if is_selected() { "true" } else { "false" }
                            tabindex=move || if is_selected() { "0" } else { "-1" }
                            on:click=move |_| active_tab.set(tab)
                        >
                            {tab.label()}
                        </button>
                    }
                }).collect_view()}
            </div>

            <div
                id="home-tabpanel"
                role="tabpanel"
                aria-labelledby=move || active_tab.get().id()
            >
                {move || match overview_res.get() {
                    None => view! {
                        <div class="skeleton-stack" aria-busy="true" aria-label="Memuat katalog audio">
                            <div class="skeleton-row"></div>
                            <div class="skeleton-row"></div>
                            <div class="skeleton-row"></div>
                        </div>
                    }.into_any(),
                    Some(Err(err)) => view! {
                        <div class="state-panel" role="alert">
                            <h2 class="state-panel__title">"Katalog gagal dimuat"</h2>
                            <p class="state-panel__desc">{err}</p>
                            <div class="state-panel__actions">
                                <button
                                    type="button"
                                    class="btn btn--primary"
                                    on:click=move |_| reload_tick.update(|n| *n += 1)
                                >
                                    "Coba lagi"
                                </button>
                            </div>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => {
                        let tab = active_tab.get();
                        let show_albums = matches!(tab, HomeTab::Semua | HomeTab::Album) && !data.albums.is_empty();
                        let show_tracks = matches!(tab, HomeTab::Semua | HomeTab::Lagu) && !data.tracks.is_empty();
                        let show_playlists = matches!(tab, HomeTab::Semua | HomeTab::Playlist) && !data.playlists.is_empty();

                        if !show_albums && !show_tracks && !show_playlists {
                            let (heading, desc) = match tab {
                                HomeTab::Semua => (
                                    "Rak arsip masih kosong",
                                    "Belum ada rekaman pribadi maupun musik Creative Commons di arsip ini. Unggah rekaman Anda atau jelajahi koleksi.",
                                ),
                                HomeTab::Lagu => (
                                    "Belum ada lagu di arsip",
                                    "Unggah file audio pribadi atau tambahkan rilis Creative Commons untuk mulai mendengarkan.",
                                ),
                                HomeTab::Album => (
                                    "Belum ada rilisan album",
                                    "Album akan muncul otomatis setelah trek dengan metadata album tersedia di arsip.",
                                ),
                                HomeTab::Playlist => (
                                    "Belum ada playlist publik",
                                    "Buat playlist di halaman Koleksi untuk menyusun daftar putar pilihan Anda.",
                                ),
                            };
                            view! {
                                <div class="state-panel">
                                    <h2 class="state-panel__title">{heading}</h2>
                                    <p class="state-panel__desc">{desc}</p>
                                    <div class="state-panel__actions">
                                        <A href="/unggah" attr:class="btn btn--primary">"Unggah Rekaman"</A>
                                        <A href="/koleksi" attr:class="btn btn--secondary">"Buka Koleksi"</A>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            let albums = data.albums.clone();
                            let tracks = data.tracks.clone();
                            let playlists = data.playlists.clone();

                            view! {
                                <div>
                                    {show_albums.then(|| view! {
                                        <div class="section-block">
                                            <h2 class="section-heading">"Rilisan Album"</h2>
                                            <div class="sleeve-grid">
                                                {albums.into_iter().map(|album| {
                                                    let href = format!("/album/{}", album.id);
                                                    view! {
                                                        <A href=href attr:class="sleeve-item">
                                                            <div class="sleeve-art">
                                                                <TapeSpoolIcon />
                                                            </div>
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

                                    {show_tracks.then(|| view! {
                                        <div class="section-block">
                                            <h2 class="section-heading">"Daftar Lagu"</h2>
                                            <ol class="track-table">
                                                {tracks.into_iter().map(|track| {
                                                    let dur = format_duration_mmss(track.duration_ms);
                                                    let track_for_play = track.clone();
                                                    let label = format!("Pilih lagu {}", track.title);
                                                    view! {
                                                        <li class="track-row">
                                                            <button
                                                                type="button"
                                                                class="track-play-btn"
                                                                aria-label=label
                                                                on:click=move |_| {
                                                                    player.duration_ms.set(track_for_play.duration_ms);
                                                                    player.position_ms.set(0);
                                                                    player.current_track.set(Some(track_for_play.clone()));
                                                                }
                                                            >
                                                                <PlayIcon />
                                                            </button>
                                                            <div class="track-main">
                                                                <p class="track-title">{track.title}</p>
                                                                <div class="track-sub-row">
                                                                    <span class="track-sub">{track.artist_name}</span>
                                                                    <span class="license-pill">{track.license.license_name}</span>
                                                                </div>
                                                            </div>
                                                            <span class="tabular-nums track-sub">{dur}</span>
                                                        </li>
                                                    }
                                                }).collect_view()}
                                            </ol>
                                        </div>
                                    })}

                                    {show_playlists.then(|| view! {
                                        <div class="section-block">
                                            <h2 class="section-heading">"Playlist Publik"</h2>
                                            <div class="sleeve-grid">
                                                {playlists.into_iter().map(|pl| {
                                                    view! {
                                                        <A href="/koleksi" attr:class="sleeve-item">
                                                            <div class="sleeve-art">
                                                                <TapeSpoolIcon />
                                                            </div>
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
                }}
            </div>
        </section>
    }
}
