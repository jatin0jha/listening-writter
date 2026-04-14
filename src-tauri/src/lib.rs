mod commands;
mod types;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::health::check_ollama,
            commands::health::list_ollama_models,
            commands::health::pick_media_file,
            commands::health::pick_save_path,
            commands::models::list_whisper_models,
            commands::models::download_whisper_model,
            commands::models::delete_whisper_model,
            commands::transcribe::transcribe_file,
            commands::translate::translate_subtitles,
            commands::srt::format_srt,
            commands::srt::export_srt,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
