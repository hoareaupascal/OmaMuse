use std::collections::BTreeSet;
use std::fs::{self, File};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use tempfile::tempdir;
use uuid::Uuid;

use omamuse_lib::database::repositories::images;
use omamuse_lib::error::AppError;
use omamuse_lib::models::{
    GalleryQuery, GalleryScope, NewImage, Tone,
};
use omamuse_lib::services::asset_service::{self, AssetVariant};
use omamuse_lib::services::{image_service, library_service};
use omamuse_lib::state::AppState;

fn setup() -> (tempfile::TempDir, AppState) {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize app state");
    (dir, state)
}

fn make_image(
    state: &AppState,
    collection_id: &str,
    folder_id: Option<&str>,
    hash_seed: &str,
) -> String {
    let mut hash = [b'0'; 64];
    let bytes = hash_seed.as_bytes();
    for (index, value) in bytes.iter().enumerate() {
        hash[index % 64] = *value;
    }
    let input = NewImage {
        collection_id: collection_id.to_string(),
        folder_id: folder_id.map(str::to_string),
        filename: format!("image-{hash_seed}.png"),
        title: Some(format!("Title {hash_seed}")),
        description: None,
        storage_key: format!("images/{}.png", Uuid::new_v4()),
        content_hash: String::from_utf8(hash.to_vec()).unwrap(),
        mime_type: "image/png".to_string(),
        format: "PNG".to_string(),
        file_size: 1024,
        width: 800,
        height: if hash_seed.len() % 2 == 0 { 600 } else { 1200 },
    };
    let created = state
        .db
        .with_conn(|conn| images::create(conn, &input))
        .expect("create image row");
    created.id
}

