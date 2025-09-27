use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MediaFormat {
    MP4,
    AVI,
    MOV,
    MKV,
    WEBM,
    WAV,
    MP3,
    FLAC,
    Unknown,
}

#[derive(Debug, Deserialize)]
struct FFprobeOutput {
    format: Option<FFprobeFormat>,
    streams: Option<Vec<FFprobeStream>>,
}

#[derive(Debug, Deserialize)]
struct FFprobeFormat {
    duration: Option<String>,
    bit_rate: Option<String>,
    size: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FFprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u16>,
    bit_rate: Option<String>,
    duration: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

impl MediaFormat {
    pub fn is_video(&self) -> bool {
        matches!(
            self,
            Self::MP4 | Self::AVI | Self::MOV | Self::MKV | Self::WEBM
        )
    }

    pub fn is_audio(&self) -> bool {
        matches!(self, Self::WAV | Self::MP3 | Self::FLAC)
    }

    pub fn supports_subtitles(&self) -> bool {
        matches!(self, Self::MP4 | Self::MKV)
    }

    pub fn is_supported(&self) -> bool {
        matches!(
            self,
            Self::MP4
                | Self::AVI
                | Self::MOV
                | Self::MKV
                | Self::WEBM
                | Self::WAV
                | Self::MP3
                | Self::FLAC
        )
    }

    pub fn from_extension(from_ext: &str) -> Self {
        match from_ext.to_lowercase().as_str() {
            "mp4" => Self::MP4,
            "avi" => Self::AVI,
            "mov" => Self::MOV,
            "mkv" => Self::MKV,
            "webm" => Self::WEBM,
            "wav" => Self::WAV,
            "mp3" => Self::MP3,
            "flac" => Self::FLAC,
            _ => Self::Unknown,
        }
    }

    pub fn extension(&self) -> &str {
        match self {
            Self::MP4 => "mp4",
            Self::AVI => "avi",
            Self::MOV => "mov",
            Self::MKV => "mkv",
            Self::WEBM => "webm",
            Self::WAV => "wav",
            Self::MP3 => "mp3",
            Self::FLAC => "flac",
            Self::Unknown => "",
        }
    }

    pub fn description(&self) -> &str {
        match self {
            Self::MP4 => "MPEG-4 Video",
            Self::AVI => "Audio Video Interleave",
            Self::MOV => "QuickTime Movie",
            Self::MKV => "Matroska Video",
            Self::WEBM => "WebM Video",
            Self::WAV => "Waveform Audio",
            Self::MP3 => "MPEG Audio Layer III",
            Self::FLAC => "Free Lossless Audio Codec",
            Self::Unknown => "Format inconnu",
        }
    }

