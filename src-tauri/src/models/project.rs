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
    pub audio_file_path: Option<PathBuf>,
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
    pub video_with_subtitles: bool,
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
    pub input_file: String,
    pub segment_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectStatus {
    Created,
    AudioExtracting,
    Transcribing,
    Completed,
    Failed(String),
    Cancelled,
}

impl ProjectStatus {
    pub fn is_processing(&self) -> bool {
        matches!(
            self,
            ProjectStatus::AudioExtracting | ProjectStatus::Transcribing
        )
    }

    pub fn is_finished(&self) -> bool {
        matches!(
            self,
            ProjectStatus::Completed | ProjectStatus::Failed(_) | ProjectStatus::Cancelled
        )
    }

    pub fn description(&self) -> &str {
        match self {
            ProjectStatus::Created => "Créé",
            ProjectStatus::AudioExtracting => "Extraction audio",
            ProjectStatus::Transcribing => "Transcription en cours",
            ProjectStatus::Completed => "Terminé",
            ProjectStatus::Failed(_) => "Échec",
            ProjectStatus::Cancelled => "Annulé",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CinemaFormat {
    Original,  // 16:9 original
    Letterbox, // 21:9 cinéma
    Pillarbox, // Portrait avec barres
    Square,    // 1:1 Instagram
    Vertical,  // 9:16 TikTok/Stories
}

impl CinemaFormat {
    pub fn description(&self) -> &str {
        match self {
            CinemaFormat::Original => "Original (16:9)",
            CinemaFormat::Letterbox => "Cinéma (21:9)",
            CinemaFormat::Pillarbox => "Portrait avec barres",
            CinemaFormat::Square => "Carré (1:1)",
            CinemaFormat::Vertical => "Vertical (9:16)",
        }
    }

    pub fn aspect_ratio(&self) -> (u32, u32) {
        match self {
            CinemaFormat::Original => (16, 9),
            CinemaFormat::Letterbox => (21, 9),
            CinemaFormat::Pillarbox => (4, 3),
            CinemaFormat::Square => (1, 1),
            CinemaFormat::Vertical => (9, 16),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VideoQuality {
    Draft,    // Rapide, basse qualité
    Standard, // Équilibre qualité/vitesse
    High,     // Haute qualité
    Cinema,   // Qualité maximale
}

impl VideoQuality {
    pub fn description(&self) -> &str {
        match self {
            VideoQuality::Draft => "Brouillon (rapide)",
            VideoQuality::Standard => "Standard",
            VideoQuality::High => "Haute qualité",
            VideoQuality::Cinema => "Qualité cinéma",
        }
    }

    pub fn crf_value(&self) -> u8 {
        match self {
            VideoQuality::Draft => 28,
            VideoQuality::Standard => 23,
            VideoQuality::High => 18,
            VideoQuality::Cinema => 15,
        }
    }

    pub fn preset(&self) -> &str {
        match self {
            VideoQuality::Draft => "ultrafast",
            VideoQuality::Standard => "medium",
            VideoQuality::High => "slow",
            VideoQuality::Cinema => "veryslow",
        }
    }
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
            return Err("Le fichier d'entrée n'existe pas".to_string());
        }

        // Validation du nom
        if name.trim().is_empty() {
            return Err("Le nom du projet ne peut pas être vide".to_string());
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        println!("Création du projet '{}' avec ID: {}", name, id);

        Ok(Project {
            id,
            name: name.trim().to_string(),
            description: None,
            input_file_path: input_file,
            audio_file_path: None,
            created_at: now,
            last_modified: now,
            whisper_model: Some(WhisperModel::Base),
            segments: Vec::new(),
            subtitle_style: SubtitleStyle::default(),
            export_format: Some(SubtitleFormat::SRT),
            export_settings: ExportSettings::default(),
            project_status: ProjectStatus::Created,
            processing_progress: 0.0,
        })
    }

    pub fn new_with_description(
        name: String,
        input_file: PathBuf,
        description: String,
    ) -> Result<Self, String> {
        let mut project = Self::new(name, input_file)?;
        project.description = Some(description.trim().to_string());
        Ok(project)
    }

    // Getters
    pub fn get_duration(&self) -> Option<f64> {
        self.segments.last().map(|segment| segment.end)
    }

    pub fn is_processing(&self) -> bool {
        self.project_status.is_processing()
    }

    pub fn is_finished(&self) -> bool {
        self.project_status.is_finished()
    }

    pub fn get_progress_percentage(&self) -> u8 {
        (self.processing_progress * 100.0).round() as u8
    }

    // Sauvegarde et chargement
    pub fn save_to_file(&self, save_path: &PathBuf) -> Result<(), String> {
        println!(
            "Sauvegarde du projet {} vers {}",
            self.name,
            save_path.display()
        );

        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Impossible de sérialiser le projet: {}", e))?;

        // Créer le répertoire parent si nécessaire
        if let Some(parent) = save_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Impossible de créer le répertoire: {}", e))?;
        }

        fs::write(save_path, json)
            .map_err(|e| format!("Impossible d'écrire le fichier projet: {}", e))?;

        println!("Projet sauvegardé avec succès");
        Ok(())
    }

    pub fn load_from_file(file_path: &PathBuf) -> Result<Self, String> {
        if !file_path.exists() {
            return Err("Le fichier projet n'existe pas".to_string());
        }

        println!("Chargement du projet depuis {}", file_path.display());

        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Impossible de lire le fichier projet: {}", e))?;

        let project: Project = serde_json::from_str(&content)
            .map_err(|e| format!("Impossible d'analyser le fichier projet: {}", e))?;

        // Validation après chargement
        if let Err(validation_error) = project.validate() {
            println!(
                "Attention: Projet chargé avec des erreurs de validation: {}",
                validation_error
            );
        }

        println!("Projet '{}' chargé avec succès", project.name);
        Ok(project)
    }

    // Gestion des segments
    pub fn add_segments(&mut self, new_segments: Vec<SubtitleSegment>) -> Result<(), String> {
        if new_segments.is_empty() {
            return Err("Aucun segment à ajouter".to_string());
        }

        println!("Ajout de {} segments au projet", new_segments.len());
        self.segments = new_segments;
        self.last_modified = Utc::now();
        self.processing_progress = 1.0;
        self.project_status = ProjectStatus::Completed;
        Ok(())
    }

    pub fn add_segment(&mut self, segment: SubtitleSegment) -> Result<(), String> {
        if !segment.is_valid() {
            return Err("Segment invalide".to_string());
        }

        self.segments.push(segment);
        self.last_modified = Utc::now();
        Ok(())
    }

    pub fn remove_segment(&mut self, index: usize) -> Result<(), String> {
        if index >= self.segments.len() {
            return Err("Index de segment hors limites".to_string());
        }

        self.segments.remove(index);
        self.last_modified = Utc::now();
        println!("Segment {} supprimé", index);
        Ok(())
    }

    pub fn update_segment(&mut self, index: usize, segment: SubtitleSegment) -> Result<(), String> {
        if index >= self.segments.len() {
            return Err("Index de segment hors limites".to_string());
        }

        if !segment.is_valid() {
            return Err("Segment invalide".to_string());
        }

        self.segments[index] = segment;
        self.last_modified = Utc::now();
        Ok(())
    }

    // Mise à jour du statut et progrès
    pub fn update_status(&mut self, status: ProjectStatus) {
        println!(
            "Changement de statut: {:?} -> {:?}",
            self.project_status, status
        );
        self.project_status = status;
        self.last_modified = Utc::now();
    }

    pub fn update_progress(&mut self, progress: f32) {
        let old_progress = self.processing_progress;
        self.processing_progress = progress.clamp(0.0, 1.0);
        self.last_modified = Utc::now();

        if (self.processing_progress - old_progress).abs() > 0.1 {
            println!("Progrès: {:.1}%", self.processing_progress * 100.0);
        }
    }

    // Gestion des fichiers
    pub fn set_audio_file_path(&mut self, audio_path: PathBuf) {
        println!("Fichier audio défini: {}", audio_path.display());
        self.audio_file_path = Some(audio_path);
        self.last_modified = Utc::now();
    }

    pub fn cleanup_temp_files(&self) -> Result<(), String> {
        let mut cleaned = 0;

        if let Some(audio_path) = &self.audio_file_path {
            if audio_path.exists() {
                fs::remove_file(audio_path)
                    .map_err(|e| format!("Impossible de nettoyer le fichier audio: {}", e))?;
                cleaned += 1;
            }
        }

        if cleaned > 0 {
            println!(
                "Nettoyage: {} fichier(s) temporaire(s) supprimé(s)",
                cleaned
            );
        }

        Ok(())
    }

    // Validation
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Le nom du projet ne peut pas être vide".to_string());
        }

        if !self.input_file_path.exists() {
            return Err("Le fichier d'entrée n'existe plus".to_string());
        }

        if let Some(audio_path) = &self.audio_file_path {
            if !audio_path.exists() {
                return Err("Le fichier audio n'existe plus".to_string());
            }
        }

        // Validation des segments
        for (i, segment) in self.segments.iter().enumerate() {
            if !segment.is_valid() {
                return Err(format!("Segment {} invalide", i));
            }
        }

        Ok(())
    }

    // Statistiques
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
            processing_time: None,
        }
    }

