use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use uuid::Uuid;

mod transcription;
use transcription::{SubtitleSegment, WhisperModel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcription {
    pub id: String,
    pub name: String,
    pub input_file_path: PathBuf,
    pub created_at: String,
    pub last_modified: String,
    pub whisper_model: Option<WhisperModel>,
    pub segments: Vec<SubtitleSegment>,
    pub export_format: Option<String>,
}

impl Transcription {
    pub fn new(name: String, input_file: PathBuf) -> Result<Self, String> {
        let id = Uuid::new_v4().to_string();
        let ts = Utc::now().to_rfc3339();
        Ok(Transcription {
            id,
            name,
            input_file_path: input_file,
            created_at: ts.clone(),
            last_modified: ts,
            whisper_model: None,
            segments: Vec::new(),
            export_format: None,
        })
    }

    pub fn save_to_file(&self, save_path: PathBuf) -> Result<(), String> {
        let json = serde_json::to_string(self)?;
        fs::write(&save_path, json)?;
        Ok(())
    }

    pub fn load_from_file(file_path: String) -> Result<Self, String> {
        let content = fs::read_to_string(file_path)?;
        let project = serde_json::from_str(&content)?;
        Ok(project)
    }

    pub fn add_segments(&mut self, new_segment: Vec<SubtitleSegment>) -> Result<(), String> {
        self.segments = new_segment;
        self.last_modified = Utc::now().to_rfc3339();
        Ok(())
    }
}
