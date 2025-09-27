import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export const useTauri = () => {
  const [isProcessing, setIsProcessing] = useState(false);
  const [progress, setProgress] = useState(0);
  const [project, setProject] = useState(null);
  const [error, setError] = useState(null);

  // Fonction pour sélectionner un fichier via Tauri
  const selectFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Video",
            extensions: ["mp4", "avi", "mov", "mkv", "webm"],
          },
        ],
      });
      return selected;
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  // Conversion du style frontend vers backend
  const convertStyleToBackend = (frontendStyle) => {
    return {
      font_family: frontendStyle.fontFamily || "Arial",
      font_size: parseFloat(frontendStyle.fontSize) || 24.0,
      bold: frontendStyle.fontWeight === "bold",
      italic: false,
      underline: false,
      primary_color: frontendStyle.color || "#FFFFFF",
      secondary_color: "#000000",
      outline_color: "#000000",
      back_color:
        frontendStyle.backgroundColor === "transparent"
          ? "#00000000"
          : "#80000000",
      outline: frontendStyle.textShadow !== "none" ? 2.0 : 0.0,
      shadow: frontendStyle.textShadow !== "none" ? 1.0 : 0.0,
      alignment:
        frontendStyle.textAlign === "left"
          ? 1
          : frontendStyle.textAlign === "right"
          ? 3
          : 2,
      margin_left: 10,
      margin_right: 10,
      margin_vertical: 30,
    };
  };

  const startTranscription = async (
    filePath,
    projectName,
    subtitleStyle = null
  ) => {
    setIsProcessing(true);
    setProgress(0);
    setError(null);

    try {
      const request = {
        input_file_path: filePath,
        export_format: "SRT",
        whisper_model: "Base",
        project_name: projectName,
        output_directory: null,
        subtitle_style: subtitleStyle
          ? convertStyleToBackend(subtitleStyle)
          : null,
      };

      console.log("Envoi de la requête:", request);

      // Appel réel vers Rust
      const result = await invoke("start_transcription", { request });

      // Polling du progrès
      const progressInterval = setInterval(async () => {
        try {
          const progressData = await invoke("get_transcription_progress");
          setProgress(progressData.progress_percent);

          console.log(
            `Progrès: ${progressData.progress_percent}% - ${progressData.current_step}`
          );

          if (progressData.progress_percent >= 100) {
            clearInterval(progressInterval);
            setIsProcessing(false);
            setProject(result);
          }
        } catch (err) {
          // Si plus de progrès, c'est terminé
          clearInterval(progressInterval);
          setIsProcessing(false);
          setProject(result);
        }
      }, 1000);

      return result;
    } catch (err) {
      console.error("Erreur transcription:", err);
      setError(err.toString());
      setIsProcessing(false);
      throw err;
    }
  };

  const exportVideo = async (
    projectId,
    outputPath,
    cinemaFormat = "original",
    qualityPreset = "standard"
  ) => {
    try {
      console.log("Export vidéo:", {
        projectId,
        outputPath,
        cinemaFormat,
        qualityPreset,
      });

      const result = await invoke("export_video_with_subtitles", {
        project_id: projectId, // Correction: project_id au lieu de projectId
        output_path: outputPath,
        cinema_format: cinemaFormat,
        quality_preset: qualityPreset,
      });
      return result;
    } catch (err) {
      console.error("Erreur export:", err);
      setError(err.toString());
      throw err;
    }
  };

  const exportSubtitles = async (projectId, formats, outputDirectory) => {
    try {
      const result = await invoke("export_subtitles", {
        project_id: projectId,
        formats: formats,
        output_directory: outputDirectory,
      });
      return result;
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const getProjectInfo = async (projectId) => {
    try {
      return await invoke("get_project_info", { project_id: projectId });
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const cancelTranscription = async () => {
    try {
      await invoke("cancel_transcription");
      setIsProcessing(false);
      setProgress(0);
      return true;
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const listActiveProjects = async () => {
    try {
      return await invoke("list_active_projects");
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const downloadWhisperModel = async (model) => {
    try {
      return await invoke("download_whisper_model", { model });
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const getSystemInfo = async () => {
    try {
      return await invoke("get_system_info");
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  return {
    selectFile,
    startTranscription,
    exportVideo,
    exportSubtitles,
    getProjectInfo,
    cancelTranscription,
    listActiveProjects,
    downloadWhisperModel,
    getSystemInfo,
    isProcessing,
    progress,
    project,
    error,
  };
};
