//! Global authentication state backed by `/api/auth/*` HTTP-only session cookies.
use gloo_net::http::Request;
use leptos::prelude::*;
use pita_shared::model::{AuthSessionResponse, UserPublic};
use wasm_bindgen_futures::spawn_local;

use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

#[derive(Clone, Copy)]
pub struct AuthState {
    pub user: RwSignal<Option<UserPublic>>,
    pub loaded: RwSignal<bool>,
    pub auth_tick: RwSignal<u32>,
}

impl AuthState {
    pub fn new() -> Self {
        let state = Self {
            user: RwSignal::new(None),
            loaded: RwSignal::new(false),
            auth_tick: RwSignal::new(0),
        };
        state.refresh_session();
        state
    }

    pub fn refresh_session(&self) {
        let user_sig = self.user;
        let loaded_sig = self.loaded;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/auth/me").send().await
                && resp.ok()
                && let Ok(session) = resp.json::<AuthSessionResponse>().await
            {
                user_sig.set(session.user);
            } else {
                user_sig.set(None);
            }
            loaded_sig.set(true);
        });
    }

    pub fn set_authenticated_user(&self, user: UserPublic, library: LibraryState) {
        self.user.set(Some(user));
        self.loaded.set(true);
        self.auth_tick.update(|n| *n += 1);
        library.refresh_favorites();
        library.refresh_playlists();
        library.version_tick.update(|n| *n += 1);
    }

    pub fn logout(&self, library: LibraryState, player: PlayerState) {
        let this = *self;
        spawn_local(async move {
            let _ = Request::post("/api/auth/logout").send().await;
            this.user.set(None);
            this.loaded.set(true);
            this.auth_tick.update(|n| *n += 1);
            library.clear_user_data();
            player
                .status_notice
                .set(Some("Anda telah keluar dari akun Pita.".to_string()));
        });
    }
}

impl Default for AuthState {
    fn default() -> Self {
        Self::new()
    }
}
