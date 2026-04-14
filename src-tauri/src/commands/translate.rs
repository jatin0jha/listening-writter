use crate::types::{ProgressEvent, Subtitle};
use ollama_rs::generation::chat::request::ChatMessageRequest;
use ollama_rs::generation::chat::ChatMessage;
use ollama_rs::Ollama;
use tauri::{AppHandle, Emitter};

const BATCH_SIZE: usize = 10;
const CONTEXT_LINES: usize = 3;

fn build_translate_prompt(
    source_lang: &str,
    source_code: &str,
    target_lang: &str,
    target_code: &str,
    text: &str,
) -> String {
    format!(
        "You are a professional {} ({}) to {} ({}) translator. \
         Your goal is to accurately convey the meaning and nuances of the \
         original {} text while adhering to {} grammar, vocabulary, and \
         cultural sensitivities.\n\
         Produce only the {} translation, without any additional explanations \
         or commentary. Please translate the following {} text into {}:\n\n\n{}",
        source_lang, source_code,
        target_lang, target_code,
        source_lang,
        target_lang,
        target_lang,
        source_lang,
        target_lang,
        text,
    )
}

#[tauri::command]
pub async fn translate_subtitles(
    app: AppHandle,
    subtitles: Vec<Subtitle>,
    source_lang: String,
    source_code: String,
    target_lang: String,
    target_code: String,
    ollama_model: String,
) -> Result<Vec<Subtitle>, String> {
    let mut ollama = Ollama::default();
    let total = subtitles.len();
    let mut translated = subtitles.clone();

    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "translating".to_string(),
            progress: 0.0,
            message: "Starting translation...".to_string(),
        },
    );

    for batch_start in (0..total).step_by(BATCH_SIZE) {
        let batch_end = (batch_start + BATCH_SIZE).min(total);
        let context_start = batch_start.saturating_sub(CONTEXT_LINES);

        let mut text_block = String::new();

        if context_start < batch_start {
            text_block.push_str("[Previous context for reference]\n");
            for i in context_start..batch_start {
                text_block.push_str(&format!("{}\n", translated[i].text));
            }
            text_block.push_str("\n[Translate the following lines — output one line per input line]\n");
        }

        for i in batch_start..batch_end {
            text_block.push_str(&format!("{}\n", subtitles[i].text));
        }

        let prompt = build_translate_prompt(
            &source_lang,
            &source_code,
            &target_lang,
            &target_code,
            &text_block,
        );

        let messages = vec![ChatMessage::user(prompt)];

        let mut history = vec![];
        let request = ChatMessageRequest::new(ollama_model.clone(), messages);
        let response = ollama
            .send_chat_messages_with_history(&mut history, request)
            .await
            .map_err(|e| format!("Translation error (batch {}): {}", batch_start, e))?;

        let response_text = response.message.content.clone();
        let lines: Vec<&str> = response_text
            .lines()
            .filter(|l: &&str| !l.trim().is_empty())
            .collect();

        let batch_count = batch_end - batch_start;
        let offset = if lines.len() > batch_count {
            lines.len() - batch_count
        } else {
            0
        };

        for (j, i) in (batch_start..batch_end).enumerate() {
            if (j + offset) < lines.len() {
                translated[i].text = lines[j + offset].trim().to_string();
            }
        }

        let progress = (batch_end as f64 / total as f64) * 100.0;
        let _ = app.emit(
            "progress",
            ProgressEvent {
                stage: "translating".to_string(),
                progress,
                message: format!("Translating: {}/{} segments", batch_end, total),
            },
        );
    }

    let _ = app.emit(
        "progress",
        ProgressEvent {
            stage: "translation_complete".to_string(),
            progress: 100.0,
            message: "Translation complete".to_string(),
        },
    );

    Ok(translated)
}
