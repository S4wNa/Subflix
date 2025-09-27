use crate::models::transcription::SubtitleSegment;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum SubtitleFormat {
    SRT,
    ASS,
    WebVTT,
}

impl SubtitleFormat {
    pub fn extension(&self) -> &str {
        match self {
            SubtitleFormat::SRT => "srt",
            SubtitleFormat::ASS => "ass",
            SubtitleFormat::WebVTT => "vtt",
        }
    }

    pub fn mime_type(&self) -> &str {
        match self {
            SubtitleFormat::SRT => "text/plain",
            SubtitleFormat::ASS => "text/x-ass",
            SubtitleFormat::WebVTT => "text/vtt",
        }
    }

    pub fn description(&self) -> &str {
        match self {
            SubtitleFormat::SRT => "SubRip Subtitle",
            SubtitleFormat::ASS => "Advanced SubStation Alpha",
            SubtitleFormat::WebVTT => "Web Video Text Track",
        }
    }

    pub fn all_formats() -> Vec<SubtitleFormat> {
        vec![
            SubtitleFormat::SRT,
            SubtitleFormat::ASS,
            SubtitleFormat::WebVTT,
        ]
    }

    pub fn supports_styling(&self) -> bool {
        matches!(self, SubtitleFormat::ASS)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SubtitleStyle {
    // Typography
    pub font_family: String,
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,

    // Colors (hex format)
    pub primary_color: String,
    pub secondary_color: String,
    pub outline_color: String,
    pub back_color: String,

    // Effects
    pub outline: f32,
    pub shadow: f32,

    // Positioning
    pub alignment: u8, // 1-9 numpad style
    pub margin_left: u32,
    pub margin_right: u32,
    pub margin_vertical: u32,
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        SubtitleStyle {
            font_family: "Arial".to_string(),
            font_size: 24.0,
            bold: false,
            italic: false,
            underline: false,
            primary_color: "#FFFFFF".to_string(),
            secondary_color: "#000000".to_string(),
            outline_color: "#000000".to_string(),
            back_color: "#80000000".to_string(), // Semi-transparent black
            outline: 2.0,
            shadow: 0.0,
            alignment: 2, // Bottom center
            margin_left: 10,
            margin_right: 10,
            margin_vertical: 30,
        }
    }
}

impl SubtitleStyle {
    pub fn new() -> Self {
        Self::default()
    }

    // Presets pour différents styles
    pub fn netflix_style() -> Self {
        SubtitleStyle {
            font_family: "Netflix Sans".to_string(),
            font_size: 28.0,
            bold: false,
            italic: false,
            underline: false,
            primary_color: "#FFFFFF".to_string(),
            secondary_color: "#000000".to_string(),
            outline_color: "#000000".to_string(),
            back_color: "#CC000000".to_string(),
            outline: 3.0,
            shadow: 1.0,
            alignment: 2,
            margin_left: 15,
            margin_right: 15,
            margin_vertical: 40,
        }
    }

    pub fn cinema_style() -> Self {
        SubtitleStyle {
            font_family: "Helvetica".to_string(),
            font_size: 32.0,
            bold: false,
            italic: false,
            underline: false,
            primary_color: "#FFFFFFFF".to_string(),
            secondary_color: "#000000".to_string(),
            outline_color: "#000000".to_string(),
            back_color: "#00000000".to_string(), // Transparent
            outline: 4.0,
            shadow: 2.0,
            alignment: 2,
            margin_left: 20,
            margin_right: 20,
            margin_vertical: 60,
        }
    }

    pub fn youtube_style() -> Self {
        SubtitleStyle {
            font_family: "Roboto".to_string(),
            font_size: 26.0,
            bold: true,
            italic: false,
            underline: false,
            primary_color: "#FFFFFF".to_string(),
            secondary_color: "#000000".to_string(),
            outline_color: "#000000".to_string(),
            back_color: "#99000000".to_string(),
            outline: 2.5,
            shadow: 1.5,
            alignment: 2,
            margin_left: 12,
            margin_right: 12,
            margin_vertical: 35,
        }
    }

