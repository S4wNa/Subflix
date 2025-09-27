import { useState, useRef, useCallback } from "react";
import { Upload, AlertCircle } from "lucide-react";
import "./App.css";

function FileDropZone({ onFileSelect, isProcessing }) {
  const [isDragOver, setIsDragOver] = useState(false);
  const [error, setError] = useState(null);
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
        // Pour Tauri, on a besoin du chemin système
        if (window.__TAURI__) {
          setError(
            "Drag & drop non supporté avec Tauri. Utilisez le bouton 'Choisir un fichier'."
          );
          return;
        }
        onFileSelect(videoFile);
      }
    },
    [onFileSelect]
  );

  // Fonction pour sélectionner via l'API Tauri
  const handleTauriFileSelect = async () => {
    try {
      setError(null);

      // Import dynamique de l'API Tauri
      const { open } = await import("@tauri-apps/plugin-dialog");

      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Video",
            extensions: ["mp4", "avi", "mov", "mkv", "webm"],
          },
        ],
      });

      if (selected && !Array.isArray(selected)) {
        // Extraire le nom du fichier depuis le chemin
        const fileName = selected.split(/[\\/]/).pop();
        onFileSelect({
          name: fileName,
          path: selected,
          type: "video/" + fileName.split(".").pop(),
        });
      }
      // Si l'utilisateur annule, ne rien faire (pas d'erreur)
    } catch (err) {
      console.error("Erreur sélection Tauri:", err);
      setError("Erreur lors de la sélection du fichier.");
      // SUPPRIMER cette ligne qui cause la boucle :
      // fileInputRef.current?.click();
    }
  };

  const handleFileInput = useCallback(
    (e) => {
      const file = e.target.files[0];
      if (file) {
        setError(null);
        onFileSelect(file);
      }
    },
    [onFileSelect]
  );

  const handleClick = () => {
    // Correction: utiliser __TAURI_INTERNALS__ pour Tauri v2
    // console.log("__TAURI__:", window.__TAURI__);
    // console.log("__TAURI_INTERNALS__:", window.__TAURI_INTERNALS__);
    if (window.__TAURI_INTERNALS__) {
      handleTauriFileSelect();
    } else {
      fileInputRef.current?.click();
    }
  };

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
    <div className="space-y-4">
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 flex items-start space-x-3">
          <AlertCircle className="h-5 w-5 text-red-500 mt-0.5 flex-shrink-0" />
          <div className="text-red-700 text-sm">{error}</div>
        </div>
      )}

      <div
        className={`border-2 border-dashed rounded-lg p-12 text-center transition-all duration-200 cursor-pointer ${
          isDragOver
            ? "border-blue-500 bg-blue-50 scale-105"
            : "border-gray-300 hover:border-gray-400 hover:bg-gray-50"
        }`}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        onClick={handleClick}
      >
        <Upload className="mx-auto h-12 w-12 text-gray-400 mb-4" />
        <h3 className="text-lg font-semibold text-gray-700 mb-2">
          {window.__TAURI_INTERNALS__
            ? "Sélectionnez votre vidéo"
            : "Déposez votre vidéo ici"}
        </h3>
        <p className="text-gray-500 mb-4">
          Formats supportés: MP4, AVI, MOV, MKV, WEBM
        </p>
        <button
          type="button"
          className="bg-blue-600 text-white px-6 py-2 rounded-lg hover:bg-blue-700 transition-colors"
        >
          Choisir un fichier
        </button>

        {/* Input fallback pour navigateur classique */}
        <input
          ref={fileInputRef}
          type="file"
          accept="video/*,.mp4,.avi,.mov,.mkv,.webm"
          onChange={handleFileInput}
          className="hidden"
        />
      </div>

      <div className="text-center text-sm text-gray-500">
        <p>
          {window.__TAURI_INTERNALS__
            ? "📁 Utilise l'API Tauri pour un accès sécurisé aux fichiers"
            : "🌐 Mode navigateur - drag & drop disponible"}
        </p>
      </div>
    </div>
  );
}

export default FileDropZone;
