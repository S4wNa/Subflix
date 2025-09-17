use super::transcription::SubtitleSegment;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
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
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SubtitleStyle {
    pub font_name: String,
    pub font_size: u32,
    pub primary_color: String,
    pub secondary_color: String,
    pub outline_width: f32,
    pub shadow_depth: f32,
    pub alignment: u32,
    pub margin_vertical: u32,
}

impl SubtitleStyle {
    pub fn default() -> Self {
        SubtitleStyle {
            font_name: "Arial".to_string(),
            font_size: 20,
            primary_color: "#ffffff".to_string(),
            secondary_color: "#000000".to_string(),
            outline_width: 1.0,
            shadow_depth: 0.5,
            alignment: 2,
            margin_vertical: 20,
        }
    }

    pub fn new() -> Self {
        Self::default()
    }
}

// Helper function pour formater le temps au format ASS (H:MM:SS.ss)
fn format_ass_time(seconds: f32) -> String {
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = seconds % 60.0;
    format!("{}:{:02}:{:05.2}", hours, minutes, secs)
}

// Helper function pour convertir hex vers couleur ASS
pub fn hex_to_ass_color(hex: &str) -> String {
    if hex.starts_with('#') && hex.len() == 7 {
        let r = &hex[1..3];
        let g = &hex[3..5];
        let b = &hex[5..7];
        return format!("&H{}{}{}", b, g, r);
    }
    hex.to_string()
}

pub fn format_as_srt(segments: &Vec<SubtitleSegment>) -> Result<String, String> {
    let mut output = String::new();

    for (i, seg) in segments.iter().enumerate() {
        // Numéro de sous-titre
        output.push_str(&format!("{}\n", i + 1));

        // Timestamp au format SRT (remplacer . par ,)
        let timestamp = seg.format_time_range().replace('.', ",");
        output.push_str(&format!("{}\n", timestamp));

        // Texte du segment
        output.push_str(&format!("{}\n\n", seg.text));
    }

    Ok(output)
}

pub fn format_as_webvtt(segments: &Vec<SubtitleSegment>) -> Result<String, String> {
    let mut output = String::from("WEBVTT\n\n");

    for seg in segments.iter() {
        // Timestamp au format WebVTT
        let timestamp = seg.format_time_range();
        output.push_str(&format!("{}\n", timestamp));

        // Texte du segment
        output.push_str(&format!("{}\n\n", seg.text));
    }

    Ok(output)
}

pub fn format_as_ass(
    segments: &Vec<SubtitleSegment>,
    style: &SubtitleStyle,
) -> Result<String, String> {
    let mut output = String::new();

    // Header ASS
    output.push_str("[Script Info]\n");
    output.push_str("Title: Subflix Generated Subtitles\n");
    output.push_str("ScriptType: v4.00+\n\n");

    // Section Styles
    output.push_str("[V4+ Styles]\n");
    output.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n");
    output.push_str(&format!(
        "Style: Default,{},{},{},{},&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,{},{},{},0,0,{},1\n\n",
        style.font_name,
        style.font_size,
        hex_to_ass_color(&style.primary_color),
        hex_to_ass_color(&style.secondary_color),
        style.outline_width,
        style.shadow_depth,
        style.alignment,
        style.margin_vertical
    ));

    // Section Events
    output.push_str("[Events]\n");
    output.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );

    for seg in segments.iter() {
        let start_time = format_ass_time(seg.start_time);
        let end_time = format_ass_time(seg.end_time);

        output.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            start_time, end_time, seg.text
        ));
    }

    Ok(output)
}
