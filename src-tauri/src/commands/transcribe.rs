use crate::commands::models::model_path;
use crate::types::{ProgressEvent, Subtitle};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

fn find_ffmpeg() -> Result<PathBuf, String> {
    let candidates = [
        "/opt/homebrew/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "/usr/bin/ffmpeg",
        "/bin/ffmpeg",
    ];

    for path in &candidates {
        let p = PathBuf::from(path);
        if p.exists() {
            return Ok(p);
        }
    }

    // Fall back to PATH lookup
    if let Ok(output) = Command::new("which").arg("ffmpeg").output() {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() {
                return Ok(PathBuf::from(path));
            }
        }
    }

    Err(
        "FFmpeg not found. Please install it:\n  brew install ffmpeg\nor download from https://ffmpeg.org"
            .to_string(),
    )
}

fn extract_audio(input_path: &str, output_path: &Path) -> Result<(), String> {
    let ffmpeg = find_ffmpeg()?;

    let output = Command::new(&ffmpeg)
        .args([
            "-i",
            input_path,
            "-vn",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "-ac",
            "1",
            "-y",
            output_path.to_str().unwrap(),
        ])
        .output()
        .map_err(|e| format!("Failed to start FFmpeg: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("FFmpeg failed: {}", stderr));
    }

    if !output_path.exists() {
        return Err("FFmpeg did not produce output file".to_string());
    }

    Ok(())
}

fn read_wav_samples(path: &Path) -> Result<Vec<f32>, String> {
    let mut reader =
        hound::WavReader::open(path).map_err(|e| format!("Failed to read WAV: {}", e))?;
    let spec = reader.spec();

    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => reader
            .samples::<i16>()
            .filter_map(|s| s.ok())
            .map(|s| s as f32 / i16::MAX as f32)
            .collect(),
        hound::SampleFormat::Float => reader.samples::<f32>().filter_map(|s| s.ok()).collect(),
    };

    Ok(samples)
}

#[tauri::command]
pub async fn transcribe_file(
    app: AppHandle,
    file_path: String,
    model_name: String,
    language: Option<String>,
) -> Result<Vec<Subtitle>, String> {
    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "extracting".to_string(),
            progress: 0.0,
            message: "Extracting audio from file...".to_string(),
        },
    );

    let temp_dir = std::env::temp_dir();
    let wav_path = temp_dir.join("v2srt_temp_audio.wav");

    extract_audio(&file_path, &wav_path)?;

    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "loading_model".to_string(),
            progress: 25.0,
            message: "Loading Whisper model...".to_string(),
        },
    );

    let m_path = model_path(&app, &model_name)?;
    if !m_path.exists() {
        return Err(format!(
            "Model '{}' not found. Please download it first.",
            model_name
        ));
    }

    let model_path_str = m_path.to_string_lossy().to_string();
    let lang = language.clone();

    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "transcribing".to_string(),
            progress: 40.0,
            message: "Transcribing audio (this may take a while)...".to_string(),
        },
    );

    let subtitles = tokio::task::spawn_blocking(move || -> Result<Vec<Subtitle>, String> {
        let ctx = WhisperContext::new_with_params(
            &model_path_str,
            WhisperContextParameters::default(),
        )
        .map_err(|e| format!("Failed to load model: {}", e))?;

        let mut state = ctx
            .create_state()
            .map_err(|e| format!("Failed to create state: {}", e))?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        if let Some(ref l) = lang {
            if l != "auto" {
                params.set_language(Some(l));
            }
        }
        params.set_translate(false);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        let samples = read_wav_samples(&wav_path)?;

        state
            .full(params, &samples)
            .map_err(|e| format!("Transcription failed: {}", e))?;

        let n_segments = state
            .full_n_segments()
            .map_err(|e| format!("Failed to get segments: {}", e))?;

        let mut subtitles = Vec::new();
        for i in 0..n_segments {
            let start = state
                .full_get_segment_t0(i)
                .map_err(|e| format!("Segment error: {}", e))?;
            let end = state
                .full_get_segment_t1(i)
                .map_err(|e| format!("Segment error: {}", e))?;
            let text = state
                .full_get_segment_text(i)
                .map_err(|e| format!("Segment error: {}", e))?;

            let text = text.trim().to_string();
            if !text.is_empty() {
                subtitles.push(Subtitle {
                    index: subtitles.len() + 1,
                    start_ms: start * 10,
                    end_ms: end * 10,
                    text,
                });
            }
        }

        Ok(subtitles)
    })
    .await
    .map_err(|e| format!("Task error: {}", e))??;

    let _ = std::fs::remove_file(temp_dir.join("v2srt_temp_audio.wav"));

    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "transcription_complete".to_string(),
            progress: 100.0,
            message: format!("Transcription complete: {} segments", subtitles.len()),
        },
    );

    Ok(subtitles)
}
