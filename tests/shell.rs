//! The Hedgerow side-menu shell: the signed-in pages use it, the menu groups
//! Kestrel's pages and hides the administrators' entries from everybody else,
//! and the kit's stylesheets carry Kestrel's amber.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{App, Web};

/// The side menu's links, in order: `(href, label)`.
fn side_links(html: &str) -> Vec<(String, String)> {
    let nav = html
        .split("<nav class=\"side-nav\"")
        .nth(1)
        .expect("the side menu")
        .split("</nav>")
        .next()
        .unwrap();
    let mut links = Vec::new();
    for part in nav.split("<a ").skip(1) {
        let href = part
            .split("href=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let text = part.split('>').skip(1).collect::<Vec<_>>().join(">");
        let text = text.split("</a").next().unwrap();
        let mut label = String::new();
        let mut in_tag = false;
        for c in text.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                c if !in_tag => label.push(c),
                _ => {}
            }
        }
        links.push((href.to_string(), label.trim().to_string()));
    }
    links
}

#[tokio::test]
async fn signed_in_pages_have_the_side_menu() {
    let app = App::new().await;
    let mut admin = Web::new(&app, "ada", "admin").await;
    let page = admin.get("/projects").await;
    assert_eq!(page.status, StatusCode::OK);
    for needle in [
        "has-side",
        "/static/shell.css",
        "/static/shell.js",
        "side-account",
    ] {
        assert!(page.body.contains(needle), "{needle}");
    }
    // The top bar's markup is gone.
    assert!(!page.body.contains("tabbar"), "no tab bar");
    assert_eq!(
        side_links(&page.body),
        [
            ("/projects", "Projects"),
            ("/settings/security", "Security"),
            ("/settings/tokens", "API tokens"),
            ("/settings/notifications", "Notifications"),
            ("/settings/users", "Users"),
            ("/settings/general", "General"),
        ]
        .map(|(h, l)| (h.to_string(), l.to_string()))
    );
    assert!(page.body.contains("Manage"), "the admin heading");
    // The current page is marked, and the home link leads to the projects.
    assert!(page.body.contains("aria-current=\"page\""));
    assert!(page.body.contains("href=\"/projects\""));
}

#[tokio::test]
async fn only_administrators_see_the_manage_entries() {
    let app = App::new().await;
    for role in ["editor", "viewer"] {
        let name: &'static str = if role == "editor" { "erin" } else { "vic" };
        let mut user = Web::new(&app, name, role).await;
        let page = user.get("/projects").await;
        assert_eq!(page.status, StatusCode::OK);
        let hrefs: Vec<String> = side_links(&page.body).into_iter().map(|l| l.0).collect();
        assert_eq!(
            hrefs,
            ["/projects", "/settings/security", "/settings/tokens"],
            "{role}"
        );
        assert!(!page.body.contains("/settings/users"), "{role}");
        assert!(!page.body.contains("/settings/notifications"), "{role}");
        // The menu hides; the pages still refuse.
        let users = user.get("/settings/users").await;
        assert_eq!(users.status, StatusCode::FORBIDDEN, "{role}");
    }
}

#[tokio::test]
async fn project_pages_keep_the_projects_entry_current_and_show_the_platform() {
    let app = App::new().await;
    let mut admin = Web::new(&app, "ada", "admin").await;
    let id = app.project_id;
    for tab in [
        "",
        "/issues",
        "/releases",
        "/web",
        "/app",
        "/alerts",
        "/debug-files",
        "/settings",
    ] {
        let page = admin.get(&format!("/projects/{id}{tab}")).await;
        assert_eq!(page.status, StatusCode::OK, "{tab}");
        assert!(page.body.contains("kk-tile"), "{tab}: the platform's tile");
        let current = page
            .body
            .split("side-link")
            .filter(|p| p.contains("aria-current=\"page\""))
            .count();
        assert!(current >= 1, "{tab}: the menu marks the projects entry");
    }
}

#[tokio::test]
async fn pages_have_titles_with_pictures() {
    let app = App::new().await;
    let mut admin = Web::new(&app, "ada", "admin").await;
    for (path, icon) in [
        ("/projects", "#box"),
        ("/projects/new", "#plus"),
        ("/projects/groups", "#dashboard"),
        ("/settings/notifications", "#bell"),
    ] {
        let page = admin.get(path).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(page.body.contains("page-title-icon"), "{path}");
        assert!(
            page.body.contains(&format!("/static/icons.svg{icon}")),
            "{path}"
        );
    }
}

#[tokio::test]
async fn stylesheets_carry_the_kestrels_amber() {
    let app = App::new().await;
    let get = |path: &'static str| {
        let app = &app;
        async move {
            app.send(Request::get(path).body(Body::empty()).unwrap())
                .await
        }
    };
    let style = get("/static/style.css").await;
    assert_eq!(style.status, StatusCode::OK);
    // The kit's sheet first, then the brand tokens and Kestrel's page parts.
    assert!(style.body.contains("--brand: light-dark(#6656e8"));
    assert!(style.body.contains("--brand: light-dark(#9e5100, #ff9f0a)"));
    assert!(style.body.contains(".kk-project"));
    // The third chart series is not the brand's own orange.
    assert!(style.body.contains("--chart: var(--pal-indigo)"));
    let shell = get("/static/shell.css").await;
    assert_eq!(shell.status, StatusCode::OK);
    assert!(shell.body.contains("--brand-text: light-dark(#8f5200"));
    assert!(!shell.body.contains(".kk-project"));
    // A browser that has the file asks again and gets a 304.
    let etag = style.header("etag").to_string();
    let again = app
        .send(
            Request::get("/static/style.css")
                .header(header::IF_NONE_MATCH, etag)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(again.status, StatusCode::NOT_MODIFIED);
}
