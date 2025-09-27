use chrono::Utc;
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

// Import des modules locaux
use crate::models::audio_process::MediaFile;
use crate::models::project::{Project, ProjectInfo, ProjectStatus};
use crate::models::subtitle_exp::{SubtitleExporter, SubtitleFormat, SubtitleStyle};
use crate::models::transcription::{
    ModelManager, SubtitleSegment, WhisperModel, WhisperTranscriber,
};

// État global pour le suivi des transcriptions
lazy_static! {
    static ref TRANSCRIPTION_STATE: Mutex<Option<TranscriptionProgress>> = Mutex::new(None);
    static ref ACTIVE_PROJECTS: Mutex<std::collections::HashMap<String, Arc<Mutex<Project>>>> =
        Mutex::new(std::collections::HashMap::new());
}

static CANCEL_FLAG: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionProgress {
    pub project_id: String,
    pub current_step: String,
    pub progress_percent: f32,
    pub estimated_time_remaining: Option<u32>,
    pub processed_duration: Option<f64>,
    pub total_duration: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionRequest {
    pub input_file_path: String,
    pub export_format: SubtitleFormat,
    pub whisper_model: WhisperModel,
    pub project_name: String,
    pub output_directory: Option<String>,
    pub subtitle_style: Option<SubtitleStyle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub success: bool,
    pub project_id: String,
    pub output_files: Vec<String>,
    pub error_message: Option<String>,
    pub processing_time: Option<f64>,
}

// === COMMANDES TAURI PRINCIPALES ===

#[tauri::command]
pub async fn start_transcription(
    request: TranscriptionRequest,
) -> Result<TranscriptionResult, String> {
    println!("Début de transcription pour: {}", request.input_file_path);

    // Validation du fichier d'entrée
    if !std::path::Path::new(&request.input_file_path).exists() {
        return Err("Fichier d'entrée introuvable".to_string());
    }

    // Validation du format de fichier
    let media_file = MediaFile::from_path(&request.input_file_path)?;
    if !media_file.is_valid() {
        return Err("Fichier média invalide ou non supporté".to_string());
    }

    // Création du projet
    let input_path = PathBuf::from(&request.input_file_path);
    let mut project = Project::new(request.project_name.clone(), input_path)?;
    project.whisper_model = Some(request.whisper_model.clone());
    project.export_format = Some(request.export_format.clone());

    if let Some(style) = request.subtitle_style.clone() {
        project.subtitle_style = style;
    }

    let project_id = project.id.clone();
    let project_id_for_result = project_id.clone();
    let project_arc = Arc::new(Mutex::new(project));

    // Enregistrer le projet actif
    {
        let mut active_projects = ACTIVE_PROJECTS.lock().unwrap();
        active_projects.insert(project_id.clone(), project_arc.clone());
    }

    // Réinitialiser le flag d'annulation
    CANCEL_FLAG.store(false, Ordering::Relaxed);

    // Lancer la transcription en arrière-plan
    let request_clone = request.clone();
    let project_id_clone = project_id.clone();
    let project_arc_clone = project_arc.clone();

    tokio::spawn(async move {
        let start_time = std::time::Instant::now();
        let result =
            process_transcription(request_clone, project_id_clone, project_arc_clone).await;
        let processing_time = start_time.elapsed().as_secs_f64();
        cleanup_transcription_state(&project_id, processing_time, result.is_ok()).await;
    });

    Ok(TranscriptionResult {
        success: true,
        project_id: project_id_for_result,
        output_files: vec![],
        error_message: None,
        processing_time: None,
    })
}

#[tauri::command]
pub async fn get_transcription_progress() -> Result<TranscriptionProgress, String> {
    let state = TRANSCRIPTION_STATE.lock().unwrap();
    match state.as_ref() {
        Some(progress) => Ok(progress.clone()),
        None => Err("Aucune transcription en cours".to_string()),
    }
}

#[tauri::command]
pub async fn cancel_transcription() -> Result<bool, String> {
    println!("Annulation de la transcription demandée");
    CANCEL_FLAG.store(true, Ordering::Relaxed);

    // Mettre à jour tous les projets actifs
    {
        let active_projects = ACTIVE_PROJECTS.lock().unwrap();
        for (_, project_arc) in active_projects.iter() {
            if let Ok(mut project) = project_arc.try_lock() {
                project.update_status(ProjectStatus::Cancelled);
            }
        }
    }

    // Réinitialiser l'état
    *TRANSCRIPTION_STATE.lock().unwrap() = None;

    Ok(true)
}

#[tauri::command]
pub async fn get_project_info(project_id: String) -> Result<ProjectInfo, String> {
    let active_projects = ACTIVE_PROJECTS.lock().unwrap();

    if let Some(project_arc) = active_projects.get(&project_id) {
        let project = project_arc.lock().unwrap();

        Ok(ProjectInfo {
            id: project.id.clone(),
            name: project.name.clone(),
            status: project.project_status.clone(),
            progress: project.processing_progress,
            created_at: project.created_at,
            input_file: project.input_file_path.to_string_lossy().to_string(),
            segment_count: project.segments.len(),
        })
    } else {
        Err("Projet non trouvé".to_string())
    }
}

#[tauri::command]
pub async fn list_active_projects() -> Result<Vec<ProjectInfo>, String> {
    let active_projects = ACTIVE_PROJECTS.lock().unwrap();
    let mut projects_info = Vec::new();

    for (_, project_arc) in active_projects.iter() {
        if let Ok(project) = project_arc.try_lock() {
            projects_info.push(ProjectInfo {
                id: project.id.clone(),
                name: project.name.clone(),
                status: project.project_status.clone(),
                progress: project.processing_progress,
                created_at: project.created_at,
                input_file: project.input_file_path.to_string_lossy().to_string(),
                segment_count: project.segments.len(),
            });
        }
    }

    Ok(projects_info)
}

#[tauri::command]
pub async fn export_subtitles(
    project_id: String,
    formats: Vec<SubtitleFormat>,
    output_directory: String,
) -> Result<Vec<String>, String> {
    let active_projects = ACTIVE_PROJECTS.lock().unwrap();

    let project_arc = active_projects
        .get(&project_id)
        .ok_or("Projet non trouvé")?;

    let project = project_arc.lock().unwrap();

    if project.segments.is_empty() {
        return Err("Aucun segment de transcription disponible".to_string());
    }

    let exporter = SubtitleExporter::new(project.segments.clone(), project.subtitle_style.clone());
    let mut output_files = Vec::new();

    for format in formats {
        let filename = format!(
            "{}_{}.{}",
            project.name.replace(' ', "_"),
            project.id,
            format.extension()
        );
        let output_path = PathBuf::from(&output_directory).join(filename);

        exporter.export_to_file(format, &output_path)?;
        output_files.push(output_path.to_string_lossy().to_string());
    }

    Ok(output_files)
}

#[tauri::command]
pub async fn download_whisper_model(model: WhisperModel) -> Result<bool, String> {
    println!("Téléchargement du modèle Whisper: {:?}", model);
    let mut model_manager = ModelManager::new()?;
    model_manager.download_model(model).await?;
    Ok(true)
}

#[tauri::command]
pub async fn export_video_with_subtitles(
    project_id: String,
    output_path: String,
    cinema_format: String,
    quality_preset: String,
) -> Result<String, String> {
    println!(
        "Export vidéo pour projet {}: format={}, qualité={}",
        project_id, cinema_format, quality_preset
    );

    let active_projects = ACTIVE_PROJECTS.lock().unwrap();
    let project_arc = active_projects
        .get(&project_id)
        .ok_or("Projet non trouvé")?;

    let project = project_arc.lock().unwrap();

    if project.segments.is_empty() {
        return Err("Aucun segment de transcription disponible".to_string());
    }

    // Créer un fichier SRT temporaire pour FFmpeg
    let temp_dir = std::env::temp_dir();
    let temp_srt = temp_dir.join(format!("temp_subtitles_{}.srt", project_id));
    let exporter = SubtitleExporter::new(project.segments.clone(), project.subtitle_style.clone());
    exporter.export_to_file(SubtitleFormat::SRT, &temp_srt)?;

    // Construire la commande FFmpeg selon le format
    let mut ffmpeg_cmd = std::process::Command::new("ffmpeg");
    ffmpeg_cmd
        .arg("-i")
        .arg(&project.input_file_path.to_string_lossy().to_string())
        .arg("-vf");

    // Filtres vidéo selon le format cinéma
    let video_filter = match cinema_format.as_str() {
        "letterbox" => format!(
            "scale=1920:800,pad=1920:1080:0:140:black,subtitles={}",
            temp_srt.to_string_lossy()
        ),
        "vertical" => format!(
            "scale=608:1080,pad=1080:1920:236:0:black,subtitles={}",
            temp_srt.to_string_lossy()
        ),
        "square" => format!("scale=1080:1080,subtitles={}", temp_srt.to_string_lossy()),
        _ => format!("subtitles={}", temp_srt.to_string_lossy()), // Original
    };

    ffmpeg_cmd.arg(&video_filter);

    // Presets de qualité
    match quality_preset.as_str() {
        "draft" => {
            ffmpeg_cmd.args(&["-crf", "28", "-preset", "ultrafast"]);
        }
        "standard" => {
            ffmpeg_cmd.args(&["-crf", "23", "-preset", "medium"]);
        }
        "high" => {
            ffmpeg_cmd.args(&["-crf", "18", "-preset", "slow"]);
        }
        "cinema" => {
            ffmpeg_cmd.args(&["-crf", "15", "-preset", "veryslow"]);
        }
        _ => {
            ffmpeg_cmd.args(&["-crf", "23", "-preset", "medium"]);
        }
    }

    ffmpeg_cmd.args(&["-y", &output_path]);

    println!("Commande FFmpeg: {:?}", ffmpeg_cmd);

    // Exécuter FFmpeg
    let output = ffmpeg_cmd
        .output()
        .map_err(|e| format!("Échec d'exécution de FFmpeg: {}", e))?;

    if !output.status.success() {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Erreur FFmpeg: {}", error_msg));
    }

    // Nettoyer le fichier temporaire
    let _ = std::fs::remove_file(&temp_srt);

    println!("Export vidéo terminé: {}", output_path);
    Ok(output_path)
}

#[tauri::command]
pub async fn cleanup_old_projects(max_age_hours: u64) -> Result<usize, String> {
    let mut active_projects = ACTIVE_PROJECTS.lock().unwrap();
    let now = Utc::now();
    let mut removed_count = 0;

    active_projects.retain(|_, project_arc| {
        if let Ok(project) = project_arc.try_lock() {
            let age = now.signed_duration_since(project.created_at);
            let should_keep = age.num_hours() < max_age_hours as i64 || project.is_processing();

            if !should_keep {
                removed_count += 1;
                let _ = project.cleanup_temp_files();
            }

            should_keep
        } else {
            true
        }
    });

    println!("Nettoyage: {} projets supprimés", removed_count);
    Ok(removed_count)
}

#[tauri::command]
pub async fn get_system_info() -> Result<serde_json::Value, String> {
    use serde_json::json;

    let ffmpeg_available = check_ffmpeg_availability();
    let active_count = ACTIVE_PROJECTS.lock().unwrap().len();
    let cancel_flag = CANCEL_FLAG.load(Ordering::Relaxed);

    println!(
        "Info système - FFmpeg: {}, Projets actifs: {}",
        ffmpeg_available, active_count
    );

    Ok(json!({
        "ffmpeg_available": ffmpeg_available,
        "whisper_models_path": get_whisper_models_directory(),
        "active_projects_count": active_count,
        "cancel_flag": cancel_flag,
    }))
}

#[tauri::command]
pub async fn list_available_models() -> Result<Vec<String>, String> {
    let models = WhisperModel::all_models()
        .into_iter()
        .map(|m| format!("{:?}", m))
        .collect();
    Ok(models)
}

#[tauri::command]
pub async fn list_downloaded_models() -> Result<Vec<String>, String> {
    let model_manager = ModelManager::new()?;
    let models = model_manager
        .list_downloaded_models()
        .into_iter()
        .map(|m| format!("{:?}", m))
        .collect();
    Ok(models)
}

// === LOGIQUE PRINCIPALE DE TRANSCRIPTION ===

async fn process_transcription(
    request: TranscriptionRequest,
    project_id: String,
    project_arc: Arc<Mutex<Project>>,
) -> Result<Vec<String>, String> {
    println!("Début du traitement de transcription pour {}", project_id);

    // ÉTAPE 1: Validation et initialisation
    update_progress(
        &project_id,
        "Validation du fichier d'entrée...",
        5.0,
        Some(180),
        None,
        None,
    )
    .await;

    {
        let mut project = project_arc.lock().unwrap();
        project.update_status(ProjectStatus::AudioExtracting);
    }

    if CANCEL_FLAG.load(Ordering::Relaxed) {
        return Err("Transcription annulée".to_string());
    }

    let media_file = MediaFile::from_path(&request.input_file_path)?;
    if !media_file.is_valid() {
        return Err("Fichier média invalide".to_string());
    }

    // ÉTAPE 2: Extraction audio
    update_progress(
        &project_id,
        "Extraction audio de la vidéo...",
        15.0,
        Some(120),
        None,
        None,
    )
    .await;

    let audio_path = if media_file.is_video() {
        let extracted_path = MediaFile::extract_audio_from_video(&request.input_file_path)?;

        {
            let mut project = project_arc.lock().unwrap();
            project.set_audio_file_path(PathBuf::from(&extracted_path));
        }

        extracted_path
    } else {
        request.input_file_path.clone()
    };

    if CANCEL_FLAG.load(Ordering::Relaxed) {
        return Err("Transcription annulée".to_string());
    }

    // ÉTAPE 3: Chargement du modèle Whisper
    update_progress(
        &project_id,
        "Chargement du modèle Whisper...",
        30.0,
        Some(90),
        None,
        None,
    )
    .await;

    {
        let mut project = project_arc.lock().unwrap();
        project.update_status(ProjectStatus::Transcribing);
    }

    let mut transcriber = WhisperTranscriber::new()?;
    transcriber
        .load_model(request.whisper_model.clone())
        .await?;

    if CANCEL_FLAG.load(Ordering::Relaxed) {
        return Err("Transcription annulée".to_string());
    }

    // ÉTAPE 4: Transcription
    update_progress(
        &project_id,
        "Transcription audio...",
        50.0,
        Some(60),
        None,
        None,
    )
    .await;

    let segments = transcribe_with_progress(&mut transcriber, &audio_path, &project_id).await?;

    if CANCEL_FLAG.load(Ordering::Relaxed) {
        return Err("Transcription annulée".to_string());
    }

    // ÉTAPE 5: Sauvegarde des segments dans le projet
    update_progress(
        &project_id,
        "Traitement des résultats de transcription...",
        85.0,
        Some(15),
        None,
        None,
    )
    .await;

    {
        let mut project = project_arc.lock().unwrap();
        project.add_segments(segments)?;
        project.update_status(ProjectStatus::Completed);
    }

    // ÉTAPE 6: Export des sous-titres
    update_progress(
        &project_id,
        "Génération des fichiers de sous-titres...",
        95.0,
        Some(5),
        None,
        None,
    )
    .await;

    let output_files = export_project_subtitles(&project_arc, &request).await?;

    // Nettoyage des fichiers temporaires
    if media_file.is_video() {
        let _ = MediaFile::cleanup_temp_file(&audio_path);
    }

    update_progress(
        &project_id,
        "Transcription terminée!",
        100.0,
        None,
        None,
        None,
    )
    .await;

    println!("Transcription terminée avec succès pour {}", project_id);
    Ok(output_files)
}

async fn transcribe_with_progress(
    transcriber: &mut WhisperTranscriber,
    audio_path: &str,
    project_id: &str,
) -> Result<Vec<SubtitleSegment>, String> {
    println!("Début de la transcription de {}", audio_path);

    // CHANGEMENT PRINCIPAL : .await ajouté ici
    let segments = transcriber.transcribe_file(audio_path).await?;

    // Simulation de progrès pendant la transcription
    for i in 0..10 {
        if CANCEL_FLAG.load(Ordering::Relaxed) {
            return Err("Transcription annulée".to_string());
        }

        let progress = 50.0 + (i as f32 * 3.0); // 50% -> 80%
        let remaining_time = Some((10 - i) * 6);

        update_progress(
            project_id,
            "Transcription audio...",
            progress,
            remaining_time,
            None,
            None,
        )
        .await;
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    }

    println!(
        "Transcription terminée: {} segments générés",
        segments.len()
    );
    Ok(segments)
}

async fn export_project_subtitles(
    project_arc: &Arc<Mutex<Project>>,
    request: &TranscriptionRequest,
) -> Result<Vec<String>, String> {
    let project = project_arc.lock().unwrap();
    let exporter = SubtitleExporter::new(project.segments.clone(), project.subtitle_style.clone());

    let output_dir = request
        .output_directory
        .as_ref()
        .map(|d| PathBuf::from(d))
        .unwrap_or_else(|| {
            project
                .input_file_path
                .parent()
                .unwrap_or(&PathBuf::from("."))
                .to_path_buf()
        });

    let base_filename = format!("{}_{}", project.name.replace(' ', "_"), project.id);

    let base_path = output_dir.join(base_filename);
    let base_path_str = base_path.to_string_lossy();

    let filename = format!("{}.{}", base_path_str, request.export_format.extension());
    let output_path = PathBuf::from(filename);

    exporter.export_to_file(request.export_format.clone(), &output_path)?;

    println!("Sous-titres exportés vers: {}", output_path.display());
    Ok(vec![output_path.to_string_lossy().to_string()])
}

// === FONCTIONS UTILITAIRES ===

async fn update_progress(
    project_id: &str,
    step: &str,
    percent: f32,
    time_remaining: Option<u32>,
    processed_duration: Option<f64>,
    total_duration: Option<f64>,
) {
    let progress = TranscriptionProgress {
        project_id: project_id.to_string(),
        current_step: step.to_string(),
        progress_percent: percent.clamp(0.0, 100.0),
        estimated_time_remaining: time_remaining,
        processed_duration,
        total_duration,
    };

    *TRANSCRIPTION_STATE.lock().unwrap() = Some(progress);

    // Mettre à jour aussi le projet
    if let Some(project_arc) = ACTIVE_PROJECTS.lock().unwrap().get(project_id) {
        if let Ok(mut project) = project_arc.try_lock() {
            project.update_progress(percent / 100.0);
        }
    }
}

async fn cleanup_transcription_state(project_id: &str, _processing_time: f64, success: bool) {
    *TRANSCRIPTION_STATE.lock().unwrap() = None;

    if let Some(project_arc) = ACTIVE_PROJECTS.lock().unwrap().get(project_id) {
        if let Ok(mut project) = project_arc.try_lock() {
            if success {
                project.update_status(ProjectStatus::Completed);
            } else {
                project.update_status(ProjectStatus::Failed(
                    "Échec de la transcription".to_string(),
                ));
            }
        }
    }

    println!(
        "Nettoyage de l'état de transcription pour {}: succès={}",
        project_id, success
    );
}

fn check_ffmpeg_availability() -> bool {
    match std::process::Command::new("ffmpeg")
        .arg("-version")
        .output()
    {
        Ok(output) => {
            let available = output.status.success();
            println!(
                "Vérification FFmpeg: {}",
                if available {
                    "disponible"
                } else {
                    "indisponible"
                }
            );
            available
        }
        Err(_) => {
            println!("FFmpeg non trouvé");
            false
        }
    }
}

fn get_whisper_models_directory() -> String {
    "./whisper-models".to_string()
}
