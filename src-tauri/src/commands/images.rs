use std::path::PathBuf;

use tauri::State;

use super::run_blocking;
use crate::error::Result;
use crate::models::{
    DerivativeResult, ImageDetails, ImportReport, PaletteResult, UpdateImageDetailsInput,
};
use crate::services::image_service;
use crate::state::AppState;

/// Import images selected by the user or dropped onto the window. Processing
/// runs off the UI thread; per-file results are returned in the report.
#[tauri::command]
pub async fn import_images(
    state: State<'_, AppState>,
    paths: Vec<String>,
    collection_id: Option<String>,
    set_title: Option<String>,
) -> Result<ImportReport> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    run_blocking("import", move || {
        image_service::import_files_with_title(
            &db,
            storage.as_ref(),
            &paths,
            collection_id.as_deref(),
            set_title.as_deref(),
        )
    })
    .await
}

#[tauri::command]
pub async fn regenerate_image_palette(
    state: State<'_, AppState>,
    image_id: String,
) -> Result<PaletteResult> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    run_blocking("palette regeneration", move || {
        image_service::regenerate_palette(&db, storage.as_ref(), &image_id)
    })
    .await
}

#[tauri::command]
pub async fn regenerate_image_derivatives(
    state: State<'_, AppState>,
    image_id: String,
) -> Result<DerivativeResult> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    run_blocking("derivative regeneration", move || {
        image_service::regenerate_derivatives(&db, storage.as_ref(), &image_id)
    })
    .await
}

#[tauri::command]
pub async fn get_image_details(
    state: State<'_, AppState>,
    image_id: String,
) -> Result<ImageDetails> {
    let db = state.db.clone();
    run_blocking("image details", move || {
        image_service::get_image_details(&db, &image_id)
    })
    .await
}

#[tauri::command]
pub async fn update_image_details(
    state: State<'_, AppState>,
    image_id: String,
    input: UpdateImageDetailsInput,
) -> Result<ImageDetails> {
    let db = state.db.clone();
    run_blocking("update image details", move || {
        image_service::update_image_details(&db, &image_id, &input)
    })
    .await
}

#[tauri::command]
pub async fn delete_image(state: State<'_, AppState>, image_id: String) -> Result<()> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    run_blocking("delete image", move || {
        image_service::delete_image(&db, storage.as_ref(), &image_id)
    })
    .await
}

#[tauri::command]
pub async fn export_image(
    state: State<'_, AppState>,
    image_id: String,
    destination: String,
) -> Result<String> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    run_blocking("export image", move || {
        image_service::export_image(&db, storage.as_ref(), &image_id, &destination)
    })
    .await
}
