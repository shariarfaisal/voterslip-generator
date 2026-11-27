import { Download, FolderKanban, Image, Languages, LayoutTemplate, Users } from "lucide-react";
import { t } from "../lib/i18n";
import { useAppStore } from "../store/useAppStore";

export function Navbar() {
  const {
    lang,
    setLang,
    activeTab,
    setActiveTab,
    projects,
    activeProjectId,
    setExportOpen,
  } = useAppStore();

  const activeProject = projects.find((p) => p.id === activeProjectId);

  const navBtn = (
    id: "projects" | "voters" | "editor" | "posters",
    label: string,
    Icon: typeof FolderKanban
  ) => {
    const active = activeTab === id;
    return (
      <button
        onClick={() => setActiveTab(id)}
        className={`flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition ${
          active
            ? "bg-teal-600 text-white shadow-sm"
            : "text-slate-600 hover:bg-slate-100 hover:text-slate-900"
        }`}
      >
        <Icon className="h-4 w-4 shrink-0" />
        <span>{label}</span>
      </button>
    );
  };

  const mobileNavBtn = (
    id: "projects" | "voters" | "editor" | "posters",
    label: string,
    Icon: typeof FolderKanban
  ) => {
    const active = activeTab === id;
    return (
      <button
        onClick={() => setActiveTab(id)}
        className={`flex flex-col items-center justify-center gap-0.5 py-2 text-[11px] font-medium transition ${
          active ? "text-teal-600" : "text-slate-500 hover:text-slate-800"
        }`}
      >
        <Icon className={`h-5 w-5 ${active ? "text-teal-600" : "text-slate-500"}`} />
        <span className="truncate max-w-[76px]">{label}</span>
      </button>
    );
  };

  return (
    <>
      <header className="flex h-14 shrink-0 items-center justify-between border-b border-slate-200 bg-white px-3 sm:px-4">
        <div className="flex items-center gap-2.5 min-w-0">
          <img
            src="/logo.png"
            alt="VoterSlip Studio"
            className="h-8 w-8 shrink-0 rounded-lg object-cover shadow-sm"
          />
          <span className="font-semibold tracking-tight text-slate-900 truncate text-sm sm:text-base">
            {t(lang, "appTitle")}
          </span>
          {activeProject && (
            <span className="hidden lg:inline-flex items-center rounded-full bg-teal-50 px-2.5 py-0.5 text-xs font-medium text-teal-800 border border-teal-200 max-w-[220px] truncate">
              {activeProject.name} ({activeProject.active_count})
            </span>
          )}
        </div>

        <nav className="hidden md:flex items-center gap-1">
          {navBtn("projects", t(lang, "projectsTab"), FolderKanban)}
          {navBtn("voters", t(lang, "votersTab"), Users)}
          {navBtn("editor", t(lang, "editorTab"), LayoutTemplate)}
          {navBtn("posters", t(lang, "postersTab"), Image)}
        </nav>

        <div className="flex items-center gap-1.5 sm:gap-2 shrink-0">
          <button
            onClick={() => setLang(lang === "en" ? "bn" : "en")}
            className="flex items-center gap-1 rounded-lg border border-slate-200 px-2 sm:px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
            title="Switch Language"
          >
            <Languages className="h-3.5 w-3.5" />
            {lang === "en" ? "বাংলা" : "EN"}
          </button>

          <button
            disabled={!activeProject}
            onClick={() => setExportOpen(true)}
            className="flex items-center gap-1.5 rounded-lg bg-slate-900 px-2.5 sm:px-3 py-1.5 text-xs sm:text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-40"
          >
            <Download className="h-4 w-4" />
            <span className="hidden sm:inline">{t(lang, "exportBtn")}</span>
          </button>
        </div>
      </header>

      {/* Mobile Bottom Navigation Bar */}
      <nav className="md:hidden fixed bottom-0 inset-x-0 z-40 grid grid-cols-4 border-t border-slate-200 bg-white/95 backdrop-blur">
        {mobileNavBtn("projects", lang === "en" ? "Projects" : "প্রজেক্ট", FolderKanban)}
        {mobileNavBtn("voters", lang === "en" ? "Voters" : "ভোটার", Users)}
        {mobileNavBtn("editor", lang === "en" ? "Slip Editor" : "স্লিপ", LayoutTemplate)}
        {mobileNavBtn("posters", lang === "en" ? "Posters" : "পোস্টার", Image)}
      </nav>
    </>
  );
}
