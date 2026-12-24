use std::collections::BTreeSet;

use rusqlite::params;
use tempfile::tempdir;
use uuid::Uuid;

use omamuse_lib::database::repositories::{images, metadata, tags};
use omamuse_lib::error::AppError;
use omamuse_lib::models::{
    GalleryFilters, GalleryPage, GalleryQuery, GalleryScope, GallerySort, ImageMetadataInput,
    NewImage, Tone, UpdateImageDetailsInput,
};
use omamuse_lib::services::{image_service, library_service};
use omamuse_lib::state::AppState;

struct Fixture {
    col_a: String,
    col_b: String,
    root: String,
    child: String,
    img1: String,
    img2: String,
    img3: String,
    img4: String,
}

struct ImageSpec<'a> {
    filename: &'a str,
    title: &'a str,
    description: Option<&'a str>,
    width: i64,
    height: i64,
    format: &'a str,
    mime: &'a str,
    file_size: i64,
    tone: Tone,
    dominant: &'a str,
    visual_theme: &'a str,
    design_scheme: &'a str,
    tag_names: &'a [&'a str],
    collection_id: &'a str,
    folder_id: Option<&'a str>,
    favorite: bool,
    created_at: &'a str,
    updated_at: &'a str,
}

fn create_image(state: &AppState, seed: &str, spec: &ImageSpec<'_>) -> String {
    let id = Uuid::new_v4().to_string();
    let extension = match spec.format {
        "JPEG" => "jpg",
        "PNG" => "png",
        "WEBP" => "webp",
        "GIF" => "gif",
        _ => "bin",
    };
    let input = NewImage {
        collection_id: spec.collection_id.to_string(),
        folder_id: spec.folder_id.map(str::to_string),
        filename: spec.filename.to_string(),
        title: Some(spec.title.to_string()),
        description: spec.description.map(str::to_string),
        storage_key: format!("images/{id}.{extension}"),
        content_hash: format!("{:0>64}", seed),
        mime_type: spec.mime.to_string(),
        format: spec.format.to_string(),
        file_size: spec.file_size,
        width: spec.width,
        height: spec.height,
    };
    let metadata_input = ImageMetadataInput {
        tone: spec.tone,
        dominant_color: Some(spec.dominant.to_string()),
        visual_theme: Some(spec.visual_theme.to_string()),
        design_scheme: Some(spec.design_scheme.to_string()),
        exif_json: None,
    };

    state
        .db
        .with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            images::create_with_id(&tx, &id, &input)?;
            metadata::create(&tx, &id, &metadata_input)?;
            for name in spec.tag_names {
                let tag = match tags::find_by_name(&tx, name)? {
                    Some(existing) => existing,
                    None => tags::create(&tx, name)?,
                };
                tags::attach(&tx, &id, &tag.id)?;
            }
            tx.execute(
                "UPDATE images SET created_at = ?1, updated_at = ?2, is_favorite = ?3 WHERE id = ?4",
                params![
                    spec.created_at,
                    spec.updated_at,
                    if spec.favorite { 1 } else { 0 },
                    id
                ],
            )?;
            tx.commit()?;
            Ok(())
        })
        .expect("create fixture image");
    id
}

