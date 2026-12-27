//! Album and Artist detail route scaffolds.
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;

#[component]
pub fn AlbumDetailPage() -> impl IntoView {
    let params = use_params_map();
    let album_id = move || params.get().get("id").unwrap_or_default();

    view! {
        <section aria-labelledby="album-title">
            <div class="page-header">
                <div>
                    <h1 id="album-title" class="page-title">"Detail Album"</h1>
                    <p class="page-subtitle">"Rilisan dan daftar lagu beserta keterangan lisensinya."</p>
                </div>
                <A href="/" attr:class="btn btn--secondary">"Kembali ke Beranda"</A>
            </div>
            <div class="state-panel">
                <h2 class="state-panel__title">"Rincian album belum dimuat"</h2>
                <p class="state-panel__desc">
                    {move || format!("Data lengkap untuk rilisan \"{}\" akan tampil di halaman ini.", album_id())}
                </p>
            </div>
        </section>
    }
}

#[component]
pub fn ArtistDetailPage() -> impl IntoView {
    let params = use_params_map();
    let artist_id = move || params.get().get("id").unwrap_or_default();

    view! {
        <section aria-labelledby="artist-title">
            <div class="page-header">
                <div>
                    <h1 id="artist-title" class="page-title">"Profil Artis"</h1>
                    <p class="page-subtitle">"Diskografi dan katalog karya dari pencipta terkait."</p>
                </div>
                <A href="/" attr:class="btn btn--secondary">"Kembali ke Beranda"</A>
            </div>
            <div class="state-panel">
                <h2 class="state-panel__title">"Profil artis belum dimuat"</h2>
                <p class="state-panel__desc">
                    {move || format!("Daftar lagu dan album untuk \"{}\" akan tampil di halaman ini.", artist_id())}
                </p>
            </div>
        </section>
    }
}
