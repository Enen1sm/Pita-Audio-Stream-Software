//! Album, Artist, and Playlist detail pages backed by Phase 3 REST endpoints.
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use pita_shared::model::{
    AlbumDetailResponse, ArtistDetailResponse, PlaylistDetailResponse, ReorderPlaylistRequest,
    UpdatePlaylistRequest,
};
use pita_shared::validation::format_duration_mmss;
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::{ArrowDownIcon, ArrowUpIcon, PlayIcon, TapeSpoolIcon, TrashIcon};
use crate::components::track_list::TrackList;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

async fn fetch_album(id: String) -> Result<AlbumDetailResponse, String> {
    let resp = Request::get(&format!("/api/albums/{id}"))
        .send()
        .await
        .map_err(|_| "Gagal memuat detail album.".to_string())?;
    if resp.status() == 404 {
        return Err("Album tidak ditemukan di arsip.".to_string());
    }
    if !resp.ok() {
        return Err("Detail album sedang tidak dapat diakses.".to_string());
    }
    resp.json::<AlbumDetailResponse>()
        .await
        .map_err(|_| "Format detail album tidak dapat dibaca.".to_string())
}

async fn fetch_artist(id: String) -> Result<ArtistDetailResponse, String> {
    let resp = Request::get(&format!("/api/artists/{id}"))
        .send()
        .await
        .map_err(|_| "Gagal memuat profil artis.".to_string())?;
    if resp.status() == 404 {
        return Err("Artis tidak ditemukan di arsip.".to_string());
    }
    if !resp.ok() {
        return Err("Profil artis sedang tidak dapat diakses.".to_string());
    }
    resp.json::<ArtistDetailResponse>()
        .await
        .map_err(|_| "Format profil artis tidak dapat dibaca.".to_string())
}

async fn fetch_playlist(id: String) -> Result<PlaylistDetailResponse, String> {
    let resp = Request::get(&format!("/api/playlists/{id}"))
        .send()
        .await
        .map_err(|_| "Gagal memuat detail playlist.".to_string())?;
    if resp.status() == 404 {
        return Err("Playlist tidak ditemukan atau telah dihapus.".to_string());
    }
    if !resp.ok() {
        return Err("Playlist sedang tidak dapat diakses.".to_string());
    }
    resp.json::<PlaylistDetailResponse>()
        .await
        .map_err(|_| "Format detail playlist tidak dapat dibaca.".to_string())
}

