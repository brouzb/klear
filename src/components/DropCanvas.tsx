import { useState } from "react";
import {
  ChevronDown,
  ChevronUp,
  FolderOpen,
  Layers,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
} from "lucide-react";
import type { ScanPolicy } from "../types";
import { formatBytes } from "../utils/format";
import { ScanPolicyControls } from "./ScanPolicyControls";

interface DropCanvasProps {
  isDragging: boolean;
  lastError: string | null;
  policy: ScanPolicy;
  onPolicyChange: (next: ScanPolicy) => void;
  onBrowseFolders: () => void;
}

function summarizePolicy(p: ScanPolicy): string {
  const parts: string[] = [];
  if (p.minSizeBytes > 0) parts.push(`>= ${formatBytes(p.minSizeBytes)}`);
  if (p.maxSizeBytes !== null) parts.push(`<= ${formatBytes(p.maxSizeBytes)}`);
  if (p.excludedCategories.length > 0) {
    parts.push(`${7 - p.excludedCategories.length}/7 types`);
  }
  if (p.excludedExtensions.length > 0) {
    parts.push(`-${p.excludedExtensions.length} ext`);
  }
  if (p.fastVerifyLarge) parts.push("Fast >100 MB");
  if (p.skipDevAndCache) parts.push("Skip Dev & Cache");
  return parts.length > 0 ? parts.join(" · ") : "All files";
}

export function DropCanvas({
  isDragging,
  lastError,
  policy,
  onPolicyChange,
  onBrowseFolders,
}: DropCanvasProps) {
  const [showFilters, setShowFilters] = useState(false);

  return (
    <main className="flex-1 flex flex-col items-center justify-center p-6 overflow-y-auto">
      <div
        className={`w-full max-w-2xl rounded-3xl border-2 border-dashed transition-all duration-200 p-10 text-center bg-white ${
          isDragging
            ? "border-[#0B57D0] bg-[#EDF3FC] scale-[1.01] shadow-lg"
            : "border-[#C7CDD4] hover:border-[#0B57D0]/60 shadow-xs"
        }`}
      >
        <div
          className={`w-16 h-16 mx-auto rounded-2xl flex items-center justify-center mb-5 transition-colors ${
            isDragging
              ? "bg-[#0B57D0] text-white"
              : "bg-[#D3E3FD] text-[#0B57D0]"
          }`}
        >
          <FolderOpen className="w-8 h-8" />
        </div>

        <h1 className="text-2xl font-semibold text-[#1F1F1F] tracking-tight mb-2">
          {isDragging ? "Drop folders to start scanning" : "Drop a folder to find duplicates"}
        </h1>
        <p className="text-sm text-[#5E5E5E] max-w-md mx-auto mb-6 leading-relaxed">
          Klear scans heaviest duplicate groups first with BLAKE3 verification,
          inspects format properties, and recommends which copy to keep.
        </p>

        <button
          type="button"
          onClick={onBrowseFolders}
          className="h-11 px-6 rounded-full bg-[#0B57D0] hover:bg-[#0842A0] text-white text-sm font-medium transition-colors inline-flex items-center gap-2 shadow-xs"
        >
          <FolderOpen className="w-4 h-4" />
          <span>Choose Folder(s)</span>
        </button>

        {lastError && (
          <div className="mt-5 px-4 py-2.5 rounded-xl bg-[#FCE8E6] text-[#C5221F] text-xs font-medium inline-block">
            {lastError}
          </div>
        )}
      </div>

      {/* Collapsible Pre-Scan Filters */}
      <div className="w-full max-w-2xl mt-4 bg-white border border-[#E1E3E1] rounded-2xl overflow-hidden">
        <button
          type="button"
          onClick={() => setShowFilters((v) => !v)}
          className="w-full px-4 py-3 flex items-center justify-between text-xs hover:bg-[#F8FAFD] transition-colors"
        >
          <span className="inline-flex items-center gap-2 font-semibold text-[#1F1F1F]">
            <SlidersHorizontal className="w-3.5 h-3.5 text-[#0B57D0]" />
            <span>Scan Filters</span>
          </span>
          <span className="inline-flex items-center gap-2 text-[#5E5E5E]">
            <span>{summarizePolicy(policy)}</span>
            {showFilters ? (
              <ChevronUp className="w-4 h-4" />
            ) : (
              <ChevronDown className="w-4 h-4" />
            )}
          </span>
        </button>

        {showFilters && (
          <div className="px-4 pb-4 pt-2 border-t border-[#E1E3E1] bg-[#F8FAFD]">
            <ScanPolicyControls
              policy={policy}
              mode="pre-scan"
              onApply={onPolicyChange}
            />
          </div>
        )}
      </div>

      <div className="w-full max-w-2xl grid grid-cols-1 sm:grid-cols-3 gap-3 mt-4">
        <div className="bg-white border border-[#E1E3E1] rounded-2xl p-4">
          <div className="flex items-center gap-2 text-xs font-semibold text-[#1F1F1F] mb-1">
            <Layers className="w-4 h-4 text-[#0B57D0]" />
            <span>Heavy-First BLAKE3</span>
          </div>
          <p className="text-xs text-[#5E5E5E] leading-relaxed">
            Verifies largest space-saving duplicates first with live skip controls.
          </p>
        </div>

        <div className="bg-white border border-[#E1E3E1] rounded-2xl p-4">
          <div className="flex items-center gap-2 text-xs font-semibold text-[#1F1F1F] mb-1">
            <Sparkles className="w-4 h-4 text-[#0B57D0]" />
            <span>Smart Auto-Keep</span>
          </div>
          <p className="text-xs text-[#5E5E5E] leading-relaxed">
            Prefers human filenames and deeper organized subfolders over dumps.
          </p>
        </div>

        <div className="bg-white border border-[#E1E3E1] rounded-2xl p-4">
          <div className="flex items-center gap-2 text-xs font-semibold text-[#1F1F1F] mb-1">
            <ShieldCheck className="w-4 h-4 text-[#137333]" />
            <span>Safe &amp; Undoable</span>
          </div>
          <p className="text-xs text-[#5E5E5E] leading-relaxed">
            Moves files to Windows Recycle Bin with multi-step Ctrl+Z restore.
          </p>
        </div>
      </div>
    </main>
  );
}