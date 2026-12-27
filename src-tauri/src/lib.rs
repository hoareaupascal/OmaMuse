//! Native shell for OmaMuse.
//!
//! Phase 1 exposes the read-only Omarchy theme/font adapter in [`omarchy`].
//! Phase 2 adds SQLite, migrations, repositories and managed filesystem
//! storage. Phase 3 adds local image importing and processing services in
//! [`services`]. Phase 4 adds library queries/navigation commands and the
//! local `omamuse://` asset protocol in [`protocol`].

pub mod commands;
pub mod database;
pub mod error;
pub mod models;
pub mod omarchy;
pub mod protocol;
pub mod services;
pub mod state;
pub mod storage;

use tauri::Manager;

use crate::error::AppError;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("omamuse", |ctx, request| {
            protocol::handle_asset_request(ctx, request)
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(|err| {
                AppError::Storage(format!("cannot locate app data directory: {err}"))
            })?;
            let state = AppState::initialize(&data_dir)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            omarchy::omarchy_palette,
            omarchy::omarchy_theme_revision,
            omarchy::omarchy_font,
            commands::images::import_images,
            commands::images::regenerate_image_palette,
            commands::images::regenerate_image_derivatives,
            commands::images::get_image_details,
            commands::images::update_image_details,
            commands::images::delete_image,
            commands::images::export_image,
            commands::sets::get_image_set_details,
            commands::sets::update_image_set_details,
            commands::sets::rename_image_set,
            commands::sets::set_image_set_cover,
            commands::sets::reorder_image_set,
            commands::sets::remove_image_from_set,
            commands::sets::delete_image_set,
            commands::sets::set_image_set_favorite,
            commands::sets::move_image_set,
            commands::sets::add_images_to_set,
            commands::library::list_collections,
            commands::library::create_collection,
            commands::library::rename_collection,
            commands::library::move_collection,
            commands::library::delete_collection,
            commands::library::list_folders,
            commands::library::create_folder,
            commands::library::rename_folder,
            commands::library::move_folder,
            commands::library::delete_folder,
            commands::library::list_library_images,
            commands::library::get_filter_facets,
            commands::library::list_tags,
            commands::library::create_tag,
            commands::library::rename_tag,
            commands::library::delete_tag,
            commands::library::set_image_favorite,
            commands::library::move_image
        ])
        .run(tauri::generate_context!())
        .expect("error while running OmaMuse");
}