    pub fn mime_type(&self) -> &str {
        match self {
            Self::MP4 => "video/mp4",
            Self::AVI => "video/x-msvideo",
            Self::MOV => "video/quicktime",
            Self::MKV => "video/x-matroska",
            Self::WEBM => "video/webm",
            Self::WAV => "audio/wav",
            Self::MP3 => "audio/mpeg",
            Self::FLAC => "audio/flac",
            Self::Unknown => "application/octet-stream",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AudioData {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

impl AudioData {
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: u16) -> Self {
        AudioData {
            samples,
            sample_rate,
            channels,
        }
    }

    pub fn is_mono(&self) -> bool {
        self.channels == 1
    }

    pub fn is_stereo(&self) -> bool {
        self.channels == 2
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 || self.channels == 0 {
            return 0.0;
        }
        let samples = self.sample_count() as f64;
        let sample_rate = self.sample_rate as f64;
        let channels = self.channels as f64;
        samples / sample_rate / channels
    }

    pub fn to_mono(&self) -> Result<Self, String> {
        if !self.is_valid() {
            return Err("Données audio invalides, échec de conversion mono".to_string());
        }

        if self.is_mono() {
            Ok(self.clone())
        } else if self.is_stereo() {
            let mut vector_mono = Vec::<f32>::new();

            for pair in self.samples.chunks_exact(2) {
                let left = pair[0];
                let right = pair[1];
                let avg = (left + right) / 2.0;
                vector_mono.push(avg);
            }

            Ok(AudioData {
                samples: vector_mono,
                sample_rate: self.sample_rate,
                channels: 1,
            })
        } else {
            // Pour les cas multi-canal (>2), on prend simplement le premier canal
            let mut vector_mono = Vec::<f32>::new();
            let channels = self.channels as usize;

            for chunk in self.samples.chunks_exact(channels) {
                vector_mono.push(chunk[0]); // Premier canal seulement
            }

            Ok(AudioData {
                samples: vector_mono,
                sample_rate: self.sample_rate,
                channels: 1,
            })
        }
    }

    // Resampling amélioré avec validation
    pub fn resample(&self, new_sample_rate: u32) -> Result<Self, String> {
        if new_sample_rate == 0 {
            return Err("Le taux d'échantillonnage ne peut pas être zéro".to_string());
        }

        if new_sample_rate == self.sample_rate {
            return Ok(self.clone());
        }

        if !self.is_valid() {
            return Err("Données audio invalides pour le resampling".to_string());
        }

        // Resampling simple par interpolation linéaire
        let ratio = self.sample_rate as f64 / new_sample_rate as f64;
        let new_length = (self.samples.len() as f64 / ratio) as usize;

        if new_length == 0 {
            return Err("Longueur de données audio résultante invalide".to_string());
        }

        let mut new_samples = Vec::with_capacity(new_length);

        for i in 0..new_length {
            let src_index = i as f64 * ratio;
            let index_floor = src_index.floor() as usize;
            let index_ceil = (src_index.ceil() as usize).min(self.samples.len() - 1);

            if index_floor == index_ceil {
                new_samples.push(self.samples[index_floor]);
            } else {
                let frac = src_index - src_index.floor();
                let interpolated = self.samples[index_floor] * (1.0 - frac as f32)
                    + self.samples[index_ceil] * (frac as f32);
                new_samples.push(interpolated);
            }
        }

        Ok(AudioData {
            samples: new_samples,
            sample_rate: new_sample_rate,
            channels: self.channels,
        })
    }

    pub fn prepare_for_whisper(&self) -> Result<Self, String> {
        println!(
            "Préparation audio pour Whisper: {} canaux, {} Hz",
            self.channels, self.sample_rate
        );
        let mono_audio = self.to_mono()?;
        let resampled = mono_audio.resample(16000)?;
        println!(
            "Audio préparé: {} échantillons à 16kHz mono",
            resampled.sample_count()
        );
        Ok(resampled)
    }

    pub fn is_valid(&self) -> bool {
        !self.samples.is_empty()
            && self.sample_rate > 0
            && self.sample_rate <= 192000
            && self.channels > 0
            && self.channels <= 8
    }

    // Nouvelles méthodes utiles
    pub fn get_peak_amplitude(&self) -> f32 {
        self.samples
            .iter()
            .map(|&sample| sample.abs())
            .fold(0.0, f32::max)
    }

    pub fn get_rms_amplitude(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }

        let sum_squares: f32 = self.samples.iter().map(|&sample| sample * sample).sum();

        (sum_squares / self.samples.len() as f32).sqrt()
    }

    pub fn normalize(&mut self) -> Result<(), String> {
        let peak = self.get_peak_amplitude();
        if peak == 0.0 {
            return Err("Impossible de normaliser un signal silencieux".to_string());
        }

        let scale = 0.95 / peak; // Éviter la saturation
        for sample in &mut self.samples {
            *sample *= scale;
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct MediaFile {
    pub path: PathBuf,
    pub format: MediaFormat,
    pub size_bytes: Option<u64>,
}

impl MediaFile {
    pub fn new(path: PathBuf, format: MediaFormat, size_bytes: Option<u64>) -> Self {
        MediaFile {
            path,
            format,
            size_bytes,
        }
    }

    pub fn from_path(path: &str) -> Result<MediaFile, String> {
        let path_buf = PathBuf::from(path);

        if !path_buf.exists() {
            return Err(format!("Le fichier n'existe pas: {}", path));
        }

        let extension = match path_buf.extension() {
            Some(ext) => match ext.to_str() {
                Some(e) => e,
                None => return Err("Extension invalide".to_string()),
            },
            None => return Err("Impossible d'extraire l'extension du chemin".to_string()),
        };

        let format = MediaFormat::from_extension(extension);
        if format == MediaFormat::Unknown {
            return Err(format!("Format de fichier non supporté: {}", extension));
        }

        let size_bytes = match fs::metadata(&path_buf) {
            Ok(meta) => Some(meta.len()),
            Err(_) => None,
        };

        println!("Fichier média détecté: {} ({})", path, format.description());

        Ok(MediaFile {
            path: path_buf,
            format,
            size_bytes,
        })
    }

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    pub fn is_valid(&self) -> bool {
        self.exists() && self.format.is_supported()
    }

    pub fn is_audio(&self) -> bool {
        self.format.is_audio()
    }

    pub fn is_video(&self) -> bool {
        self.format.is_video()
    }

    pub fn supports_subtitles(&self) -> bool {
        self.format.supports_subtitles()
    }

    pub fn get_file_size_mb(&self) -> f64 {
        self.size_bytes.unwrap_or(0) as f64 / (1024.0 * 1024.0)
    }

    // Extraction audio améliorée avec gestion d'erreurs
    pub fn extract_audio_from_video(video_path: &str) -> Result<String, String> {
        println!("Extraction audio depuis: {}", video_path);

        let media_file = MediaFile::from_path(video_path)?;

        if !media_file.is_video() {
            return Err("Le fichier n'est pas au format vidéo".to_string());
        }

        if !media_file.is_valid() {
            return Err("Fichier vidéo invalide".to_string());
        }

        // Génération du nom de fichier de sortie dans un répertoire temporaire
        let temp_dir = std::env::temp_dir();
        let file_stem = media_file
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("audio");
        let output_path = temp_dir.join(format!("{}_audio.wav", file_stem));

        println!("Extraction vers: {}", output_path.display());

        // Vérification de la disponibilité de FFmpeg
        if !Self::check_ffmpeg() {
            return Err("FFmpeg n'est pas disponible".to_string());
        }

        // Commande FFmpeg pour extraction audio optimisée pour Whisper
        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-i")
            .arg(video_path)
            .arg("-acodec")
            .arg("pcm_s16le") // Format PCM 16-bit
            .arg("-ar")
            .arg("16000") // Sample rate 16kHz (optimal pour Whisper)
            .arg("-ac")
            .arg("1") // Mono
            .arg("-loglevel")
            .arg("error") // Réduire la verbosité
            .arg("-y") // Overwrite output file
            .arg(&output_path);

        println!("Commande FFmpeg: {:?}", cmd);

        let output = cmd
            .output()
            .map_err(|e| format!("Échec d'exécution de FFmpeg: {}", e))?;

        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Erreur FFmpeg: {}", error_msg));
        }

        // Vérification que le fichier a été créé et a une taille raisonnable
        if !output_path.exists() {
            return Err("Échec de l'extraction audio: fichier de sortie non créé".to_string());
        }

        let audio_size = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);

        if audio_size < 1024 {
            // Moins de 1KB
            return Err("Fichier audio extrait trop petit".to_string());
        }

        println!("Extraction audio réussie: {} bytes", audio_size);
        Ok(output_path.to_string_lossy().to_string())
    }

    // Vérification de la disponibilité de FFmpeg
    pub fn check_ffmpeg() -> bool {
        match Command::new("ffmpeg").arg("-version").output() {
            Ok(output) => {
                let available = output.status.success();
                if !available {
                    println!("FFmpeg n'est pas disponible");
                }
                available
            }
            Err(_) => {
                println!("FFmpeg non trouvé dans le PATH");
                false
            }
        }
    }

    // Informations média améliorées
    pub fn get_media_info(&self) -> Result<MediaInfo, String> {
        if !self.exists() {
            return Err("Le fichier n'existe pas".to_string());
        }

        println!("Analyse du fichier avec FFprobe: {}", self.path.display());

        let output = Command::new("ffprobe")
            .arg("-v")
            .arg("quiet")
            .arg("-print_format")
            .arg("json")
            .arg("-show_format")
            .arg("-show_streams")
            .arg(&self.path)
            .output()
            .map_err(|e| format!("Échec d'exécution de FFprobe: {}", e))?;

        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Erreur FFprobe: {}", error_msg));
        }

        let json_str = String::from_utf8_lossy(&output.stdout);

        // Parser le JSON avec serde_json
        let ffprobe_data: FFprobeOutput = serde_json::from_str(&json_str)
            .map_err(|e| format!("Impossible d'analyser le JSON FFprobe: {}", e))?;

        // Extraire les informations
        let mut duration = 0.0;
        let mut sample_rate = None;
        let mut channels = None;
        let mut bitrate = None;
        let mut has_audio = false;
        let mut has_video = false;
        let mut video_width = None;
        let mut video_height = None;
        let mut audio_codec = None;
        let mut video_codec = None;

        // Parser la durée depuis le format
        if let Some(format) = &ffprobe_data.format {
            if let Some(duration_str) = &format.duration {
                duration = duration_str.parse::<f64>().unwrap_or(0.0);
            }
            if let Some(bitrate_str) = &format.bit_rate {
                bitrate = bitrate_str.parse::<u32>().ok();
            }
        }

        // Parser les streams
        if let Some(streams) = &ffprobe_data.streams {
            for stream in streams {
                if let Some(codec_type) = &stream.codec_type {
                    match codec_type.as_str() {
                        "audio" => {
                            has_audio = true;
                            audio_codec = stream.codec_name.clone();

                            if let Some(sr_str) = &stream.sample_rate {
                                sample_rate = sr_str.parse::<u32>().ok();
                            }

                            channels = stream.channels;

                            if let Some(br_str) = &stream.bit_rate {
                                if let Ok(br) = br_str.parse::<u32>() {
                                    bitrate = Some(br);
                                }
                            }

                            if duration == 0.0 {
                                if let Some(dur_str) = &stream.duration {
                                    duration = dur_str.parse::<f64>().unwrap_or(0.0);
                                }
                            }
                        }
                        "video" => {
                            has_video = true;
                            video_codec = stream.codec_name.clone();
                            video_width = stream.width;
                            video_height = stream.height;
                        }
                        _ => {}
                    }
                }
            }
        }

        let info = MediaInfo {
            duration,
            has_video,
            has_audio,
            sample_rate,
            channels,
            bitrate,
            video_width,
            video_height,
            audio_codec,
            video_codec,
            file_size: self.size_bytes,
        };

        println!(
            "Analyse terminée: durée={:.2}s, audio={}, vidéo={}",
            info.duration, info.has_audio, info.has_video
        );

        Ok(info)
    }

    // Méthode helper pour obtenir des infos audio rapides
    pub fn get_audio_info(&self) -> Result<(u32, u16, f64), String> {
        let info = self.get_media_info()?;

        let sample_rate = info.sample_rate.unwrap_or(44100);
        let channels = info.channels.unwrap_or(2);
        let duration = info.duration;

        Ok((sample_rate, channels, duration))
    }

    // Vérification de compatibilité Whisper améliorée
    pub fn is_whisper_compatible(&self) -> Result<bool, String> {
        let info = self.get_media_info()?;

        let compatible = info.has_audio
            && info.duration > 0.1
            && info.duration < 3600.0
            && info.sample_rate.is_some()
            && info.channels.is_some();

        if !compatible {
            if !info.has_audio {
                return Err("Le fichier ne contient pas d'audio".to_string());
            }
            if info.duration <= 0.1 {
                return Err("Fichier audio trop court".to_string());
            }
            if info.duration >= 3600.0 {
                return Err("Fichier audio trop long (> 1h)".to_string());
            }
        }

        Ok(compatible)
    }

    // Cleanup amélioré des fichiers temporaires
    pub fn cleanup_temp_file(path: &str) -> Result<(), String> {
        let path_buf = PathBuf::from(path);
        if path_buf.exists() {
            println!("Nettoyage du fichier temporaire: {}", path);
            std::fs::remove_file(&path_buf)
                .map_err(|e| format!("Impossible de nettoyer le fichier temporaire: {}", e))?;
        }
        Ok(())
    }

    // Validation complète du fichier
    pub fn validate(&self) -> Result<(), String> {
        if !self.exists() {
            return Err("Le fichier n'existe pas".to_string());
        }

        if !self.format.is_supported() {
            return Err("Format de fichier non supporté".to_string());
        }

        if self.get_file_size_mb() == 0.0 {
            return Err("Fichier vide".to_string());
        }

        // Validation spécifique selon le type
        if self.is_video() || self.is_audio() {
            let info = self.get_media_info()?;

            if info.duration <= 0.0 {
                return Err("Durée invalide".to_string());
            }

            if self.is_audio() && !info.has_audio {
                return Err("Fichier audio sans piste audio".to_string());
            }
        }

        Ok(())
    }
}

// Structure pour les informations média enrichie
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub duration: f64,
    pub has_video: bool,
    pub has_audio: bool,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub bitrate: Option<u32>,
    pub video_width: Option<u32>,
    pub video_height: Option<u32>,
    pub audio_codec: Option<String>,
    pub video_codec: Option<String>,
    pub file_size: Option<u64>,
}

impl MediaInfo {
    pub fn get_resolution_string(&self) -> String {
        match (self.video_width, self.video_height) {
            (Some(w), Some(h)) => format!("{}x{}", w, h),
            _ => "Inconnue".to_string(),
        }
    }

