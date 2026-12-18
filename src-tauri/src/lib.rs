mod commands;
mod recents;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::OpenProject::default())
        .invoke_handler(tauri::generate_handler![
            commands::recent_projects,
            commands::pick_project,
            commands::open_recent,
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
