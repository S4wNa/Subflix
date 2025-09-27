// import { invoke } from "@tauri-apps/api/tauri";
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export const useTauri = () => {
  const [isProcessing, setIsProcessing] = useState(false);
  const [progress, setProgress] = useState(0);
  const [project, setProject] = useState(null);
  const [error, setError] = useState(null);

  const startTranscription = async (filePath, projectName) => {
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
        subtitle_style: null,
      };

      // Appel réel vers Rust
      const result = await invoke("start_transcription", { request });

      // Polling du progrès
      const progressInterval = setInterval(async () => {
        try {
          const progressData = await invoke("get_transcription_progress");
          setProgress(progressData.progress_percent);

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
      const result = await invoke("export_video_with_subtitles", {
        projectId,
        outputPath,
        cinemaFormat,
        qualityPreset,
      });
      return result;
    } catch (err) {
      setError(err.toString());
      throw err;
    }
  };

  const getProjectInfo = async (projectId) => {
    try {
      return await invoke("get_project_info", { projectId });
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

  return {
    startTranscription,
    exportVideo,
    getProjectInfo,
    cancelTranscription,
    listActiveProjects,
    isProcessing,
    progress,
    project,
    error,
  };
};
