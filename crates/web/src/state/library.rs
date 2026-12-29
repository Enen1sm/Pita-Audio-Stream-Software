//! Global reactive library state for favorites, playlists, and playlist-picker drawer.
use gloo_net::http::Request;
use leptos::prelude::*;
use pita_shared::model::{
    AddPlaylistTrackRequest, CreatePlaylistRequest, FavoriteStatusResponse,
    LibraryOverviewResponse, MaterializeTrackRequest, PlaylistSummary, ProviderId, TrackSummary,
};
use wasm_bindgen_futures::spawn_local;

use crate::state::player::PlayerState;

#[derive(Clone, Copy)]
pub struct LibraryState {
    pub favorite_ids: RwSignal<Vec<String>>,
    pub playlists: RwSignal<Vec<PlaylistSummary>>,
    pub picker_track: RwSignal<Option<TrackSummary>>,
    pub picker_error: RwSignal<Option<String>>,
    pub picker_busy: RwSignal<bool>,
    pub version_tick: RwSignal<u32>,
}

impl LibraryState {
    pub fn new() -> Self {
        let state = Self {
            favorite_ids: RwSignal::new(Vec::new()),
            playlists: RwSignal::new(Vec::new()),
            picker_track: RwSignal::new(None),
            picker_error: RwSignal::new(None),
            picker_busy: RwSignal::new(false),
            version_tick: RwSignal::new(0),
        };
        state.refresh_favorites();
        state.refresh_playlists();
        state
    }

    pub fn open_picker(&self, track: TrackSummary, player: PlayerState) {
        if player.queue_open.get_untracked() {
            player.queue_open.set(false);
        }
        self.picker_error.set(None);
        self.picker_busy.set(false);
        self.picker_track.set(Some(track));
    }

    pub fn close_picker(&self) {
        self.picker_track.set(None);
        self.picker_error.set(None);
        self.picker_busy.set(false);
    }

    pub fn is_favorite(&self, track_id: &str) -> bool {
        self.favorite_ids.get().iter().any(|id| id == track_id)
    }

    pub fn clear_user_data(&self) {
        self.favorite_ids.set(Vec::new());
        self.playlists.set(Vec::new());
        self.close_picker();
        self.version_tick.update(|n| *n += 1);
    }