    // Validation des couleurs
    pub fn validate_colors(&self) -> Result<(), String> {
        let colors = [
            (&self.primary_color, "primary_color"),
            (&self.secondary_color, "secondary_color"),
            (&self.outline_color, "outline_color"),
            (&self.back_color, "back_color"),
        ];

        for (color, name) in colors.iter() {
            if !is_valid_hex_color(color) {
                return Err(format!("Couleur hex invalide pour {}: {}", name, color));
            }
        }

        Ok(())
    }

    // Validation complète du style
    pub fn validate(&self) -> Result<(), String> {
        // Validation des couleurs
        self.validate_colors()?;

        // Validation des valeurs numériques
        if self.font_size <= 0.0 || self.font_size > 200.0 {
            return Err("Taille de police doit être entre 1 et 200".to_string());
        }

        if self.alignment == 0 || self.alignment > 9 {
            return Err("Alignement doit être entre 1 et 9".to_string());
        }

        if self.outline < 0.0 || self.outline > 10.0 {
            return Err("Contour doit être entre 0 et 10".to_string());
        }

        if self.shadow < 0.0 || self.shadow > 10.0 {
            return Err("Ombre doit être entre 0 et 10".to_string());
        }

        Ok(())
    }
}

// Validation des couleurs hex (améliorée)
fn is_valid_hex_color(color: &str) -> bool {
    if !color.starts_with('#') {
        return false;
    }

    let hex_part = &color[1..];
    // Support #RGB, #RRGGBB, #AARRGGBB
    if !matches!(hex_part.len(), 3 | 6 | 8) {
        return false;
    }

    hex_part.chars().all(|c| c.is_ascii_hexdigit())
}

// Helper functions pour le formatage des temps
fn format_srt_time(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    let milliseconds = ((secs.fract() * 1000.0).round() as u32).min(999);
    let whole_seconds = secs.floor() as u32;

    format!(
        "{:02}:{:02}:{:02},{:03}",
        hours, minutes, whole_seconds, milliseconds
    )
}

fn format_webvtt_time(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    let milliseconds = ((secs.fract() * 1000.0).round() as u32).min(999);
    let whole_seconds = secs.floor() as u32;

    format!(
        "{:02}:{:02}:{:02}.{:03}",
        hours, minutes, whole_seconds, milliseconds
    )
}

fn format_ass_time(seconds: f64) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    let centiseconds = ((secs.fract() * 100.0).round() as u32).min(99);
    let whole_seconds = secs.floor() as u32;

    format!(
        "{}:{:02}:{:02}.{:02}",
        hours, minutes, whole_seconds, centiseconds
    )
}

// Conversion hex vers couleur ASS (BGR format) - améliorée
fn hex_to_ass_color(hex: &str) -> String {
    if !is_valid_hex_color(hex) {
        return "&H00FFFFFF".to_string(); // Default white
    }

    let hex_part = &hex[1..];

    match hex_part.len() {
        6 => {
            // #RRGGBB
            let r = u32::from_str_radix(&hex_part[0..2], 16).unwrap_or(255);
            let g = u32::from_str_radix(&hex_part[2..4], 16).unwrap_or(255);
            let b = u32::from_str_radix(&hex_part[4..6], 16).unwrap_or(255);
            format!("&H{:02X}{:02X}{:02X}", b, g, r)
        }
        8 => {
            // #AARRGGBB
            let a = u32::from_str_radix(&hex_part[0..2], 16).unwrap_or(128);
            let r = u32::from_str_radix(&hex_part[2..4], 16).unwrap_or(255);
            let g = u32::from_str_radix(&hex_part[4..6], 16).unwrap_or(255);
            let b = u32::from_str_radix(&hex_part[6..8], 16).unwrap_or(255);
            format!("&H{:02X}{:02X}{:02X}{:02X}", a, b, g, r)
        }
        3 => {
            // #RGB - expansion vers #RRGGBB
            let r = u32::from_str_radix(&hex_part[0..1].repeat(2), 16).unwrap_or(255);
            let g = u32::from_str_radix(&hex_part[1..2].repeat(2), 16).unwrap_or(255);
            let b = u32::from_str_radix(&hex_part[2..3].repeat(2), 16).unwrap_or(255);
            format!("&H{:02X}{:02X}{:02X}", b, g, r)
        }
        _ => "&H00FFFFFF".to_string(),
    }
}

