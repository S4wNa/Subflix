import { useState, useEffect } from "react";
import {
  Download,
  Film,
  RotateCcw,
  AlertCircle,
  CheckCircle,
} from "lucide-react";
import { useTauri } from "./useTauri.js";
import FileDropZone from "./FileDropZone.jsx";
import FormatSelector from "./FormatSelector.jsx";
import RealtimeStyleEditor from "./RealtimeStyleEditor.jsx";
import "./App.css";

function App() {
  const [videoFile, setVideoFile] = useState(null);
  const [cinemaFormat, setCinemaFormat] = useState({
    id: "original",
    name: "Original",
    ratio: "16:9",
  });

  // GARDER votre structure de style originale
  const [subtitleStyle, setSubtitleStyle] = useState({
    fontFamily: "Arial",
    fontSize: 24,
    color: "#FFFFFF",
    fontWeight: "normal",
    textShadow: "2px 2px 4px rgba(0,0,0,0.8)",
    backgroundColor: "transparent",
    textAlign: "center",
  });

  const [currentTime, setCurrentTime] = useState(0);
  const [showExportPanel, setShowExportPanel] = useState(false);
  const [exportOptions, setExportOptions] = useState({
    quality: "standard",
    format: "mp4",
    resolution: "1080p",
  });
  const [error, setError] = useState(null);
  const [successMessage, setSuccessMessage] = useState(null);

  const {
    startTranscription,
    exportVideo,
    isProcessing,
    progress,
    project,
    error: tauriError,
  } = useTauri();

  useEffect(() => {
    if (tauriError) {
      setError(tauriError);
    }
  }, [tauriError]);

  const handleFileSelect = async (file) => {
    setError(null);
    setSuccessMessage(null);
    setVideoFile(file);

    console.log("Fichier sélectionné:", file); // ← Ajoutez ça
    console.log("Chemin:", file.path); // ← Et ça

    try {
      // useTauri.js se charge de la conversion du style
      const fileName = file.name.split(".")[0];
      await startTranscription(file.path, fileName, subtitleStyle);
    } catch (err) {
      setError(`Erreur lors du démarrage de la transcription: ${err}`);
    }
  };

  const handleExport = async () => {
    if (!project || !videoFile) {
      setError("Aucun projet à exporter");
      return;
    }

    try {
      setError(null);
      const outputPath = `./exports/${videoFile.name.split(".")[0]}_subflix_${
        cinemaFormat.id
      }.mp4`;

      await exportVideo(
        project.project_id,
        outputPath,
        cinemaFormat.id,
        exportOptions.quality
      );

      setSuccessMessage(`Export terminé ! Fichier sauvé: ${outputPath}`);
      setShowExportPanel(false);
    } catch (error) {
      setError(`Erreur lors de l'export: ${error}`);
    }
  };

  const resetApp = () => {
    setVideoFile(null);
    setError(null);
    setSuccessMessage(null);
    setShowExportPanel(false);
  };

  if (!videoFile) {
    return (
      <div className="min-h-screen bg-gray-50 p-6">
        <div className="max-w-4xl mx-auto">
          <div className="text-center mb-8">
            <h1 className="text-4xl font-bold text-gray-900 mb-2">SUBFLIX</h1>
            <p className="text-xl text-gray-600 mb-8">
              Éditeur de sous-titres temps réel avec styles cinématographiques
            </p>
          </div>

          {error && (
            <div className="mb-6 bg-red-50 border border-red-200 rounded-lg p-4 flex items-start space-x-3">
              <AlertCircle className="h-5 w-5 text-red-500 mt-0.5 flex-shrink-0" />
              <div className="text-red-700">{error}</div>
            </div>
          )}

          <FileDropZone
            onFileSelect={handleFileSelect}
            isProcessing={isProcessing}
          />

          {isProcessing && (
            <div className="mt-6 bg-white rounded-lg p-6 shadow-sm">
              <div className="flex items-center justify-between mb-2">
                <span className="font-medium text-gray-700">Progression</span>
                <span className="text-sm text-gray-500">
                  {Math.round(progress)}%
                </span>
              </div>
              <div className="w-full bg-gray-200 rounded-full h-3">
                <div
                  className="bg-blue-600 h-3 rounded-full transition-all duration-300"
                  style={{ width: `${progress}%` }}
                ></div>
              </div>
            </div>
          )}
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header */}
      <div className="bg-white shadow-sm border-b">
        <div className="max-w-7xl mx-auto px-6 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-4">
              <h1 className="text-2xl font-bold text-gray-900">SUBFLIX</h1>
              <span className="text-sm bg-green-100 text-green-700 px-2 py-1 rounded-full">
                Temps réel
              </span>
            </div>
            <div className="flex items-center space-x-4">
              <button
                onClick={() => setShowExportPanel(!showExportPanel)}
                disabled={!project || isProcessing}
                className={`flex items-center space-x-2 px-4 py-2 rounded-lg transition-colors ${
                  project && !isProcessing
                    ? "bg-blue-600 text-white hover:bg-blue-700"
                    : "bg-gray-300 text-gray-500 cursor-not-allowed"
                }`}
              >
                <Download size={16} />
                <span>Exporter</span>
              </button>
              <button
                onClick={resetApp}
                className="flex items-center space-x-2 bg-gray-600 text-white px-4 py-2 rounded-lg hover:bg-gray-700 transition-colors"
              >
                <RotateCcw size={16} />
                <span>Nouveau</span>
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="max-w-7xl mx-auto p-6">
        {/* Messages */}
        {error && (
          <div className="mb-6 bg-red-50 border border-red-200 rounded-lg p-4 flex items-start space-x-3">
            <AlertCircle className="h-5 w-5 text-red-500 mt-0.5 flex-shrink-0" />
            <div className="text-red-700">{error}</div>
          </div>
        )}

        {successMessage && (
          <div className="mb-6 bg-green-50 border border-green-200 rounded-lg p-4 flex items-start space-x-3">
            <CheckCircle className="h-5 w-5 text-green-500 mt-0.5 flex-shrink-0" />
            <div className="text-green-700">{successMessage}</div>
          </div>
        )}

        {isProcessing && (
          <div className="mb-6 bg-white rounded-lg p-6 shadow-sm">
            <div className="flex items-center justify-between mb-2">
              <span className="font-medium text-gray-700">
                Transcription en cours
              </span>
              <span className="text-sm text-gray-500">
                {Math.round(progress)}%
              </span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-3">
              <div
                className="bg-blue-600 h-3 rounded-full transition-all duration-300"
                style={{ width: `${progress}%` }}
              ></div>
            </div>
          </div>
        )}

        <div className="grid grid-cols-1 lg:grid-cols-4 gap-6">
          {/* Panneau de gauche - Formats */}
          <div className="lg:col-span-1">
            <div className="bg-white rounded-lg p-6 shadow-sm h-fit">
              <FormatSelector
                selectedFormat={cinemaFormat}
                onFormatChange={setCinemaFormat}
                isRealTime={true}
              />
            </div>
          </div>

          {/* Centre - Lecteur vidéo */}
          <div className="lg:col-span-2">
            <div className="bg-white rounded-lg p-6 shadow-sm">
              <div className="text-center p-12 bg-gray-100 rounded-lg">
                <Film className="mx-auto h-16 w-16 text-gray-400 mb-4" />
                <h3 className="text-lg font-semibold text-gray-700 mb-2">
                  Lecteur vidéo
                </h3>
                <p className="text-gray-500 mb-4">
                  Format: {cinemaFormat.name} ({cinemaFormat.ratio})
                </p>
                <div
                  className="mx-auto p-4 rounded bg-black text-center text-white"
                  style={{
                    ...subtitleStyle,
                    fontSize: `${subtitleStyle.fontSize}px`,
                    fontFamily: subtitleStyle.fontFamily,
                    color: subtitleStyle.color,
                    fontWeight: subtitleStyle.fontWeight,
                    textShadow: subtitleStyle.textShadow,
                    backgroundColor: subtitleStyle.backgroundColor,
                    textAlign: subtitleStyle.textAlign,
                    maxWidth: "300px",
                  }}
                >
                  Aperçu du style en temps réel
                </div>
              </div>
            </div>
          </div>

          {/* Panneau de droite - Styles */}
          <div className="lg:col-span-1">
            <div className="bg-white rounded-lg p-6 shadow-sm h-fit">
              <RealtimeStyleEditor
                style={subtitleStyle}
                onStyleChange={setSubtitleStyle}
                previewMode={true}
              />
            </div>
          </div>
        </div>

        {/* Panneau d'export */}
        {showExportPanel && (
          <div className="mt-6 bg-white rounded-lg p-6 shadow-sm">
            <h3 className="text-lg font-semibold text-gray-900 mb-4">
              Options d'export
            </h3>
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div>
                <label className="block text-sm font-medium text-gray-600 mb-2">
                  Qualité
                </label>
                <select
                  value={exportOptions.quality}
                  onChange={(e) =>
                    setExportOptions({
                      ...exportOptions,
                      quality: e.target.value,
                    })
                  }
                  className="w-full p-2 border border-gray-300 rounded-lg"
                >
                  <option value="draft">Brouillon (rapide)</option>
                  <option value="standard">Standard</option>
                  <option value="high">Haute qualité</option>
                  <option value="cinema">Cinéma (lent)</option>
                </select>
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-600 mb-2">
                  Format
                </label>
                <select
                  value={exportOptions.format}
                  onChange={(e) =>
                    setExportOptions({
                      ...exportOptions,
                      format: e.target.value,
                    })
                  }
                  className="w-full p-2 border border-gray-300 rounded-lg"
                >
                  <option value="mp4">MP4 (vidéo avec sous-titres)</option>
                  <option value="srt">SRT (sous-titres seuls)</option>
                  <option value="both">MP4 + SRT</option>
                </select>
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-600 mb-2">
                  Résolution
                </label>
                <select
                  value={exportOptions.resolution}
                  onChange={(e) =>
                    setExportOptions({
                      ...exportOptions,
                      resolution: e.target.value,
                    })
                  }
                  className="w-full p-2 border border-gray-300 rounded-lg"
                >
                  <option value="original">Originale</option>
                  <option value="1080p">1080p</option>
                  <option value="720p">720p</option>
                  <option value="480p">480p</option>
                </select>
              </div>
            </div>

            <div className="mt-6 flex items-center justify-between">
              <div className="text-sm text-gray-500">
                Format: {cinemaFormat.name} ({cinemaFormat.ratio}) • Police:{" "}
                {subtitleStyle.fontFamily} {subtitleStyle.fontSize}px
              </div>
              <div className="flex space-x-3">
                <button
                  onClick={() => setShowExportPanel(false)}
                  className="px-4 py-2 text-gray-600 border border-gray-300 rounded-lg hover:bg-gray-50"
                >
                  Annuler
                </button>
                <button
                  onClick={handleExport}
                  disabled={!project}
                  className={`px-6 py-2 rounded-lg transition-colors ${
                    project
                      ? "bg-blue-600 text-white hover:bg-blue-700"
                      : "bg-gray-300 text-gray-500 cursor-not-allowed"
                  }`}
                >
                  Exporter maintenant
                </button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
