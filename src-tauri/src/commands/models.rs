use crate::types::{ProgressEvent, WhisperModelInfo};
use futures_util::StreamExt;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

const WHISPER_MODELS: &[(&str, &str)] = &[
    ("tiny", "75 MB"),
    ("base", "142 MB"),
    ("small", "466 MB"),
    ("medium", "1.5 GB"),
    ("large-v3-turbo", "1.5 GB"),
];

const HF_BASE_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

pub fn models_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let dir = data_dir.join("models");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

pub fn model_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    Ok(models_dir(app)?.join(format!("ggml-{}.bin", name)))
}

#[tauri::command]
pub async fn list_whisper_models(app: AppHandle) -> Result<Vec<WhisperModelInfo>, String> {
    let dir = models_dir(&app)?;
    Ok(WHISPER_MODELS
        .iter()
        .map(|(name, size)| {
            let path = dir.join(format!("ggml-{}.bin", name));
            WhisperModelInfo {
                name: name.to_string(),
                size: size.to_string(),
                downloaded: path.exists(),
            }
        })
        .collect())
}

#[tauri::command]
pub async fn download_whisper_model(app: AppHandle, model_name: String) -> Result<String, String> {
    let url = format!("{}/ggml-{}.bin", HF_BASE_URL, model_name);
    let path = model_path(&app, &model_name)?;

    if path.exists() {
        return Ok(path.to_string_lossy().to_string());
    }

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Download failed with status: {}",
            response.status()
        ));
    }

    let total_size = response.content_length().unwrap_or(0);
    let temp_path = path.with_extension("bin.part");
    let mut file =
        fs::File::create(&temp_path).map_err(|e| format!("Failed to create file: {}", e))?;

    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();
    let mut last_reported = 0.0_f64;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Download error: {}", e))?;
        file.write_all(&chunk)
            .map_err(|e| format!("Write error: {}", e))?;
        downloaded += chunk.len() as u64;

        let progress = if total_size > 0 {
            (downloaded as f64 / total_size as f64) * 100.0
        } else {
            0.0
        };

        if progress - last_reported > 0.5 {
            last_reported = progress;
            let _ = app.emit(
                "download-progress",
                ProgressEvent {
                    stage: "downloading".to_string(),
                    progress,
                    message: format!(
                        "Downloading {} model: {:.0}% ({:.1}/{:.1} MB)",
                        model_name,
                        progress,
                        downloaded as f64 / 1_048_576.0,
                        total_size as f64 / 1_048_576.0
                    ),
                },
            );
        }
    }

    drop(file);
    fs::rename(&temp_path, &path).map_err(|e| format!("Failed to finalize download: {}", e))?;

    let _ = app.emit(
        "download-progress",
        ProgressEvent {
            stage: "complete".to_string(),
            progress: 100.0,
            message: format!("Model {} downloaded successfully", model_name),
        },
    );

    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn delete_whisper_model(app: AppHandle, model_name: String) -> Result<(), String> {
    let path = model_path(&app, &model_name)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Failed to delete model: {}", e))?;
    }
    Ok(())
}
