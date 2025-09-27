import "./App.css";
function RealtimeStyleEditor({ style, onStyleChange, previewMode }) {
  const fonts = [
    "Arial",
    "Helvetica",
    "Times New Roman",
    "Roboto",
    "Open Sans",
    "Montserrat",
    "Bebas Neue",
    "Impact",
    "Comic Sans MS",
  ];

  const presetColors = [
    "#FFFFFF",
    "#000000",
    "#FFD700",
    "#FF6B6B",
    "#4ECDC4",
    "#45B7D1",
    "#96CEB4",
    "#FFEAA7",
    "#FF7675",
    "#74B9FF",
    "#00B894",
    "#FDCB6E",
  ];

  const stylePresets = {
    netflix: {
      fontFamily: "Arial",
      fontSize: 28,
      color: "#FFFFFF",
      fontWeight: "bold",
      textShadow: "2px 2px 4px rgba(0,0,0,0.8)",
      backgroundColor: "transparent",
    },
    cinema: {
      fontFamily: "Times New Roman",
      fontSize: 32,
      color: "#FFD700",
      fontWeight: "normal",
      textShadow: "1px 1px 2px rgba(0,0,0,0.9)",
      backgroundColor: "rgba(0,0,0,0.7)",
    },
    modern: {
      fontFamily: "Montserrat",
      fontSize: 24,
      color: "#FFFFFF",
      fontWeight: "600",
      textShadow: "none",
      backgroundColor: "rgba(0,0,0,0.5)",
    },
    tiktok: {
      fontFamily: "Impact",
      fontSize: 36,
      color: "#FFFFFF",
      fontWeight: "bold",
      textShadow: "3px 3px 0px #000000",
      backgroundColor: "transparent",
    },
  };

  const applyPreset = (presetName) => {
    const preset = stylePresets[presetName];
    onStyleChange({ ...style, ...preset });
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h3 className="font-semibold text-gray-700">Styles des sous-titres</h3>
        {previewMode && (
          <span className="text-xs bg-blue-100 text-blue-700 px-2 py-1 rounded-full">
            Aperçu en direct
          </span>
        )}
      </div>

      {/* Presets rapides */}
      <div>
        <label className="block text-sm font-medium text-gray-600 mb-2">
          Presets rapides
        </label>
        <div className="grid grid-cols-2 gap-2">
          {Object.keys(stylePresets).map((preset) => (
            <button
              key={preset}
              onClick={() => applyPreset(preset)}
              className="p-2 text-sm bg-gray-100 hover:bg-gray-200 rounded capitalize transition-colors"
            >
              {preset}
            </button>
          ))}
        </div>
      </div>

      {/* Police */}
      <div>
        <label className="block text-sm font-medium text-gray-600 mb-2">
          Police
        </label>
        <select
          value={style.fontFamily}
          onChange={(e) =>
            onStyleChange({ ...style, fontFamily: e.target.value })
          }
          className="w-full p-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        >
          {fonts.map((font) => (
            <option key={font} value={font} style={{ fontFamily: font }}>
              {font}
            </option>
          ))}
        </select>
      </div>

      {/* Taille */}
      <div>
        <label className="block text-sm font-medium text-gray-600 mb-2">
          Taille: {style.fontSize}px
        </label>
        <input
          type="range"
          min="12"
          max="72"
          value={style.fontSize}
          onChange={(e) =>
            onStyleChange({ ...style, fontSize: parseInt(e.target.value) })
          }
          className="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
        />
        <div className="flex justify-between text-xs text-gray-500 mt-1">
          <span>Petit</span>
          <span>Normal</span>
          <span>Grand</span>
        </div>
      </div>

      {/* Couleur du texte */}
      <div>
        <label className="block text-sm font-medium text-gray-600 mb-2">
          Couleur du texte
        </label>
        <div className="flex items-center space-x-2 mb-2">
          <input
            type="color"
            value={style.color}
            onChange={(e) => onStyleChange({ ...style, color: e.target.value })}
            className="w-12 h-8 border border-gray-300 rounded cursor-pointer"
          />
          <input
            type="text"
            value={style.color}
            onChange={(e) => onStyleChange({ ...style, color: e.target.value })}
            className="flex-1 p-2 border border-gray-300 rounded text-sm font-mono"
            placeholder="#FFFFFF"
          />
        </div>
        <div className="grid grid-cols-6 gap-2">
          {presetColors.map((color) => (
            <button
              key={color}
              onClick={() => onStyleChange({ ...style, color })}
              className={`w-8 h-8 rounded border-2 transition-all ${
                style.color === color
                  ? "border-gray-800 scale-110"
                  : "border-gray-200 hover:scale-105"
              }`}
              style={{ backgroundColor: color }}
            />
          ))}
        </div>
      </div>

      {/* Options de style */}
      <div className="space-y-3">
        <div className="flex items-center space-x-2">
          <input
            type="checkbox"
            id="bold"
            checked={style.fontWeight === "bold"}
            onChange={(e) =>
              onStyleChange({
                ...style,
                fontWeight: e.target.checked ? "bold" : "normal",
              })
            }
            className="rounded"
          />
          <label htmlFor="bold" className="text-sm text-gray-600">
            Gras
          </label>
        </div>

        <div className="flex items-center space-x-2">
          <input
            type="checkbox"
            id="shadow"
            checked={style.textShadow !== "none"}
            onChange={(e) =>
              onStyleChange({
                ...style,
                textShadow: e.target.checked
                  ? "2px 2px 4px rgba(0,0,0,0.8)"
                  : "none",
              })
            }
            className="rounded"
          />
          <label htmlFor="shadow" className="text-sm text-gray-600">
            Ombre portée
          </label>
        </div>

        <div className="flex items-center space-x-2">
          <input
            type="checkbox"
            id="background"
            checked={style.backgroundColor !== "transparent"}
            onChange={(e) =>
              onStyleChange({
                ...style,
                backgroundColor: e.target.checked
                  ? "rgba(0,0,0,0.7)"
                  : "transparent",
              })
            }
            className="rounded"
          />
          <label htmlFor="background" className="text-sm text-gray-600">
            Arrière-plan
          </label>
        </div>
      </div>

      {/* Position */}
      <div>
        <label className="block text-sm font-medium text-gray-600 mb-2">
          Position
        </label>
        <select
          value={style.textAlign || "center"}
          onChange={(e) =>
            onStyleChange({ ...style, textAlign: e.target.value })
          }
          className="w-full p-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500"
        >
          <option value="left">Gauche</option>
          <option value="center">Centre</option>
          <option value="right">Droite</option>
        </select>
      </div>
    </div>
  );
}

export default RealtimeStyleEditor;
