import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

const WhisperModelSelector = ({ selectedModel, onModelChange }) => {
  const [availableModels, setAvailableModels] = useState([]);
  const [downloadedModels, setDownloadedModels] = useState([]);
  const [downloading, setDownloading] = useState(null);
  const [downloadProgress, setDownloadProgress] = useState({});

  const models = [
    {
      name: "Tiny",
      size: "39 MB",
      description: "Le plus rapide, précision basique (~32x vitesse)",
      recommended: "Vidéos courtes, tests rapides",
    },
    {
      name: "Base",
      size: "142 MB",
      description: "Équilibre vitesse/qualité (~16x vitesse)",
      recommended: "Usage général, bon compromis",
    },
    {
      name: "Small",
      size: "466 MB",
      description: "Bonne qualité, vitesse modérée (~6x vitesse)",
      recommended: "Contenu important, qualité requise",
    },
    {
      name: "Medium",
      size: "1.5 GB",
      description: "Haute qualité, plus lent (~2x vitesse)",
      recommended: "Contenu professionnel",
    },
    {
      name: "LargeV3",
      size: "3.1 GB",
      description: "Meilleure qualité, le plus lent (~1x vitesse)",
      recommended: "Qualité maximale requise",
    },
  ];

  useEffect(() => {
    loadModelInfo();
  }, []);

  const loadModelInfo = async () => {
    try {
      // Cette commande n'existe pas encore, à ajouter dans tauri_commands.rs
      const available = await invoke("list_available_models");
      const downloaded = await invoke("list_downloaded_models");
      setAvailableModels(available);
      setDownloadedModels(downloaded);
    } catch (error) {
      console.error("Erreur chargement modèles:", error);
    }
  };

  const downloadModel = async (modelName) => {
    setDownloading(modelName);
    try {
      await invoke("download_whisper_model", { model: modelName });
      await loadModelInfo(); // Recharger la liste
    } catch (error) {
      console.error("Erreur téléchargement:", error);
    } finally {
      setDownloading(null);
    }
  };

  const isDownloaded = (modelName) => {
    return downloadedModels.includes(modelName);
  };

  return (
    <div className="bg-white rounded-lg shadow-sm border p-6">
      <h3 className="text-lg font-semibold text-gray-900 mb-4">
        Modèle Whisper
      </h3>

      <div className="space-y-3">
        {models.map((model) => (
          <div
            key={model.name}
            className={`p-4 border rounded-lg cursor-pointer transition-all ${
              selectedModel === model.name
                ? "border-blue-500 bg-blue-50"
                : "border-gray-200 hover:border-gray-300"
            }`}
            onClick={() => onModelChange(model.name)}
          >
            <div className="flex items-center justify-between">
              <div className="flex-1">
                <div className="flex items-center gap-3 mb-2">
                  <h4 className="font-medium text-gray-900">{model.name}</h4>
                  <span className="text-sm text-gray-500">{model.size}</span>
                  {isDownloaded(model.name) && (
                    <span className="px-2 py-1 bg-green-100 text-green-800 text-xs rounded-full">
                      Téléchargé
                    </span>
                  )}
                </div>

                <p className="text-sm text-gray-600 mb-1">
                  {model.description}
                </p>
                <p className="text-xs text-gray-500">
                  Recommandé pour: {model.recommended}
                </p>
              </div>

              <div className="ml-4">
                {downloading === model.name ? (
                  <div className="flex items-center gap-2">
                    <div className="animate-spin w-4 h-4 border-2 border-blue-600 border-t-transparent rounded-full"></div>
                    <span className="text-sm text-blue-600">
                      Téléchargement...
                    </span>
                  </div>
                ) : !isDownloaded(model.name) ? (
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      downloadModel(model.name);
                    }}
                    className="px-3 py-1 bg-blue-600 text-white text-sm rounded hover:bg-blue-700 transition-colors"
                  >
                    Télécharger
                  </button>
                ) : (
                  <div className="w-6 h-6 bg-green-500 rounded-full flex items-center justify-center">
                    <svg
                      className="w-4 h-4 text-white"
                      fill="none"
                      stroke="currentColor"
                      viewBox="0 0 24 24"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth={2}
                        d="M5 13l4 4L19 7"
                      />
                    </svg>
                  </div>
                )}
              </div>
            </div>
          </div>
        ))}
      </div>

      <div className="mt-4 p-3 bg-gray-50 rounded">
        <p className="text-sm text-gray-600">
          <strong>Conseil:</strong> Commencez par le modèle{" "}
          <strong>Base</strong> pour tester, puis passez à{" "}
          <strong>Small</strong> ou <strong>Medium</strong> selon vos besoins de
          qualité.
        </p>
      </div>
    </div>
  );
};

export default WhisperModelSelector;
