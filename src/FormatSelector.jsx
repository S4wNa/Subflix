import "./App.css";

import { Film, Smartphone, Monitor, Tv } from "lucide-react";

function FormatSelector({ selectedFormat, onFormatChange, isRealTime }) {
  const formats = [
    {
      id: "original",
      name: "Original",
      ratio: "16:9",
      icon: Monitor,
      color: "bg-blue-500",
      description: "Format standard YouTube/TV",
      dimensions: "1920x1080",
    },
    {
      id: "letterbox",
      name: "Cinéma",
      ratio: "21:9",
      icon: Film,
      color: "bg-purple-500",
      description: "Format cinéma avec bandes noires",
      dimensions: "1920x800",
    },
    {
      id: "vertical",
      name: "TikTok/Stories",
      ratio: "9:16",
      icon: Smartphone,
      color: "bg-pink-500",
      description: "Format vertical mobile",
      dimensions: "1080x1920",
    },
    {
      id: "square",
      name: "Instagram",
      ratio: "1:1",
      icon: Monitor,
      color: "bg-orange-500",
      description: "Format carré Instagram",
      dimensions: "1080x1080",
    },
    {
      id: "netflix",
      name: "Netflix Style",
      ratio: "16:9",
      icon: Tv,
      color: "bg-red-500",
      description: "Style Netflix avec overlay",
      dimensions: "1920x1080",
    },
  ];

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="font-semibold text-gray-700">Format d'écran</h3>
        {isRealTime && (
          <span className="text-xs bg-green-100 text-green-700 px-2 py-1 rounded-full">
            Temps réel
          </span>
        )}
      </div>

      <div className="grid grid-cols-1 gap-3">
        {formats.map((format) => {
          const Icon = format.icon;
          const isSelected = selectedFormat?.id === format.id;

          return (
            <button
              key={format.id}
              onClick={() => onFormatChange(format)}
              className={`p-4 rounded-lg border-2 transition-all duration-200 text-left ${
                isSelected
                  ? `border-blue-500 ${format.color} text-white shadow-lg`
                  : "border-gray-200 hover:border-gray-300 bg-white hover:shadow-md"
              }`}
            >
              <div className="flex items-center space-x-3 mb-2">
                <Icon size={20} />
                <div>
                  <div className="font-medium">{format.name}</div>
                  <div
                    className={`text-sm ${
                      isSelected ? "text-gray-200" : "text-gray-500"
                    }`}
                  >
                    {format.ratio}
                  </div>
                </div>
              </div>
              <div
                className={`text-xs ${
                  isSelected ? "text-gray-200" : "text-gray-500"
                }`}
              >
                {format.description}
              </div>
              <div
                className={`text-xs font-mono mt-1 ${
                  isSelected ? "text-gray-200" : "text-gray-400"
                }`}
              >
                {format.dimensions}
              </div>
            </button>
          );
        })}
      </div>
    </div>
  );
}

export default FormatSelector;
