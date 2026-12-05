import { useEffect } from "react";
import { EditorView } from "./components/EditorView";
import { ExportModal } from "./components/ExportModal";
import { Navbar } from "./components/Navbar";
import { PosterStudioView } from "./components/PosterStudioView";
import { ProjectsView } from "./components/ProjectsView";
import { VotersView } from "./components/VotersView";
import { api, assetToSrc } from "./lib/tauri";
import { useAppStore } from "./store/useAppStore";

export default function App() {
  const {
    activeTab,
    activeProjectId,
    refreshProjects,
    refreshTemplates,
    refreshAssets,
    assets,
    setPreviewVoters,
  } = useAppStore();

  useEffect(() => {
    refreshProjects();
    refreshTemplates();
    refreshAssets();
  }, []);

  // Load first 25 active voters for live editor preview whenever active project changes
  useEffect(() => {
    if (!activeProjectId) {
      setPreviewVoters([]);
      return;
    }
    api
      .queryVoters({
        project_id: activeProjectId,
        status: "active",
        page: 1,
        page_size: 25,
      })
      .then((res) => setPreviewVoters(res.items))
      .catch(() => {});
  }, [activeProjectId]);

  // Register user-uploaded custom fonts dynamically in document.fonts
  useEffect(() => {
    assets
      .filter((a) => a.kind === "font")
      .forEach((a) => {
        const family = a.name.replace(/\.[^.]+$/, "");
        const face = new FontFace(family, `url("${assetToSrc(a.file_path)}")`);
        face
          .load()
          .then((loaded) => document.fonts.add(loaded))
          .catch(() => {});
      });
  }, [assets]);

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-slate-50">
      <Navbar />
      <main className="flex flex-1 flex-col overflow-y-auto pb-16 md:pb-0">
        {activeTab === "projects" && <ProjectsView />}
        {activeTab === "voters" && <VotersView />}
        {activeTab === "editor" && <EditorView />}
        {activeTab === "posters" && <PosterStudioView />}
      </main>
      <ExportModal />
    </div>
  );
}
