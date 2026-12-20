mod commands;
#[cfg(target_os = "macos")]
mod menu;
mod projects;

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::build).on_menu_event(menu::on_event);
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::OpenProject::default())
        .invoke_handler(tauri::generate_handler![
            commands::saved_projects,
            commands::count_sections,
            commands::remove_project,
            commands::new_project,
            commands::open_project,
            commands::replace_setup_file,
            commands::reload,
            commands::read_file,
            commands::preview_body,
            commands::save_file,
            commands::update_fields,
            commands::repair_index,
            commands::repair_docs,
            commands::create_section,
            commands::rename_section,
            commands::delete_section,
            commands::create_doc,
            commands::rename_doc,
            commands::delete_doc,
            commands::add_link,
            commands::relabel_link,
            commands::remove_link,
            commands::save_positions,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the app");
}
