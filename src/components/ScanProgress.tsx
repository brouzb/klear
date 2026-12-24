import { useEffect, useState } from "react";
import {
  ChevronDown,
  ChevronUp,
  FastForward,
  Loader2,
  SlidersHorizontal,
  X,
} from "lucide-react";
import type { ScanPolicy, ScanProgressEvent } from "../types";
import { formatBytes, stageLabel } from "../utils/format";
import { BidiPath } from "./BidiPath";
import { ScanPolicyControls } from "./ScanPolicyControls";

interface ScanProgressProps {
  progress: ScanProgressEvent | null;
  folders: string[];
  policy: ScanPolicy;
  onUpdateLivePolicy: (next: ScanPolicy) => void;
  onStopEarly: () => void;
  onCancel: () => void;
}

export function ScanProgress({
  progress,
  folders,
  policy,
  onUpdateLivePolicy,
  onStopEarly,
  onCancel,
}: ScanProgressProps) {
  const [showControls, setShowControls] = useState(false);
  const [stoppingEarly, setStoppingEarly] = useState(false);

  // Auto-open live skip controls if scan takes longer than 2.5 seconds
  useEffect(() => {
    const timer = window.setTimeout(() => setShowControls(true), 2500);
    return () => window.clearTimeout(timer);
  }, []);

  const stage = progress?.stage ?? "scanning";
  const processed = progress?.processed ?? 0;
  const total = progress?.total ?? null;
  const bytesProcessed = progress?.bytesProcessed ?? 0;
  const bytesTotal = progress?.bytesTotal ?? null;
  const speed = progress?.speedBytesPerSec ?? 0;
  const confirmedSoFar = progress?.confirmedGroupsSoFar ?? 0;
  const skippedByPolicy = progress?.skippedByPolicy ?? 0;

  const pct =
    bytesTotal && bytesTotal > 0
      ? Math.min(100, Math.round((bytesProcessed / bytesTotal) * 100))
      : total && total > 0
      ? Math.min(100, Math.round((processed / total) * 100))
      : null;

  const handleStopEarlyClick = () => {
    setStoppingEarly(true);
    onStopEarly();
  };

  return (
    <main className="flex-1 flex items-center justify-center p-6 overflow-y-auto">
      <div className="w-full max-w-2xl bg-white border border-[#E1E3E1] rounded-3xl p-7 shadow-xs">
        {/* Header Row */}
        <div className="flex flex-wrap items-center justify-between gap-3 mb-5">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 rounded-full bg-[#D3E3FD] text-[#0B57D0] flex items-center justify-center shrink-0">
              <Loader2 className="w-5 h-5 animate-spin" />
            </div>
            <div>
              <h2 className="text-base font-semibold text-[#1F1F1F]">
                {stoppingEarly ? "Finalizing confirmed duplicates..." : stageLabel(stage)}
              </h2>
              <p className="text-xs text-[#5E5E5E] tabular-nums">
                {total !== null
                  ? `${processed.toLocaleString()} of ${total.toLocaleString()} items${
                      pct !== null ? ` (${pct}%)` : ""
                    }`
                  : `${processed.toLocaleString()} files discovered so far`}
                {bytesTotal && bytesTotal > 0
                  ? ` • ${formatBytes(bytesProcessed)} / ${formatBytes(bytesTotal)}`
                  : ""}
                {speed > 0 ? ` • ${formatBytes(speed)}/s` : ""}
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            {confirmedSoFar > 0 && !stoppingEarly && (
              <button
                type="button"
                onClick={handleStopEarlyClick}
                title="Stop hashing remaining files and open duplicates found so far"
                className="h-9 px-3.5 rounded-full bg-[#D3E3FD] hover:bg-[#B8D2FC] text-[#041E49] text-xs font-semibold transition-colors inline-flex items-center gap-1.5"
              >
                <FastForward className="w-3.5 h-3.5 text-[#0B57D0]" />
                <span>Stop &amp; Show Found ({confirmedSoFar.toLocaleString()})</span>
              </button>
            )}

            <button
              type="button"
              onClick={onCancel}
              className="h-9 px-3.5 rounded-full border border-[#E1E3E1] hover:bg-[#FCE8E6] hover:text-[#C5221F] hover:border-[#F6AEA9] text-xs font-medium text-[#444746] transition-colors inline-flex items-center gap-1.5"
            >
              <X className="w-3.5 h-3.5" />
              <span>Cancel</span>
            </button>
          </div>
        </div>

        {/* Material 3 linear progress bar */}
        <div className="h-2 w-full rounded-full bg-[#E8EDF5] overflow-hidden mb-4">
          {pct !== null ? (
            <div
              className="h-full bg-[#0B57D0] rounded-full transition-all duration-150"
              style={{ width: `${pct}%` }}
            />
          ) : (
            <div className="h-full w-1/3 bg-[#0B57D0] rounded-full animate-pulse" />
          )}
        </div>

        {/* Current file + live status badges */}
        <div className="flex flex-wrap items-center justify-between gap-2 bg-[#F8FAFD] border border-[#E1E3E1] rounded-xl px-3.5 py-2.5 text-xs text-[#444746] min-h-[42px]">
          <div className="min-w-0 flex-1">
            {progress?.currentItem ? (
              <BidiPath path={progress.currentItem} className="line-clamp-1" />
            ) : (
              <BidiPath path={folders[0] ?? "Preparing scan..."} className="line-clamp-1" />
            )}
          </div>

          <div className="flex items-center gap-2 shrink-0 text-[11px] tabular-nums">
            {confirmedSoFar > 0 && (
              <span className="px-2 py-0.5 rounded-full bg-[#E6F4EA] text-[#137333] font-medium">
                {confirmedSoFar.toLocaleString()} groups
              </span>
            )}
            {skippedByPolicy > 0 && (
              <span className="px-2 py-0.5 rounded-full bg-[#F0F4F9] text-[#5E5E5E] font-medium">
                {skippedByPolicy.toLocaleString()} skipped
              </span>
            )}
          </div>
        </div>

        {/* Live Scan Policy Controls */}
        <div className="mt-4 pt-4 border-t border-[#E1E3E1]">
          <button
            type="button"
            onClick={() => setShowControls((v) => !v)}
            className="w-full flex items-center justify-between text-xs font-semibold text-[#1F1F1F] hover:text-[#0B57D0] transition-colors"
          >
            <span className="inline-flex items-center gap-2">
              <SlidersHorizontal className="w-3.5 h-3.5 text-[#0B57D0]" />
              <span>Speed up scan: Skip sizes, formats or folders live</span>
            </span>
            {showControls ? (
              <ChevronUp className="w-4 h-4 text-[#5E5E5E]" />
            ) : (
              <ChevronDown className="w-4 h-4 text-[#5E5E5E]" />
            )}
          </button>

          {showControls && (
            <div className="mt-3.5 p-4 rounded-2xl bg-[#F8FAFD] border border-[#E1E3E1]">
              <ScanPolicyControls
                policy={policy}
                mode="live"
                onApply={onUpdateLivePolicy}
              />
            </div>
          )}
        </div>
      </div>
    </main>
  );
}