    pub fn get_audio_format_string(&self) -> String {
        let codec = self.audio_codec.as_deref().unwrap_or("Inconnu");
        let sample_rate = self.sample_rate.unwrap_or(0);
        let channels = self.channels.unwrap_or(0);
        let bitrate = self.bitrate.unwrap_or(0);

        format!(
            "{} - {}Hz, {} canaux, {}kbps",
            codec,
            sample_rate,
            channels,
            bitrate / 1000
        )
    }

    pub fn get_file_size_string(&self) -> String {
        match self.file_size {
            Some(size) => {
                if size < 1024 {
                    format!("{} B", size)
                } else if size < 1024 * 1024 {
                    format!("{:.1} KB", size as f64 / 1024.0)
                } else if size < 1024 * 1024 * 1024 {
                    format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
                } else {
                    format!("{:.2} GB", size as f64 / (1024.0 * 1024.0 * 1024.0))
                }
            }
            None => "Inconnue".to_string(),
        }
    }

    pub fn is_hd(&self) -> bool {
        matches!((self.video_width, self.video_height),
            (Some(w), Some(h)) if w >= 1280 && h >= 720)
    }

    pub fn is_4k(&self) -> bool {
        matches!((self.video_width, self.video_height),
            (Some(w), Some(h)) if w >= 3840 && h >= 2160)
    }
}
