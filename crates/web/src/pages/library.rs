//! Library page covering Playlists (create/delete/browse), Favorite tracks, and Play History.
use gloo_net::http::Request;
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;
use pita_shared::model::{CreatePlaylistRequest, LibraryOverviewResponse, PlaylistSummary};
use pita_shared::validation::format_duration_mmss;
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::{PlayIcon, PlusIcon, TapeSpoolIcon, TrashIcon};
use crate::components::track_list::TrackList;
use crate::state::auth::AuthState;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

fn format_played_at_display(iso: &str) -> String {
    if let Some((date, time_raw)) = iso.split_once('T') {
        let hhmm: String = time_raw.chars().take(5).collect();
        if hhmm.len() == 5 {
            return format!("{date} {hhmm} UTC");
        }
    }
    iso.to_string()
}

async fn fetch_library() -> Result<LibraryOverviewResponse, String> {
    let resp = Request::get("/api/library")
        .send()
        .await
        .map_err(|_| "Gagal terhubung ke server untuk memuat koleksi.".to_string())?;
    if resp.status() == 401 {
        return Err("UNAUTHORIZED".to_string());
    }
    if !resp.ok() {
        return Err("Koleksi sedang tidak dapat diakses.".to_string());
    }
    resp.json::<LibraryOverviewResponse>()
        .await
        .map_err(|_| "Data koleksi tidak dapat dibaca.".to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibrarySection {
    Playlist,
    Favorit,
    Riwayat,
}

impl LibrarySection {
    const ALL: [Self; 3] = [Self::Playlist, Self::Favorit, Self::Riwayat];

    fn id(self) -> &'static str {
        match self {
            Self::Playlist => "lib-tab-playlist",
            Self::Favorit => "lib-tab-favorit",
            Self::Riwayat => "lib-tab-riwayat",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Playlist => "Playlist",
            Self::Favorit => "Lagu Favorit",
            Self::Riwayat => "Riwayat Putar",
        }
    }
}

#[component]
pub fn LibraryPage() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let player = expect_context::<PlayerState>();
    let library = expect_context::<LibraryState>();

    let section = RwSignal::new(LibrarySection::Playlist);
    let reload_tick = RwSignal::new(0_u32);
    let show_create_form = RwSignal::new(false);
    let new_title = RwSignal::new(String::new());
    let new_desc = RwSignal::new(String::new());
    let new_public = RwSignal::new(false);
    let create_error = RwSignal::new(Option::<String>::None);
    let confirm_delete_id = RwSignal::new(Option::<String>::None);
    let confirm_clear_history = RwSignal::new(false);
    let cached_library = RwSignal::new(Option::<Result<LibraryOverviewResponse, String>>::None);

    let tab_refs: [NodeRef<html::Button>; 3] = [NodeRef::new(), NodeRef::new(), NodeRef::new()];

    let library_res = LocalResource::new(move || {
        let _ = reload_tick.get();
        let _ = library.version_tick.get();
        let _ = auth.auth_tick.get();
        let has_user = auth.user.get().is_some();
        async move {
            if !has_user {
                return Err("UNAUTHORIZED".to_string());
            }
            fetch_library().await
        }
    });

    Effect::new(move || {
        if let Some(val) = library_res.get() {
            cached_library.set(Some(val));
        }
    });

    let on_tab_keydown = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        let current = section.get_untracked();
        let idx = LibrarySection::ALL
            .iter()
            .position(|t| *t == current)
            .unwrap_or(0);
        let next = match key.as_str() {
            "ArrowRight" => Some((idx + 1) % LibrarySection::ALL.len()),
            "ArrowLeft" => Some((idx + LibrarySection::ALL.len() - 1) % LibrarySection::ALL.len()),
            "Home" => Some(0),
            "End" => Some(LibrarySection::ALL.len() - 1),
            _ => None,
        };
        if let Some(target_idx) = next {
            ev.prevent_default();
            section.set(LibrarySection::ALL[target_idx]);
            if let Some(btn) = tab_refs[target_idx].get_untracked() {
                let _ = btn.focus();
            }
        }
    };

    let on_create_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let title = new_title.get_untracked().trim().to_string();
        if title.is_empty() {
            create_error.set(Some("Judul playlist tidak boleh kosong.".to_string()));
            return;
        }
        let desc = new_desc.get_untracked();
        let is_public = new_public.get_untracked();
        create_error.set(None);

        spawn_local(async move {
            let payload = CreatePlaylistRequest {
                title: title.clone(),
                description: if desc.trim().is_empty() {
                    None
                } else {
                    Some(desc.trim().to_string())
                },
                is_public,
            };
            let res = match Request::post("/api/playlists").json(&payload) {
                Ok(req) => req.send().await,
                Err(_) => return,
            };
            if let Ok(resp) = res
                && resp.ok()
                && resp.json::<PlaylistSummary>().await.is_ok()
            {
                new_title.set(String::new());
                new_desc.set(String::new());
                new_public.set(false);
                show_create_form.set(false);
                library.refresh_playlists();
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some(format!("Playlist \"{title}\" dibuat.")));
            } else {
                create_error.set(Some("Gagal membuat playlist baru.".to_string()));
            }
        });
    };

    let delete_playlist = move |id: String, title: String| {
        spawn_local(async move {
            if let Ok(resp) = Request::delete(&format!("/api/playlists/{id}"))
                .send()
                .await
                && resp.ok()
            {
                confirm_delete_id.set(None);
                library.refresh_playlists();
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some(format!("Playlist \"{title}\" dihapus.")));
            } else {
                player
                    .error_message
                    .set(Some("Gagal menghapus playlist.".to_string()));
            }
        });
    };

    let clear_history = move |_| {
        spawn_local(async move {
            if let Ok(resp) = Request::delete("/api/history").send().await
                && resp.ok()
            {
                confirm_clear_history.set(false);
                library.version_tick.update(|n| *n += 1);
                player
                    .status_notice
                    .set(Some("Riwayat putar dibersihkan.".to_string()));
            } else {
                player
                    .status_notice
                    .set(Some("Gagal membersihkan riwayat putar.".to_string()));
            }
        });
    };

    view! {
        <section aria-labelledby="library-title">
            <div class="page-header">
                <div>
                    <h1 id="library-title" class="page-title">"Koleksi Saya"</h1>
                    <p class="page-subtitle">
                        "Kelola playlist pribadi, lagu favorit, dan riwayat putar Anda."
                    </p>
                </div>
                <div class="state-panel__actions">
                    {move || auth.user.get().map(|_| view! {
                        <button
                            type="button"
                            class="btn btn--primary"
                            on:click=move |_| {
                                section.set(LibrarySection::Playlist);
                                show_create_form.update(|v| *v = !*v);
                            }
                        >
                            <PlusIcon />
                            <span>{move || if show_create_form.get() { "Tutup Form" } else { "Playlist Baru" }}</span>
                        </button>
                    })}
                    <A href="/masuk" attr:class="btn btn--secondary">
                        {move || if auth.user.get().is_some() { "Akun" } else { "Masuk" }}
                    </A>
                </div>
            </div>

            {move || show_create_form.get().then(|| view! {
                <form class="state-panel form-stack section-block" on:submit=on_create_submit>
                    <h2 class="state-panel__title">"Buat Playlist Baru"</h2>
                    <div class="field-group">
                        <label class="field-label" for="new-playlist-title">"Judul playlist"</label>
                        <input
                            id="new-playlist-title"
                            class="text-input"
                            type="text"
                            required
                            maxlength="120"
                            placeholder="Mis. Kaset Sore Hari"
                            prop:value=move || new_title.get()
                            on:input=move |ev| new_title.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="field-group">
                        <label class="field-label" for="new-playlist-desc">"Deskripsi (opsional)"</label>
                        <input
                            id="new-playlist-desc"
                            class="text-input"
                            type="text"
                            maxlength="300"
                            placeholder="Catatan singkat tentang daftar lagu ini"
                            prop:value=move || new_desc.get()
                            on:input=move |ev| new_desc.set(event_target_value(&ev))
                        />
                    </div>
                    <label class="checkbox-row">
                        <input
                            type="checkbox"
                            prop:checked=move || new_public.get()
                            on:change=move |ev| new_public.set(event_target_checked(&ev))
                        />
                        <span>"Tampilkan sebagai playlist publik di Beranda"</span>
                    </label>
                    {move || create_error.get().map(|err| view! {
                        <p class="form-error" role="alert">{err}</p>
                    })}
                    <div class="state-panel__actions">
                        <button type="submit" class="btn btn--primary">"Simpan Playlist"</button>
                        <button
                            type="button"
                            class="btn btn--secondary"
                            on:click=move |_| show_create_form.set(false)
                        >
                            "Batal"
                        </button>
                    </div>
                </form>
            })}

            <div
                class="tab-rail"
                role="tablist"
                aria-label="Bagian koleksi"
                on:keydown=on_tab_keydown
            >
                {LibrarySection::ALL.into_iter().enumerate().map(|(tab_idx, tab)| {
                    let is_selected = move || section.get() == tab;
                    let node_ref = tab_refs[tab_idx];
                    view! {
                        <button
                            node_ref=node_ref
                            id=tab.id()
                            type="button"
                            role="tab"
                            class="tab-btn"
                            aria-controls="library-tabpanel"
                            aria-selected=move || if is_selected() { "true" } else { "false" }
                            tabindex=move || if is_selected() { "0" } else { "-1" }
                            on:click=move |_| section.set(tab)
                        >
                            {tab.label()}
                        </button>
                    }
                }).collect_view()}
            </div>

            <div
                id="library-tabpanel"
                role="tabpanel"
                aria-labelledby=move || section.get().id()
            >
                {move || {
                    if !auth.loaded.get() {
                        return view! {
                            <div class="skeleton-stack" aria-busy="true" aria-label="Memeriksa sesi koleksi">
                                <div class="skeleton-row"></div>
                                <div class="skeleton-row"></div>
                            </div>
                        }.into_any();
                    }

                    if auth.user.get().is_none() {
                        return view! {
                            <div class="state-panel">
                                <h2 class="state-panel__title">"Masuk untuk membuka koleksi pribadi"</h2>
                                <p class="state-panel__desc">
                                    "Playlist, lagu favorit, dan riwayat putar disimpan khusus per akun agar terpisah dari pendengar lain."
                                </p>
                                <div class="state-panel__actions">
                                    <A href="/masuk" attr:class="btn btn--primary">"Masuk atau Daftar Akun"</A>
                                    <A href="/" attr:class="btn btn--secondary">"Jelajahi Katalog"</A>
                                </div>
                            </div>
                        }.into_any();
                    }

                    match cached_library.get() {
                    None => view! {
                        <div class="skeleton-stack" aria-busy="true" aria-label="Memuat koleksi">
                            <div class="skeleton-row"></div>
                            <div class="skeleton-row"></div>
                        </div>
                    }.into_any(),
                    Some(Err(err)) if err == "UNAUTHORIZED" => view! {
                        <div class="state-panel">
                            <h2 class="state-panel__title">"Sesi masuk berakhir"</h2>
                            <p class="state-panel__desc">"Silakan masuk kembali untuk mengakses playlist dan lagu favorit Anda."</p>
                            <A href="/masuk" attr:class="btn btn--primary">"Masuk ke Akun"</A>
                        </div>
                    }.into_any(),
                    Some(Err(err)) => view! {
                        <div class="state-panel" role="alert">
                            <h2 class="state-panel__title">"Koleksi gagal dimuat"</h2>
                            <p class="state-panel__desc">{err}</p>
                            <button
                                type="button"
                                class="btn btn--primary"
                                on:click=move |_| reload_tick.update(|n| *n += 1)
                            >
                                "Coba lagi"
                            </button>
                        </div>
                    }.into_any(),
                    Some(Ok(data)) => match section.get() {
                        LibrarySection::Playlist => {
                            if data.playlists.is_empty() {
                                view! {
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">"Belum ada playlist tersimpan"</h2>
                                        <p class="state-panel__desc">
                                            "Buat playlist baru untuk mengelompokkan lagu favorit atau rekaman pilihan Anda."
                                        </p>
                                        <div class="state-panel__actions">
                                            <button
                                                type="button"
                                                class="btn btn--primary"
                                                on:click=move |_| show_create_form.set(true)
                                            >
                                                "Buat Playlist Pertama"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <ul class="playlist-list">
                                        {data.playlists.into_iter().map(|pl| {
                                            let pid = pl.id.clone();
                                            let pid_confirm = pl.id.clone();
                                            let pid_exec = pl.id.clone();
                                            let ptitle_del = pl.title.clone();
                                            let ptitle_aria = pl.title.clone();
                                            let href = format!("/playlist/{}", pl.id);
                                            let vis = if pl.is_public { "Publik" } else { "Pribadi" };

                                            view! {
                                                <li class="playlist-row">
                                                    <A href=href attr:class="playlist-row__main">
                                                        <span class="playlist-row__thumb"><TapeSpoolIcon /></span>
                                                        <span class="playlist-row__text">
                                                            <span class="playlist-row__title">{pl.title}</span>
                                                            <span class="playlist-row__meta tabular-nums">
                                                                {format!("{} lagu | {}", pl.track_count, vis)}
                                                            </span>
                                                        </span>
                                                    </A>
                                                    <div class="playlist-row__actions">
                                                        {move || if confirm_delete_id.get().as_deref() == Some(&pid_confirm) {
                                                            let pid_run = pid_exec.clone();
                                                            let title_run = ptitle_del.clone();
                                                            view! {
                                                                <div class="state-panel__actions">
                                                                    <button
                                                                        type="button"
                                                                        class="btn btn--danger btn--sm"
                                                                        on:click=move |_| delete_playlist(pid_run.clone(), title_run.clone())
                                                                    >
                                                                        "Hapus"
                                                                    </button>
                                                                    <button
                                                                        type="button"
                                                                        class="btn btn--secondary btn--sm"
                                                                        on:click=move |_| confirm_delete_id.set(None)
                                                                    >
                                                                        "Batal"
                                                                    </button>
                                                                </div>
                                                            }.into_any()
                                                        } else {
                                                            let pid_set = pid.clone();
                                                            let del_label = format!("Hapus playlist {ptitle_aria}");
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn btn--ghost btn--icon"
                                                                    aria-label=del_label
                                                                    on:click=move |_| confirm_delete_id.set(Some(pid_set.clone()))
                                                                >
                                                                    <TrashIcon />
                                                                </button>
                                                            }.into_any()
                                                        }}
                                                    </div>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }
                        LibrarySection::Favorit => {
                            if data.favorites.is_empty() {
                                view! {
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">"Belum ada lagu favorit"</h2>
                                        <p class="state-panel__desc">
                                            "Klik ikon hati pada lagu mana pun di Beranda atau Pencarian untuk menyimpannya di sini."
                                        </p>
                                        <A href="/" attr:class="btn btn--secondary">"Jelajahi Arsip"</A>
                                    </div>
                                }.into_any()
                            } else {
                                let favs = data.favorites.clone();
                                let all_favs = favs.clone();
                                view! {
                                    <div>
                                        <div class="section-head-row">
                                            <h2 class="section-heading tabular-nums">
                                                {format!("{} Lagu Favorit", favs.len())}
                                            </h2>
                                            <button
                                                type="button"
                                                class="btn btn--secondary btn--sm"
                                                on:click=move |_| player.play_queue(all_favs.clone(), 0)
                                            >
                                                <PlayIcon />
                                                <span>"Putar Semua"</span>
                                            </button>
                                        </div>
                                        <TrackList tracks=favs />
                                    </div>
                                }.into_any()
                            }
                        }
                        LibrarySection::Riwayat => {
                            if data.history.is_empty() {
                                view! {
                                    <div class="state-panel">
                                        <h2 class="state-panel__title">"Riwayat putar masih kosong"</h2>
                                        <p class="state-panel__desc">
                                            "Lagu yang Anda dengarkan minimal beberapa detik akan tercatat otomatis di sini."
                                        </p>
                                        <A href="/" attr:class="btn btn--secondary">"Putar Lagu dari Beranda"</A>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div>
                                        <div class="section-head-row">
                                            <h2 class="section-heading">"Riwayat Putar Terbaru"</h2>
                                            {move || if confirm_clear_history.get() {
                                                view! {
                                                    <div class="state-panel__actions">
                                                        <button
                                                            type="button"
                                                            class="btn btn--danger btn--sm"
                                                            on:click=clear_history
                                                        >
                                                            "Ya, Bersihkan"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn--secondary btn--sm"
                                                            on:click=move |_| confirm_clear_history.set(false)
                                                        >
                                                            "Batal"
                                                        </button>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="btn btn--secondary btn--sm"
                                                        on:click=move |_| confirm_clear_history.set(true)
                                                    >
                                                        <TrashIcon />
                                                        <span>"Bersihkan Riwayat"</span>
                                                    </button>
                                                }.into_any()
                                            }}
                                        </div>
                                        <ol class="track-table">
                                            {data.history.into_iter().map(|entry| {
                                                let track = entry.track;
                                                let t_play = track.clone();
                                                let dur = format_duration_mmss(track.duration_ms);
                                                let artist_href = format!("/artis/{}", track.artist_id);
                                                view! {
                                                    <li class="track-row">
                                                        <button
                                                            type="button"
                                                            class="track-play-btn"
                                                            aria-label=format!("Putar ulang {}", track.title)
                                                            on:click=move |_| player.play_queue(vec![t_play.clone()], 0)
                                                        >
                                                            <PlayIcon />
                                                        </button>
                                                        <div class="track-main">
                                                            <p class="track-title">{track.title}</p>
                                                            <div class="track-sub-row">
                                                                <A href=artist_href attr:class="track-sub track-link">{track.artist_name}</A>
                                                                <span class="status-sep" aria-hidden="true">"|"</span>
                                                                <span class="track-sub tabular-nums">{format_played_at_display(&entry.played_at)}</span>
                                                            </div>
                                                        </div>
                                                        <span class="tabular-nums track-sub">{dur}</span>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ol>
                                    </div>
                                }.into_any()
                            }
                        }
                    },
                }}}
            </div>
        </section>
    }
}
