//! The macOS menu bar: Tauri's default one with a different Quit item.
//!
//! The default Quit item ends the app without asking the window, so unsaved changes would be lost. This
//! one closes the window like its close button does. The app ends when its only window is closed.

use tauri::menu::{Menu, MenuEvent, MenuItem, MenuItemKind};
use tauri::{AppHandle, Manager, Result, Wry};

const QUIT: &str = "quit";

pub fn build(app: &AppHandle) -> Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    if let Some(MenuItemKind::Submenu(app_menu)) = menu.items()?.first() {
        // Quit is the last item of the app's own menu.
        let last = app_menu.items()?.len().saturating_sub(1);
        app_menu.remove_at(last)?;
        let title = format!("Quit {}", app.package_info().name);
        app_menu.append(&MenuItem::with_id(app, QUIT, title, true, Some("Cmd+Q"))?)?;
    }
    Ok(menu)
}

pub fn on_event(app: &AppHandle, event: MenuEvent) {
    if event.id() == QUIT {
        for window in app.webview_windows().values() {
            // Fails only if the window is already gone.
            let _ = window.close();
        }
    }
}
