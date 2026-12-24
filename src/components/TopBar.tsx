import { FolderPlus, RefreshCw, RotateCcw, Undo2 } from "lucide-react";
import type { ScanSummary } from "../types";
import { formatBytes, formatDurationMs } from "../utils/format";

interface TopBarProps {
  summary: ScanSummary | null;
  activeGroupsCount: number;
  totalReclaimableBytes: number;
  undoCount: number;
  isScanning: boolean;
  isRefreshing: boolean;
  isUndoing: boolean;
  onBrowseFolders: () => void;
  onRefreshResults: () => void;
  onUndoTrash: () => void;
  onResetHome: () => void;
}

function KlearLogo() {
  return (
    <svg viewBox="0 0 64 64" className="w-9 h-9 shrink-0 drop-shadow-xs" aria-hidden="true">
      <defs>
        <linearGradient id="klearBg" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stopColor="#1A73E8" />
          <stop offset="100%" stopColor="#0B57D0" />
        </linearGradient>
      </defs>
      <rect x="3" y="3" width="58" height="58" rx="15" fill="url(#klearBg)" />
      <rect x="23" y="18" width="26" height="31" rx="5" fill="#D3E3FD" fillOpacity="0.62" />
      <rect x="14" y="13" width="28" height="33" rx="5" fill="#FFFFFF" />
      <rect x="19" y="20" width="18" height="3" rx="1.5" fill="#D3E3FD" />
      <rect x="19" y="26" width="13" height="3" rx="1.5" fill="#E8EDF5" />
      <circle cx="44" cy="44" r="11.5" fill="#0B57D0" />
      <circle cx="44" cy="44" r="9.8" fill="#188038" />
      <path
        d="M39.5 44.3 L42.7 47.5 L48.8 41"
        fill="none"
        stroke="#FFFFFF"
        strokeWidth="3"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function TopBar({
  summary,
  activeGroupsCount,
  totalReclaimableBytes,
  undoCount,
  isScanning,
  isRefreshing,
  isUndoing,
  onBrowseFolders,
  onRefreshResults,
  onUndoTrash,
  onResetHome,
}: TopBarProps) {
  return (
    <header className="h-16 px-5 bg-[#F8FAFD] border-b border-[#E1E3E1] flex items-center justify-between shrink-0">
      <button
        type="button"
        onClick={onResetHome}
        disabled={isScanning}
        className="flex items-center gap-2.5 group focus:outline-none disabled:opacity-60"
        title="Back to start"
      >
        <KlearLogo />
        <div className="text-left">
          <div className="text-[17px] font-semibold tracking-tight text-[#1F1F1F] leading-tight">
            Klear
          </div>
          <div className="text-[11px] text-[#5E5E5E] leading-tight">
            Smart Duplicate Finder
          </div>
        </div>
      </button>

      {summary && !isScanning && (
        <div className="hidden lg:flex items-center gap-2 bg-white border border-[#E1E3E1] rounded-full px-4 py-1.5 text-xs text-[#444746]">
          {summary.stoppedEarly && (
            <>
              <span
                title="Scan was stopped early; showing confirmed duplicates found so far"
                className="px-2 py-0.5 rounded-full bg-[#FEF7E0] text-[#B06000] text-[11px] font-semibold"
              >
                Partial
              </span>
              <span className="text-[#C7CDD4]">•</span>
            </>
          )}
          <span>
            <strong className="text-[#1F1F1F] font-semibold">
              {summary.totalFilesScanned.toLocaleString()}
            </strong>{" "}
            files
          </span>
          <span className="text-[#C7CDD4]">•</span>
          <span>
            <strong className="text-[#0B57D0] font-semibold">
              {activeGroupsCount.toLocaleString()}
            </strong>{" "}
            groups
          </span>
          <span className="text-[#C7CDD4]">•</span>
          <span>
            <strong className="text-[#137333] font-semibold tabular-nums">
              {formatBytes(totalReclaimableBytes)}
            </strong>{" "}
            reclaimable
          </span>
          <span className="text-[#C7CDD4]">•</span>
          <span className="text-[#747775]">{formatDurationMs(summary.elapsedMs)}</span>
        </div>
      )}

      <div className="flex items-center gap-2">
        {summary && !isScanning && undoCount > 0 && (
          <button
            type="button"
            onClick={onUndoTrash}
            disabled={isUndoing}
            title="Restore last deleted file(s) from Windows Recycle Bin (Ctrl+Z)"
            className="h-9 px-3.5 rounded-full bg-[#EDF3FC] border border-[#0B57D0]/30 hover:bg-[#D3E3FD] disabled:opacity-50 text-sm font-medium text-[#0B57D0] transition-colors inline-flex items-center gap-1.5"
          >
            <Undo2 className={`w-4 h-4 ${isUndoing ? "animate-pulse" : ""}`} />
            <span>
              {isUndoing
                ? "Restoring..."
                : undoCount > 1
                ? `Undo (${undoCount})`
                : "Undo"}
            </span>
          </button>
        )}

        {summary && !isScanning && activeGroupsCount > 0 && (
          <button
            type="button"
            onClick={onRefreshResults}
            disabled={isRefreshing || isUndoing}
            title="Re-check listed files & re-sort by reclaimable size (F5)"
            className="h-9 px-3.5 rounded-full bg-white border border-[#E1E3E1] hover:bg-[#EDF3FC] hover:border-[#0B57D0]/40 hover:text-[#0B57D0] disabled:opacity-50 text-sm font-medium text-[#1F1F1F] transition-colors inline-flex items-center gap-1.5"
          >
            <RefreshCw className={`w-4 h-4 ${isRefreshing ? "animate-spin text-[#0B57D0]" : ""}`} />
            <span>{isRefreshing ? "Refreshing..." : "Refresh"}</span>
          </button>
        )}

        {summary && !isScanning && (
          <button
            type="button"
            onClick={onResetHome}
            className="h-9 px-3.5 rounded-full text-sm font-medium text-[#444746] hover:bg-[#E8EDF5] transition-colors inline-flex items-center gap-1.5"
          >
            <RotateCcw className="w-4 h-4" />
            <span>Start Over</span>
          </button>
        )}

        <button
          type="button"
          onClick={onBrowseFolders}
          disabled={isScanning}
          className="h-9 px-4 rounded-full bg-[#0B57D0] hover:bg-[#0842A0] disabled:opacity-50 text-white text-sm font-medium transition-colors inline-flex items-center gap-2 shadow-xs"
        >
          <FolderPlus className="w-4 h-4" />
          <span>{summary ? "Scan Folder" : "Browse Folder"}</span>
        </button>
      </div>
    </header>
  );
}