#[component]
pub fn AlbumDetailPage() -> impl IntoView {
    let params = use_params_map();
    let player = expect_context::<PlayerState>();
    let album_id = move || params.get().get("id").unwrap_or_default();

    let album_res = LocalResource::new(move || fetch_album(album_id()));

    view! {
        <section aria-labelledby="album-title">
            {move || match album_res.get() {
                None => view! {
                    <div class="skeleton-stack" aria-busy="true" aria-label="Memuat album">
                        <div class="skeleton-row"></div>
                        <div class="skeleton-row"></div>
                    </div>
                }.into_any(),
                Some(Err(err)) => view! {
                    <div class="state-panel" role="alert">
                        <h1 id="album-title" class="state-panel__title">"Album tidak tersedia"</h1>
                        <p class="state-panel__desc">{err}</p>
                        <A href="/" attr:class="btn btn--primary">"Kembali ke Beranda"</A>
                    </div>
                }.into_any(),
                Some(Ok(detail)) => {
                    let album = detail.album;
                    let tracks = detail.tracks;
                    let tracks_play = tracks.clone();
                    let artist_href = format!("/artis/{}", album.artist_id);
                    let year_text = album
                        .release_year
                        .map(|y| format!("Rilis {y}"))
                        .unwrap_or_else(|| "Arsip Audio".to_string());

                    view! {
                        <div>
                            <div class="detail-hero">
                                <div class="detail-hero__cover"><TapeSpoolIcon /></div>
                                <div class="detail-hero__info">
                                    <h1 id="album-title" class="page-title">{album.title}</h1>
                                    <p class="page-subtitle">
                                        <A href=artist_href attr:class="track-link">{album.artist_name}</A>
                                        <span class="status-sep" aria-hidden="true">" | "</span>
                                        <span class="tabular-nums">{format!("{year_text} | {} lagu", tracks.len())}</span>
                                    </p>
                                    <div class="state-panel__actions">
                                        <button
                                            type="button"
                                            class="btn btn--primary"
                                            disabled=tracks.is_empty()
                                            on:click=move |_| player.play_queue(tracks_play.clone(), 0)
                                        >
                                            <PlayIcon />
                                            <span>"Putar Album"</span>
                                        </button>
                                        <A href="/" attr:class="btn btn--secondary">"Beranda"</A>
                                    </div>
                                </div>
                            </div>

                            {if tracks.is_empty() {
                                view! {
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">"Belum ada lagu di album ini"</h2>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="section-block">
                                        <h2 class="section-heading">"Daftar Trek"</h2>
                                        <TrackList tracks=tracks show_album_link=false />
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
pub fn ArtistDetailPage() -> impl IntoView {
    let params = use_params_map();
    let player = expect_context::<PlayerState>();
    let artist_id = move || params.get().get("id").unwrap_or_default();

    let artist_res = LocalResource::new(move || fetch_artist(artist_id()));

    view! {
        <section aria-labelledby="artist-title">
            {move || match artist_res.get() {
                None => view! {
                    <div class="skeleton-stack" aria-busy="true" aria-label="Memuat profil artis">
                        <div class="skeleton-row"></div>
                        <div class="skeleton-row"></div>
                    </div>
                }.into_any(),
                Some(Err(err)) => view! {
                    <div class="state-panel" role="alert">
                        <h1 id="artist-title" class="state-panel__title">"Artis tidak tersedia"</h1>
                        <p class="state-panel__desc">{err}</p>
                        <A href="/" attr:class="btn btn--primary">"Kembali ke Beranda"</A>
                    </div>
                }.into_any(),
                Some(Ok(detail)) => {
                    let artist = detail.artist;
                    let albums = detail.albums;
                    let tracks = detail.tracks;
                    let tracks_play = tracks.clone();

                    view! {
                        <div>
                            <div class="page-header">
                                <div>
                                    <h1 id="artist-title" class="page-title">{artist.name}</h1>
                                    <p class="page-subtitle">
                                        {artist.bio.unwrap_or_else(|| "Pencipta dan kontributor arsip audio Pita.".to_string())}
                                    </p>
                                </div>
                                <div class="state-panel__actions">
                                    <button
                                        type="button"
                                        class="btn btn--primary"
                                        disabled=tracks.is_empty()
                                        on:click=move |_| player.play_queue(tracks_play.clone(), 0)
                                    >
                                        <PlayIcon />
                                        <span>"Putar Semua"</span>
                                    </button>
                                    <A href="/" attr:class="btn btn--secondary">"Beranda"</A>
                                </div>
                            </div>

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
                                                        <span class="sleeve-meta tabular-nums">
                                                            {album.release_year.map(|y| y.to_string()).unwrap_or_else(|| "Rilisan".to_string())}
                                                        </span>
                                                    </div>
                                                </A>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {(!tracks.is_empty()).then(|| view! {
                                <div class="section-block">
                                    <h2 class="section-heading">"Semua Lagu"</h2>
                                    <TrackList tracks=tracks />
                                </div>
                            })}
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
pub fn PlaylistDetailPage() -> impl IntoView {
    let params = use_params_map();
    let navigate = use_navigate();
    let player = expect_context::<PlayerState>();
    let library = expect_context::<LibraryState>();

    let playlist_id = move || params.get().get("id").unwrap_or_default();
    let editing = RwSignal::new(false);
    let edit_title = RwSignal::new(String::new());
    let edit_desc = RwSignal::new(String::new());
    let edit_public = RwSignal::new(false);
    let edit_error = RwSignal::new(Option::<String>::None);
    let is_saving = RwSignal::new(false);
    let confirm_delete = RwSignal::new(false);
    let cached_playlist = RwSignal::new(Option::<Result<PlaylistDetailResponse, String>>::None);

    let playlist_res = LocalResource::new(move || {
        let _ = library.version_tick.get();
        fetch_playlist(playlist_id())
    });

    Effect::new(move || {
        if let Some(val) = playlist_res.get() {
            cached_playlist.set(Some(val));
        }
    });

    let save_edit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let pid = playlist_id();
        let title = edit_title.get_untracked().trim().to_string();
        if title.is_empty() {
            edit_error.set(Some("Judul playlist tidak boleh kosong.".to_string()));
            return;
        }
        let desc = edit_desc.get_untracked();
        let is_public = edit_public.get_untracked();
        edit_error.set(None);
        is_saving.set(true);

        spawn_local(async move {
            let body = UpdatePlaylistRequest {
                title,
                description: if desc.trim().is_empty() {
                    None
                } else {
                    Some(desc.trim().to_string())
                },
                is_public,
            };
            let res = match Request::patch(&format!("/api/playlists/{pid}")).json(&body) {
                Ok(req) => req.send().await,
                Err(_) => {
                    is_saving.set(false);
                    edit_error.set(Some("Gagal menyiapkan pembaruan playlist.".to_string()));
                    return;
                }
            };
            is_saving.set(false);
            if let Ok(resp) = res
                && resp.ok()
            {
                editing.set(false);
                library.refresh_playlists();
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some("Perubahan playlist disimpan.".to_string()));
            } else {
                edit_error.set(Some("Gagal menyimpan perubahan playlist.".to_string()));
            }
        });
    };

    let move_track = move |from_pos: i64, to_pos: i64| {
        let pid = playlist_id();
        spawn_local(async move {
            let body = ReorderPlaylistRequest {
                from_position: from_pos,
                to_position: to_pos,
            };
            if let Ok(req) =
                Request::put(&format!("/api/playlists/{pid}/tracks/reorder")).json(&body)
                && let Ok(resp) = req.send().await
                && resp.ok()
            {
                library.version_tick.update(|n| *n += 1);
            } else {
                player
                    .status_notice
                    .set(Some("Gagal mengubah urutan lagu di playlist.".to_string()));
            }
        });
    };

    let remove_track = move |position: i64| {
        let pid = playlist_id();
        spawn_local(async move {
            if let Ok(resp) = Request::delete(&format!("/api/playlists/{pid}/tracks/{position}"))
                .send()
                .await
                && resp.ok()
            {
                library.refresh_playlists();
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some("Lagu dihapus dari playlist.".to_string()));
            } else {
                player
                    .status_notice
                    .set(Some("Gagal menghapus lagu dari playlist.".to_string()));
            }
        });
    };

    let delete_current_playlist = Callback::new(move |_: ()| {
        let pid = playlist_id();
        let nav = navigate.clone();
        spawn_local(async move {
            if let Ok(resp) = Request::delete(&format!("/api/playlists/{pid}"))
                .send()
                .await
                && resp.ok()
            {
                library.refresh_playlists();
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some("Playlist dihapus.".to_string()));
                nav("/koleksi", Default::default());
            } else {
                confirm_delete.set(false);
                player
                    .status_notice
                    .set(Some("Gagal menghapus playlist.".to_string()));
            }
        });
    });

    view! {
        <section aria-labelledby="playlist-title">
            {move || match cached_playlist.get() {
                None => view! {
                    <div class="skeleton-stack" aria-busy="true" aria-label="Memuat playlist">
                        <div class="skeleton-row"></div>
                        <div class="skeleton-row"></div>
                    </div>
                }.into_any(),
                Some(Err(err)) => view! {
                    <div class="state-panel" role="alert">
                        <h1 id="playlist-title" class="state-panel__title">"Playlist tidak tersedia"</h1>
                        <p class="state-panel__desc">{err}</p>
                        <A href="/koleksi" attr:class="btn btn--primary">"Kembali ke Koleksi"</A>
                    </div>
                }.into_any(),
                Some(Ok(detail)) => {
                    let pl = detail.playlist;
                    let entries = detail.tracks;
                    let total_entries = entries.len();
                    let all_tracks: Vec<_> = entries.iter().map(|e| e.track.clone()).collect();
                    let play_all_tracks = all_tracks.clone();

                    let start_title = pl.title.clone();
                    let start_desc = pl.description.clone().unwrap_or_default();
                    let start_pub = pl.is_public;

                    view! {
                        <div>
                            <div class="page-header">
                                <div>
                                    <h1 id="playlist-title" class="page-title">{pl.title}</h1>
                                    <p class="page-subtitle tabular-nums">
                                        {format!(
                                            "{} lagu | {}",
                                            total_entries,
                                            if pl.is_public { "Publik" } else { "Pribadi" }
                                        )}
                                    </p>
                                    {pl.description.map(|desc| view! {
                                        <p class="page-subtitle">{desc}</p>
                                    })}
                                </div>
                                <div class="state-panel__actions">
                                    <A href="/koleksi" attr:class="btn btn--secondary">"Koleksi"</A>
                                    <button
                                        type="button"
                                        class="btn btn--primary"
                                        disabled=all_tracks.is_empty()
                                        on:click=move |_| player.play_queue(play_all_tracks.clone(), 0)
                                    >
                                        <PlayIcon />
                                        <span>"Putar Playlist"</span>
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn--secondary"
                                        on:click=move |_| {
                                            edit_title.set(start_title.clone());
                                            edit_desc.set(start_desc.clone());
                                            edit_public.set(start_pub);
                                            edit_error.set(None);
                                            editing.update(|v| *v = !*v);
                                        }
                                    >
                                        "Ubah"
                                    </button>
                                    {move || if confirm_delete.get() {
                                        view! {
                                            <div class="state-panel__actions">
                                                <button
                                                    type="button"
                                                    class="btn btn--danger"
                                                    on:click=move |_| delete_current_playlist.run(())
                                                >
                                                    "Ya, Hapus"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="btn btn--secondary"
                                                    on:click=move |_| confirm_delete.set(false)
                                                >
                                                    "Batal"
                                                </button>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <button
                                                type="button"
                                                class="btn btn--secondary"
                                                on:click=move |_| confirm_delete.set(true)
                                            >
                                                "Hapus"
                                            </button>
                                        }.into_any()
                                    }}
                                </div>
                            </div>

                            {move || editing.get().then(|| view! {
                                <form class="state-panel form-stack section-block" on:submit=save_edit>
                                    <h2 class="state-panel__title">"Ubah Info Playlist"</h2>
                                    <div class="field-group">
                                        <label class="field-label" for="edit-playlist-title">"Judul"</label>
                                        <input
                                            id="edit-playlist-title"
                                            class="text-input"
                                            type="text"
                                            required
                                            maxlength="120"
                                            prop:value=move || edit_title.get()
                                            on:input=move |ev| edit_title.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="field-group">
                                        <label class="field-label" for="edit-playlist-desc">"Deskripsi"</label>
                                        <input
                                            id="edit-playlist-desc"
                                            class="text-input"
                                            type="text"
                                            maxlength="300"
                                            prop:value=move || edit_desc.get()
                                            on:input=move |ev| edit_desc.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <label class="checkbox-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || edit_public.get()
                                            on:change=move |ev| edit_public.set(event_target_checked(&ev))
                                        />
                                        <span>"Tampilkan sebagai playlist publik"</span>
                                    </label>
                                    {move || edit_error.get().map(|err| view! {
                                        <p class="form-error" role="alert">{err}</p>
                                    })}
                                    <div class="state-panel__actions">
                                        <button
                                            type="submit"
                                            class="btn btn--primary"
                                            disabled=move || is_saving.get()
                                        >
                                            {move || if is_saving.get() { "Menyimpan…" } else { "Simpan" }}
                                        </button>
                                        <button
                                            type="button"
                                            class="btn btn--secondary"
                                            on:click=move |_| editing.set(false)
                                        >
                                            "Batal"
                                        </button>
                                    </div>
                                </form>
                            })}

                            {if entries.is_empty() {
                                view! {
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">"Playlist ini masih kosong"</h2>
                                        <p class="state-panel__desc">
                                            "Tambahkan lagu dari Beranda atau Pencarian memakai tombol Simpan ke Playlist pada setiap baris lagu."
                                        </p>
                                        <A href="/" attr:class="btn btn--secondary">"Jelajahi Lagu"</A>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <ol class="track-table">
                                        {entries.into_iter().enumerate().map(|(idx, entry)| {
                                            let pos = entry.position;
                                            let track = entry.track;
                                            let dur = format_duration_mmss(track.duration_ms);
                                            let queue_snap = all_tracks.clone();
                                            let artist_href = format!("/artis/{}", track.artist_id);
                                            let title_display = track.title.clone();
                                            let title_aria = track.title.clone();
                                            let can_up = idx > 0;
                                            let can_down = idx + 1 < total_entries;

                                            view! {
                                                <li class="track-row">
                                                    <button
                                                        type="button"
                                                        class="track-play-btn"
                                                        aria-label=format!("Putar {title_aria}")
                                                        on:click=move |_| player.play_queue(queue_snap.clone(), idx)
                                                    >
                                                        <PlayIcon />
                                                    </button>
                                                    <div class="track-main">
                                                        <p class="track-title">{title_display}</p>
                                                        <div class="track-sub-row">
                                                            <A href=artist_href attr:class="track-sub track-link">{track.artist_name}</A>
                                                            <span class="license-pill">{track.license.license_name}</span>
                                                        </div>
                                                    </div>
                                                    <div class="track-actions">
                                                        <button
                                                            type="button"
                                                            class="btn btn--ghost btn--icon"
                                                            disabled=!can_up
                                                            aria-label=format!("Naikkan urutan {title_aria}")
                                                            on:click=move |_| move_track(pos, pos - 1)
                                                        >
                                                            <ArrowUpIcon />
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn--ghost btn--icon"
                                                            disabled=!can_down
                                                            aria-label=format!("Turunkan urutan {title_aria}")
                                                            on:click=move |_| move_track(pos, pos + 1)
                                                        >
                                                            <ArrowDownIcon />
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn--ghost btn--icon"
                                                            aria-label=format!("Hapus {title_aria} dari playlist")
                                                            on:click=move |_| remove_track(pos)
                                                        >
                                                            <TrashIcon />
                                                        </button>
                                                        <span class="tabular-nums track-sub track-duration">{dur}</span>
                                                    </div>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ol>
                                }.into_any()
                            }}
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}
