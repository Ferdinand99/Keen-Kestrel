//! Kestrel's touches on the kit's design system, served in place of two of
//! the kit's files.
//!
//! vole-kit's design system (`/static/style.css`, and `/static/shell.css` for
//! the side menu) paints the family's colour and has no setting for a
//! product's own. The kit serves its files before the product's, so these
//! routes answer the same paths with the kit's file followed by Kestrel's
//! additions:
//!
//! - `style.css` gets `static/kestrel-brand.css` (the brand tokens in the
//!   kestrel's amber) and `static/kestrel.css` (the layout of Kestrel's own
//!   pages: titles with a picture, bars of controls, lists in cards).
//! - `shell.css` gets `static/kestrel-brand.css`, because the side menu sets
//!   its own colour for the current entry.
//!
//! The answer is the kit's bytes plus Kestrel's, so its `ETag` is made from
//! all the files' hashes. A browser asks every time and gets `304` when
//! nothing changed, so a new release is never shown with the old colours.

use std::sync::OnceLock;

use axum::Router;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use vole_kit::http::assets::kit_file;

/// One of the kit's files with Kestrel's additions, and the tag of the whole.
struct Joined {
    body: Vec<u8>,
    etag: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The kit's `name` followed by Kestrel's `additions`, in order; `None` if any
/// file is missing.
fn join(name: &str, additions: &[&str]) -> Option<Joined> {
    let kit = kit_file(name)?;
    let mut body = kit.data.into_owned();
    let mut etag = hex(&kit.sha256[..8]);
    for addition in additions {
        let own = crate::product::static_file(addition)?;
        body.extend_from_slice(b"\n");
        body.extend_from_slice(&own.data);
        etag.push_str(&hex(&own.sha256[..8]));
    }
    Some(Joined {
        body,
        etag: format!("\"{etag}\""),
    })
}

fn respond(
    cell: &'static OnceLock<Option<Joined>>,
    name: &str,
    additions: &[&str],
    headers: &HeaderMap,
) -> Response {
    let Some(file) = cell.get_or_init(|| join(name, additions)).as_ref() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let not_modified = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == file.etag));
    let mut response = if not_modified {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        (
            [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
            file.body.clone(),
        )
            .into_response()
    };
    let h = response.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    if let Ok(v) = HeaderValue::from_str(&file.etag) {
        h.insert(header::ETAG, v);
    }
    response
}

/// The kit's file and what Kestrel adds to it, for each path.
const STYLE: (&str, &[&str]) = ("style.css", &["kestrel-brand.css", "kestrel.css"]);
const SHELL: (&str, &[&str]) = ("shell.css", &["kestrel-brand.css"]);

static STYLE_CELL: OnceLock<Option<Joined>> = OnceLock::new();
static SHELL_CELL: OnceLock<Option<Joined>> = OnceLock::new();

/// `GET /static/style.css` and `/static/shell.css`, with Kestrel's additions.
/// Public, like the rest of `/static/`.
pub fn routes<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/static/style.css",
            get(|h: HeaderMap| async move { respond(&STYLE_CELL, STYLE.0, STYLE.1, &h) }),
        )
        .route(
            "/static/shell.css",
            get(|h: HeaderMap| async move { respond(&SHELL_CELL, SHELL.0, SHELL.1, &h) }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_joined_file_has_all_its_parts() {
        for (name, additions) in [STYLE, SHELL] {
            let joined = join(name, additions).expect(name);
            let kit = kit_file(name).unwrap();
            assert!(joined.body.starts_with(&kit.data), "{name}");
            let mut rest = &joined.body[kit.data.len()..];
            for addition in additions {
                let own = crate::product::static_file(addition).unwrap();
                let at = rest
                    .windows(own.data.len())
                    .position(|w| w == &*own.data)
                    .unwrap_or_else(|| panic!("{addition} in {name}"));
                rest = &rest[at + own.data.len()..];
            }
        }
    }
}
