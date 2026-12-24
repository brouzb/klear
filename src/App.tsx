import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Undo2 } from "lucide-react";
import {
  DEFAULT_SCAN_POLICY,
  type CategoryFilter,
  type DuplicateFileItem,
  type DuplicateGroup,
  type RefreshResult,
  type ScanPolicy,
  type ScanProgressEvent,
  type ScanSummary,
  type SelectionRule,
  type TrashResult,
  type UndoResult,
} from "./types";
import { formatBytes } from "./utils/format";
import {
  applySelectionRule,
  countFullySelectedGroups,
  ensureGroupHasKeeper,
} from "./utils/selection";
import { TopBar } from "./components/TopBar";
import { DropCanvas } from "./components/DropCanvas";
import { ScanProgress } from "./components/ScanProgress";
import { FilterBar } from "./components/FilterBar";
import { ResultsList } from "./components/ResultsList";
import { InspectorPanel } from "./components/InspectorPanel";
import { ActionBar } from "./components/ActionBar";

interface UndoSnapshot {
  batchId: number;
  deletedIds: number[];
  affectedGroups: { group: DuplicateGroup; index: number }[];
}

interface ToastState {
  id: number;
  message: string;
  canUndo?: boolean;
}

export default function App() {
  const [isDragging, setIsDragging] = useState(false);
  const [isScanning, setIsScanning] = useState(false);
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [isDeleting, setIsDeleting] = useState(false);
  const [isUndoing, setIsUndoing] = useState(false);
  const [deletingFileId, setDeletingFileId] = useState<number | null>(null);
  const [scanFolders, setScanFolders] = useState<string[]>([]);
  const [scanPolicy, setScanPolicy] = useState<ScanPolicy>(DEFAULT_SCAN_POLICY);
  const [progress, setProgress] = useState<ScanProgressEvent | null>(null);
  const [summary, setSummary] = useState<ScanSummary | null>(null);
  const [groups, setGroups] = useState<DuplicateGroup[]>([]);
  const [undoStack, setUndoStack] = useState<UndoSnapshot[]>([]);
  const [category, setCategory] = useState<CategoryFilter>("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [activeRule, setActiveRule] = useState<SelectionRule>("smart");
  const [inspectedFileId, setInspectedFileId] = useState<number | null>(null);
  const [toast, setToast] = useState<ToastState | null>(null);
  const [lastError, setLastError] = useState<string | null>(null);

  const isScanningRef = useRef(false);
  const policyRef = useRef<ScanPolicy>(DEFAULT_SCAN_POLICY);
  const groupsRef = useRef<DuplicateGroup[]>([]);
  const toastTimerRef = useRef<number | null>(null);

  useEffect(() => {
    isScanningRef.current = isScanning;
  }, [isScanning]);

  useEffect(() => {
    policyRef.current = scanPolicy;
  }, [scanPolicy]);

  useEffect(() => {
    groupsRef.current = groups;
  }, [groups]);

  const showToast = useCallback((message: string, canUndo = false) => {
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    const id = Date.now();
    setToast({ id, message, canUndo });
    toastTimerRef.current = window.setTimeout(() => {
      setToast((prev) => (prev?.id === id ? null : prev));
    }, canUndo ? 6000 : 4500);
  }, []);

  const runScan = useCallback(async (folders: string[]) => {
    if (folders.length === 0) return;
    setLastError(null);
    setScanFolders(folders);
    setIsScanning(true);
    setProgress(null);
    setInspectedFileId(null);
    setUndoStack([]);

    try {
      const result = await invoke<ScanSummary>("start_scan", {
        folders,
        policy: policyRef.current,
      });
      setSummary(result);
      setGroups(result.groups);
      setCategory("all");
      setSearchQuery("");
      setActiveRule("smart");
      if (result.groups.length > 0 && result.groups[0].files.length > 0) {
        setInspectedFileId(result.groups[0].files[0].id);
      }
      if (result.stoppedEarly) {
        showToast(
          `Stopped early • Showing ${result.duplicateGroupsCount.toLocaleString()} confirmed duplicate groups`
        );
      }
    } catch (err) {
      const msg = typeof err === "string" ? err : String(err);
      if (!msg.toLowerCase().includes("cancelled")) {
        setLastError(msg);
      }
    } finally {
      setIsScanning(false);
      setProgress(null);
    }
  }, [showToast]);

  useEffect(() => {
    const unlistenPromise = listen<ScanProgressEvent>("scan-progress", (e) => {
      setProgress(e.payload);
    });
    return () => {
      unlistenPromise.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    const blockBrowserDrop = (e: DragEvent) => e.preventDefault();
    window.addEventListener("dragover", blockBrowserDrop);
    window.addEventListener("drop", blockBrowserDrop);

    const unlistenPromise = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "enter" || event.payload.type === "over") {
        if (!isScanningRef.current) setIsDragging(true);
      } else if (event.payload.type === "drop") {
        setIsDragging(false);
        if (!isScanningRef.current && event.payload.paths.length > 0) {
          void runScan(event.payload.paths);
        }
      } else {
        setIsDragging(false);
      }
    });

    return () => {
      window.removeEventListener("dragover", blockBrowserDrop);
      window.removeEventListener("drop", blockBrowserDrop);
      unlistenPromise.then((fn) => fn());
    };
  }, [runScan]);

  const handleBrowseFolders = async () => {
    const selected = await open({
      directory: true,
      multiple: true,
      title: "Select folder(s) to scan for duplicates",
    });
    if (!selected) return;
    const list = Array.isArray(selected) ? selected : [selected];
    if (list.length > 0) void runScan(list);
  };

  const handleUpdateLivePolicy = useCallback(
    async (next: ScanPolicy) => {
      setScanPolicy(next);
      try {
        await invoke("update_scan_policy", { policy: next });
        showToast("Live scan filter applied to remaining files");
      } catch (err) {
        showToast(`Could not update filter: ${String(err)}`);
      }
    },
    [showToast]
  );

  const handleStopEarly = useCallback(async () => {
    await invoke("stop_scan_early");
  }, []);

  const handleCancelScan = async () => {
    await invoke("cancel_scan");
  };

  const handleResetHome = () => {
    setSummary(null);
    setGroups([]);
    setUndoStack([]);
    setInspectedFileId(null);
    setLastError(null);
  };

  const handleToggleFile = useCallback((groupId: string, fileId: number) => {
    setGroups((prev) =>
      prev.map((g) => {
        if (g.groupId !== groupId) return g;
        return {
          ...g,
          files: g.files.map((f) =>
            f.id === fileId
              ? { ...f, selectedForDelete: !f.selectedForDelete }
              : f
          ),
        };
      })
    );
  }, []);

  const handleApplyRule = useCallback((rule: SelectionRule) => {
    setActiveRule(rule);
    setGroups((prev) => applySelectionRule(prev, rule));
  }, []);

  const handleOpenFile = useCallback(
    async (fileId: number) => {
      try {
        await invoke("open_file", { fileId });
      } catch (err) {
        showToast(`Could not open file: ${String(err)}`);
      }
    },
    [showToast]
  );

  const handleRevealFile = useCallback(
    async (fileId: number) => {
      try {
        await invoke("reveal_in_explorer", { fileId });
      } catch (err) {
        showToast(`Could not open Explorer: ${String(err)}`);
      }
    },
    [showToast]
  );

  const captureUndoSnapshot = useCallback(
    (batchId: number, deletedIds: number[]) => {
      const deletedSet = new Set(deletedIds);
      const affectedGroups: { group: DuplicateGroup; index: number }[] = [];
      groupsRef.current.forEach((group, index) => {
        if (group.files.some((f) => deletedSet.has(f.id))) {
          affectedGroups.push({
            index,
            group: { ...group, files: group.files.map((f) => ({ ...f })) },
          });
        }
      });
      if (affectedGroups.length > 0) {
        setUndoStack((prev) => [
          ...prev.slice(-19),
          { batchId, deletedIds, affectedGroups },
        ]);
      }
    },
    []
  );

  const pruneRemovedIds = useCallback(
    (removedIds: number[], rebalanceMissingKeepers: boolean, resort: boolean) => {
      const removedSet = new Set(removedIds);
      setGroups((prev) => {
        const next = prev
          .map((g) => {
            if (removedSet.size === 0) return g;
            const remaining = g.files.filter((f) => !removedSet.has(f.id));
            if (remaining.length === g.files.length) return g;
            const updated: DuplicateGroup = {
              ...g,
              files: remaining,
              reclaimableBytes: g.sizeBytes * Math.max(0, remaining.length - 1),
            };
            return rebalanceMissingKeepers
              ? ensureGroupHasKeeper(updated, activeRule)
              : updated;
          })
          .filter((g) => g.files.length > 1);

        if (resort) {
          next.sort(
            (a, b) =>
              b.reclaimableBytes - a.reclaimableBytes ||
              b.sizeBytes - a.sizeBytes
          );
        }
        return next;
      });
      if (removedSet.size > 0) {
        setInspectedFileId((curr) =>
          curr !== null && removedSet.has(curr) ? null : curr
        );
      }
    },
    [activeRule]
  );

  const handleRefreshResults = useCallback(async () => {
    if (isRefreshing || isScanning || groups.length === 0) return;
    setIsRefreshing(true);
    try {
      const res = await invoke<RefreshResult>("refresh_results");
      pruneRemovedIds(res.removedIds, true, true);
      if (res.removedIds.length === 0) {
        showToast(`List refreshed & sorted (${res.elapsedMs} ms)`);
      } else {
        const resolvedPart =
          res.resolvedGroupsCount > 0
            ? ` • ${res.resolvedGroupsCount} group(s) resolved`
            : "";
        showToast(
          `Refreshed & sorted in ${res.elapsedMs} ms • ${res.removedIds.length} missing file(s) removed${resolvedPart}`
        );
      }
    } catch (err) {
      showToast(`Refresh failed: ${String(err)}`);
    } finally {
      setIsRefreshing(false);
    }
  }, [groups.length, isRefreshing, isScanning, pruneRemovedIds, showToast]);

  const handleUndoLastTrash = useCallback(async () => {
    if (isUndoing || isScanning || isDeleting || undoStack.length === 0) return;
    setIsUndoing(true);
    try {
      const res = await invoke<UndoResult>("undo_last_trash");
      const matchedSnapshot =
        undoStack.find((s) => s.batchId === res.batchId) ??
        undoStack[undoStack.length - 1];

      setUndoStack((prev) => prev.filter((s) => s.batchId !== res.batchId));

      if (matchedSnapshot && res.restoredIds.length > 0) {
        const restoredSet = new Set(res.restoredIds);
        const batchDeletedSet = new Set(matchedSnapshot.deletedIds);

        setGroups((prev) => {
          const next = prev.map((g) => ({ ...g, files: [...g.files] }));
          const sortedAffected = [...matchedSnapshot.affectedGroups].sort(
            (a, b) => a.index - b.index
          );

          for (const { group: snapGroup, index: snapIndex } of sortedAffected) {
            const restoredInGroup = snapGroup.files.filter((f) =>
              restoredSet.has(f.id)
            );
            if (restoredInGroup.length === 0) continue;

            const existingIdx = next.findIndex(
              (g) => g.groupId === snapGroup.groupId
            );
            if (existingIdx >= 0) {
              const existing = next[existingIdx];
              const existingIds = new Set(existing.files.map((f) => f.id));
              const mergedMap = new Map<number, DuplicateFileItem>();
              for (const f of existing.files) mergedMap.set(f.id, f);
              for (const f of restoredInGroup) {
                if (!existingIds.has(f.id)) mergedMap.set(f.id, f);
              }
              const orderedFiles = snapGroup.files
                .map((f) => mergedMap.get(f.id))
                .filter((f): f is DuplicateFileItem => Boolean(f));
              for (const f of mergedMap.values()) {
                if (!orderedFiles.some((x) => x.id === f.id)) {
                  orderedFiles.push(f);
                }
              }
              next[existingIdx] = {
                ...existing,
                files: orderedFiles,
                reclaimableBytes:
                  existing.sizeBytes * Math.max(0, orderedFiles.length - 1),
              };
            } else {
              const revivedFiles = snapGroup.files.filter(
                (f) => restoredSet.has(f.id) || !batchDeletedSet.has(f.id)
              );
              if (revivedFiles.length > 1) {
                const insertAt = Math.min(snapIndex, next.length);
                next.splice(insertAt, 0, {
                  ...snapGroup,
                  files: revivedFiles,
                  reclaimableBytes:
                    snapGroup.sizeBytes * Math.max(0, revivedFiles.length - 1),
                });
              }
            }
          }
          return next;
        });
      }

      if (res.restoredIds.length > 0 && res.failed.length === 0) {
        showToast(
          `Restored ${res.restoredIds.length} file(s) from Recycle Bin`
        );
      } else if (res.restoredIds.length > 0) {
        showToast(
          `Restored ${res.restoredIds.length} file(s) (${res.failed.length} could not be restored)`
        );
      } else if (res.failed.length > 0) {
        showToast(`Undo failed: ${res.failed[0][1]}`);
      }
    } catch (err) {
      showToast(`Undo failed: ${String(err)}`);
    } finally {
      setIsUndoing(false);
    }
  }, [isDeleting, isScanning, isUndoing, showToast, undoStack]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "F5" && summary && !isScanning && groups.length > 0) {
        e.preventDefault();
        void handleRefreshResults();
        return;
      }
      if (
        (e.ctrlKey || e.metaKey) &&
        !e.shiftKey &&
        e.key.toLowerCase() === "z"
      ) {
        const tag = (e.target as HTMLElement | null)?.tagName;
        if (tag === "INPUT" || tag === "TEXTAREA") return;
        if (summary && !isScanning && undoStack.length > 0) {
          e.preventDefault();
          void handleUndoLastTrash();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    summary,
    isScanning,
    groups.length,
    undoStack.length,
    handleRefreshResults,
    handleUndoLastTrash,
  ]);

  const handleQuickDeleteFile = useCallback(
    async (_groupId: string, file: DuplicateFileItem) => {
      setDeletingFileId(file.id);
      try {
        const res = await invoke<TrashResult>("trash_files", {
          fileIds: [file.id],
          allowDeleteAll: false,
        });
        if (res.deletedIds.length > 0) {
          if (res.batchId !== null) {
            captureUndoSnapshot(res.batchId, res.deletedIds);
          }
          pruneRemovedIds(res.deletedIds, true, false);
          showToast(
            `Moved "${file.fileName}" to Recycle Bin • Freed ${formatBytes(
              res.reclaimedBytes
            )}`,
            res.batchId !== null
          );
        } else if (res.failed.length > 0) {
          showToast(`Failed to delete: ${res.failed[0][1]}`);
        }
      } catch (err) {
        showToast(String(err));
      } finally {
        setDeletingFileId(null);
      }
    },
    [captureUndoSnapshot, pruneRemovedIds, showToast]
  );

  const handleConfirmTrash = async (allowDeleteAll: boolean) => {
    const fileIds: number[] = [];
    for (const g of groups) {
      for (const f of g.files) {
        if (f.selectedForDelete) fileIds.push(f.id);
      }
    }
    if (fileIds.length === 0) return;

    setIsDeleting(true);
    try {
      const res = await invoke<TrashResult>("trash_files", {
        fileIds,
        allowDeleteAll,
      });
      if (res.deletedIds.length > 0 && res.batchId !== null) {
        captureUndoSnapshot(res.batchId, res.deletedIds);
      }
      pruneRemovedIds(res.deletedIds, true, false);

      const failNote =
        res.failed.length > 0 ? ` (${res.failed.length} failed)` : "";
      showToast(
        `Moved ${res.deletedIds.length} files to Recycle Bin • Freed ${formatBytes(
          res.reclaimedBytes
        )}${failNote}`,
        res.deletedIds.length > 0 && res.batchId !== null
      );
    } catch (err) {
      showToast(String(err));
    } finally {
      setIsDeleting(false);
    }
  };

  const categoryCounts = useMemo(() => {
    const counts: Record<CategoryFilter, number> = {
      all: groups.length,
      image: 0,
      video: 0,
      audio: 0,
      document: 0,
      archive: 0,
      executable: 0,
      other: 0,
    };
    for (const g of groups) {
      counts[g.category] = (counts[g.category] ?? 0) + 1;
    }
    return counts;
  }, [groups]);

  const filteredGroups = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return groups.filter((g) => {
      if (category !== "all" && g.category !== category) return false;
      if (!q) return true;
      return g.files.some(
        (f) =>
          f.fileName.toLowerCase().includes(q) ||
          f.parentDir.toLowerCase().includes(q)
      );
    });
  }, [groups, category, searchQuery]);

  const inspectedFile = useMemo<DuplicateFileItem | null>(() => {
    if (inspectedFileId === null) return null;
    for (const g of groups) {
      const found = g.files.find((f) => f.id === inspectedFileId);
      if (found) return found;
    }
    return null;
  }, [groups, inspectedFileId]);

  const totalReclaimableBytes = useMemo(
    () => groups.reduce((acc, g) => acc + g.reclaimableBytes, 0),
    [groups]
  );

  const { selectedCount, selectedBytes, fullySelectedGroupsCount } = useMemo(() => {
    let count = 0;
    let bytes = 0;
    for (const g of groups) {
      for (const f of g.files) {
        if (f.selectedForDelete) {
          count += 1;
          bytes += f.sizeBytes;
        }
      }
    }
    return {
      selectedCount: count,
      selectedBytes: bytes,
      fullySelectedGroupsCount: countFullySelectedGroups(groups),
    };
  }, [groups]);

  return (
    <div className="relative h-screen w-screen flex flex-col bg-[#F8FAFD] overflow-hidden">
      <TopBar
        summary={summary}
        activeGroupsCount={groups.length}
        totalReclaimableBytes={totalReclaimableBytes}
        undoCount={undoStack.length}
        isScanning={isScanning}
        isRefreshing={isRefreshing}
        isUndoing={isUndoing}
        onBrowseFolders={handleBrowseFolders}
        onRefreshResults={handleRefreshResults}
        onUndoTrash={handleUndoLastTrash}
        onResetHome={handleResetHome}
      />

      {isScanning ? (
        <ScanProgress
          progress={progress}
          folders={scanFolders}
          policy={scanPolicy}
          onUpdateLivePolicy={handleUpdateLivePolicy}
          onStopEarly={handleStopEarly}
          onCancel={handleCancelScan}
        />
      ) : !summary ? (
        <DropCanvas
          isDragging={isDragging}
          lastError={lastError}
          policy={scanPolicy}
          onPolicyChange={setScanPolicy}
          onBrowseFolders={handleBrowseFolders}
        />
      ) : (
        <>
          <FilterBar
            category={category}
            categoryCounts={categoryCounts}
            searchQuery={searchQuery}
            activeRule={activeRule}
            onCategoryChange={setCategory}
            onSearchChange={setSearchQuery}
            onApplyRule={handleApplyRule}
          />

          <div className="flex-1 flex min-h-0 overflow-hidden">
            <ResultsList
              groups={filteredGroups}
              inspectedFileId={inspectedFileId}
              deletingFileId={deletingFileId}
              hasActiveFilters={category !== "all" || searchQuery.trim().length > 0}
              onToggleFile={handleToggleFile}
              onInspectFile={(file) => setInspectedFileId(file.id)}
              onOpenFile={handleOpenFile}
              onRevealFile={handleRevealFile}
              onQuickDeleteFile={handleQuickDeleteFile}
            />

            <InspectorPanel
              file={inspectedFile}
              onClose={() => setInspectedFileId(null)}
              onOpenFile={handleOpenFile}
              onRevealFile={handleRevealFile}
            />
          </div>

          <ActionBar
            selectedCount={selectedCount}
            selectedBytes={selectedBytes}
            fullySelectedGroupsCount={fullySelectedGroupsCount}
            isDeleting={isDeleting}
            onResetSelection={() => handleApplyRule("smart")}
            onConfirmTrash={handleConfirmTrash}
          />
        </>
      )}

      {isDragging && !isScanning && (
        <div className="fixed inset-0 z-50 bg-[#0B57D0]/12 backdrop-blur-[2px] flex items-center justify-center p-8 pointer-events-none">
          <div className="bg-white border-2 border-dashed border-[#0B57D0] rounded-3xl px-12 py-9 shadow-xl flex flex-col items-center">
            <div className="w-14 h-14 rounded-2xl bg-[#0B57D0] text-white flex items-center justify-center mb-3">
              <FolderOpen className="w-7 h-7" />
            </div>
            <div className="text-lg font-semibold text-[#1F1F1F]">
              Drop folder(s) to scan
            </div>
            <div className="text-xs text-[#5E5E5E] mt-1">
              Release to start duplicate analysis with Klear
            </div>
          </div>
        </div>
      )}

      {toast && (
        <div className="fixed bottom-20 left-1/2 -translate-x-1/2 z-50 pl-5 pr-3 py-2 rounded-full bg-[#1F1F1F] text-white text-xs font-medium shadow-lg flex items-center gap-3">
          <span>{toast.message}</span>
          {toast.canUndo && undoStack.length > 0 && (
            <button
              type="button"
              disabled={isUndoing}
              onClick={() => void handleUndoLastTrash()}
              className="px-2.5 py-1 rounded-full bg-[#A8C7FA]/20 hover:bg-[#A8C7FA]/30 text-[#A8C7FA] font-semibold inline-flex items-center gap-1 transition-colors"
            >
              <Undo2 className="w-3.5 h-3.5" />
              <span>Undo</span>
            </button>
          )}
        </div>
      )}
    </div>
  );
}