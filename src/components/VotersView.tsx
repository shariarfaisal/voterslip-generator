import { useEffect, useState } from "react";
import { CheckSquare, Edit3, Plus, Search, Square, Trash2 } from "lucide-react";
import { t } from "../lib/i18n";
import { api } from "../lib/tauri";
import { useAppStore } from "../store/useAppStore";
import type { Voter, VoterQueryResult, VoterStatus } from "../types/models";

export function VotersView() {
  const { lang, activeProjectId, refreshProjects, setPreviewVoters } = useAppStore();

  const [search, setSearch] = useState("");
  const [status, setStatus] = useState<string>("all");
  const [serialFrom, setSerialFrom] = useState("");
  const [serialTo, setSerialTo] = useState("");
  const [page, setPage] = useState(1);
  const pageSize = 50;

  const [result, setResult] = useState<VoterQueryResult>({
    items: [],
    total_matching: 0,
    active_matching: 0,
    selected_matching: 0,
  });

  const [editing, setEditing] = useState<Voter | null>(null);

  const loadVoters = async () => {
    if (!activeProjectId) return;
    const res = await api.queryVoters({
      project_id: activeProjectId,
      search: search || undefined,
      status: status === "all" ? undefined : status,
      serial_from: serialFrom ? Number(serialFrom) : undefined,
      serial_to: serialTo ? Number(serialTo) : undefined,
      page,
      page_size: pageSize,
    });
    setResult(res);
    if (page === 1 && !search && status === "all") {
      const actives = res.items.filter((v) => v.status === "active");
      if (actives.length > 0) setPreviewVoters(actives.slice(0, 25));
    }
  };

  useEffect(() => {
    setPage(1);
  }, [activeProjectId, search, status, serialFrom, serialTo]);

  useEffect(() => {
    loadVoters();
  }, [activeProjectId, search, status, serialFrom, serialTo, page]);

  if (!activeProjectId) {
    return (
      <div className="p-8 text-center text-sm text-slate-500">
        Select or import a project first.
      </div>
    );
  }

  const toggleSelect = async (v: Voter) => {
    await api.upsertVoter({ ...v, is_selected: !v.is_selected });
    loadVoters();
  };

  const bulkSelect = async (selected: boolean) => {
    await api.setVotersSelectedBulk(activeProjectId, selected, selected);
    loadVoters();
  };

  const handleSaveEdit = async () => {
    if (!editing) return;
    await api.upsertVoter(editing);
    setEditing(null);
    await loadVoters();
    await refreshProjects();
  };

  const handleDelete = async (id: string) => {
    await api.deleteVoter(id);
    await loadVoters();
    await refreshProjects();
  };

  const startAddVoter = () => {
    setEditing({
      id: crypto.randomUUID(),
      project_id: activeProjectId,
      serial_no: String(result.total_matching + 1),
      serial_num: result.total_matching + 1,
      name: "",
      voter_no: "",
      father_name: "",
      mother_name: "",
      occupation: "",
      dob: "",
      address: "",
      status: "active",
      is_selected: true,
    });
  };

  const totalPages = Math.max(1, Math.ceil(result.total_matching / pageSize));

  return (
    <div className="mx-auto w-full max-w-7xl space-y-4 p-4 md:p-6">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-4">
        <div className="relative w-full min-w-0 sm:w-auto sm:min-w-[240px] sm:flex-1">
          <Search className="absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
          <input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder={t(lang, "searchVoters")}
            className="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm font-bengali"
          />
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          {(["all", "active", "deleted", "migrated"] as const).map((st) => (
            <button
              key={st}
              onClick={() => setStatus(st)}
              className={`rounded-lg px-3 py-1.5 text-xs font-medium ${
                status === st
                  ? "bg-teal-600 text-white"
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
              }`}
            >
              {t(lang, st)}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1.5 text-xs">
          <input
            type="number"
            placeholder="From #"
            value={serialFrom}
            onChange={(e) => setSerialFrom(e.target.value)}
            className="w-20 rounded-lg border border-slate-300 px-2 py-1.5"
          />
          <span>-</span>
          <input
            type="number"
            placeholder="To #"
            value={serialTo}
            onChange={(e) => setSerialTo(e.target.value)}
            className="w-20 rounded-lg border border-slate-300 px-2 py-1.5"
          />
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => bulkSelect(true)}
            className="rounded-lg border border-slate-300 px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            {t(lang, "selectAllActive")}
          </button>
          <button
            onClick={() => bulkSelect(false)}
            className="rounded-lg border border-slate-300 px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            {t(lang, "deselectAll")}
          </button>
          <button
            onClick={startAddVoter}
            className="inline-flex items-center gap-1 rounded-lg bg-teal-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-teal-700"
          >
            <Plus className="h-3.5 w-3.5" />
            {t(lang, "addVoter")}
          </button>
        </div>
      </div>

      {/* Table */}
      <div className="overflow-x-auto rounded-2xl border border-slate-200 bg-white">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-slate-200 bg-slate-50 text-xs uppercase text-slate-500">
            <tr>
              <th className="px-3 py-2.5 w-10">Sel</th>
              <th className="px-3 py-2.5">Serial</th>
              <th className="px-3 py-2.5">Name</th>
              <th className="px-3 py-2.5">Voter No</th>
              <th className="px-3 py-2.5">Father / Mother</th>
              <th className="px-3 py-2.5">Occupation & DOB</th>
              <th className="px-3 py-2.5">Address</th>
              <th className="px-3 py-2.5">Status</th>
              <th className="px-3 py-2.5 text-right">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100 font-bengali">
            {result.items.map((v) => (
              <tr key={v.id} className="hover:bg-slate-50/80">
                <td className="px-3 py-2">
                  <button
                    onClick={() => toggleSelect(v)}
                    className="text-slate-600 hover:text-teal-600"
                  >
                    {v.is_selected ? (
                      <CheckSquare className="h-4 w-4 text-teal-600" />
                    ) : (
                      <Square className="h-4 w-4" />
                    )}
                  </button>
                </td>
                <td className="px-3 py-2 font-medium">{v.serial_no}</td>
                <td className="px-3 py-2 font-medium text-slate-900 whitespace-nowrap">{v.name}</td>
                <td className="px-3 py-2 text-xs text-slate-600">{v.voter_no}</td>
                <td className="px-3 py-2 text-xs text-slate-700">
                  <div>পিতা: {v.father_name}</div>
                  <div>মাতা: {v.mother_name}</div>
                </td>
                <td className="px-3 py-2 text-xs text-slate-600">
                  <div>{v.occupation}</div>
                  <div>{v.dob}</div>
                </td>
                <td className="px-3 py-2 text-xs text-slate-600 max-w-xs truncate">
                  {v.address}
                </td>
                <td className="px-3 py-2">
                  <span
                    className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium ${
                      v.status === "active"
                        ? "bg-emerald-50 text-emerald-700"
                        : v.status === "deleted"
                        ? "bg-rose-50 text-rose-700"
                        : "bg-amber-50 text-amber-700"
                    }`}
                  >
                    {v.status}
                  </span>
                </td>
                <td className="px-3 py-2 text-right whitespace-nowrap">
                  <button
                    onClick={() => setEditing({ ...v })}
                    className="rounded p-1 text-slate-500 hover:bg-slate-100 hover:text-slate-900"
                  >
                    <Edit3 className="h-4 w-4" />
                  </button>
                  <button
                    onClick={() => handleDelete(v.id)}
                    className="rounded p-1 text-slate-400 hover:bg-rose-50 hover:text-rose-600"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {/* Pagination */}
      <div className="flex items-center justify-between text-xs text-slate-600">
        <span>
          Showing {result.items.length} of {result.total_matching} matching (Selected:{" "}
          {result.selected_matching})
        </span>
        <div className="flex items-center gap-2">
          <button
            disabled={page <= 1}
            onClick={() => setPage((p) => Math.max(1, p - 1))}
            className="rounded border border-slate-300 bg-white px-2.5 py-1 disabled:opacity-40"
          >
            Prev
          </button>
          <span>
            Page {page} / {totalPages}
          </span>
          <button
            disabled={page >= totalPages}
            onClick={() => setPage((p) => Math.min(totalPages, p + 1))}
            className="rounded border border-slate-300 bg-white px-2.5 py-1 disabled:opacity-40"
          >
            Next
          </button>
        </div>
      </div>

      {/* Edit / Add Voter Modal */}
      {editing && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
          <div className="w-full max-w-lg rounded-2xl bg-white p-6 shadow-xl space-y-4">
            <h3 className="text-lg font-semibold text-slate-900">Edit Voter Record</h3>
            <div className="grid gap-3 sm:grid-cols-2">
              {(
                [
                  ["serial_no", "Serial No"],
                  ["voter_no", "Voter No"],
                  ["name", "Name"],
                  ["father_name", "Father / Husband"],
                  ["mother_name", "Mother"],
                  ["occupation", "Occupation"],
                  ["dob", "Date of Birth"],
                ] as [keyof Voter, string][]
              ).map(([k, lbl]) => (
                <label key={k} className="flex flex-col gap-1 text-xs">
                  <span className="font-medium text-slate-600">{lbl}</span>
                  <input
                    value={String(editing[k] ?? "")}
                    onChange={(e) =>
                      setEditing({ ...editing, [k]: e.target.value })
                    }
                    className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-bengali"
                  />
                </label>
              ))}
              <label className="flex flex-col gap-1 text-xs">
                <span className="font-medium text-slate-600">Status</span>
                <select
                  value={editing.status}
                  onChange={(e) =>
                    setEditing({ ...editing, status: e.target.value as VoterStatus })
                  }
                  className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm"
                >
                  <option value="active">Active</option>
                  <option value="deleted">Deleted (কর্তন)</option>
                  <option value="migrated">Migrated (মাইগ্রেট)</option>
                </select>
              </label>
              <label className="sm:col-span-2 flex flex-col gap-1 text-xs">
                <span className="font-medium text-slate-600">Address</span>
                <textarea
                  rows={2}
                  value={editing.address}
                  onChange={(e) =>
                    setEditing({ ...editing, address: e.target.value })
                  }
                  className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-bengali"
                />
              </label>
            </div>
            <div className="flex justify-end gap-2 pt-2">
              <button
                onClick={() => setEditing(null)}
                className="rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700"
              >
                Cancel
              </button>
              <button
                onClick={handleSaveEdit}
                className="rounded-lg bg-teal-600 px-4 py-2 text-sm font-medium text-white hover:bg-teal-700"
              >
                Save Voter
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
