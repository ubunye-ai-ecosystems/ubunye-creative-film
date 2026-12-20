//! Ubunye: no update check reaches upstream (an upstream FilmCraft "update" would replace Ubunye
//! Film), and Help > Check for Updates opens our product page instead of craft-update.

use filmcraft_engine::Session;
use serde_json::json;

use crate::FilmcraftApp;

#[test]
fn the_updater_never_names_an_upstream_repository() {
    let app = &crate::UPDATE_APP;
    assert!(!app.repo.starts_with("storytold/"), "update checks must not target {}", app.repo);
    assert_eq!(app.repo, "ubunye-ai-ecosystems/ubunye-creative-film");
    assert_eq!(app.name, crate::brand::NAME);
}

#[test]
fn check_for_updates_opens_the_product_page_and_starts_no_check() {
    use craft::ui::runtime::open::OpenRequest;
    let ctx = egui::Context::default();
    let mut app = FilmcraftApp::new(Session::default(), &ctx);
    crate::menus::invoke_command(&mut app, &ctx, "app.checkForUpdates", json!({})).unwrap();
    // the open request joins the frame's output; nothing is run for real here
    let opened: Vec<String> = craft::ui::runtime::frame::take_output(&ctx)
        .opened
        .into_iter()
        .filter_map(|request| match request {
            OpenRequest::Url { url, .. } => Some(url),
            _ => None,
        })
        .collect();
    assert_eq!(opened, [crate::brand::PRODUCT_URL.to_string()]);
    assert!(!app.updates_rt.manual_window_open, "no craft-update window");
}
