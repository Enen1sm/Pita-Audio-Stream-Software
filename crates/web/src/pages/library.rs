//! Library page covering Playlists, Favorites, and Play History tabs with WAI-ARIA keyboard support.
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;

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
    let section = RwSignal::new(LibrarySection::Playlist);
    let tab_refs: [NodeRef<html::Button>; 3] = [NodeRef::new(), NodeRef::new(), NodeRef::new()];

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

    view! {
        <section aria-labelledby="library-title">
            <div class="page-header">
                <div>
                    <h1 id="library-title" class="page-title">"Koleksi Saya"</h1>
                    <p class="page-subtitle">
                        "Kelola playlist pribadi, lagu favorit, dan riwayat putar Anda."
                    </p>
                </div>
                <A href="/masuk" attr:class="btn btn--secondary">"Masuk ke Akun"</A>
            </div>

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
                <div class="state-panel">
                    <h2 class="state-panel__title">
                        {move || match section.get() {
                            LibrarySection::Playlist => "Belum ada playlist tersimpan",
                            LibrarySection::Favorit => "Belum ada lagu favorit",
                            LibrarySection::Riwayat => "Riwayat putar masih kosong",
                        }}
                    </h2>
                    <p class="state-panel__desc">
                        {move || match section.get() {
                            LibrarySection::Playlist => "Susun daftar lagu pilihan Anda di sini setelah katalog tersedia.",
                            LibrarySection::Favorit => "Tandai lagu yang Anda sukai dari daftar putar untuk akses cepat.",
                            LibrarySection::Riwayat => "Lagu yang selesai atau baru Anda dengarkan akan tercatat di sini.",
                        }}
                    </p>
                    <div class="state-panel__actions">
                        <A href="/" attr:class="btn btn--secondary">"Kembali ke Beranda"</A>
                    </div>
                </div>
            </div>
        </section>
    }
}
