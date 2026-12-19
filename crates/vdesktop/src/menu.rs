//! macOS 原生菜单

#![cfg(target_os = "macos")]

use crate::ShellState;
use tauri::Runtime;

pub fn setup<R: Runtime>(
    app: &tauri::App<R>,
    state: &ShellState,
) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{MenuBuilder, PredefinedMenuItem, SubmenuBuilder};

    let app_name = &state.config.app_name;
    let i18n = &state.i18n;
    let t = |key: &str| i18n.t(key, &[("app", app_name)]);
    let app_menu = SubmenuBuilder::new(app, app_name)
        .item(&PredefinedMenuItem::about(
            app,
            Some(&t("tauri.menu.about")),
            None,
        )?)
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some(&t("tauri.menu.hide")))?)
        .item(&PredefinedMenuItem::hide_others(
            app,
            Some(&t("tauri.menu.hideOthers")),
        )?)
        .item(&PredefinedMenuItem::show_all(
            app,
            Some(&t("tauri.menu.showAll")),
        )?)
        .separator()
        .item(&PredefinedMenuItem::quit(app, Some(&t("tauri.menu.quit")))?)
        .build()?;

    let edit_menu = SubmenuBuilder::new(app, t("tauri.menu.edit"))
        .item(&PredefinedMenuItem::undo(app, Some(&t("tauri.menu.undo")))?)
        .item(&PredefinedMenuItem::redo(app, Some(&t("tauri.menu.redo")))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some(&t("tauri.menu.cut")))?)
        .item(&PredefinedMenuItem::copy(app, Some(&t("tauri.menu.copy")))?)
        .item(&PredefinedMenuItem::paste(
            app,
            Some(&t("tauri.menu.paste")),
        )?)
        .item(&PredefinedMenuItem::select_all(
            app,
            Some(&t("tauri.menu.selectAll")),
        )?)
        .build()?;

    let window_menu = SubmenuBuilder::new(app, t("tauri.menu.window"))
        .item(&PredefinedMenuItem::minimize(
            app,
            Some(&t("tauri.menu.minimize")),
        )?)
        .item(&PredefinedMenuItem::maximize(
            app,
            Some(&t("tauri.menu.maximize")),
        )?)
        .item(&PredefinedMenuItem::fullscreen(
            app,
            Some(&t("tauri.menu.fullscreen")),
        )?)
        .separator()
        .item(&PredefinedMenuItem::bring_all_to_front(
            app,
            Some(&t("tauri.menu.bringAllToFront")),
        )?)
        .build()?;

    let menu = MenuBuilder::new(app)
        .item(&app_menu)
        .item(&edit_menu)
        .item(&window_menu)
        .build()?;

    app.set_menu(menu)?;
    Ok(())
}
