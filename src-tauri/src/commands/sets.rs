use std::path::PathBuf;

use tauri::State;

use super::run_blocking;
use crate::error::Result;
use crate::models::{
    GalleryImage, ImageSetDetails, ImportReport, UpdateImageSetInput,
};
use crate::services::{image_service, set_service};
use crate::state::AppState;

#[tauri::command]
pub async fn get_image_set_details(
    state: State<'_, AppState>,
    set_id: String,
) -> Result<ImageSetDetails> {
    let db = state.db.clone();
    run_blocking("image set details", move || {
        set_service::get_image_set_details(&db, &set_id)
    })
    .await
}

#[tauri::command]
pub async fn update_image_set_details(
    state: State<'_, AppState>,
    set_id: String,
    input: UpdateImageSetInput,
) -> Result<ImageSetDetails> {
    let db = state.db.clone();
    run_blocking("update image set details", move || {
        set_service::update_image_set_details(&db, &set_id, &input)
    })
    .await
}

#[tauri::command]
pub async fn rename_image_set(
    state: State<'_, AppState>,
    set_id: String,
    title: String,
) -> Result<ImageSetDetails> {
    let db = state.db.clone();
    run_blocking("rename image set", move || {
        set_service::rename_image_set(&db, &set_id, &title)
    })
    .await
}

#[tauri::command]
pub async fn set_image_set_cover(
    state: State<'_, AppState>,
    set_id: String,
    image_id: String,
) -> Result<ImageSetDetails> {
    let db = state.db.clone();
    run_blocking("set image set cover", move || {
        set_service::set_image_set_cover(&db, &set_id, &image_id)
    })
    .await
}

#[tauri::command]
pub async fn reorder_image_set(
    state: State<'_, AppState>,
    set_id: String,
    image_ids: Vec<String>,
) -> Result<ImageSetDetails> {
    let db = state.db.clone();
    run_blocking("reorder image set", move || {
        set_service::reorder_image_set(&db, &set_id, &image_ids)
    })
    .await
}

#[tauri::command]
pub async fn remove_image_from_set(
    state: State<'_, AppState>,
    set_id: String,
    image_id: String,
) -> Result<Option<ImageSetDetails>> {
    let db = state.db.clone();
    run_blocking("remove image from set", move || {
        set_service::remove_image_from_set(&db, &set_id, &image_id)
    })
    .await
}

#[tauri::command]
pub async fn delete_image_set(state: State<'_, AppState>, set_id: String) -> Result<()> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    run_blocking("delete image set", move || {
        set_service::delete_image_set(&db, storage.as_ref(), &set_id)
    })
    .await
}

#[tauri::command]
pub async fn set_image_set_favorite(
    state: State<'_, AppState>,
    set_id: String,
    favorite: bool,
) -> Result<GalleryImage> {
    let db = state.db.clone();
    run_blocking("set image set favorite", move || {
        set_service::set_image_set_favorite(&db, &set_id, favorite)
    })
    .await
}

#[tauri::command]
pub async fn move_image_set(
    state: State<'_, AppState>,
    set_id: String,
    collection_id: String,
    folder_id: Option<String>,
) -> Result<GalleryImage> {
    let db = state.db.clone();
    run_blocking("move image set", move || {
        set_service::move_image_set(&db, &set_id, &collection_id, folder_id.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn add_images_to_set(
    state: State<'_, AppState>,
    set_id: String,
    paths: Vec<String>,
) -> Result<ImportReport> {
    let db = state.db.clone();
    let storage = state.storage.clone();
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    run_blocking("add images to set", move || {
        image_service::import_files_into_set(&db, storage.as_ref(), &set_id, &paths)
    })
    .await
}
