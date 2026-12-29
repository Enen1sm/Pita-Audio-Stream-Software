use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;

use crate::components::mini_player::MiniPlayerDock;
use crate::components::nav::{MobileBottomNav, TopNavBar};
use crate::components::playlist_picker::PlaylistPickerDrawer;
use crate::components::queue_drawer::QueueDrawer;
use crate::components::youtube_panel::YoutubePanel;
use crate::pages::auth::AuthPage;
use crate::pages::detail::{AlbumDetailPage, ArtistDetailPage, PlaylistDetailPage};
use crate::pages::home::HomePage;
use crate::pages::library::LibraryPage;
use crate::pages::search::SearchPage;
use crate::pages::upload::UploadPage;
use crate::state::auth::AuthState;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

#[component]
pub fn App() -> impl IntoView {
    let player = PlayerState::new();
    let library = LibraryState::new();
    let auth = AuthState::new();
    provide_context(player);
    provide_context(library);
    provide_context(auth);

    view! {
        <Router>
            <div class="app-shell">
                <a class="skip-link" href="#main-content">"Lewati ke konten utama"</a>
                <TopNavBar />
                <main id="main-content" class="main-workspace" tabindex="-1">
                    <Routes fallback=|| view! {
                        <div class="state-panel">
                            <h1 class="state-panel__title">"Halaman tidak ditemukan"</h1>
                            <p class="state-panel__desc">"Rute yang Anda tuju tidak tersedia di arsip Pita."</p>
                            <div class="state-panel__actions">
                                <A href="/" attr:class="btn btn--primary">"Kembali ke Beranda"</A>
                            </div>
                        </div>
                    }>
                        <Route path=path!("/") view=HomePage />
                        <Route path=path!("/cari") view=SearchPage />
                        <Route path=path!("/koleksi") view=LibraryPage />
                        <Route path=path!("/album/:id") view=AlbumDetailPage />
                        <Route path=path!("/artis/:id") view=ArtistDetailPage />
                        <Route path=path!("/playlist/:id") view=PlaylistDetailPage />
                        <Route path=path!("/unggah") view=UploadPage />
                        <Route path=path!("/masuk") view=AuthPage />
                    </Routes>
                </main>
                <MiniPlayerDock />
                <YoutubePanel />
                <QueueDrawer />
                <PlaylistPickerDrawer />
                <MobileBottomNav />
            </div>
        </Router>
    }
}
