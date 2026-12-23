mod library;
mod transfer;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{fs, path::PathBuf};
slint::include_modules!();

const DATA_ROOT: &str = "/mnt/us/books/KlovaBookshelf";
const LIBRARY_ROOT: &str = "/mnt/us/books/KlovaBookshelf/Library";
const CACHE_ROOT: &str = "/mnt/us/books/KlovaBookshelf/cache/spine-labels";
const DEFAULT_FONT: &[u8] = include_bytes!("../assets/fonts/RobotoCondensed-Regular.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../assets/fonts/RobotoCondensed-Bold.ttf");
const CAVEAT_FONT: &[u8] = include_bytes!("../assets/fonts/Caveat-Regular.ttf");
const INTER_FONT: &[u8] = include_bytes!("../assets/fonts/Inter-ExtraBold.ttf");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(LIBRARY_ROOT)?;
    fs::create_dir_all(CACHE_ROOT)?;
    fs::create_dir_all(format!("{DATA_ROOT}/logs"))?;

    let backend = slint_backend_kindle::install(DEFAULT_FONT)?;
    backend.register_font_from_memory(BOLD_FONT)?;
    backend.register_font_from_memory(CAVEAT_FONT)?;
    backend.register_font_from_memory(INTER_FONT)?;

    let ui = AppWindow::new()?;
    let library_path = PathBuf::from(LIBRARY_ROOT);
    let cache_path = PathBuf::from(CACHE_ROOT);

    match transfer::start_server(library_path.clone()) {
        Ok(info) => {
            ui.set_transfer_url(info.url.into());
            ui.set_transfer_code(info.code.into());
        }
        Err(error) => {
            eprintln!("KLOVA wireless transfer unavailable: {error}");
            ui.set_transfer_url("Wireless transfer unavailable".into());
            ui.set_transfer_code("------".into());
        }
    }

    let refresh_ui = {
        let weak = ui.as_weak();
        let path = library_path.clone();
        let cache = cache_path.clone();
        move || {
            let books = library::scan_books(&path);
            let items = library::to_slint_items(&books, &path, &cache);
            let split = items.len().div_ceil(2);
            if let Some(window) = weak.upgrade() {
                window.set_book_count(SharedString::from(format!("{} books", books.len())));
                window.set_upper_books(ModelRc::new(VecModel::from(items[..split].to_vec())));
                window.set_lower_books(ModelRc::new(VecModel::from(items[split..].to_vec())));
                if let Some(first) = books.first() {
                    window.set_selected_title(first.title.clone().into());
                    window.set_selected_author(first.author.clone().into());
                } else {
                    window.set_selected_title("Your shelf is waiting".into());
                    window.set_selected_author("Add EPUB, PDF or TXT books over Wi-Fi".into());
                }
            }
        }
    };
    refresh_ui();

    let weak = ui.as_weak();
    ui.on_book_selected(move |title, author| {
        if let Some(window) = weak.upgrade() {
            window.set_selected_title(title);
            window.set_selected_author(author);
        }
    });

    ui.on_refresh_library(move || refresh_ui());
    ui.on_switch_view({
        let weak = ui.as_weak();
        move |view| {
            if let Some(window) = weak.upgrade() {
                window.set_current_view(view);
            }
        }
    });
    ui.on_open_wireless({
        let weak = ui.as_weak();
        move || {
            if let Some(window) = weak.upgrade() {
                window.set_transfer_open(true);
            }
        }
    });
    ui.on_close_app(|| {
        let _ = slint::quit_event_loop();
    });

    ui.run()?;
    Ok(())
}
