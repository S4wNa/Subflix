use std::fs;
use std::fs::File;

use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
    LargeV3,
}
impl WhisperModel {
    pub fn filename(&self) -> &str {
        match self {
            Self::Tiny => "ggml-tiny.bin",
            Self::Base => "ggml-base.bin",
            Self::Small => "ggml-small.bin",
            Self::Medium => "ggml-medium.bin",
            Self::LargeV3 => "ggml-large.bin",
        }
    }
    pub fn size_mb(&self) -> u32 {
        match self {
            Self::Tiny => 77,
            Self::Base => 290,
            Self::Small => 967,
            Self::Medium => 1900,
            Self::LargeV3 => 3000,
        }
    }
    pub fn download_url(&self) -> &str {
        match self {
            Self::Tiny => "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin",
            Self::Base => "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
            Self::Small => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"
            }
            Self::Medium => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.bin"
            }
            Self::LargeV3 => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3.bin"
            }
        }
    }
    pub fn description(&self) -> &str {
        match self {
            Self::Tiny => "Fastest, lower quality",
            Self::Base => "Balanced speed/quality",
            Self::Small => "Good quality, slower",
            Self::Medium => "High quality, quite slow",
            Self::LargeV3 => "Best quality, very slow",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SubtitleSegment {
    pub start_time: f32,
    pub end_time: f32,
    pub text: String,
    pub confidence: f32,
}

impl SubtitleSegment {
    pub fn new(start_time: f32, end_time: f32, text: String, confidence: f32) -> Self {
        SubtitleSegment {
            start_time,
            end_time,
            text,
            confidence,
        }
    }

    pub fn duration(&self) -> f32 {
        self.end_time - self.start_time
    }

    pub fn is_high_confidence(&self) -> bool {
        self.confidence > 0.8
    }

    pub fn format_time_range(&self) -> String {
        let start_formatted = self.format_seconds(self.start_time);
        let end_formatted = self.format_seconds(self.end_time);
        format!("{} --> {}", start_formatted, end_formatted)
    }
    pub fn format_seconds(&self, seconds: f32) -> String {
        let hours = (seconds / 3600.0) as u32;
        let minutes = ((seconds % 3600.0) / 60.0) as u32;
        let secs = (seconds % 60.0) as u32;
        let millis = ((seconds % 1.0) * 1000.0) as u32;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, secs, millis)
    }
}

#[derive(Debug, Clone)]
pub struct ModelManager {
    pub cache_dir: PathBuf,
    pub download_models: HashSet<WhisperModel>,
}

impl ModelManager {
    pub fn new() -> Result<Self, String> {
        let cache_dir = PathBuf::from("./src-tauri/src/whisper-models");
        fs::create_dir_all(&cache_dir)?;
        let download_models = HashSet::new();
        Ok(ModelManager {
            cache_dir,
            download_models,
        })
    }
    pub fn is_cached(&self, model: &WhisperModel) -> bool {
        self.download_models.contains(model)
    }

    pub fn get_model_path(&self, model: &WhisperModel) -> PathBuf {
        self.cache_dir.join(model.filename())
    }
}

#[derive(Debug, Clone)]
pub struct WhisperTranscriber {
    pub model_manager: ModelManager,
    pub current_model: Option<WhisperModel>,
    pub context: Option<()>,
}

impl WhisperTranscriber {
    pub fn new() -> Result<Self, String> {
        let model_manager = ModelManager::new()?;
        Ok(WhisperTranscriber {
            model_manager,
            current_model: None,
            context: None,
        })
    }
    pub fn is_ready(&self) -> bool {
        self.current_model.is_some()
    }
    pub fn unload_model(&mut self) {
        self.current_model = None;
        self.context = None;
    }
    pub fn load_model(&mut self, model: WhisperModel) -> Result<(), String> {
        // self.model_manager.ensure_model(&model)?;
        self.current_model = Some(model);
        Ok(())
    }
}