fn seed(state: &AppState) -> Fixture {
    let col_a = library_service::create_collection(&state.db, "A").expect("collection A").id;
    let col_b = library_service::create_collection(&state.db, "B").expect("collection B").id;
    let root = library_service::create_folder(&state.db, &col_a, None, "Root")
        .expect("root")
        .id;
    let child = library_service::create_folder(&state.db, &col_a, Some(&root), "Child")
        .expect("child")
        .id;

    let img1 = create_image(
        state,
        "img1",
        &ImageSpec {
            filename: "sunset.jpg",
            title: "Sunset over mountains",
            description: Some("Warm orange landscape"),
            width: 1920,
            height: 1080,
            format: "JPEG",
            mime: "image/jpeg",
            file_size: 500_000,
            tone: Tone::Light,
            dominant: "#F59E0B",
            visual_theme: "Nature",
            design_scheme: "Warm",
            tag_names: &["Warm", "Landscape"],
            collection_id: &col_a,
            folder_id: Some(&root),
            favorite: true,
            created_at: "2024-01-01T00:00:00.000Z",
            updated_at: "2024-03-01T00:00:00.000Z",
        },
    );
    let img2 = create_image(
        state,
        "img2",
        &ImageSpec {
            filename: "ui-dark.png",
            title: "Dark Dashboard",
            description: Some("Admin interface"),
            width: 3840,
            height: 2160,
            format: "PNG",
            mime: "image/png",
            file_size: 1_200_000,
            tone: Tone::Dark,
            dominant: "#0E1720",
            visual_theme: "UI",
            design_scheme: "Nord",
            tag_names: &["Dark UI", "Minimalist"],
            collection_id: &col_a,
            folder_id: Some(&child),
            favorite: false,
            created_at: "2024-02-01T00:00:00.000Z",
            updated_at: "2024-02-01T00:00:00.000Z",
        },
    );
    let img3 = create_image(
        state,
        "img3",
        &ImageSpec {
            filename: "minimal.webp",
            title: "Minimal Poster",
            description: None,
            width: 800,
            height: 1200,
            format: "WEBP",
            mime: "image/webp",
            file_size: 90_000,
            tone: Tone::Light,
            dominant: "#E2E8F0",
            visual_theme: "UI",
            design_scheme: "Minimal",
            tag_names: &["Minimalist"],
            collection_id: &col_b,
            folder_id: None,
            favorite: true,
            created_at: "2024-03-01T00:00:00.000Z",
            updated_at: "2024-04-01T00:00:00.000Z",
        },
    );
    let img4 = create_image(
        state,
        "img4",
        &ImageSpec {
            filename: "vector.gif",
            title: "Retro Animation",
            description: Some("Loops"),
            width: 640,
            height: 480,
            format: "GIF",
            mime: "image/gif",
            file_size: 10_000,
            tone: Tone::Mixed,
            dominant: "#84CC16",
            visual_theme: "Motion",
            design_scheme: "Retro",
            tag_names: &["Warm"],
            collection_id: &col_a,
            folder_id: None,
            favorite: false,
            created_at: "2024-04-01T00:00:00.000Z",
            updated_at: "2024-01-01T00:00:00.000Z",
        },
    );

    Fixture {
        col_a,
        col_b,
        root,
        child,
        img1,
        img2,
        img3,
        img4,
    }
}

fn base_query(scope: GalleryScope) -> GalleryQuery {
    GalleryQuery {
        scope,
        collection_id: None,
        folder_id: None,
        filters: GalleryFilters::default(),
        sort: GallerySort::Recent,
        offset: 0,
        limit: 100,
    }
}

fn run(state: &AppState, query: &GalleryQuery) -> GalleryPage {
    library_service::list_gallery_images(&state.db, query).expect("gallery query")
}

fn id_set(page: &GalleryPage) -> BTreeSet<&str> {
    page.items.iter().map(|item| item.id.as_str()).collect()
}

fn assert_ids(page: &GalleryPage, expected: &[&str]) {
    let expected: BTreeSet<&str> = expected.iter().copied().collect();
    assert_eq!(id_set(page), expected);
}

fn ordered_ids(page: &GalleryPage) -> Vec<&str> {
    page.items.iter().map(|item| item.id.as_str()).collect()
}

