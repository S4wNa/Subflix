use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

// Import des modules locaux
use crate::models::subtitle_exp::{SubtitleFormat, SubtitleStyle};
use crate::models::transcription::{SubtitleSegment, WhisperModel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub input_file_path: PathBuf,
    pub audio_file_path: Option<PathBuf>, // Fichier audio extrait
    pub created_at: DateTime<Utc>,
    pub last_modified: DateTime<Utc>,
    pub whisper_model: Option<WhisperModel>,
    pub segments: Vec<SubtitleSegment>,
    pub subtitle_style: SubtitleStyle,
    pub export_format: Option<SubtitleFormat>,
    pub export_settings: ExportSettings,
    pub project_status: ProjectStatus,
    pub processing_progress: f32, // 0.0 - 1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSettings {
    pub output_directory: Option<PathBuf>,
    pub filename_prefix: Option<String>,
    pub include_original_video: bool,
    pub video_with_subtitles: bool, // Embed subtitles dans la vidéo
    pub separate_subtitle_files: bool,
    pub cinema_format: Option<CinemaFormat>,
    pub quality_preset: VideoQuality,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub status: ProjectStatus,
    pub progress: f32,
    pub input_file: String,   // AJOUT: Champ manquant
    pub segment_count: usize, // AJOUT: Champ manquant
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectStatus {
    Created,
    AudioExtracting,
    Transcribing,
    Completed,
    Failed(String),
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CinemaFormat {
    Original,  // 16:9 original
    Letterbox, // 21:9 cinéma
    Pillarbox, // Portrait avec barres
    Square,    // 1:1 Instagram
    Vertical,  // 9:16 TikTok/Stories
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VideoQuality {
    Draft,    // Rapide, basse qualité
    Standard, // Équilibre qualité/vitesse
    High,     // Haute qualité
    Cinema,   // Qualité maximale
}

impl Default for ExportSettings {
    fn default() -> Self {
        ExportSettings {
            output_directory: None,
            filename_prefix: None,
            include_original_video: false,
            video_with_subtitles: true,
            separate_subtitle_files: true,
            cinema_format: Some(CinemaFormat::Original),
            quality_preset: VideoQuality::Standard,
        }
    }
}

impl Project {
    pub fn new(name: String, input_file: PathBuf) -> Result<Self, String> {
        // Validation du fichier d'entrée
        if !input_file.exists() {
            return Err("Input file does not exist".to_string());
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        Ok(Project {
            id,
            name,
            description: None,
            input_file_path: input_file,
            audio_file_path: None,
            created_at: now,
            last_modified: now,
            whisper_model: Some(WhisperModel::Base), // Modèle par défaut
            segments: Vec::new(),
            subtitle_style: SubtitleStyle::default(),
            export_format: Some(SubtitleFormat::SRT),
            export_settings: ExportSettings::default(),
            project_status: ProjectStatus::Created,
            processing_progress: 0.0,
        })
    }
    pub fn get_duration(&self) -> Option<f64> {
        self.segments.last().map(|segment| segment.end)
    }
    pub fn is_processing(&self) -> bool {
        matches!(
            self.project_status,
            ProjectStatus::AudioExtracting | ProjectStatus::Transcribing
        )
    }

    pub fn new_with_description(
        name: String,
        input_file: PathBuf,
        description: String,
    ) -> Result<Self, String> {
        let mut project = Self::new(name, input_file)?;
        project.description = Some(description);
        Ok(project)
    }

    // Sauvegarde du projet
    pub fn save_to_file(&self, save_path: &PathBuf) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize project: {}", e))?;

        // Créer le répertoire parent si nécessaire
        if let Some(parent) = save_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        fs::write(save_path, json).map_err(|e| format!("Failed to write project file: {}", e))?;

        Ok(())
    }

    // Chargement du projet
    pub fn load_from_file(file_path: &PathBuf) -> Result<Self, String> {
        if !file_path.exists() {
            return Err("Project file does not exist".to_string());
        }

        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read project file: {}", e))?;

        let project: Project = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse project file: {}", e))?;

        Ok(project)
    }

    // Mise à jour des segments
    pub fn add_segments(&mut self, new_segments: Vec<SubtitleSegment>) -> Result<(), String> {
        self.segments = new_segments;
        self.last_modified = Utc::now();
        self.processing_progress = 1.0; // Transcription terminée
        self.project_status = ProjectStatus::Completed;
        Ok(())
    }

    // Ajout d'un segment individuel
    pub fn add_segment(&mut self, segment: SubtitleSegment) -> Result<(), String> {
        self.segments.push(segment);
        self.last_modified = Utc::now();
        Ok(())
    }

    // Suppression d'un segment
    pub fn remove_segment(&mut self, index: usize) -> Result<(), String> {
        if index >= self.segments.len() {
            return Err("Segment index out of bounds".to_string());
        }
        self.segments.remove(index);
        self.last_modified = Utc::now();
        Ok(())
    }

    // Mise à jour d'un segment
    pub fn update_segment(&mut self, index: usize, segment: SubtitleSegment) -> Result<(), String> {
        if index >= self.segments.len() {
            return Err("Segment index out of bounds".to_string());
        }
        self.segments[index] = segment;
        self.last_modified = Utc::now();
        Ok(())
    }

    // Mise à jour du statut
    pub fn update_status(&mut self, status: ProjectStatus) {
        self.project_status = status;
        self.last_modified = Utc::now();
    }

    // Mise à jour du progrès
    pub fn update_progress(&mut self, progress: f32) {
        self.processing_progress = progress.clamp(0.0, 1.0);
        self.last_modified = Utc::now();
    }

    // Définition du chemin audio
    pub fn set_audio_file_path(&mut self, audio_path: PathBuf) {
        self.audio_file_path = Some(audio_path);
        self.last_modified = Utc::now();
    }

    // Nettoyage des fichiers temporaires
    pub fn cleanup_temp_files(&self) -> Result<(), String> {
        if let Some(audio_path) = &self.audio_file_path {
            if audio_path.exists() {
                fs::remove_file(audio_path)
                    .map_err(|e| format!("Failed to cleanup audio file: {}", e))?;
            }
        }
        Ok(())
    }

    // Validation du projet
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }

        if !self.input_file_path.exists() {
            return Err("Input file no longer exists".to_string());
        }

        if let Some(audio_path) = &self.audio_file_path {
            if !audio_path.exists() {
                return Err("Audio file no longer exists".to_string());
            }
        }

        Ok(())
    }

    // Export des statistiques du projet
    pub fn get_statistics(&self) -> ProjectStatistics {
        let total_duration = self.get_duration().unwrap_or(0.0);
        let word_count = self
            .segments
            .iter()
            .map(|segment| segment.text.split_whitespace().count())
            .sum();

        let average_segment_duration = if !self.segments.is_empty() {
            self.segments
                .iter()
                .map(|segment| segment.end - segment.start)
                .sum::<f64>()
                / self.segments.len() as f64
        } else {
            0.0
        };

        ProjectStatistics {
            total_duration,
            segment_count: self.segments.len(),
            word_count,
            average_segment_duration,
            whisper_model: self.whisper_model.clone(),
            created_at: self.created_at,
            processing_time: None, // À calculer lors du processing
        }
    }

    // Clone pour backup
    pub fn create_backup(&self) -> Project {
        self.clone()
    }

    // Réinitialisation pour reprocessing
    pub fn reset_for_reprocessing(&mut self) {
        self.segments.clear();
        self.processing_progress = 0.0;
        self.project_status = ProjectStatus::Created;
        self.audio_file_path = None;
        self.last_modified = Utc::now();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStatistics {
    pub total_duration: f64,
    pub segment_count: usize,
    pub word_count: usize,
    pub average_segment_duration: f64,
    pub whisper_model: Option<WhisperModel>,
    pub created_at: DateTime<Utc>,
    pub processing_time: Option<f64>, // en secondes
}

// Manager de projets pour gérer plusieurs projets
#[derive(Debug)]
pub struct ProjectManager {
    pub projects_directory: PathBuf,
}

impl ProjectManager {
    pub fn new(projects_dir: PathBuf) -> Result<Self, String> {
        if !projects_dir.exists() {
            fs::create_dir_all(&projects_dir)
                .map_err(|e| format!("Failed to create projects directory: {}", e))?;
        }

        Ok(ProjectManager {
            projects_directory: projects_dir,
        })
    }

    pub fn save_project(&self, project: &Project) -> Result<PathBuf, String> {
        let filename = format!("{}.subflix", project.id);
        let save_path = self.projects_directory.join(filename);
        project.save_to_file(&save_path)?;
        Ok(save_path)
    }

    pub fn load_project(&self, project_id: &str) -> Result<Project, String> {
        let filename = format!("{}.subflix", project_id);
        let file_path = self.projects_directory.join(filename);
        Project::load_from_file(&file_path)
    }

    pub fn list_projects(&self) -> Result<Vec<ProjectInfo>, String> {
        let mut projects = Vec::new();

        let entries = fs::read_dir(&self.projects_directory)
            .map_err(|e| format!("Failed to read projects directory: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "subflix") {
                match Project::load_from_file(&path) {
                    Ok(project) => {
                        projects.push(ProjectInfo {
                            id: project.id,
                            name: project.name,
                            created_at: project.created_at,
                            status: project.project_status,
                            progress: project.processing_progress,
                            input_file: project.input_file_path.to_string_lossy().to_string(), // CORRECTION
                            segment_count: project.segments.len(), // CORRECTION
                        });
                    }
                    Err(_) => continue, // Skip corrupted projects
                }
            }
        }

        // Tri par date de création (plus récent en premier)
        projects.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        Ok(projects)
    }

    pub fn delete_project(&self, project_id: &str) -> Result<(), String> {
        let filename = format!("{}.subflix", project_id);
        let file_path = self.projects_directory.join(filename);

        if file_path.exists() {
            fs::remove_file(file_path).map_err(|e| format!("Failed to delete project: {}", e))?;
        }

        Ok(())
    }
}
