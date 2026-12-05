import { create } from "zustand";
import type { Lang } from "../lib/i18n";
import { api } from "../lib/tauri";
import type {
  Asset,
  CanvasElement,
  Project,
  Template,
  Voter,
} from "../types/models";

export type AppTab = "projects" | "voters" | "editor" | "posters";

interface AppState {
  lang: Lang;
  setLang: (lang: Lang) => void;
  activeTab: AppTab;
  setActiveTab: (tab: AppTab) => void;

  projects: Project[];
  activeProjectId: string | null;
  setActiveProjectId: (id: string | null) => void;
  refreshProjects: () => Promise<void>;

  templates: Template[];
  activeTemplate: Template | null;
  pastTemplates: Template[];
  futureTemplates: Template[];
  refreshTemplates: () => Promise<void>;
  selectTemplate: (tpl: Template) => void;
  updateActiveTemplate: (updater: (prev: Template) => Template, recordHistory?: boolean) => void;
  undo: () => void;
  redo: () => void;

  selectedElementId: string | null;
  setSelectedElementId: (id: string | null) => void;
  updateElement: (id: string, patch: Partial<CanvasElement>, recordHistory?: boolean) => void;

  assets: Asset[];
  refreshAssets: () => Promise<void>;

  previewVoters: Voter[];
  previewVoterIdx: number;
  setPreviewVoters: (voters: Voter[]) => void;
  setPreviewVoterIdx: (idx: number) => void;

  exportOpen: boolean;
  setExportOpen: (open: boolean) => void;
}

export const useAppStore = create<AppState>((set, get) => ({
  lang: "en",
  setLang: (lang) => set({ lang }),
  activeTab: "projects",
  setActiveTab: (activeTab) => set({ activeTab }),

  projects: [],
  activeProjectId: null,
  setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
  refreshProjects: async () => {
    const projects = await api.listProjects();
    const cur = get().activeProjectId;
    const nextId = cur && projects.some((p) => p.id === cur) ? cur : projects[0]?.id ?? null;
    set({ projects, activeProjectId: nextId });
  },

  templates: [],
  activeTemplate: null,
  pastTemplates: [],
  futureTemplates: [],
  refreshTemplates: async () => {
    const templates = await api.listTemplates();
    const curId = get().activeTemplate?.id;
    const activeTemplate =
      (curId ? templates.find((t) => t.id === curId) : null) ??
      templates.find((t) => t.id === "builtin-classic-4up") ??
      templates[0] ??
      null;
    set({ templates, activeTemplate });
  },
  selectTemplate: (tpl) =>
    set({
      activeTemplate: structuredClone(tpl),
      pastTemplates: [],
      futureTemplates: [],
      selectedElementId: null,
    }),
  updateActiveTemplate: (updater, recordHistory = true) => {
    const cur = get().activeTemplate;
    if (!cur) return;
    const next = updater(structuredClone(cur));
    if (recordHistory) {
      const past = [...get().pastTemplates.slice(-49), cur];
      set({ activeTemplate: next, pastTemplates: past, futureTemplates: [] });
    } else {
      set({ activeTemplate: next });
    }
  },
  undo: () => {
    const { pastTemplates, activeTemplate, futureTemplates } = get();
    if (pastTemplates.length === 0 || !activeTemplate) return;
    const prev = pastTemplates[pastTemplates.length - 1];
    set({
      activeTemplate: prev,
      pastTemplates: pastTemplates.slice(0, -1),
      futureTemplates: [activeTemplate, ...futureTemplates.slice(0, 49)],
    });
  },
  redo: () => {
    const { pastTemplates, activeTemplate, futureTemplates } = get();
    if (futureTemplates.length === 0 || !activeTemplate) return;
    const next = futureTemplates[0];
    set({
      activeTemplate: next,
      pastTemplates: [...pastTemplates, activeTemplate],
      futureTemplates: futureTemplates.slice(1),
    });
  },

  selectedElementId: null,
  setSelectedElementId: (selectedElementId) => set({ selectedElementId }),
  updateElement: (id, patch, recordHistory = true) => {
    get().updateActiveTemplate(
      (tpl) => ({
        ...tpl,
        elements: tpl.elements.map((el) => (el.id === id ? { ...el, ...patch } : el)),
      }),
      recordHistory
    );
  },

  assets: [],
  refreshAssets: async () => {
    const assets = await api.listAssets();
    set({ assets });
  },

  previewVoters: [],
  previewVoterIdx: 0,
  setPreviewVoters: (previewVoters) => set({ previewVoters, previewVoterIdx: 0 }),
  setPreviewVoterIdx: (previewVoterIdx) => set({ previewVoterIdx }),

  exportOpen: false,
  setExportOpen: (exportOpen) => set({ exportOpen }),
}));