    pub fn refresh_favorites(&self) {
        let fav_sig = self.favorite_ids;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/favorites/ids").send().await {
                if resp.ok()
                    && let Ok(ids) = resp.json::<Vec<String>>().await
                {
                    fav_sig.set(ids);
                } else if resp.status() == 401 {
                    fav_sig.set(Vec::new());
                }
            }
        });
    }

    pub fn refresh_playlists(&self) {
        let pl_sig = self.playlists;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/library").send().await {
                if resp.ok()
                    && let Ok(lib) = resp.json::<LibraryOverviewResponse>().await
                {
                    pl_sig.set(lib.playlists);
                } else if resp.status() == 401 {
                    pl_sig.set(Vec::new());
                }
            }
        });
    }

    pub fn toggle_favorite(&self, track: TrackSummary, player: PlayerState) {
        let track_id = track.id.clone();
        let title = track.title.clone();
        let currently_fav = self
            .favorite_ids
            .get_untracked()
            .iter()
            .any(|id| id == &track_id);
        let next_fav = !currently_fav;

        self.favorite_ids.update(|ids| {
            if next_fav {
                if !ids.iter().any(|id| id == &track_id) {
                    ids.push(track_id.clone());
                }
            } else {
                ids.retain(|id| id != &track_id);
            }
        });

        let track_for_mat = track.clone();
        let fav_sig = self.favorite_ids;
        let tick_sig = self.version_tick;
        spawn_local(async move {
            if track_for_mat.provider != ProviderId::Local
                && let Ok(mat_req) =
                    Request::post("/api/tracks/materialize").json(&MaterializeTrackRequest {
                        track: track_for_mat,
                    })
            {
                let _ = mat_req.send().await;
            }
            let url = format!("/api/favorites/{track_id}");
            let req = if next_fav {
                Request::post(&url)
            } else {
                Request::delete(&url)
            };
            match req.send().await {
                Ok(resp) if resp.ok() => {
                    if let Ok(status) = resp.json::<FavoriteStatusResponse>().await {
                        player.status_notice.set(Some(if status.is_favorite {
                            format!("Ditambahkan ke Lagu Favorit: {title}")
                        } else {
                            format!("Dihapus dari Lagu Favorit: {title}")
                        }));
                        tick_sig.update(|n| *n += 1);
                    }
                }
                Ok(resp) if resp.status() == 401 => {
                    fav_sig.update(|ids| {
                        if currently_fav {
                            if !ids.iter().any(|id| id == &track_id) {
                                ids.push(track_id.clone());
                            }
                        } else {
                            ids.retain(|id| id != &track_id);
                        }
                    });
                    player.status_notice.set(Some(
                        "Masuk ke akun Pita terlebih dahulu untuk menyimpan Lagu Favorit."
                            .to_string(),
                    ));
                }
                _ => {
                    fav_sig.update(|ids| {
                        if currently_fav {
                            if !ids.iter().any(|id| id == &track_id) {
                                ids.push(track_id.clone());
                            }
                        } else {
                            ids.retain(|id| id != &track_id);
                        }
                    });
                    player
                        .status_notice
                        .set(Some("Gagal memperbarui Lagu Favorit.".to_string()));
                }
            }
        });
    }

    pub fn add_track_to_playlist(
        &self,
        playlist_id: String,
        playlist_title: String,
        track: TrackSummary,
        player: PlayerState,
    ) {
        let this = *self;
        let track_title = track.title.clone();
        this.picker_busy.set(true);
        this.picker_error.set(None);
        spawn_local(async move {
            if track.provider != ProviderId::Local
                && let Ok(mat_req) =
                    Request::post("/api/tracks/materialize").json(&MaterializeTrackRequest {
                        track: track.clone(),
                    })
            {
                let _ = mat_req.send().await;
            }
            let body = AddPlaylistTrackRequest { track_id: track.id };
            let res =
                match Request::post(&format!("/api/playlists/{playlist_id}/tracks")).json(&body) {
                    Ok(req) => req.send().await,
                    Err(_) => {
                        this.picker_busy.set(false);
                        this.picker_error
                            .set(Some("Gagal menyiapkan permintaan.".to_string()));
                        return;
                    }
                };
            this.picker_busy.set(false);
            if let Ok(resp) = res {
                if resp.ok() {
                    this.close_picker();
                    this.refresh_playlists();
                    this.version_tick.update(|n| *n += 1);
                    player.status_notice.set(Some(format!(
                        "\"{track_title}\" ditambahkan ke playlist \"{playlist_title}\""
                    )));
                } else if resp.status() == 401 {
                    this.picker_error.set(Some(
                        "Silakan masuk terlebih dahulu untuk mengelola playlist.".to_string(),
                    ));
                } else {
                    this.picker_error
                        .set(Some("Gagal menambahkan lagu ke playlist.".to_string()));
                }
            } else {
                this.picker_error
                    .set(Some("Gagal terhubung ke server.".to_string()));
            }
        });
    }

    pub fn create_playlist_and_add_track(
        &self,
        title: String,
        track: TrackSummary,
        player: PlayerState,
        on_success_clear: Callback<()>,
    ) {
        let this = *self;
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            this.picker_error
                .set(Some("Nama playlist tidak boleh kosong.".to_string()));
            return;
        }
        this.picker_busy.set(true);
        this.picker_error.set(None);
        spawn_local(async move {
            let payload = CreatePlaylistRequest {
                title: trimmed,
                description: None,
                is_public: false,
            };
            let res = match Request::post("/api/playlists").json(&payload) {
                Ok(req) => req.send().await,
                Err(_) => {
                    this.picker_busy.set(false);
                    this.picker_error.set(Some(
                        "Gagal menyiapkan permintaan playlist baru.".to_string(),
                    ));
                    return;
                }
            };
            if let Ok(resp) = res {
                if resp.ok()
                    && let Ok(created) = resp.json::<PlaylistSummary>().await
                {
                    on_success_clear.run(());
                    this.add_track_to_playlist(created.id, created.title, track, player);
                } else if resp.status() == 401 {
                    this.picker_busy.set(false);
                    this.picker_error.set(Some(
                        "Silakan masuk terlebih dahulu untuk membuat playlist.".to_string(),
                    ));
                } else {
                    this.picker_busy.set(false);
                    this.picker_error.set(Some(
                        "Judul playlist tidak valid atau gagal dibuat.".to_string(),
                    ));
                }
            } else {
                this.picker_busy.set(false);
                this.picker_error
                    .set(Some("Gagal terhubung ke server.".to_string()));
            }
        });
    }
}

impl Default for LibraryState {
    fn default() -> Self {
        Self::new()
    }
}
