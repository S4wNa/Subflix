// src/lib.rs

pub mod models {
    pub mod audio_process;
    pub mod project;
    pub mod subtitle_exp;
    pub mod tauri_commands;
    pub mod transcription;
}

// Re-export des structures principales pour faciliter l'utilisation
pub use models::audio_process::{AudioData, MediaFile, MediaFormat};
pub use models::project::{Project, ProjectInfo, ProjectManager, ProjectStatus};
pub use models::subtitle_exp::{SubtitleExporter, SubtitleFormat, SubtitleStyle};
pub use models::tauri_commands::*;
pub use models::transcription::{SubtitleSegment, WhisperModel, WhisperTranscriber};

// Configuration pour Tauri
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            // Commandes principales
            start_transcription,
            get_transcription_progress,
            cancel_transcription,
            // Gestion des projets
            get_project_info,
            list_active_projects,
            export_subtitles,
            export_video_with_subtitles, // AJOUT: Export vidéo avec sous-titres incrustés
            // Utilitaires
            cleanup_old_projects,
            get_system_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