#[test]
fn search_matches_title_filename_description_and_tags_with_escaping_and_and_terms() {
    let (_dir, state) = tempdir_state();
    let fx = seed(&state);

    let all = run(&state, &base_query(GalleryScope::All));
    assert_eq!(all.total, 4);

    let mut q = base_query(GalleryScope::All);
    q.filters.search = Some("sunset".to_string());
    assert_ids(&run(&state, &q), &[&fx.img1]);

    q.filters.search = Some("ui-dark".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);

    q.filters.search = Some("dashboard".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);

    q.filters.search = Some("admin".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);

    q.filters.search = Some("MINIMALIST".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2, &fx.img3]);

    q.filters.search = Some("warm".to_string());
    assert_ids(&run(&state, &q), &[&fx.img1, &fx.img4]);

    // Multiple whitespace-separated terms are ANDed across fields/tags.
    q.filters.search = Some("warm orange".to_string());
    assert_ids(&run(&state, &q), &[&fx.img1]);

    q.filters.search = Some("   ".to_string());
    assert_eq!(run(&state, &q).total, 4);

    // LIKE wildcards are escaped as literal characters.
    q.filters.search = Some("%".to_string());
    assert_eq!(run(&state, &q).total, 0);
    q.filters.search = Some("_".to_string());
    assert_eq!(run(&state, &q).total, 0);
}

