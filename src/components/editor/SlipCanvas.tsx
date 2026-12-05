import { useEffect, useRef, useState } from "react";
import {
  Group,
  Image as KonvaImage,
  Layer,
  Line,
  Rect,
  Stage,
  Text,
  Transformer,
} from "react-konva";
import type Konva from "konva";
import { ChevronLeft, ChevronRight, Redo2, Undo2, ZoomIn, ZoomOut } from "lucide-react";
import { assetToSrc } from "../../lib/tauri";
import { computeSlipDimensions, resolveTokens } from "../../lib/tokens";
import { useAppStore } from "../../store/useAppStore";
import type { CanvasElement } from "../../types/models";

const MM_TO_PX = 4.2; // High-clarity canvas scale (1mm = 4.2px)
const PT_TO_PX = (MM_TO_PX * 25.4) / 72;

function useLoadedImage(src?: string) {
  const [img, setImg] = useState<HTMLImageElement | null>(null);
  useEffect(() => {
    if (!src) {
      setImg(null);
      return;
    }
    const image = new window.Image();
    image.crossOrigin = "anonymous";
    image.onload = () => setImg(image);
    image.src = src;
  }, [src]);
  return img;
}

function useGrayscaleCanvas(image: HTMLImageElement | null, grayscale?: boolean | null) {
  const [bwCanvas, setBwCanvas] = useState<HTMLCanvasElement | null>(null);
  useEffect(() => {
    if (!image || !grayscale) {
      setBwCanvas(null);
      return;
    }
    const w = image.naturalWidth || image.width;
    const h = image.naturalHeight || image.height;
    if (!w || !h) {
      setBwCanvas(null);
      return;
    }
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      setBwCanvas(null);
      return;
    }
    ctx.drawImage(image, 0, 0, w, h);
    const imgData = ctx.getImageData(0, 0, w, h);
    const data = imgData.data;
    for (let i = 0; i < data.length; i += 4) {
      const lum = Math.round(0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2]);
      data[i] = lum;
      data[i + 1] = lum;
      data[i + 2] = lum;
    }
    ctx.putImageData(imgData, 0, 0);
    setBwCanvas(canvas);
  }, [image, grayscale]);
  return grayscale ? bwCanvas ?? image : image;
}

function SlipImageNode({
  el,
  src,
  onSelect,
  onDragEnd,
  onTransformEnd,
}: {
  el: CanvasElement;
  src?: string;
  onSelect: () => void;
  onDragEnd: (e: Konva.KonvaEventObject<DragEvent>) => void;
  onTransformEnd: (e: Konva.KonvaEventObject<Event>) => void;
}) {
  const rawImage = useLoadedImage(src);
  const image = useGrayscaleCanvas(rawImage, el.grayscale);
  const wPx = el.width_mm * MM_TO_PX;
  const hPx = el.height_mm * MM_TO_PX;
  const inset = el.stroke && el.image_fit === "contain" ? 1.0 * MM_TO_PX : 0;

  return (
    <Group
      id={el.id}
      x={el.x_mm * MM_TO_PX}
      y={el.y_mm * MM_TO_PX}
      width={wPx}
      height={hPx}
      rotation={el.rotation}
      opacity={el.opacity}
      draggable={!el.locked}
      onClick={onSelect}
      onTap={onSelect}
      onDragEnd={onDragEnd}
      onTransformEnd={onTransformEnd}
    >
      {(el.fill || el.stroke) && (
        <Rect
          width={wPx}
          height={hPx}
          fill={el.fill || "#ffffff"}
          stroke={el.stroke || undefined}
          strokeWidth={(el.stroke_width_mm ?? 0) * MM_TO_PX}
          cornerRadius={(el.corner_radius_mm ?? 0) * MM_TO_PX}
        />
      )}
      <KonvaImage
        image={image ?? undefined}
        x={inset}
        y={inset}
        width={Math.max(4, wPx - inset * 2)}
        height={Math.max(4, hPx - inset * 2)}
        cornerRadius={(el.corner_radius_mm ?? 0) * MM_TO_PX}
      />
    </Group>
  );
}