#[test]
fn collections_and_folders_manage_and_report_subtree_counts() {
    let (_dir, state) = setup();

    let ui = library_service::create_collection(&state.db, "UI").expect("create collection");
    assert_eq!(ui.name, "UI");
    assert_eq!(ui.image_count, 0);
    let empty = library_service::create_collection(&state.db, "Empty").expect("create empty");

    // Collection ordering: move Empty up before UI, then back down.
    let reordered = library_service::move_collection(&state.db, &empty.id, -1)
        .expect("move collection up");
    assert_eq!(reordered[0].id, empty.id);
    assert_eq!(reordered[1].id, ui.id);
    let reordered = library_service::move_collection(&state.db, &empty.id, 1)
        .expect("move collection down");
    assert_eq!(reordered[0].id, ui.id);
    assert_eq!(reordered[1].id, empty.id);
    assert!(matches!(
        library_service::move_collection(&state.db, &ui.id, 0).unwrap_err(),
        AppError::InvalidInput(_)
    ));

    let renamed = library_service::rename_collection(&state.db, &ui.id, "Interface").expect("rename");
    assert_eq!(renamed.name, "Interface");

    let root = library_service::create_folder(&state.db, &ui.id, None, "Root").expect("root folder");
    let child =
        library_service::create_folder(&state.db, &ui.id, Some(&root.id), "Child").expect("child");
    let grand = library_service::create_folder(&state.db, &ui.id, Some(&child.id), "Grand")
        .expect("grand");

    let _a_direct = make_image(&state, &ui.id, None, "a1");
    let _a_root = make_image(&state, &ui.id, Some(&root.id), "a2");
    let a_child = make_image(&state, &ui.id, Some(&child.id), "a3");
    let _a_grand = make_image(&state, &ui.id, Some(&grand.id), "a4");
    let empty_image = make_image(&state, &empty.id, None, "b1");

    let collections = library_service::list_collections(&state.db).expect("list collections");
    let by_name: std::collections::HashMap<&str, i64> =
        collections.iter().map(|c| (c.name.as_str(), c.image_count)).collect();
    assert_eq!(by_name.get("Interface"), Some(&4));
    assert_eq!(by_name.get("Empty"), Some(&1));

    let folders = library_service::list_folders(&state.db, &ui.id).expect("list folders");
    let counts: std::collections::HashMap<&str, i64> =
        folders.iter().map(|f| (f.name.as_str(), f.image_count)).collect();
    assert_eq!(counts.get("Root"), Some(&3)); // root + child + grand
    assert_eq!(counts.get("Child"), Some(&2)); // child + grand
    assert_eq!(counts.get("Grand"), Some(&1));

    let renamed_folder =
        library_service::rename_folder(&state.db, &grand.id, "Grand renamed").expect("rename folder");
    assert_eq!(renamed_folder.name, "Grand renamed");

    // Deleting a folder moves its own image to the collection root and
    // reparents children; images are never deleted.
    let summary = library_service::delete_folder(&state.db, &child.id).expect("delete child");
    assert_eq!(summary.moved_images, 1);
    assert_eq!(summary.reparented_folders, 1);
    let moved_child_image = state
        .db
        .with_conn(|conn| images::get(conn, &a_child))
        .expect("load moved image");
    assert_eq!(moved_child_image.folder_id, None);
    let folders_after = library_service::list_folders(&state.db, &ui.id).expect("list folders");
    let grand_after = folders_after
        .iter()
        .find(|folder| folder.id == grand.id)
        .expect("grand exists");
    assert_eq!(grand_after.parent_id.as_deref(), Some(root.id.as_str()));
    let root_after = folders_after
        .iter()
        .find(|folder| folder.id == root.id)
        .expect("root exists");
    assert_eq!(root_after.image_count, 2); // root image + grand image

    // Non-empty collection deletion is refused with a clear conflict.
    let err = library_service::delete_collection(&state.db, &empty.id).unwrap_err();
    assert!(matches!(err, AppError::Conflict(_)));
    assert!(err.to_string().contains("not empty"));

    // Moving the last image out makes the collection deletable.
    let moved = library_service::move_image(&state.db, &empty_image, &ui.id, None)
        .expect("move image");
    assert_eq!(moved.collection_id, ui.id);
    assert_eq!(moved.folder_id, None);
    library_service::delete_collection(&state.db, &empty.id).expect("delete empty collection");
    assert!(library_service::list_collections(&state.db)
        .expect("list")
        .iter()
        .all(|collection| collection.id != empty.id));

    // UI collection still contains images and folders, so deletion remains blocked.
    assert!(library_service::delete_collection(&state.db, &ui.id).is_err());
}

