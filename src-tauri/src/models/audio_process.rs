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
}

#[derive(Debug, Deserialize)]
struct FFprobeStream {
    codec_type: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u16>,
    bit_rate: Option<String>,
    duration: Option<String>,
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
            return Err("Audio data invalid, to_mono failed".to_string());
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

    // Implémentation basique du resampling (à améliorer avec une vraie librairie)
    pub fn resample(&self, new_sample_rate: u32) -> Self {
        if new_sample_rate == self.sample_rate {
            return self.clone();
        }

        // Resampling simple par interpolation linéaire
        let ratio = self.sample_rate as f64 / new_sample_rate as f64;
        let new_length = (self.samples.len() as f64 / ratio) as usize;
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

        AudioData {
            samples: new_samples,
            sample_rate: new_sample_rate,
            channels: self.channels,
        }
    }

    pub fn prepare_for_whisper(&self) -> Result<Self, String> {
        let mono_audio = self.to_mono()?;
        Ok(mono_audio.resample(16000))
    }

    pub fn is_valid(&self) -> bool {
        !self.samples.is_empty() && self.sample_rate > 0 && self.channels > 0 && self.channels <= 8
        // Support jusqu'à 8 canaux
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

        let extension = match path_buf.extension() {
            Some(ext) => match ext.to_str() {
                Some(e) => e,
                None => return Err("Extension invalid".to_string()),
            },
            None => return Err("Couldn't extract the extension from the path".to_string()),
        };

        let format = MediaFormat::from_extension(extension);

        let size_bytes = match fs::metadata(&path_buf) {
            Ok(meta) => Some(meta.len()),
            Err(_) => None,
        };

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

    // Implémentation réelle de l'extraction audio avec FFmpeg
    pub fn extract_audio_from_video(video_path: &str) -> Result<String, String> {
        let media_file = MediaFile::from_path(video_path)?;

        if !media_file.is_video() {
            return Err("File is not a video format".to_string());
        }

        if !media_file.is_valid() {
            return Err("Invalid video file".to_string());
        }

        // Génération du nom de fichier de sortie
        let output_path =
            video_path.replace(&format!(".{}", media_file.format.extension()), "_audio.wav");

        // Commande FFmpeg pour extraction audio optimisée pour Whisper
        let output = Command::new("ffmpeg")
            .arg("-i")
            .arg(video_path)
            .arg("-acodec")
            .arg("pcm_s16le") // Format PCM 16-bit
            .arg("-ar")
            .arg("16000") // Sample rate 16kHz (optimal pour Whisper)
            .arg("-ac")
            .arg("1") // Mono
            .arg("-y") // Overwrite output file
            .arg(&output_path)
            .output()
            .map_err(|e| format!("Failed to execute FFmpeg: {}", e))?;

        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("FFmpeg error: {}", error_msg));
        }

        // Vérification que le fichier a été créé
        if !std::path::Path::new(&output_path).exists() {
            return Err("Audio extraction failed: output file not created".to_string());
        }

        Ok(output_path)
    }

    // Nouvelle méthode pour obtenir les informations du média avec FFprobe
   pub fn get_media_info(&self) -> Result<MediaInfo, String> {
        if !self.exists() {
            return Err("File does not exist".to_string());
        }

        let output = Command::new("ffprobe")
            .arg("-v")
            .arg("quiet")
            .arg("-print_format")
            .arg("json")
            .arg("-show_format")
            .arg("-show_streams")
            .arg(&self.path)
            .output()
            .map_err(|e| format!("Failed to execute FFprobe: {}", e))?;

        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("FFprobe error: {}", error_msg));
        }

        let json_str = String::from_utf8_lossy(&output.stdout);
        
        // Parser le JSON avec serde_json
        let ffprobe_data: FFprobeOutput = serde_json::from_str(&json_str)
            .map_err(|e| format!("Failed to parse FFprobe JSON: {}", e))?;

        // Extraire les informations
        let mut duration = 0.0;
        let mut sample_rate = None;
        let mut channels = None;
        let mut bitrate = None;
        let mut has_audio = false;
        let has_video = self.is_video();

        // Parser la durée depuis le format
        if let Some(format) = &ffprobe_data.format {
            if let Some(duration_str) = &format.duration {
                duration = duration_str.parse::<f64>().unwrap_or(0.0);
            }
            if let Some(bitrate_str) = &format.bit_rate {
                bitrate = bitrate_str.parse::<u32>().ok();
            }
        }

        // Parser les streams pour trouver l'audio
        if let Some(streams) = &ffprobe_data.streams {
            for stream in streams {
                if let Some(codec_type) = &stream.codec_type {
                    if codec_type == "audio" {
                        has_audio = true;
                        
                        // Sample rate
                        if let Some(sr_str) = &stream.sample_rate {
                            sample_rate = sr_str.parse::<u32>().ok();
                        }
                        
                        // Channels
                        channels = stream.channels;
                        
                        // Bitrate du stream audio (priorité sur format)
                        if let Some(br_str) = &stream.bit_rate {
                            if let Ok(br) = br_str.parse::<u32>() {
                                bitrate = Some(br);
                            }
                        }
                        
                        // Si pas de durée dans format, essayer le stream
                        if duration == 0.0 {
                            if let Some(dur_str) = &stream.duration {
                                duration = dur_str.parse::<f64>().unwrap_or(0.0);
                            }
                        }
                        
                        break; // Prendre le premier stream audio
                    }
                }
            }
        }

        Ok(MediaInfo {
            duration,
            has_video,
            has_audio,
            sample_rate,
            channels,
            bitrate,
        })
    }

    // Méthode helper pour obtenir des infos audio rapides
    pub fn get_audio_info(&self) -> Result<(u32, u16, f64), String> {
        let info = self.get_media_info()?;
        
        let sample_rate = info.sample_rate.unwrap_or(44100);
        let channels = info.channels.unwrap_or(2);
        let duration = info.duration;
        
        Ok((sample_rate, channels, duration))
    }

    // Méthode pour vérifier si un fichier a de l'audio utilisable pour Whisper
    pub fn is_whisper_compatible(&self) -> Result<bool, String> {
        let info = self.get_media_info()?;
        
        Ok(info.has_audio && 
           info.duration > 0.1 && // Au moins 100ms
           info.sample_rate.is_some() && 
           info.channels.is_some())
    }
    // Cleanup des fichiers temporaires
    pub fn cleanup_temp_file(path: &str) -> Result<(), String> {
        if std::path::Path::new(path).exists() {
            std::fs::remove_file(path)
                .map_err(|e| format!("Failed to cleanup temp file: {}", e))?;
        }
        Ok(())
    }
}

// Structure pour les informations média
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub duration: f64,
    pub has_video: bool,
    pub has_audio: bool,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub bitrate: Option<u32>,
}
