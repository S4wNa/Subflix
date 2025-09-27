import { useState, useRef, useCallback } from "react";
import "./App.css";

import { Upload } from "lucide-react";

function FileDropZone({ onFileSelect, isProcessing }) {
  const [isDragOver, setIsDragOver] = useState(false);
  const fileInputRef = useRef(null);

  const handleDragOver = useCallback((e) => {
    e.preventDefault();
    setIsDragOver(true);
  }, []);

  const handleDragLeave = useCallback((e) => {
    e.preventDefault();
    setIsDragOver(false);
  }, []);

  const handleDrop = useCallback(
    (e) => {
      e.preventDefault();
      setIsDragOver(false);

      const files = Array.from(e.dataTransfer.files);
      const videoFile = files.find(
        (file) =>
          file.type.startsWith("video/") ||
          ["mp4", "avi", "mov", "mkv", "webm"].includes(
            file.name.split(".").pop()?.toLowerCase()
          )
      );

      if (videoFile) {
        onFileSelect(videoFile);
      }
    },
    [onFileSelect]
  );

  const handleFileInput = useCallback(
    (e) => {
      const file = e.target.files[0];
      if (file) {
        onFileSelect(file);
      }
    },
    [onFileSelect]
  );

  if (isProcessing) {
    return (
      <div className="border-2 border-blue-500 rounded-lg p-12 text-center bg-blue-50">
        <div className="animate-spin w-12 h-12 border-4 border-blue-500 border-t-transparent rounded-full mx-auto mb-4"></div>
        <h3 className="text-lg font-semibold text-blue-700 mb-2">
          Transcription en cours...
        </h3>
        <p className="text-blue-600">
          Patientez pendant l'extraction et l'analyse
        </p>
      </div>
    );
  }

  return (
    <div
      className={`border-2 border-dashed rounded-lg p-12 text-center transition-all duration-200 cursor-pointer ${
        isDragOver
          ? "border-blue-500 bg-blue-50 scale-105"
          : "border-gray-300 hover:border-gray-400 hover:bg-gray-50"
      }`}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onClick={() => fileInputRef.current?.click()}
    >
      <Upload className="mx-auto h-12 w-12 text-gray-400 mb-4" />
      <h3 className="text-lg font-semibold text-gray-700 mb-2">
        Déposez votre vidéo ici
      </h3>
      <p className="text-gray-500 mb-4">
        Formats supportés: MP4, AVI, MOV, MKV, WEBM
      </p>
      <button className="bg-blue-600 text-white px-6 py-2 rounded-lg hover:bg-blue-700 transition-colors">
        Choisir un fichier
      </button>
      <input
        ref={fileInputRef}
        type="file"
        accept="video/*,.mp4,.avi,.mov,.mkv,.webm"
        onChange={handleFileInput}
        className="hidden"
      />
    </div>
  );
}

export default FileDropZone;