// Exporters (fonctions déjà correctes, juste quelques améliorations mineures)
pub fn format_as_srt(segments: &[SubtitleSegment]) -> Result<String, String> {
    if segments.is_empty() {
        return Ok(String::new());
    }

    let mut output = String::new();

    for (i, segment) in segments.iter().enumerate() {
        // Validation du segment
        if !segment.is_valid() {
            return Err(format!("Segment invalide à l'index {}", i));
        }

        // Numéro de sous-titre
        output.push_str(&format!("{}\n", i + 1));

        // Timestamp au format SRT
        let start_time = format_srt_time(segment.start);
        let end_time = format_srt_time(segment.end);
        output.push_str(&format!("{} --> {}\n", start_time, end_time));

        // Texte du segment (nettoyage des caractères spéciaux)
        let clean_text = segment
            .text
            .replace('\r', "")
            .replace('\n', " ")
            .trim()
            .to_string();

        if clean_text.is_empty() {
            return Err(format!("Texte vide dans le segment {}", i + 1));
        }

        output.push_str(&format!("{}\n\n", clean_text));
    }

    Ok(output)
}

pub fn format_as_webvtt(segments: &[SubtitleSegment]) -> Result<String, String> {
    if segments.is_empty() {
        return Ok("WEBVTT\n\n".to_string());
    }

    let mut output = String::from("WEBVTT\n\n");

    for (i, segment) in segments.iter().enumerate() {
        if !segment.is_valid() {
            return Err(format!("Segment invalide à l'index {}", i));
        }

        // ID optionnel
        output.push_str(&format!("{}\n", i + 1));

        // Timestamp au format WebVTT
        let start_time = format_webvtt_time(segment.start);
        let end_time = format_webvtt_time(segment.end);
        output.push_str(&format!("{} --> {}\n", start_time, end_time));

        // Texte du segment
        let clean_text = segment.text.replace('\r', "").trim().to_string();

        if clean_text.is_empty() {
            return Err(format!("Texte vide dans le segment {}", i + 1));
        }

        output.push_str(&format!("{}\n\n", clean_text));
    }

    Ok(output)
}

pub fn format_as_ass(
    segments: &[SubtitleSegment],
    style: &SubtitleStyle,
) -> Result<String, String> {
    // Validation du style
    style.validate()?;

    if segments.is_empty() {
        return Err("Aucun segment à exporter".to_string());
    }

    let mut output = String::new();

    // Header ASS amélioré
    output.push_str("[Script Info]\n");
    output.push_str("Title: Subflix Generated Subtitles\n");
    output.push_str("ScriptType: v4.00+\n");
    output.push_str("ScaledBorderAndShadow: yes\n");
    output.push_str("PlayResX: 1920\n");
    output.push_str("PlayResY: 1080\n");
    output.push_str("WrapStyle: 0\n");
    output.push_str("Collisions: Normal\n\n");

    // Section Styles
    output.push_str("[V4+ Styles]\n");
    output.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n");

    // Style definition
    output.push_str(&format!(
        "Style: Default,{},{},{},{},{},{},{},{},{},0,100,100,0,0,1,{},{},{},{},{},{},1\n\n",
        style.font_family,
        style.font_size as u32,
        hex_to_ass_color(&style.primary_color),
        hex_to_ass_color(&style.secondary_color),
        hex_to_ass_color(&style.outline_color),
        hex_to_ass_color(&style.back_color),
        if style.bold { -1 } else { 0 },
        if style.italic { -1 } else { 0 },
        if style.underline { -1 } else { 0 },
        style.outline,
        style.shadow,
        style.alignment,
        style.margin_left,
        style.margin_right,
        style.margin_vertical
    ));

    // Section Events
    output.push_str("[Events]\n");
    output.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );

    for (i, segment) in segments.iter().enumerate() {
        if !segment.is_valid() {
            return Err(format!("Segment invalide à l'index {}", i));
        }

        let start_time = format_ass_time(segment.start);
        let end_time = format_ass_time(segment.end);

        // Échappement du texte ASS
        let escaped_text = segment
            .text
            .replace('\\', "\\\\")
            .replace('{', "\\{")
            .replace('}', "\\}")
            .replace('\n', "\\N")
            .replace('\r', "")
            .trim()
            .to_string();

        if escaped_text.is_empty() {
            return Err(format!("Texte vide dans le segment {}", i + 1));
        }

        output.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            start_time, end_time, escaped_text
        ));
    }

    Ok(output)
}

