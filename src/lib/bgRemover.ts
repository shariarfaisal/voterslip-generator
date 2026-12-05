import { removeBackground } from "@imgly/background-removal";
import { api } from "./tauri";
import type { Asset } from "../types/models";

export async function removeImageBgAI(
  assetId: string,
  assetName: string,
  onProgress?: (msg: string) => void
): Promise<Asset> {
  onProgress?.("Loading image...");
  let inputBlob: Blob;

  if (assetId.startsWith("builtin-")) {
    const resp = await fetch(`/assets/${assetId}.png`);
    if (!resp.ok) throw new Error("Failed to load built-in image");
    inputBlob = await resp.blob();
  } else {
    const rawBytes = await api.readAssetBytes(assetId);
    inputBlob = new Blob([new Uint8Array(rawBytes)]);
  }

  onProgress?.("Initializing AI model...");
  const outBlob = await removeBackground(inputBlob, {
    model: "isnet_quint8",
    progress: (key: string, current: number, total: number) => {
      if (total > 0) {
        const pct = Math.min(100, Math.round((current / total) * 100));
        if (key.includes("fetch")) {
          onProgress?.(`Downloading AI model (${pct}%)...`);
        } else {
          onProgress?.(`Removing background (${pct}%)...`);
        }
      }
    },
  });

  onProgress?.("Saving cutout...");
  const buf = new Uint8Array(await outBlob.arrayBuffer());
  const stem = assetName.replace(/\.[^.]+$/, "");
  return api.saveAssetBytes(`${stem}_ai_nobg.png`, Array.from(buf), "image", "cutouts");
}