    // Utilitaires
    pub fn create_backup(&self) -> Project {
        let mut backup = self.clone();
        backup.id = format!("{}_backup", self.id);
        backup.name = format!("{} (Sauvegarde)", self.name);
        backup
    }

    pub fn reset_for_reprocessing(&mut self) {
        println!("Réinitialisation du projet pour retraitement");
        self.segments.clear();
        self.processing_progress = 0.0;
        self.project_status = ProjectStatus::Created;
        self.audio_file_path = None;
        self.last_modified = Utc::now();
    }

    // Nouvelles méthodes utiles
    pub fn get_file_size(&self) -> Result<u64, String> {
        self.input_file_path
            .metadata()
            .map(|m| m.len())
            .map_err(|e| format!("Impossible d'obtenir la taille du fichier: {}", e))
    }

    pub fn get_file_extension(&self) -> Option<String> {
        self.input_file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
    }

    pub fn is_audio_extracted(&self) -> bool {
        self.audio_file_path.is_some()
    }

    pub fn has_segments(&self) -> bool {
        !self.segments.is_empty()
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
    pub processing_time: Option<f64>,
}

impl ProjectStatistics {
    pub fn words_per_minute(&self) -> f64 {
        if self.total_duration > 0.0 {
            (self.word_count as f64) * 60.0 / self.total_duration
        } else {
            0.0
        }
    }

