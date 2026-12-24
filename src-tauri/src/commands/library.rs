use tauri::State;

use super::run_blocking;
use crate::error::Result;
use crate::models::{
    CollectionSummary, FilterFacets, FolderDeleteSummary, FolderSummary, GalleryImage, GalleryPage,
    GalleryQuery, TagListEntry,
};
use crate::services::library_service;
use crate::state::AppState;

#[tauri::command]
pub async fn list_collections(state: State<'_, AppState>) -> Result<Vec<CollectionSummary>> {
    let db = state.db.clone();
    run_blocking("list collections", move || {
        library_service::list_collections(&db)
    })
    .await
}

#[tauri::command]
pub async fn create_collection(
    state: State<'_, AppState>,
    name: String,
) -> Result<CollectionSummary> {
    let db = state.db.clone();
    run_blocking("create collection", move || {
        library_service::create_collection(&db, &name)
    })
    .await
}

#[tauri::command]
pub async fn rename_collection(
    state: State<'_, AppState>,
    collection_id: String,
    name: String,
) -> Result<CollectionSummary> {
    let db = state.db.clone();
    run_blocking("rename collection", move || {
        library_service::rename_collection(&db, &collection_id, &name)
    })
    .await
}

#[tauri::command]
pub async fn move_collection(
    state: State<'_, AppState>,
    collection_id: String,
    direction: i64,
) -> Result<Vec<CollectionSummary>> {
    let db = state.db.clone();
    run_blocking("move collection", move || {
        library_service::move_collection(&db, &collection_id, direction)
    })
    .await
}

#[tauri::command]
pub async fn delete_collection(
    state: State<'_, AppState>,
    collection_id: String,
) -> Result<()> {
    let db = state.db.clone();
    run_blocking("delete collection", move || {
        library_service::delete_collection(&db, &collection_id)
    })
    .await
}

#[tauri::command]
pub async fn list_folders(
    state: State<'_, AppState>,
    collection_id: String,
) -> Result<Vec<FolderSummary>> {
    let db = state.db.clone();
    run_blocking("list folders", move || {
        library_service::list_folders(&db, &collection_id)
    })
    .await
}

#[tauri::command]
pub async fn create_folder(
    state: State<'_, AppState>,
    collection_id: String,
    parent_id: Option<String>,
    name: String,
) -> Result<FolderSummary> {
    let db = state.db.clone();
    run_blocking("create folder", move || {
        library_service::create_folder(&db, &collection_id, parent_id.as_deref(), &name)
    })
    .await
}

#[tauri::command]
pub async fn rename_folder(
    state: State<'_, AppState>,
    folder_id: String,
    name: String,
) -> Result<FolderSummary> {
    let db = state.db.clone();
    run_blocking("rename folder", move || {
        library_service::rename_folder(&db, &folder_id, &name)
    })
    .await
}

#[tauri::command]
pub async fn move_folder(
    state: State<'_, AppState>,
    folder_id: String,
    parent_id: Option<String>,
) -> Result<FolderSummary> {
    let db = state.db.clone();
    run_blocking("move folder", move || {
        library_service::move_folder(&db, &folder_id, parent_id.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn delete_folder(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<FolderDeleteSummary> {
    let db = state.db.clone();
    run_blocking("delete folder", move || {
        library_service::delete_folder(&db, &folder_id)
    })
    .await
}

#[tauri::command]
pub async fn list_library_images(
    state: State<'_, AppState>,
    query: GalleryQuery,
) -> Result<GalleryPage> {
    let db = state.db.clone();
    run_blocking("list library images", move || {
        library_service::list_gallery_images(&db, &query)
    })
    .await
}

#[tauri::command]
pub async fn get_filter_facets(state: State<'_, AppState>) -> Result<FilterFacets> {
    let db = state.db.clone();
    run_blocking("filter facets", move || library_service::get_filter_facets(&db)).await
}

#[tauri::command]
pub async fn list_tags(state: State<'_, AppState>) -> Result<Vec<TagListEntry>> {
    let db = state.db.clone();
    run_blocking("list tags", move || library_service::list_tags(&db)).await
}

#[tauri::command]
pub async fn create_tag(state: State<'_, AppState>, name: String) -> Result<TagListEntry> {
    let db = state.db.clone();
    run_blocking("create tag", move || library_service::create_tag(&db, &name)).await
}

#[tauri::command]
pub async fn rename_tag(
    state: State<'_, AppState>,
    tag_id: String,
    name: String,
) -> Result<TagListEntry> {
    let db = state.db.clone();
    run_blocking("rename tag", move || {
        library_service::rename_tag(&db, &tag_id, &name)
    })
    .await
}

#[tauri::command]
pub async fn delete_tag(state: State<'_, AppState>, tag_id: String) -> Result<()> {
    let db = state.db.clone();
    run_blocking("delete tag", move || {
        library_service::delete_tag(&db, &tag_id)
    })
    .await
}

#[tauri::command]
pub async fn set_image_favorite(
    state: State<'_, AppState>,
    image_id: String,
    favorite: bool,
) -> Result<GalleryImage> {
    let db = state.db.clone();
    run_blocking("set favorite", move || {
        library_service::set_image_favorite(&db, &image_id, favorite)
    })
    .await
}

#[tauri::command]
pub async fn move_image(
    state: State<'_, AppState>,
    image_id: String,
    collection_id: String,
    folder_id: Option<String>,
) -> Result<GalleryImage> {
    let db = state.db.clone();
    run_blocking("move image", move || {
        library_service::move_image(&db, &image_id, &collection_id, folder_id.as_deref())
    })
    .await
}