#[test]
fn gallery_queries_cover_scopes_pagination_subtrees_and_mutations() {
    let (_dir, state) = setup();
    let col_a = library_service::create_collection(&state.db, "A").expect("collection A");
    let col_b = library_service::create_collection(&state.db, "B").expect("collection B");
    let root = library_service::create_folder(&state.db, &col_a.id, None, "Root").expect("root");
    let child =
        library_service::create_folder(&state.db, &col_a.id, Some(&root.id), "Child").expect("child");
    let grand =
        library_service::create_folder(&state.db, &col_a.id, Some(&child.id), "Grand").expect("grand");
    let b_folder = library_service::create_folder(&state.db, &col_b.id, None, "BFolder").expect("bfolder");

    let img_direct = make_image(&state, &col_a.id, None, "a-direct");
    let img_root = make_image(&state, &col_a.id, Some(&root.id), "a-root");
    let img_child = make_image(&state, &col_a.id, Some(&child.id), "a-child");
    let img_grand = make_image(&state, &col_a.id, Some(&grand.id), "a-grand");
    let img_b = make_image(&state, &col_b.id, None, "b-direct");

    let all = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 0,
            limit: 100,
        },
    )
    .expect("all query");
    assert_eq!(all.total, 5);
    assert_eq!(all.items.len(), 5);
    let ids: BTreeSet<&str> = all.items.iter().map(|item| item.id.as_str()).collect();
    for expected in [&img_direct, &img_root, &img_child, &img_grand, &img_b] {
        assert!(ids.contains(expected.as_str()));
    }
    assert!(all.items.iter().all(|item| item.tone == Tone::Unknown));
    assert!(all.items.iter().all(|item| item.dominant_color.is_none()));
    assert!(all.items.iter().all(|item| item.aspect_ratio > 0.0));

    // Pagination: limit clamp and offsets.
    let page_one = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 0,
            limit: 2,
        },
    )
    .expect("page one");
    assert_eq!(page_one.items.len(), 2);
    assert_eq!(page_one.total, 5);
    assert_eq!(page_one.limit, 2);
    let page_two = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 2,
            limit: 2,
        },
    )
    .expect("page two");
    assert_eq!(page_two.items.len(), 2);
    let page_three = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 4,
            limit: 2,
        },
    )
    .expect("page three");
    assert_eq!(page_three.items.len(), 1);
    let clamped_low = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: -10,
            limit: 0,
        },
    )
    .expect("clamped low");
    assert_eq!(clamped_low.limit, 1);
    assert_eq!(clamped_low.offset, 0);
    assert_eq!(clamped_low.items.len(), 1);
    let clamped_high = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::All,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 0,
            limit: 1000,
        },
    )
    .expect("clamped high");
    assert_eq!(clamped_high.limit, 200);

    // Collections include images in folders; folder views include descendants.
    let collection_a = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Collection,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: Some(col_a.id.clone()),
            folder_id: None,
            offset: 0,
            limit: 100,
        },
    )
    .expect("collection A");
    assert_eq!(collection_a.total, 4);
    let root_view = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Folder,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: Some(root.id.clone()),
            offset: 0,
            limit: 100,
        },
    )
    .expect("root folder");
    let root_ids: BTreeSet<&str> = root_view.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(root_view.total, 3);
    assert_eq!(
        root_ids,
        [img_root.as_str(), img_child.as_str(), img_grand.as_str()]
            .into_iter()
            .collect()
    );
    let child_view = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Folder,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: Some(child.id.clone()),
            offset: 0,
            limit: 100,
        },
    )
    .expect("child folder");
    assert_eq!(child_view.total, 2);
    let grand_view = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Folder,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: Some(grand.id.clone()),
            offset: 0,
            limit: 100,
        },
    )
    .expect("grand folder");
    assert_eq!(grand_view.total, 1);

    // Missing required IDs are rejected.
    assert!(matches!(
        library_service::list_gallery_images(
            &state.db,
            &GalleryQuery {
                scope: GalleryScope::Collection,
                filters: Default::default(),
                sort: Default::default(),
                collection_id: None,
                folder_id: None,
                offset: 0,
                limit: 10,
            },
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        library_service::list_gallery_images(
            &state.db,
            &GalleryQuery {
                scope: GalleryScope::Folder,
                filters: Default::default(),
                sort: Default::default(),
                collection_id: None,
                folder_id: None,
                offset: 0,
                limit: 10,
            },
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));

    // Favorites toggle and favorites view.
    let favorite = library_service::set_image_favorite(&state.db, &img_root, true).expect("favorite");
    assert!(favorite.is_favorite);
    let favorites = library_service::list_gallery_images(
        &state.db,
        &GalleryQuery {
            scope: GalleryScope::Favorites,
            filters: Default::default(),
            sort: Default::default(),
            collection_id: None,
            folder_id: None,
            offset: 0,
            limit: 100,
        },
    )
    .expect("favorites");
    assert_eq!(favorites.total, 1);
    assert_eq!(favorites.items[0].id, img_root);
    let unfavorite =
        library_service::set_image_favorite(&state.db, &img_root, false).expect("unfavorite");
    assert!(!unfavorite.is_favorite);

    // Move between folders/collections, including rejection of mismatched targets.
    assert!(matches!(
        library_service::move_image(&state.db, &img_child, &col_b.id, Some(&root.id)).unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        library_service::move_image(&state.db, &img_child, "missing-collection", None).unwrap_err(),
        AppError::NotFound(_)
    ));
    let moved = library_service::move_image(&state.db, &img_child, &col_b.id, Some(&b_folder.id))
        .expect("move to B folder");
    assert_eq!(moved.collection_id, col_b.id);
    assert_eq!(moved.folder_id.as_deref(), Some(b_folder.id.as_str()));
    let moved_back =
        library_service::move_image(&state.db, &img_child, &col_a.id, None).expect("move back");
    assert_eq!(moved_back.collection_id, col_a.id);
    assert_eq!(moved_back.folder_id, None);
}

#[test]
fn asset_service_serves_derivatives_and_originals_safely() {
    let (_dir, state) = setup();
    let source_dir = tempdir().expect("source");
    let source = source_dir.path().join("pixel.png");
    let mut buffer = RgbaImage::new(4, 4);
    for pixel in buffer.pixels_mut() {
        *pixel = Rgba([200, 120, 40, 255]);
    }
    let mut file = File::create(&source).expect("create png");
    DynamicImage::ImageRgba8(buffer)
        .write_to(&mut file, ImageFormat::Png)
        .expect("write png");
    drop(file);
    let original_bytes = fs::read(&source).expect("read source");

    let report = image_service::import_files(
        &state.db,
        state.storage.as_ref(),
        std::slice::from_ref(&source),
        None,
    )
    .expect("import");
    assert_eq!(report.imported, 1, "report: {report:?}");
    let image_id = report.items[0].image_id.clone().expect("image id");

    let thumb = asset_service::load_asset(
        &state.db,
        state.storage.as_ref(),
        &image_id,
        AssetVariant::Thumbnail,
    )
    .expect("thumbnail bytes");
    assert_eq!(thumb.content_type, "image/webp");
    assert_eq!(&thumb.bytes[0..4], b"RIFF");
    assert_eq!(&thumb.bytes[8..12], b"WEBP");
    let thumb_path = state
        .storage
        .resolve_derivative(
            &image_id,
            omamuse_lib::storage::DerivativeKind::Thumbnail,
        )
        .expect("resolve")
        .expect("exists");
    assert_eq!(thumb.bytes, fs::read(thumb_path).expect("read thumbnail"));

    let preview = asset_service::load_asset(
        &state.db,
        state.storage.as_ref(),
        &image_id,
        AssetVariant::Preview,
    )
    .expect("preview bytes");
    assert_eq!(preview.content_type, "image/webp");
    assert_eq!(&preview.bytes[0..4], b"RIFF");

    let original = asset_service::load_asset(
        &state.db,
        state.storage.as_ref(),
        &image_id,
        AssetVariant::Original,
    )
    .expect("original bytes");
    assert_eq!(original.content_type, "image/png");
    assert_eq!(original.bytes, original_bytes);

    assert!(matches!(
        asset_service::load_asset(
            &state.db,
            state.storage.as_ref(),
            "not-a-uuid",
            AssetVariant::Thumbnail,
        )
        .unwrap_err(),
        AppError::InvalidInput(_)
    ));
    assert!(matches!(
        asset_service::load_asset(
            &state.db,
            state.storage.as_ref(),
            &Uuid::new_v4().to_string(),
            AssetVariant::Thumbnail,
        )
        .unwrap_err(),
        AppError::NotFound(_)
    ));

    // Missing derivative is reported as not found after deletion.
    assert!(state
        .storage
        .delete_key(&format!("thumbnails/{image_id}.webp"))
        .expect("delete thumb"));
    assert!(matches!(
        asset_service::load_asset(
            &state.db,
            state.storage.as_ref(),
            &image_id,
            AssetVariant::Thumbnail,
        )
        .unwrap_err(),
        AppError::NotFound(_)
    ));
}
