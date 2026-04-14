use ollama_rs::Ollama;
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

#[tauri::command]
pub async fn check_ollama() -> Result<bool, String> {
    let ollama = Ollama::default();
    match ollama.list_local_models().await {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[tauri::command]
pub async fn list_ollama_models() -> Result<Vec<String>, String> {
    let ollama = Ollama::default();
    let models = ollama
        .list_local_models()
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.name).collect())
}

#[tauri::command]
pub async fn pick_media_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();

    app.dialog()
        .file()
        .add_filter(
            "Media Files",
            &[
                "mp4", "mkv", "avi", "webm", "mov", "mp3", "wav", "flac", "ogg", "m4a",
            ],
        )
        .set_title("Select Media File")
        .pick_file(move |file_path| {
            let _ = tx.send(file_path.map(|p| p.to_string()));
        });

    rx.await.map_err(|e| format!("Dialog cancelled: {}", e))
}

#[tauri::command]
pub async fn pick_save_path(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();

    app.dialog()
        .file()
        .add_filter("SRT Files", &["srt"])
        .set_file_name("subtitles.srt")
        .set_title("Save SRT File")
        .save_file(move |file_path| {
            let _ = tx.send(file_path.map(|p| p.to_string()));
        });

    rx.await.map_err(|e| format!("Dialog cancelled: {}", e))
}
