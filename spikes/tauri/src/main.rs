use gesetze::{
    db::Database,
    reader_slice::{self, Page},
};
use std::path::PathBuf;

async fn query(
    path: PathBuf,
    f: impl FnOnce(&Database) -> Result<Page, String> + Send + 'static,
) -> Result<Page, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let db = Database::open(&path).map_err(|e| e.to_string())?;
        f(&db)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn open_bgb(path: tauri::State<'_, PathBuf>, enbez: String) -> Result<Page, String> {
    query(path.inner().clone(), move |db| {
        reader_slice::bgb_norm(db, &enbez)
    })
    .await
}
#[tauri::command]
async fn open_page(path: tauri::State<'_, PathBuf>, id: i64) -> Result<Page, String> {
    query(path.inner().clone(), move |db| reader_slice::page(db, id)).await
}
#[tauri::command]
async fn mark(
    path: tauri::State<'_, PathBuf>,
    id: i64,
    paragraph: usize,
    start: usize,
    end: usize,
    displayed: String,
) -> Result<Page, String> {
    query(path.inner().clone(), move |db| {
        reader_slice::highlight(db, id, paragraph, start, end, &displayed)
    })
    .await
}
fn main() {
    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("usage: lex-tauri-spike PATH_TO_EXISTING_DB"),
    );
    assert!(path.is_file(), "Choose an existing database");
    tauri::Builder::default()
        .manage(path)
        .invoke_handler(tauri::generate_handler![open_bgb, open_page, mark])
        .run(tauri::generate_context!())
        .expect("Tauri application failed");
}
