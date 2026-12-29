//! Persistent top bar (desktop) and bottom navigation (mobile) following Option C.
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};
use pita_shared::validation::encode_query_component;

use crate::components::icons::{HomeIcon, LibraryIcon, SearchIcon, TapeSpoolIcon, UploadIcon};
use crate::state::auth::AuthState;

#[component]
pub fn TopNavBar() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let location = use_location();
    let navigate = use_navigate();
    let query = RwSignal::new(String::new());

    let is_active = move |prefix: &str| {
        let path = location.pathname.get();
        if prefix == "/" {
            path == "/"
        } else {
            path.starts_with(prefix)
        }
    };

    let on_search_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let q = query.get_untracked();
        let trimmed = q.trim();
        if trimmed.is_empty() {
            navigate("/cari", Default::default());
        } else {
            let encoded = encode_query_component(trimmed);
            navigate(&format!("/cari?q={encoded}"), Default::default());
        }
    };

    view! {
        <header class="topbar">
            <div class="topbar-inner">
                <A href="/" attr:class="brand-mark" attr:aria-label="Beranda Pita">
                    <TapeSpoolIcon class="brand-spool" />
                    <span>"Pita"</span>
                </A>

                <nav class="desktop-nav" aria-label="Navigasi utama">
                    <A
                        href="/"
                        attr:class="nav-link"
                        attr:aria-current=move || if is_active("/") { Some("page") } else { None }
                    >
                        <HomeIcon />
                        <span>"Beranda"</span>
                    </A>
                    <A
                        href="/cari"
                        attr:class="nav-link"
                        attr:aria-current=move || if is_active("/cari") { Some("page") } else { None }
                    >
                        <SearchIcon />
                        <span>"Pencarian"</span>
                    </A>
                    <A
                        href="/koleksi"
                        attr:class="nav-link"
                        attr:aria-current=move || if is_active("/koleksi") { Some("page") } else { None }
                    >
                        <LibraryIcon />
                        <span>"Koleksi"</span>
                    </A>
                </nav>

                <div class="topbar-actions">
                    <form class="quick-search-form" role="search" on:submit=on_search_submit>
                        <label class="sr-only" for="topbar-search">"Cari lagu, album, atau artis"</label>
                        <div class="search-input-wrap">
                            <SearchIcon class="search-input-icon" />
                            <input
                                id="topbar-search"
                                class="text-input text-input--with-icon"
                                type="search"
                                placeholder="Cari katalog…"
                                prop:value=move || query.get()
                                on:input=move |ev| query.set(event_target_value(&ev))
                            />
                        </div>
                    </form>
                    <A
                        href="/unggah"
                        attr:class=move || {
                            if is_active("/unggah") {
                                "btn btn--secondary topbar-action-upload nav-action-active"
                            } else {
                                "btn btn--secondary topbar-action-upload"
                            }
                        }
                        attr:aria-current=move || if is_active("/unggah") { Some("page") } else { None }
                    >
                        <UploadIcon />
                        <span>"Unggah"</span>
                    </A>
                    <A
                        href="/masuk"
                        attr:class=move || {
                            let is_logged_in = auth.user.get().is_some();
                            let active = is_active("/masuk");
                            match (is_logged_in, active) {
                                (true, true) => "btn btn--secondary topbar-user-pill nav-action-active",
                                (true, false) => "btn btn--secondary topbar-user-pill",
                                (false, true) => "btn btn--primary nav-action-active",
                                (false, false) => "btn btn--primary",
                            }
                        }
                        attr:aria-current=move || if is_active("/masuk") { Some("page") } else { None }
                    >
                        <span class="topbar-user-label">
                            {move || {
                                auth.user
                                    .get()
                                    .map(|u| u.display_name)
                                    .unwrap_or_else(|| "Masuk".to_string())
                            }}
                        </span>
                    </A>
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn MobileBottomNav() -> impl IntoView {
    let location = use_location();

    let is_active = move |prefix: &str| {
        let path = location.pathname.get();
        if prefix == "/" {
            path == "/"
        } else {
            path.starts_with(prefix)
        }
    };

    view! {
        <nav class="bottom-nav" aria-label="Navigasi seluler">
            <A
                href="/"
                attr:class="bottom-nav-link"
                attr:aria-current=move || if is_active("/") { Some("page") } else { None }
            >
                <HomeIcon />
                <span>"Beranda"</span>
            </A>
            <A
                href="/cari"
                attr:class="bottom-nav-link"
                attr:aria-current=move || if is_active("/cari") { Some("page") } else { None }
            >
                <SearchIcon />
                <span>"Cari"</span>
            </A>
            <A
                href="/koleksi"
                attr:class="bottom-nav-link"
                attr:aria-current=move || if is_active("/koleksi") { Some("page") } else { None }
            >
                <LibraryIcon />
                <span>"Koleksi"</span>
            </A>
            <A
                href="/unggah"
                attr:class="bottom-nav-link"
                attr:aria-current=move || if is_active("/unggah") { Some("page") } else { None }
            >
                <UploadIcon />
                <span>"Unggah"</span>
            </A>
        </nav>
    }
}