// Structure pour l'exportation batch (inchangée mais avec validation ajoutée)
#[derive(Debug, Clone)]
pub struct SubtitleExporter {
    pub segments: Vec<SubtitleSegment>,
    pub style: SubtitleStyle,
}

impl SubtitleExporter {
    pub fn new(segments: Vec<SubtitleSegment>, style: SubtitleStyle) -> Self {
        SubtitleExporter { segments, style }
    }

    pub fn export_to_file(
        &self,
        format: SubtitleFormat,
        output_path: &PathBuf,
    ) -> Result<(), String> {
        println!(
            "Export vers {} au format {:?}",
            output_path.display(),
            format
        );

        let content = match format {
            SubtitleFormat::SRT => format_as_srt(&self.segments)?,
            SubtitleFormat::WebVTT => format_as_webvtt(&self.segments)?,
            SubtitleFormat::ASS => format_as_ass(&self.segments, &self.style)?,
        };

        // Créer le répertoire parent si nécessaire
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Impossible de créer le répertoire: {}", e))?;
        }

        fs::write(output_path, content)
            .map_err(|e| format!("Impossible d'écrire le fichier de sous-titres: {}", e))?;

        println!("Export terminé: {}", output_path.display());
        Ok(())
    }

    pub fn export_all_formats(&self, base_path: &str) -> Result<Vec<PathBuf>, String> {
        let mut exported_files = Vec::new();

        for format in SubtitleFormat::all_formats() {
            let filename = format!("{}.{}", base_path, format.extension());
            let output_path = PathBuf::from(filename);

            self.export_to_file(format, &output_path)?;
            exported_files.push(output_path);
        }

        Ok(exported_files)
    }

    pub fn preview_format(
        &self,
        format: SubtitleFormat,
        max_segments: usize,
    ) -> Result<String, String> {
        let preview_segments = if self.segments.len() > max_segments {
            &self.segments[..max_segments]
        } else {
            &self.segments
        };

        match format {
            SubtitleFormat::SRT => format_as_srt(preview_segments),
            SubtitleFormat::WebVTT => format_as_webvtt(preview_segments),
            SubtitleFormat::ASS => format_as_ass(preview_segments, &self.style),
        }
    }

    pub fn get_statistics(&self) -> ExportStatistics {
        let total_duration = self.segments.last().map(|s| s.end).unwrap_or(0.0);

        let word_count: usize = self
            .segments
            .iter()
            .map(|s| s.text.split_whitespace().count())
            .sum();

        let character_count: usize = self.segments.iter().map(|s| s.text.len()).sum();

        ExportStatistics {
            segment_count: self.segments.len(),
            total_duration,
            word_count,
            character_count,
            average_segment_duration: if !self.segments.is_empty() {
                self.segments.iter().map(|s| s.end - s.start).sum::<f64>()
                    / self.segments.len() as f64
            } else {
                0.0
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExportStatistics {
    pub segment_count: usize,
    pub total_duration: f64,
    pub word_count: usize,
    pub character_count: usize,
    pub average_segment_duration: f64,
}