export function SlipCanvas() {
  const {
    activeTab,
    activeTemplate,
    selectedElementId,
    setSelectedElementId,
    updateElement,
    updateActiveTemplate,
    undo,
    redo,
    pastTemplates,
    futureTemplates,
    assets,
    projects,
    activeProjectId,
    previewVoters,
    previewVoterIdx,
    setPreviewVoterIdx,
  } = useAppStore();

  const [zoom, setZoom] = useState(() =>
    typeof window !== "undefined" && window.innerWidth < 640 ? 0.8 : 1
  );
  const pinchDistRef = useRef<number | null>(null);
  const trRef = useRef<Konva.Transformer | null>(null);
  const layerRef = useRef<Konva.Layer | null>(null);

  const activeProject = projects.find((p) => p.id === activeProjectId) ?? null;
  const activeVoter = previewVoters[previewVoterIdx] ?? null;

  useEffect(() => {
    const tr = trRef.current;
    const layer = layerRef.current;
    if (!tr || !layer) return;
    if (selectedElementId) {
      const node = layer.findOne(`#${selectedElementId}`);
      if (node) {
        tr.nodes([node]);
        tr.getLayer()?.batchDraw();
        return;
      }
    }
    tr.nodes([]);
    tr.getLayer()?.batchDraw();
  }, [selectedElementId, activeTemplate]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        document.activeElement instanceof HTMLInputElement ||
        document.activeElement instanceof HTMLTextAreaElement ||
        document.activeElement instanceof HTMLSelectElement
      ) {
        return;
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        if (e.shiftKey) redo();
        else undo();
      } else if ((e.key === "Delete" || e.key === "Backspace") && selectedElementId) {
        e.preventDefault();
        updateActiveTemplate((tpl) => ({
          ...tpl,
          elements: tpl.elements.filter((el) => el.id !== selectedElementId),
        }));
        setSelectedElementId(null);
      } else if (
        selectedElementId &&
        ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key)
      ) {
        const el = activeTemplate?.elements.find((x) => x.id === selectedElementId);
        if (!el || el.locked) return;
        e.preventDefault();
        const step = e.shiftKey ? 2 : 0.5;
        if (e.key === "ArrowUp") updateElement(el.id, { y_mm: Number((el.y_mm - step).toFixed(2)) });
        if (e.key === "ArrowDown") updateElement(el.id, { y_mm: Number((el.y_mm + step).toFixed(2)) });
        if (e.key === "ArrowLeft") updateElement(el.id, { x_mm: Number((el.x_mm - step).toFixed(2)) });
        if (e.key === "ArrowRight") updateElement(el.id, { x_mm: Number((el.x_mm + step).toFixed(2)) });
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectedElementId, activeTemplate]);

  if (!activeTemplate) return null;

  const { slipW, slipH } = computeSlipDimensions(activeTemplate.page_config);
  const stageW = slipW * MM_TO_PX;
  const stageH = slipH * MM_TO_PX;

  const handleDragEnd = (el: CanvasElement, e: Konva.KonvaEventObject<DragEvent>) => {
    updateElement(el.id, {
      x_mm: Number((e.target.x() / MM_TO_PX).toFixed(2)),
      y_mm: Number((e.target.y() / MM_TO_PX).toFixed(2)),
    });
  };

  const handleTransformEnd = (el: CanvasElement, e: Konva.KonvaEventObject<Event>) => {
    const node = e.target;
    const scaleX = node.scaleX();
    const scaleY = node.scaleY();
    node.scaleX(1);
    node.scaleY(1);
    updateElement(el.id, {
      x_mm: Number((node.x() / MM_TO_PX).toFixed(2)),
      y_mm: Number((node.y() / MM_TO_PX).toFixed(2)),
      width_mm: Math.max(4, Number(((node.width() * scaleX) / MM_TO_PX).toFixed(2))),
      height_mm: Math.max(2, Number(((node.height() * scaleY) / MM_TO_PX).toFixed(2))),
      rotation: Number(node.rotation().toFixed(1)),
    });
  };

  return (
    <div className="flex flex-1 flex-col bg-slate-100 overflow-hidden">
      {/* Top Preview & Zoom Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-white px-3 py-2 text-xs">
        <div className="flex items-center gap-1.5">
          <button
            disabled={pastTemplates.length === 0}
            onClick={undo}
            className="rounded p-1.5 text-slate-600 hover:bg-slate-100 disabled:opacity-30"
            title="Undo (Ctrl/Cmd+Z)"
          >
            <Undo2 className="h-4 w-4" />
          </button>
          <button
            disabled={futureTemplates.length === 0}
            onClick={redo}
            className="rounded p-1.5 text-slate-600 hover:bg-slate-100 disabled:opacity-30"
            title="Redo (Ctrl/Cmd+Shift+Z)"
          >
            <Redo2 className="h-4 w-4" />
          </button>
          <span className="ml-2 text-slate-500">
            Slip: <strong>{slipW} × {slipH} mm</strong>
          </span>
        </div>

        {/* Live Voter Switcher (hidden in Poster Studio) */}
        {activeTab !== "posters" && (
          <div className="flex items-center gap-1.5">
            <span className="text-slate-500 hidden sm:inline">Preview:</span>
            <button
              disabled={previewVoterIdx <= 0}
              onClick={() => setPreviewVoterIdx(Math.max(0, previewVoterIdx - 1))}
              className="rounded border border-slate-200 p-1 hover:bg-slate-50 disabled:opacity-30"
            >
              <ChevronLeft className="h-3.5 w-3.5" />
            </button>
            <span className="min-w-[110px] sm:min-w-[130px] text-center font-medium text-slate-800 font-bengali truncate">
              {activeVoter ? `${activeVoter.serial_no}. ${activeVoter.name}` : "Sample Voter"}
            </span>
            <button
              disabled={previewVoterIdx >= previewVoters.length - 1}
              onClick={() =>
                setPreviewVoterIdx(Math.min(previewVoters.length - 1, previewVoterIdx + 1))
              }
              className="rounded border border-slate-200 p-1 hover:bg-slate-50 disabled:opacity-30"
            >
              <ChevronRight className="h-3.5 w-3.5" />
            </button>
          </div>
        )}

        <div className="flex items-center gap-1">
          <button
            onClick={() => setZoom((z) => Math.max(0.4, Number((z - 0.1).toFixed(1))))}
            className="rounded p-1.5 text-slate-600 hover:bg-slate-100"
          >
            <ZoomOut className="h-4 w-4" />
          </button>
          <span className="w-11 text-center font-medium">{Math.round(zoom * 100)}%</span>
          <button
            onClick={() => setZoom((z) => Math.min(2, Number((z + 0.1).toFixed(1))))}
            className="rounded p-1.5 text-slate-600 hover:bg-slate-100"
          >
            <ZoomIn className="h-4 w-4" />
          </button>
        </div>
      </div>

      {/* Scrollable Canvas Viewport */}
      <div
        className="flex-1 overflow-auto p-3 sm:p-6 flex items-start justify-center touch-pan-x touch-pan-y"
        onWheel={(e) => {
          if (e.ctrlKey || e.metaKey) {
            e.preventDefault();
            setZoom((z) => {
              const next = z * Math.exp(-e.deltaY * 0.008);
              return Math.min(4, Math.max(0.25, Number(next.toFixed(3))));
            });
          }
        }}
        onTouchStart={(e) => {
          if (e.touches.length === 2) {
            const dx = e.touches[0].clientX - e.touches[1].clientX;
            const dy = e.touches[0].clientY - e.touches[1].clientY;
            pinchDistRef.current = Math.hypot(dx, dy);
          }
        }}
        onTouchMove={(e) => {
          if (e.touches.length === 2 && pinchDistRef.current) {
            const dx = e.touches[0].clientX - e.touches[1].clientX;
            const dy = e.touches[0].clientY - e.touches[1].clientY;
            const dist = Math.hypot(dx, dy);
            const ratio = dist / pinchDistRef.current;
            pinchDistRef.current = dist;
            setZoom((z) => Math.min(4, Math.max(0.25, Number((z * ratio).toFixed(3)))));
          }
        }}
        onTouchEnd={() => {
          pinchDistRef.current = null;
        }}
      >
        <div
          className="bg-white shadow-xl ring-1 ring-slate-300"
          style={{
            width: stageW * zoom,
            height: stageH * zoom,
          }}
        >
          <Stage
            width={stageW * zoom}
            height={stageH * zoom}
            scaleX={zoom}
            scaleY={zoom}
            onMouseDown={(e) => {
              if (e.target === e.target.getStage()) {
                setSelectedElementId(null);
              }
            }}
          >
            <Layer ref={layerRef}>
              <Rect x={0} y={0} width={stageW} height={stageH} fill="#ffffff" listening={false} />
              {activeTemplate.elements.map((el) => {
                if (!el.visible) return null;

                if (el.kind === "image") {
                  const asset = assets.find((a) => a.id === el.asset_id);
                  const imgSrc = el.asset_id?.startsWith("builtin-")
                    ? `/assets/${el.asset_id}.png`
                    : asset
                    ? assetToSrc(asset.file_path)
                    : undefined;
                  return (
                    <SlipImageNode
                      key={el.id}
                      el={el}
                      src={imgSrc}
                      onSelect={() => setSelectedElementId(el.id)}
                      onDragEnd={(e) => handleDragEnd(el, e)}
                      onTransformEnd={(e) => handleTransformEnd(el, e)}
                    />
                  );
                }

                if (el.kind === "line") {
                  return (
                    <Line
                      key={el.id}
                      id={el.id}
                      x={el.x_mm * MM_TO_PX}
                      y={el.y_mm * MM_TO_PX}
                      points={[0, 0, el.width_mm * MM_TO_PX, 0]}
                      stroke={el.stroke || "#111827"}
                      strokeWidth={(el.stroke_width_mm ?? 0.35) * MM_TO_PX}
                      dash={el.dashed ? [6, 4] : undefined}
                      opacity={el.opacity}
                      draggable={!el.locked}
                      onClick={() => setSelectedElementId(el.id)}
                      onTap={() => setSelectedElementId(el.id)}
                      onDragEnd={(e) => handleDragEnd(el, e)}
                    />
                  );
                }

                if (el.kind === "cut_line") {
                  const wPx = el.width_mm * MM_TO_PX;
                  const hPx = el.height_mm * MM_TO_PX;
                  return (
                    <Group
                      key={el.id}
                      id={el.id}
                      x={el.x_mm * MM_TO_PX}
                      y={el.y_mm * MM_TO_PX}
                      width={wPx}
                      height={hPx}
                      draggable={!el.locked}
                      onClick={() => setSelectedElementId(el.id)}
                      onTap={() => setSelectedElementId(el.id)}
                      onDragEnd={(e) => handleDragEnd(el, e)}
                      onTransformEnd={(e) => handleTransformEnd(el, e)}
                    >
                      <Text
                        text="✂"
                        x={0}
                        y={0}
                        fontSize={10 * PT_TO_PX}
                        fill={el.color || "#111827"}
                      />
                      <Line
                        points={[4.5 * MM_TO_PX, hPx / 2, wPx, hPx / 2]}
                        stroke={el.stroke || "#111827"}
                        strokeWidth={(el.stroke_width_mm ?? 0.3) * MM_TO_PX}
                        dash={[6, 4]}
                      />
                    </Group>
                  );
                }

                // rect, text, dynamic_text
                const wPx = el.width_mm * MM_TO_PX;
                const hPx = el.height_mm * MM_TO_PX;
                const padPx = (el.padding_mm ?? 0) * MM_TO_PX;
                const resolved = resolveTokens(el.text, activeVoter, activeProject);
                const fontStyleStr = `${el.font_weight === "bold" ? "bold" : ""} ${
                  el.font_style === "italic" ? "italic" : ""
                }`.trim();

                return (
                  <Group
                    key={el.id}
                    id={el.id}
                    x={el.x_mm * MM_TO_PX}
                    y={el.y_mm * MM_TO_PX}
                    width={wPx}
                    height={hPx}
                    rotation={el.rotation}
                    opacity={el.opacity}
                    draggable={!el.locked}
                    onClick={() => setSelectedElementId(el.id)}
                    onTap={() => setSelectedElementId(el.id)}
                    onDragEnd={(e) => handleDragEnd(el, e)}
                    onTransformEnd={(e) => handleTransformEnd(el, e)}
                  >
                    {(el.fill || el.stroke) && (
                      <Rect
                        width={wPx}
                        height={hPx}
                        fill={el.fill || undefined}
                        stroke={el.stroke || undefined}
                        strokeWidth={(el.stroke_width_mm ?? 0) * MM_TO_PX}
                        dash={el.dashed ? [5, 3] : undefined}
                        cornerRadius={(el.corner_radius_mm ?? 0) * MM_TO_PX}
                      />
                    )}
                    {resolved && (
                      <Text
                        x={padPx}
                        y={padPx}
                        width={Math.max(4, wPx - padPx * 2)}
                        height={Math.max(4, hPx - padPx * 2)}
                        text={resolved}
                        fontFamily={el.font_family || "Noto Sans Bengali"}
                        fontSize={(el.font_size_pt ?? 8.5) * PT_TO_PX}
                        fontStyle={fontStyleStr || "normal"}
                        lineHeight={el.line_height ?? 1.25}
                        align={(el.text_align as "left" | "center" | "right") || "left"}
                        verticalAlign={
                          el.fill && el.text_align === "center"
                            ? "middle"
                            : el.kind === "rect"
                            ? "middle"
                            : "top"
                        }
                        fill={el.color || "#111827"}
                        wrap="word"
                      />
                    )}
                  </Group>
                );
              })}

              <Transformer
                ref={trRef}
                rotateEnabled={true}
                enabledAnchors={[
                  "top-left",
                  "top-right",
                  "bottom-left",
                  "bottom-right",
                  "middle-left",
                  "middle-right",
                  "top-center",
                  "bottom-center",
                ]}
              />
            </Layer>
          </Stage>
        </div>
      </div>
    </div>
  );
}
