use crate::types::Subtitle;

fn ms_to_srt_time(ms: i64) -> String {
    let total_seconds = ms / 1000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    let millis = ms % 1000;
    format!("{:02}:{:02}:{:02},{:03}", hours, minutes, seconds, millis)
}

#[tauri::command]
pub fn format_srt(subtitles: Vec<Subtitle>) -> String {
    subtitles
        .iter()
        .enumerate()
        .map(|(i, sub)| {
            format!(
                "{}\n{} --> {}\n{}\n",
                i + 1,
                ms_to_srt_time(sub.start_ms),
                ms_to_srt_time(sub.end_ms),
                sub.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[tauri::command]
pub async fn export_srt(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, &content).map_err(|e| format!("Failed to write SRT: {}", e))
}
