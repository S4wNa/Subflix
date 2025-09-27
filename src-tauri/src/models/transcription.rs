use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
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
            Self::LargeV3 => "ggml-large-v3.bin",
        }
    }

    pub fn size_mb(&self) -> u32 {
        match self {
            Self::Tiny => 39,
            Self::Base => 142,
            Self::Small => 466,
            Self::Medium => 1542,
            Self::LargeV3 => 3095,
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
            Self::Tiny => "Fastest, basic accuracy (~32x speed)",
            Self::Base => "Balanced speed/quality (~16x speed)",
            Self::Small => "Good quality, moderate speed (~6x speed)",
            Self::Medium => "High quality, slower (~2x speed)",
            Self::LargeV3 => "Best quality, slowest (~1x speed)",
        }
    }

    pub fn language_support(&self) -> &str {
        match self {
            Self::Tiny | Self::Base => "39 languages",
            Self::Small | Self::Medium | Self::LargeV3 => "99+ languages",
        }
    }

    pub fn all_models() -> Vec<WhisperModel> {
        vec![
            WhisperModel::Tiny,
            WhisperModel::Base,
            WhisperModel::Small,
            WhisperModel::Medium,
            WhisperModel::LargeV3,
        ]
    }

    pub fn recommend_for_duration(duration_minutes: f64) -> WhisperModel {
        match duration_minutes {
            d if d < 5.0 => WhisperModel::LargeV3,
            d if d < 30.0 => WhisperModel::Medium,
            d if d < 120.0 => WhisperModel::Small,
            _ => WhisperModel::Base,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleSegment {
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub confidence: Option<f32>,
    pub words: Option<Vec<WordSegment>>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordSegment {
    pub start: f64,
    pub end: f64,
    pub word: String,
    pub confidence: f32,
}

impl SubtitleSegment {
    pub fn new(start: f64, end: f64, text: String) -> Self {
        SubtitleSegment {
            start,
            end,
            text,
            confidence: None,
            words: None,
            language: None,
        }
    }

    pub fn new_with_confidence(start: f64, end: f64, text: String, confidence: f32) -> Self {
        SubtitleSegment {
            start,
            end,
            text,
            confidence: Some(confidence),
            words: None,
            language: None,
        }
    }

    pub fn duration(&self) -> f64 {
        self.end - self.start
    }

    pub fn format_time_range(&self) -> String {
        format!(
            "{} --> {}",
            self.format_time(self.start),
            self.format_time(self.end)
        )
    }

    pub fn format_time(&self, seconds: f64) -> String {
        let hours = (seconds / 3600.0).floor() as u32;
        let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
        let secs = seconds % 60.0;
        let whole_seconds = secs.floor() as u32;
        let milliseconds = ((secs.fract() * 1000.0).round() as u32).min(999);

        format!(
            "{:02}:{:02}:{:02}.{:03}",
            hours, minutes, whole_seconds, milliseconds
        )
    }

    pub fn is_valid(&self) -> bool {
        self.start >= 0.0
            && self.end > self.start
            && !self.text.trim().is_empty()
            && self.duration() < 60.0
    }

    pub fn clean_text(&mut self) {
        self.text = self
            .text
            .trim()
            .replace("  ", " ")
            .replace(" ,", ",")
            .replace(" .", ".")
            .replace(" ?", "?")
            .replace(" !", "!")
            .chars()
            .filter(|&c| c != '\r')
            .collect();
    }

    pub fn merge_with(&mut self, other: &SubtitleSegment) -> Result<(), String> {
        if other.start < self.end {
            return Err("Cannot merge overlapping segments".to_string());
        }

        self.end = other.end;
        self.text.push(' ');
        self.text.push_str(&other.text);

        if let (Some(conf1), Some(conf2)) = (self.confidence, other.confidence) {
            let duration1 = self.duration();
            let duration2 = other.duration();
            let total_duration = duration1 + duration2;

            if total_duration > 0.0 {
                self.confidence = Some(
                    (conf1 * duration1 as f32 + conf2 * duration2 as f32) / total_duration as f32,
                );
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ModelManager {
    pub cache_dir: PathBuf,
    pub downloaded_models: HashSet<WhisperModel>,
}

impl ModelManager {
    pub fn new() -> Result<Self, String> {
        let cache_dir = PathBuf::from("./whisper-models");

        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to create models directory: {}", e))?;

        let mut manager = ModelManager {
            cache_dir,
            downloaded_models: HashSet::new(),
        };

        manager.scan_existing_models()?;
        Ok(manager)
    }

    fn scan_existing_models(&mut self) -> Result<(), String> {
        for model in WhisperModel::all_models() {
            if self.model_exists(&model) {
                println!("Modèle trouvé : {}", model.filename());
                self.downloaded_models.insert(model);
            }
        }
        Ok(())
    }

    pub fn model_exists(&self, model: &WhisperModel) -> bool {
        self.get_model_path(model).exists()
    }

    pub fn is_downloaded(&self, model: &WhisperModel) -> bool {
        self.downloaded_models.contains(model) && self.model_exists(model)
    }

    pub fn get_model_path(&self, model: &WhisperModel) -> PathBuf {
        self.cache_dir.join(model.filename())
    }

    pub fn get_cache_size(&self) -> Result<u64, String> {
        let mut total_size = 0u64;

        for model in &self.downloaded_models {
            let path = self.get_model_path(model);
            if let Ok(metadata) = std::fs::metadata(&path) {
                total_size += metadata.len();
            }
        }

        Ok(total_size)
    }

    pub async fn download_model(&mut self, model: WhisperModel) -> Result<(), String> {
        if self.is_downloaded(&model) {
            println!("Modèle {} déjà téléchargé", model.filename());
            return Ok(());
        }

        let url = model.download_url();
        let output_path = self.get_model_path(&model);

        println!(
            "Téléchargement du modèle {} ({} MB)...",
            model.filename(),
            model.size_mb()
        );
        println!("URL: {}", url);
        println!("Destination: {}", output_path.display());

        let response = reqwest::get(url)
            .await
            .map_err(|e| format!("Échec du téléchargement: {}", e))?;

        if !response.status().is_success() {
            return Err(format!(
                "Erreur HTTP {}: {}",
                response.status(),
                response.status().canonical_reason().unwrap_or("Unknown")
            ));
        }

        let bytes = response
            .bytes()
            .await
            .map_err(|e| format!("Échec de lecture de la réponse: {}", e))?;

        let mut file = File::create(&output_path)
            .await
            .map_err(|e| format!("Impossible de créer le fichier: {}", e))?;

        file.write_all(&bytes)
            .await
            .map_err(|e| format!("Impossible d'écrire le fichier modèle: {}", e))?;

        // Vérification de l'intégrité du fichier téléchargé
        if let Ok(metadata) = std::fs::metadata(&output_path) {
            let expected_size = model.size_mb() as u64 * 1024 * 1024;
            let actual_size = metadata.len();

            println!(
                "Taille attendue: {} MB, Taille réelle: {} MB",
                expected_size / 1024 / 1024,
                actual_size / 1024 / 1024
            );

            if actual_size < expected_size * 9 / 10 {
                std::fs::remove_file(&output_path)
                    .map_err(|e| format!("Impossible de supprimer le fichier corrompu: {}", e))?;
                return Err("Le modèle téléchargé semble corrompu (taille incorrecte)".to_string());
            }
        }

        self.downloaded_models.insert(model.clone());
        println!("Modèle {} téléchargé avec succès!", model.filename());

        Ok(())
    }

    pub fn delete_model(&mut self, model: &WhisperModel) -> Result<(), String> {
        let path = self.get_model_path(model);

        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Impossible de supprimer le modèle: {}", e))?;
        }

        self.downloaded_models.remove(model);
        println!("Modèle {} supprimé", model.filename());
        Ok(())
    }

    pub fn list_downloaded_models(&self) -> Vec<WhisperModel> {
        self.downloaded_models.iter().cloned().collect()
    }
}

#[derive(Debug, Clone)]
pub struct TranscriptionOptions {
    pub language: Option<String>,
    pub translate: bool,
    pub word_timestamps: bool,
    pub max_segment_length: f64,
    pub temperature: f32,
    pub beam_size: u32,
    pub best_of: u32,
}

impl Default for TranscriptionOptions {
    fn default() -> Self {
        TranscriptionOptions {
            language: Some("fr".to_string()),
            translate: false,
            word_timestamps: true,
            max_segment_length: 10.0,
            temperature: 0.0,
            beam_size: 5,
            best_of: 5,
        }
    }
}

#[derive(Debug)]
pub struct WhisperContext {
    pub model_path: PathBuf,
    pub model_type: WhisperModel,
    pub is_loaded: bool,
}

impl WhisperContext {
    pub fn new(model_path: PathBuf, model_type: WhisperModel) -> Self {
        WhisperContext {
            model_path,
            model_type,
            is_loaded: false,
        }
    }

    pub fn initialize(&mut self) -> Result<(), String> {
        if !self.model_path.exists() {
            return Err(format!(
                "Fichier modèle introuvable: {}",
                self.model_path.display()
            ));
        }

        self.is_loaded = true;
        println!(
            "Contexte Whisper initialisé pour le modèle: {:?}",
            self.model_type
        );
        Ok(())
    }

    // NOUVELLE MÉTHODE DE TRANSCRIPTION RÉELLE
    pub async fn transcribe(
        &self,
        audio_path: &str,
        options: &TranscriptionOptions,
    ) -> Result<Vec<SubtitleSegment>, String> {
        if !self.is_loaded {
            return Err("Contexte Whisper non initialisé".to_string());
        }

        println!("Transcription réelle avec whisper.cpp: {}", audio_path);

        // Vérifier et télécharger whisper.cpp si nécessaire
        let whisper_exe = self.ensure_whisper_binary().await?;

        // Créer fichier de sortie temporaire
        let temp_dir = std::env::temp_dir();
        let output_base = temp_dir.join(format!("whisper_output_{}", std::process::id()));

        // Construire la commande whisper.cpp
        let mut cmd = std::process::Command::new(&whisper_exe);
        cmd.arg("-m")
            .arg(&self.model_path) // Modèle
            .arg("-f")
            .arg(audio_path) // Fichier audio
            .arg("-osrt") // Output SRT
            .arg("-of")
            .arg(&output_base) // Fichier de sortie
            .arg("-t")
            .arg("4"); // Threads

        // Options de langue
        if let Some(language) = &options.language {
            cmd.arg("-l").arg(language);
        }

        // Traduction
        if options.translate {
            cmd.arg("--translate");
        }

        // Timestamps des mots
        if options.word_timestamps {
            cmd.arg("-ml").arg("1");
        }

        println!("Exécution whisper.cpp: {:?}", cmd);

        // Exécuter whisper.cpp
        let output = cmd
            .output()
            .map_err(|e| format!("Échec d'exécution de whisper.cpp: {}", e))?;

        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Erreur whisper.cpp: {}", error_msg));
        }

        // Lire le fichier SRT généré
        let srt_path = format!("{}.srt", output_base.to_string_lossy());
        let segments = self.parse_srt_file(&srt_path)?;

        // Nettoyer les fichiers temporaires
        let _ = std::fs::remove_file(&srt_path);

        println!("Transcription terminée: {} segments", segments.len());
        Ok(segments)
    }

    // Télécharger whisper.cpp automatiquement
    async fn ensure_whisper_binary(&self) -> Result<PathBuf, String> {
        let whisper_dir = PathBuf::from("./whisper-bin");
        std::fs::create_dir_all(&whisper_dir)
            .map_err(|e| format!("Impossible de créer le répertoire whisper-bin: {}", e))?;

        #[cfg(target_os = "windows")]
        let whisper_exe = whisper_dir.join("whisper.exe");
        #[cfg(not(target_os = "windows"))]
        let whisper_exe = whisper_dir.join("whisper");

        // Si le binaire existe déjà, l'utiliser
        if whisper_exe.exists() {
            return Ok(whisper_exe);
        }

        println!("Téléchargement de whisper.cpp...");

        // Télécharger le binaire pré-compilé
        let download_url = self.get_whisper_binary_url();
        let response = reqwest::get(&download_url)
            .await
            .map_err(|e| format!("Échec du téléchargement: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Erreur HTTP: {}", response.status()));
        }

        let bytes = response
            .bytes()
            .await
            .map_err(|e| format!("Échec de lecture: {}", e))?;

        // Extraire l'archive ZIP ou écrire le binaire direct
        if download_url.ends_with(".zip") {
            self.extract_zip(&bytes, &whisper_dir)?;
        } else {
            tokio::fs::write(&whisper_exe, &bytes)
                .await
                .map_err(|e| format!("Impossible d'écrire le binaire: {}", e))?;
        }

        // Rendre exécutable sur Unix
        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(metadata) = std::fs::metadata(&whisper_exe) {
                let mut perms = metadata.permissions();
                perms.set_mode(0o755);
                let _ = std::fs::set_permissions(&whisper_exe, perms);
            }
        }

        if !whisper_exe.exists() {
            return Err("whisper.exe non trouvé après installation".to_string());
        }

        println!("whisper.cpp installé: {}", whisper_exe.display());
        Ok(whisper_exe)
    }

    fn extract_zip(&self, zip_data: &[u8], target_dir: &PathBuf) -> Result<(), String> {
        use std::io::Cursor;
        use zip::ZipArchive;

        let cursor = Cursor::new(zip_data);
        let mut archive =
            ZipArchive::new(cursor).map_err(|e| format!("Archive ZIP invalide: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| format!("Erreur extraction fichier {}: {}", i, e))?;

            let outpath = target_dir.join(file.mangled_name());

            if file.name().ends_with('/') {
                std::fs::create_dir_all(&outpath)
                    .map_err(|e| format!("Impossible de créer le répertoire: {}", e))?;
            } else {
                if let Some(p) = outpath.parent() {
                    std::fs::create_dir_all(p)
                        .map_err(|e| format!("Impossible de créer le répertoire parent: {}", e))?;
                }

                let mut outfile = std::fs::File::create(&outpath)
                    .map_err(|e| format!("Impossible de créer le fichier: {}", e))?;

                std::io::copy(&mut file, &mut outfile)
                    .map_err(|e| format!("Erreur de copie: {}", e))?;
            }
        }

        println!("Archive ZIP extraite vers {}", target_dir.display());
        Ok(())
    }

    fn get_whisper_binary_url(&self) -> String {
        // URLs des releases GitHub de whisper.cpp
        #[cfg(target_os = "windows")]
        return "https://github.com/ggerganov/whisper.cpp/releases/download/v1.5.4/whisper-bin-Win32.zip".to_string();

        #[cfg(target_os = "macos")]
        return "https://github.com/ggerganov/whisper.cpp/releases/download/v1.5.4/whisper-bin-macos.zip".to_string();

        #[cfg(target_os = "linux")]
        return "https://github.com/ggerganov/whisper.cpp/releases/download/v1.5.4/whisper-bin-Linux.zip".to_string();
    }

    fn parse_srt_file(&self, srt_path: &str) -> Result<Vec<SubtitleSegment>, String> {
        if !std::path::Path::new(srt_path).exists() {
            return Err("Fichier SRT non généré".to_string());
        }

        let content = std::fs::read_to_string(srt_path)
            .map_err(|e| format!("Impossible de lire le SRT: {}", e))?;

        self.parse_srt_content(&content)
    }

    fn parse_srt_content(&self, content: &str) -> Result<Vec<SubtitleSegment>, String> {
        let mut segments = Vec::new();
        let blocks: Vec<&str> = content.split("\n\n").collect();

        for block in blocks {
            let lines: Vec<&str> = block.trim().lines().collect();
            if lines.len() < 3 {
                continue;
            }

            // Ignorer le numéro de séquence (ligne 0)
            let timeline = lines[1];
            let text = lines[2..].join(" ");

            if let Ok((start, end)) = self.parse_timeline(timeline) {
                let confidence = self.estimate_confidence(&text);

                segments.push(SubtitleSegment {
                    start,
                    end,
                    text: text.trim().to_string(),
                    confidence: Some(confidence),
                    words: None,
                    language: Some("fr".to_string()),
                });
            }
        }

        Ok(segments)
    }

    fn parse_timeline(&self, timeline: &str) -> Result<(f64, f64), String> {
        let parts: Vec<&str> = timeline.split(" --> ").collect();
        if parts.len() != 2 {
            return Err(format!("Timeline invalide: {}", timeline));
        }

        let start = self.parse_time(parts[0].trim())?;
        let end = self.parse_time(parts[1].trim())?;

        Ok((start, end))
    }

    fn parse_time(&self, time_str: &str) -> Result<f64, String> {
        // Format SRT: "00:01:23,456"
        let parse_time = time_str.replace(',', ".");
        let parts: Vec<&str> = parse_time.split(':').collect();
        if parts.len() != 3 {
            return Err(format!("Format de temps invalide: {}", time_str));
        }

        let hours: f64 = parts[0]
            .parse()
            .map_err(|_| format!("Heures invalides: {}", parts[0]))?;
        let minutes: f64 = parts[1]
            .parse()
            .map_err(|_| format!("Minutes invalides: {}", parts[1]))?;
        let seconds: f64 = parts[2]
            .parse()
            .map_err(|_| format!("Secondes invalides: {}", parts[2]))?;

        Ok(hours * 3600.0 + minutes * 60.0 + seconds)
    }

    fn estimate_confidence(&self, text: &str) -> f32 {
        let base_confidence = match self.model_type {
            WhisperModel::Tiny => 0.75,
            WhisperModel::Base => 0.85,
            WhisperModel::Small => 0.90,
            WhisperModel::Medium => 0.94,
            WhisperModel::LargeV3 => 0.97,
        };

        let mut confidence: f32 = base_confidence;

        if text.len() < 5 {
            confidence -= 0.1;
        }

        // Présence de caractères spéciaux = transcription incertaine
        if text.contains('[') || text.contains('(') {
            confidence -= 0.05;
        }

        confidence.clamp(0.0, 1.0)
    }
}

#[derive(Debug)]
pub struct WhisperTranscriber {
    pub model_manager: ModelManager,
    pub current_model: Option<WhisperModel>,
    pub context: Option<WhisperContext>,
    pub options: TranscriptionOptions,
}

impl WhisperTranscriber {
    pub fn new() -> Result<Self, String> {
        let model_manager = ModelManager::new()?;

        Ok(WhisperTranscriber {
            model_manager,
            current_model: None,
            context: None,
            options: TranscriptionOptions::default(),
        })
    }

    pub fn with_options(options: TranscriptionOptions) -> Result<Self, String> {
        let mut transcriber = Self::new()?;
        transcriber.options = options;
        Ok(transcriber)
    }

    pub fn is_ready(&self) -> bool {
        self.current_model.is_some() && self.context.as_ref().map_or(false, |ctx| ctx.is_loaded)
    }

    pub async fn load_model(&mut self, model: WhisperModel) -> Result<(), String> {
        println!("Chargement du modèle: {:?}", model);

        // Téléchargement automatique si nécessaire
        if !self.model_manager.is_downloaded(&model) {
            println!("Modèle non trouvé, téléchargement en cours...");
            self.model_manager.download_model(model.clone()).await?;
        }

        let model_path = self.model_manager.get_model_path(&model);
        println!("Chemin du modèle: {}", model_path.display());

        let mut context = WhisperContext::new(model_path, model.clone());
        context.initialize()?;

        self.context = Some(context);
        self.current_model = Some(model);

        println!("Modèle chargé avec succès: {:?}", self.current_model);
        Ok(())
    }

    pub fn unload_model(&mut self) {
        self.current_model = None;
        self.context = None;
        println!("Modèle déchargé");
    }

    pub fn set_options(&mut self, options: TranscriptionOptions) {
        self.options = options;
    }

    // MISE À JOUR: Appel async de la transcription
    pub async fn transcribe_file(
        &mut self,
        audio_path: &str,
    ) -> Result<Vec<SubtitleSegment>, String> {
        if !self.is_ready() {
            return Err("Modèle non chargé. Appelez load_model() d'abord.".to_string());
        }

        if !std::path::Path::new(audio_path).exists() {
            return Err(format!("Fichier audio introuvable: {}", audio_path));
        }

        println!("Transcription du fichier: {}", audio_path);

        if let Some(context) = &self.context {
            let segments = context.transcribe(audio_path, &self.options).await?;
            self.validate_segments(&segments)?;
            println!(
                "Transcription terminée: {} segments générés",
                segments.len()
            );
            Ok(segments)
        } else {
            Err("Aucun contexte disponible".to_string())
        }
    }

    pub fn get_model_info(&self) -> Option<ModelInfo> {
        self.current_model.as_ref().map(|model| ModelInfo {
            model: model.clone(),
            size_mb: model.size_mb(),
            description: model.description().to_string(),
            language_support: model.language_support().to_string(),
            is_loaded: self.is_ready(),
        })
    }

    fn validate_segments(&self, segments: &[SubtitleSegment]) -> Result<(), String> {
        for (i, segment) in segments.iter().enumerate() {
            if !segment.is_valid() {
                return Err(format!("Segment invalide à l'index {}: {:?}", i, segment));
            }
        }

        // Vérification des chevauchements
        for i in 1..segments.len() {
            if segments[i].start < segments[i - 1].end {
                return Err(format!(
                    "Segments qui se chevauchent détectés entre {} et {}",
                    i - 1,
                    i
                ));
            }
        }

        println!("Validation des segments réussie");
        Ok(())
    }

    pub fn list_available_models(&self) -> Vec<WhisperModel> {
        WhisperModel::all_models()
    }

    pub fn list_downloaded_models(&self) -> Vec<WhisperModel> {
        self.model_manager.list_downloaded_models()
    }

    pub fn get_cache_info(&self) -> Result<(usize, u64), String> {
        let count = self.model_manager.downloaded_models.len();
        let size = self.model_manager.get_cache_size()?;
        Ok((count, size))
    }
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub model: WhisperModel,
    pub size_mb: u32,
    pub description: String,
    pub language_support: String,
    pub is_loaded: bool,
}
