use tauri::http::{header, Method, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext};

use crate::error::AppError;
use crate::services::asset_service::{self, AssetVariant};
use crate::state::AppState;

fn error_response(status: StatusCode, message: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(message.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

/// Parse `<variant>/<image-id>` from the URL path without trusting it beyond
/// the known variant names; the image ID is validated as a UUID later.
fn parse_asset_path(path: &str) -> Option<(AssetVariant, &str)> {
    let path = path.trim_start_matches('/');
    let mut segments = path.split('/');
    let variant_segment = segments.next()?;
    let image_id = segments.next()?;
    if image_id.is_empty() || segments.next().is_some() {
        return None;
    }
    let variant = AssetVariant::parse(variant_segment)?;
    Some((variant, image_id))
}

/// Handler for the local `omamuse://localhost/<variant>/<image-id>` scheme.
/// The URL only carries a validated variant and UUID; paths are resolved from
/// the database/storage provider, never from user-supplied URL paths.
pub fn handle_asset_request<R: Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() != Method::GET {
        return error_response(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    let Some((variant, image_id)) = parse_asset_path(request.uri().path()) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid asset request");
    };

    let app = ctx.app_handle();
    let Some(state) = app.try_state::<AppState>() else {
        return error_response(StatusCode::SERVICE_UNAVAILABLE, "application state not ready");
    };

    match asset_service::load_asset(state.db.as_ref(), state.storage.as_ref(), image_id, variant) {
        Ok(asset) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, asset.content_type)
            .header(header::CACHE_CONTROL, "public, max-age=3600")
            .header(header::CONTENT_LENGTH, asset.bytes.len().to_string())
            .body(asset.bytes)
            .unwrap_or_else(|_| {
                error_response(StatusCode::INTERNAL_SERVER_ERROR, "failed to build response")
            }),
        Err(AppError::NotFound(_)) => error_response(StatusCode::NOT_FOUND, "asset not found"),
        Err(AppError::InvalidInput(_)) => error_response(StatusCode::BAD_REQUEST, "invalid asset request"),
        Err(_) => error_response(StatusCode::INTERNAL_SERVER_ERROR, "asset unavailable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_known_asset_paths() {
        assert_eq!(
            parse_asset_path("/thumb/11111111-1111-1111-1111-111111111111"),
            Some((AssetVariant::Thumbnail, "11111111-1111-1111-1111-111111111111"))
        );
        assert_eq!(
            parse_asset_path("/preview/abc"),
            Some((AssetVariant::Preview, "abc"))
        );
        assert_eq!(
            parse_asset_path("/original/abc"),
            Some((AssetVariant::Original, "abc"))
        );
        assert_eq!(parse_asset_path("/thumbnail/abc"), Some((AssetVariant::Thumbnail, "abc")));
        assert!(parse_asset_path("").is_none());
        assert!(parse_asset_path("/thumb/").is_none());
        assert!(parse_asset_path("/thumb/abc/extra").is_none());
        assert!(parse_asset_path("/unknown/abc").is_none());
        assert!(parse_asset_path("/../thumb/abc").is_none());
    }
}
