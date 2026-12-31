mod books;
mod commands;
mod covers;
mod db;
mod error;
mod isbn;
mod people;
mod shelves;
mod text;

use tauri::Manager;
use tauri_plugin_log::{RotationStrategy, TimezoneStrategy};
use tauri_specta::{Builder, collect_commands};

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::new().commands(collect_commands![
        commands::normalize_isbn,
        commands::list_bookcases,
        commands::create_bookcase,
        commands::rename_bookcase,
        commands::order_bookcases,
        commands::delete_bookcase,
        commands::create_shelf,
        commands::rename_shelf,
        commands::order_shelves,
        commands::delete_shelf,
        commands::move_books,
        commands::list_books,
        commands::books_with_isbn,
        commands::get_book,
        commands::create_book,
        commands::update_book,
        commands::add_copy,
        commands::set_cover,
        commands::delete_book,
        commands::get_person,
        commands::update_person,
    ])
}

pub fn run() {
    let mut context = tauri::generate_context!();
    if cfg!(debug_assertions) {
        // Keeps development away from the real library and lets both run at once
        context.config_mut().identifier += ".dev";
    }

    tauri::Builder::default()
        // Must be the first plugin
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(1_000_000)
                .rotation_strategy(RotationStrategy::KeepSome(3))
                .timezone_strategy(TimezoneStrategy::UseLocal)
                .build(),
        )
        .invoke_handler(specta_builder().invoke_handler())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            app.manage(db::Db::open(&data_dir.join("library.db"))?);
            app.manage(covers::Covers::open(data_dir.join("covers"))?);
            log::info!(
                "skbooks {} started, data in {}",
                app.package_info().version,
                data_dir.display()
            );
            Ok(())
        })
        .run(context)
        .expect("error while running skbooks");
}

#[cfg(test)]
mod tests {
    use specta_typescript::Typescript;

    #[test]
    fn export_bindings() {
        super::specta_builder()
            .export(
                Typescript::default().header("// @ts-nocheck\n"),
                "../src/lib/bindings.ts",
            )
            .unwrap();
    }
}