#[test]
fn filters_cover_formats_tones_colors_themes_schemes_resolution_tags_and_combinations() {
    let (_dir, state) = tempdir_state();
    let fx = seed(&state);

    let mut q = base_query(GalleryScope::All);
    q.filters.format = Some("PNG".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.format = Some("png".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.format = Some("WEBP".to_string());
    assert_ids(&run(&state, &q), &[&fx.img3]);
    q.filters.format = None;

    q.filters.tone = Some("dark".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.tone = Some("light".to_string());
    assert_ids(&run(&state, &q), &[&fx.img1, &fx.img3]);
    q.filters.tone = Some("mixed".to_string());
    assert_ids(&run(&state, &q), &[&fx.img4]);
    q.filters.tone = Some("unknown".to_string());
    assert_eq!(run(&state, &q).total, 0);
    q.filters.tone = None;

    q.filters.dominant_color = Some("#0E1720".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.dominant_color = Some("not-a-color".to_string());
    assert!(matches!(
        library_service::list_gallery_images(&state.db, &q).unwrap_err(),
        AppError::InvalidInput(_)
    ));
    q.filters.dominant_color = None;

    q.filters.visual_theme = Some("UI".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2, &fx.img3]);
    q.filters.visual_theme = Some("ui".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2, &fx.img3]);
    q.filters.visual_theme = None;

    q.filters.design_scheme = Some("Nord".to_string());
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.design_scheme = None;

    q.filters.min_long_edge = Some(3840);
    assert_ids(&run(&state, &q), &[&fx.img2]);
    q.filters.min_long_edge = Some(1920);
    assert_ids(&run(&state, &q), &[&fx.img1, &fx.img2]);
    q.filters.min_long_edge = Some(1200);
    assert_ids(&run(&state, &q), &[&fx.img1, &fx.img2, &fx.img3]);
    q.filters.min_long_edge = Some(100);
    assert_eq!(run(&state, &q).total, 4);
    q.filters.min_long_edge = Some(0);
    assert_eq!(run(&state, &q).total, 4);
    q.filters.min_long_edge = None;

    let minimalist = state
        .db
        .with_conn(|conn| {
            Ok(tags::find_by_name(conn, "Minimalist")?.expect("tag exists").id)
        })
        .expect("find tag");
    q.filters.tag_id = Some(minimalist.clone());
    assert_ids(&run(&state, &q), &[&fx.img2, &fx.img3]);

    q.filters.tag_id = Some("missing-tag".to_string());
    assert_eq!(run(&state, &q).total, 0);
    q.filters.tag_id = None;

    // Favorites scope combines with attribute filters.
    let mut favorites = base_query(GalleryScope::Favorites);
    assert_ids(&run(&state, &favorites), &[&fx.img1, &fx.img3]);
    favorites.filters.format = Some("WEBP".to_string());
    assert_ids(&run(&state, &favorites), &[&fx.img3]);
    favorites.filters.format = None;
    favorites.filters.tag_id = Some(minimalist.clone());
    assert_ids(&run(&state, &favorites), &[&fx.img3]);
    favorites.filters.tag_id = None;

    // Collection and folder-scope queries combine with filters.
    let mut col_a = base_query(GalleryScope::Collection);
    col_a.collection_id = Some(fx.col_a.clone());
    assert_ids(&run(&state, &col_a), &[&fx.img1, &fx.img2, &fx.img4]);
    col_a.filters.tone = Some("light".to_string());
    assert_ids(&run(&state, &col_a), &[&fx.img1]);
    col_a.filters.tone = None;

    let mut root_folder = base_query(GalleryScope::Folder);
    root_folder.folder_id = Some(fx.root.clone());
    assert_ids(&run(&state, &root_folder), &[&fx.img1, &fx.img2]);
    root_folder.filters.format = Some("PNG".to_string());
    assert_ids(&run(&state, &root_folder), &[&fx.img2]);

    let mut child_folder = base_query(GalleryScope::Folder);
    child_folder.folder_id = Some(fx.child.clone());
    assert_ids(&run(&state, &child_folder), &[&fx.img2]);

    // Many filters combined with search still narrow to the matching image.
    q.filters = GalleryFilters {
        search: Some("dashboard".to_string()),
        format: Some("PNG".to_string()),
        tone: Some("dark".to_string()),
        dominant_color: Some("#0e1720".to_string()),
        visual_theme: Some("UI".to_string()),
        design_scheme: Some("Nord".to_string()),
        min_long_edge: Some(3840),
        tag_id: Some(minimalist),
    };
    assert_ids(&run(&state, &q), &[&fx.img2]);
    assert_eq!(run(&state, &q).total, 1);
}

#[test]
fn sorting_and_pagination_cover_all_sort_modes() {
    let (_dir, state) = tempdir_state();
    let fx = seed(&state);

    let mut q = base_query(GalleryScope::All);
    q.sort = GallerySort::Recent;
    assert_eq!(
        ordered_ids(&run(&state, &q)),
        vec![fx.img4.as_str(), fx.img3.as_str(), fx.img2.as_str(), fx.img1.as_str()]
    );

    q.sort = GallerySort::Modified;
    assert_eq!(
        ordered_ids(&run(&state, &q)),
        vec![fx.img3.as_str(), fx.img1.as_str(), fx.img2.as_str(), fx.img4.as_str()]
    );

    q.sort = GallerySort::Filename;
    assert_eq!(
        ordered_ids(&run(&state, &q)),
        vec![fx.img3.as_str(), fx.img1.as_str(), fx.img2.as_str(), fx.img4.as_str()]
    );

    q.sort = GallerySort::Dimensions;
    assert_eq!(
        ordered_ids(&run(&state, &q)),
        vec![fx.img2.as_str(), fx.img1.as_str(), fx.img3.as_str(), fx.img4.as_str()]
    );

    q.sort = GallerySort::Size;
    assert_eq!(
        ordered_ids(&run(&state, &q)),
        vec![fx.img2.as_str(), fx.img1.as_str(), fx.img3.as_str(), fx.img4.as_str()]
    );

    // Pagination respects the selected sort and reports the full total.
    q.sort = GallerySort::Recent;
    q.limit = 2;
    q.offset = 0;
    let page1 = run(&state, &q);
    assert_eq!(page1.total, 4);
    assert_eq!(ordered_ids(&page1), vec![fx.img4.as_str(), fx.img3.as_str()]);
    q.offset = 2;
    let page2 = run(&state, &q);
    assert_eq!(page2.total, 4);
    assert_eq!(ordered_ids(&page2), vec![fx.img2.as_str(), fx.img1.as_str()]);
    q.offset = 10;
    assert_eq!(run(&state, &q).items.len(), 0);
    q.offset = -5;
    q.limit = 0;
    let clamped = run(&state, &q);
    assert_eq!(clamped.offset, 0);
    assert_eq!(clamped.limit, 1);
    assert_eq!(clamped.items.len(), 1);
}

#[test]
fn tag_management_counts_create_rename_delete_and_filter_facets() {
    let (_dir, state) = tempdir_state();
    let fx = seed(&state);

    let tags_before = library_service::list_tags(&state.db).expect("list tags");
    let counts: std::collections::HashMap<&str, i64> = tags_before
        .iter()
        .map(|tag| (tag.name.as_str(), tag.image_count))
        .collect();
    assert_eq!(counts.get("Warm"), Some(&2));
    assert_eq!(counts.get("Minimalist"), Some(&2));
    assert_eq!(counts.get("Landscape"), Some(&1));
    assert_eq!(counts.get("Dark UI"), Some(&1));

    // Create (trimmed/normalized), duplicate protection, attach to an image, rename with count.
    let created = library_service::create_tag(&state.db, "  Sketch  ").expect("create tag");
    assert_eq!(created.name, "Sketch");
    assert_eq!(created.image_count, 0);
    assert!(matches!(
        library_service::create_tag(&state.db, "sketch").unwrap_err(),
        AppError::Conflict(_)
    ));
    let img3_details = image_service::get_image_details(&state.db, &fx.img3).expect("details");
    image_service::update_image_details(
        &state.db,
        &fx.img3,
        &UpdateImageDetailsInput {
            title: img3_details.title.clone(),
            description: img3_details.description.clone(),
            visual_theme: img3_details.visual_theme.clone(),
            design_scheme: img3_details.design_scheme.clone(),
            tags: vec!["Minimalist".to_string(), "Sketch".to_string()],
        },
    )
    .expect("attach tag via metadata edit");
    let renamed =
        library_service::rename_tag(&state.db, &created.id, "Sketches").expect("rename tag");
    assert_eq!(renamed.name, "Sketches");
    assert_eq!(renamed.image_count, 1);
    let listed = library_service::list_tags(&state.db).expect("list tags");
    assert!(listed
        .iter()
        .any(|tag| tag.id == created.id && tag.name == "Sketches" && tag.image_count == 1));

    // Delete a tag: associations disappear, images remain, filter no longer matches.
    let warm = tags_before
        .iter()
        .find(|tag| tag.name == "Warm")
        .expect("Warm tag");
    library_service::delete_tag(&state.db, &warm.id).expect("delete Warm");
    let listed = library_service::list_tags(&state.db).expect("list tags");
    assert!(listed.iter().all(|tag| tag.name != "Warm"));
    assert_eq!(run(&state, &base_query(GalleryScope::All)).total, 4);
    let mut q = base_query(GalleryScope::All);
    q.filters.tag_id = Some(warm.id.clone());
    assert_eq!(run(&state, &q).total, 0);
    let details = image_service::get_image_details(&state.db, &fx.img1).expect("details");
    assert!(details.tags.iter().all(|tag| tag.name != "Warm"));
    assert!(details.tags.iter().any(|tag| tag.name == "Landscape"));

    // Deleting the temporarily used tag also succeeds.
    library_service::delete_tag(&state.db, &created.id).expect("delete Sketches");
    assert!(library_service::list_tags(&state.db)
        .expect("list")
        .iter()
        .all(|tag| tag.id != created.id));

    // Filter facets report distinct values in stable order.
    let facets = library_service::get_filter_facets(&state.db).expect("facets");
    assert_eq!(facets.formats, vec!["GIF", "JPEG", "PNG", "WEBP"]);
    assert_eq!(facets.tones, vec!["dark", "light", "mixed"]);
    assert_eq!(
        facets.dominant_colors,
        vec!["#0e1720", "#84cc16", "#e2e8f0", "#f59e0b"]
    );
    assert_eq!(facets.visual_themes, vec!["Motion", "Nature", "UI"]);
    assert_eq!(
        facets.design_schemes,
        vec!["Minimal", "Nord", "Retro", "Warm"]
    );
    let _ = (fx.col_a, fx.col_b);
}

fn tempdir_state() -> (tempfile::TempDir, AppState) {
    let dir = tempdir().expect("tempdir");
    let state = AppState::initialize(dir.path()).expect("initialize app state");
    (dir, state)
}
