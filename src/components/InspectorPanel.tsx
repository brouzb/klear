import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { ArrowUpRight, ExternalLink, File, Info, Sparkles, X } from "lucide-react";
import type { DuplicateFileItem } from "../types";
import { formatBytes, formatTimestamp } from "../utils/format";
import { BidiPath, BidiText } from "./BidiPath";

interface InspectorPanelProps {
  file: DuplicateFileItem | null;
  onClose: () => void;
  onOpenFile: (fileId: number) => void;
  onRevealFile: (fileId: number) => void;
}

export function InspectorPanel({
  file,
  onClose,
  onOpenFile,
  onRevealFile,
}: InspectorPanelProps) {
  const [imgError, setImgError] = useState(false);

  useEffect(() => {
    setImgError(false);
  }, [file?.id]);

  if (!file) {
    return (
      <aside className="hidden lg:flex w-80 xl:w-96 border-l border-[#E1E3E1] bg-white flex-col items-center justify-center p-6 text-center shrink-0">
        <div className="w-11 h-11 rounded-2xl bg-[#F0F4F9] text-[#5E5E5E] flex items-center justify-center mb-3">
          <Info className="w-5 h-5" />
        </div>
        <p className="text-sm font-medium text-[#1F1F1F]">File Inspector</p>
        <p className="text-xs text-[#5E5E5E] mt-1 max-w-[220px]">
          Click any file row to preview it, or double-click any row to open the file directly.
        </p>
      </aside>
    );
  }

  const assetUrl = convertFileSrc(file.displayPath);
  const metadataEntries = Object.entries(file.metadata.details);
  const isPdf = file.extension === "pdf";

  return (
    <aside className="w-80 xl:w-96 border-l border-[#E1E3E1] bg-white flex flex-col shrink-0 overflow-hidden">
      <div className="px-4 py-3 border-b border-[#E1E3E1] flex items-center justify-between gap-2">
        <span className="text-xs font-semibold uppercase tracking-wider text-[#5E5E5E]">
          Inspector
        </span>
        <button
          type="button"
          onClick={onClose}
          className="p-1 rounded-lg text-[#5E5E5E] hover:bg-[#F0F4F9]"
          title="Close inspector"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        <div
          onDoubleClick={() => onOpenFile(file.id)}
          title="Double-click to open file"
          className="rounded-2xl bg-[#F8FAFD] border border-[#E1E3E1] overflow-hidden flex items-center justify-center min-h-[150px] max-h-[240px] cursor-pointer"
        >
          {file.category === "image" && !imgError ? (
            <img
              src={assetUrl}
              alt={file.fileName}
              onError={() => setImgError(true)}
              className="max-h-[236px] w-full object-contain"
            />
          ) : file.category === "audio" ? (
            <div className="p-4 w-full">
              <audio key={file.id} controls src={assetUrl} className="w-full" />
            </div>
          ) : file.category === "video" ? (
            <video
              key={file.id}
              controls
              preload="metadata"
              src={assetUrl}
              className="max-h-[236px] w-full bg-black"
            />
          ) : isPdf ? (
            <iframe
              key={file.id}
              src={`${assetUrl}#toolbar=0&navpanes=0&scrollbar=0&view=FitH`}
              title={file.fileName}
              className="w-full h-[236px] bg-white border-0"
            />
          ) : (
            <div className="flex flex-col items-center py-7 text-[#747775]">
              <File className="w-9 h-9 mb-2 stroke-[1.5]" />
              <span className="text-xs uppercase font-medium">
                .{file.extension || "file"} preview unavailable
              </span>
            </div>
          )}
        </div>

        <div>
          <BidiText
            text={file.fileName}
            className="text-sm font-semibold text-[#1F1F1F] break-all block selectable-text"
          />
          <div className="mt-2 flex items-center gap-2 flex-wrap">
            {file.selectedForDelete ? (
              <span className="px-2.5 py-0.5 rounded-full bg-[#FCE8E6] text-[#C5221F] text-xs font-medium">
                Marked for Recycle Bin
              </span>
            ) : (
              <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#E6F4EA] text-[#137333] text-xs font-medium">
                <Sparkles className="w-3.5 h-3.5" />
                <span>Keeping this copy</span>
              </span>
            )}
            <span className="px-2 py-0.5 rounded-full bg-[#F0F4F9] text-[#444746] text-xs font-medium">
              Score: {file.score > 0 ? `+${file.score}` : file.score}
            </span>
          </div>
          {file.keepReason && (
            <p className="text-xs text-[#137333] mt-1.5">
              Summary: {file.keepReason}
            </p>
          )}
        </div>

        {file.scoreBreakdown.length > 0 && (
          <div>
            <h4 className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-2">
              Ranking Signals
            </h4>
            <ul className="space-y-1.5">
              {file.scoreBreakdown.map((sig, i) => {
                const isNegative = sig.startsWith("-");
                return (
                  <li
                    key={`${i}-${sig}`}
                    className={`px-2.5 py-1.5 rounded-lg text-xs font-medium ${
                      isNegative
                        ? "bg-[#FCE8E6]/70 text-[#B3261E]"
                        : "bg-[#E6F4EA]/70 text-[#137333]"
                    }`}
                  >
                    <BidiText text={sig} />
                  </li>
                );
              })}
            </ul>
          </div>
        )}

        <div className="p-3 rounded-xl bg-[#F8FAFD] border border-[#E1E3E1]">
          <div className="text-[11px] font-medium text-[#5E5E5E] mb-1">
            Location
          </div>
          <BidiPath
            path={file.displayPath}
            className="text-xs text-[#1F1F1F] selectable-text"
          />
          <div className="mt-2.5 flex items-center gap-4 flex-wrap">
            <button
              type="button"
              onClick={() => onOpenFile(file.id)}
              className="inline-flex items-center gap-1 text-xs font-medium text-[#0B57D0] hover:underline"
            >
              <ArrowUpRight className="w-3.5 h-3.5" />
              <span>Open File</span>
            </button>
            <button
              type="button"
              onClick={() => onRevealFile(file.id)}
              className="inline-flex items-center gap-1 text-xs font-medium text-[#444746] hover:text-[#0B57D0] hover:underline"
            >
              <ExternalLink className="w-3.5 h-3.5" />
              <span>Show in Explorer</span>
            </button>
          </div>
        </div>

        <div>
          <h4 className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-2">
            File System
          </h4>
          <dl className="divide-y divide-[#F0F4F9] border border-[#E1E3E1] rounded-xl text-xs">
            <div className="px-3 py-2 flex justify-between gap-2">
              <dt className="text-[#5E5E5E]">Exact Size</dt>
              <dd className="text-[#1F1F1F] font-medium text-right tabular-nums">
                {formatBytes(file.sizeBytes)} ({file.sizeBytes.toLocaleString()} B)
              </dd>
            </div>
            <div className="px-3 py-2 flex justify-between gap-2">
              <dt className="text-[#5E5E5E]">Created</dt>
              <dd className="text-[#1F1F1F]">{formatTimestamp(file.createdTs)}</dd>
            </div>
            <div className="px-3 py-2 flex justify-between gap-2">
              <dt className="text-[#5E5E5E]">Modified</dt>
              <dd className="text-[#1F1F1F]">{formatTimestamp(file.modifiedTs)}</dd>
            </div>
          </dl>
        </div>

        {metadataEntries.length > 0 && (
          <div>
            <h4 className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-2">
              Format Properties
            </h4>
            <dl className="divide-y divide-[#F0F4F9] border border-[#E1E3E1] rounded-xl text-xs">
              {metadataEntries.map(([key, value]) => (
                <div key={key} className="px-3 py-2 flex justify-between gap-3">
                  <dt className="text-[#5E5E5E] shrink-0">{key}</dt>
                  <dd className="text-[#1F1F1F] font-medium text-right break-all">
                    <BidiText text={value} />
                  </dd>
                </div>
              ))}
            </dl>
          </div>
        )}
      </div>
    </aside>
  );
}