
use serde::{Deserialize, Serialize};
use std::sync::{Arc,Mutex};
use tokio::task;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::command;
use super::{transcription::*, audio_process::*, project::*, subtitle_exp::*}




static TRANSCRIPTION_STATE: Mutex<Option<TranscriptionProgress>>
static CANCEL_FLAG: AtomicBool

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct TranscriptionProgress{
    current_step:String,
    progress_percent:f32,
    estimated_time_remaining:Option<u32>
}

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct TranscriptionRequest {
    input_file_path:String,
    export_format: SubtitleFormat,
    whisper_model:WhisperModel,
    project_name: String
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct TranscriptionResult {
    success: bool,
    project_id: String,
    output_file_path: Option<String>,
    error_message: Option<String>
}