    pub fn segments_per_minute(&self) -> f64 {
        if self.total_duration > 0.0 {
            (self.segment_count as f64) * 60.0 / self.total_duration
        } else {
            0.0
        }
    }
}

// Manager de projets
#[derive(Debug)]
pub struct ProjectManager {
    pub projects_directory: PathBuf,
}

impl ProjectManager {
    pub fn new(projects_dir: PathBuf) -> Result<Self, String> {
        if !projects_dir.exists() {
            println!(
                "Création du répertoire de projets: {}",
                projects_dir.display()
            );
            fs::create_dir_all(&projects_dir)
                .map_err(|e| format!("Impossible de créer le répertoire de projets: {}", e))?;
        }

        println!(
            "Gestionnaire de projets initialisé: {}",
            projects_dir.display()
        );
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
            .map_err(|e| format!("Impossible de lire le répertoire de projets: {}", e))?;

        for entry in entries {
            let entry =
                entry.map_err(|e| format!("Impossible de lire l'entrée du répertoire: {}", e))?;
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
                            input_file: project.input_file_path.to_string_lossy().to_string(),
                            segment_count: project.segments.len(),
                        });
                    }
                    Err(error) => {
                        println!(
                            "Impossible de charger le projet {}: {}",
                            path.display(),
                            error
                        );
                        continue;
                    }
                }
            }
        }

        // Tri par date de création (plus récent en premier)
        projects.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        println!("Trouvé {} projet(s)", projects.len());
        Ok(projects)
    }

    pub fn delete_project(&self, project_id: &str) -> Result<(), String> {
        let filename = format!("{}.subflix", project_id);
        let file_path = self.projects_directory.join(filename);

        if file_path.exists() {
            fs::remove_file(&file_path)
                .map_err(|e| format!("Impossible de supprimer le projet: {}", e))?;
            println!("Projet {} supprimé", project_id);
        } else {
            return Err("Le projet n'existe pas".to_string());
        }

        Ok(())
    }

    pub fn project_exists(&self, project_id: &str) -> bool {
        let filename = format!("{}.subflix", project_id);
        let file_path = self.projects_directory.join(filename);
        file_path.exists()
    }

    pub fn get_projects_count(&self) -> usize {
        self.list_projects().map(|p| p.len()).unwrap_or(0)
    }
}
