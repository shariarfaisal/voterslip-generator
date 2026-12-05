import { useState } from "react";
import { EditorToolbar } from "./editor/EditorToolbar";
import { InspectorPanel } from "./editor/InspectorPanel";
import { SlipCanvas } from "./editor/SlipCanvas";

export function EditorView() {
  const [mobilePane, setMobilePane] = useState<"canvas" | "tools" | "props">("canvas");

  return (
    <div className="flex flex-1 flex-col overflow-hidden">
      {/* Mobile Pane Switcher */}
      <div className="md:hidden grid grid-cols-3 border-b border-slate-200 bg-white p-1 gap-1 shrink-0">
        {(
          [
            ["canvas", "Canvas"],
            ["tools", "Tools & Templates"],
            ["props", "Properties"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            onClick={() => setMobilePane(id)}
            className={`rounded-md py-1.5 text-xs font-medium transition ${
              mobilePane === id
                ? "bg-teal-600 text-white shadow-sm"
                : "text-slate-600 hover:bg-slate-100"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      <div className="flex flex-1 flex-col md:flex-row overflow-hidden">
        <div className={`${mobilePane === "tools" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex`}>
          <EditorToolbar />
        </div>
        <div className={`${mobilePane === "canvas" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex md:flex-1`}>
          <SlipCanvas />
        </div>
        <div className={`${mobilePane === "props" ? "flex flex-1 overflow-hidden" : "hidden"} md:flex`}>
          <InspectorPanel />
        </div>
      </div>
    </div>
  );
}
