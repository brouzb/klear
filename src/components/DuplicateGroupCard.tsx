import {
  AlertTriangle,
  Check,
  ExternalLink,
  Loader2,
  Sparkles,
  Trash2,
} from "lucide-react";
import type { DuplicateFileItem, DuplicateGroup } from "../types";
import { formatBytes, formatTimestamp } from "../utils/format";
import { BidiPath, BidiText } from "./BidiPath";
import { GroupThumbnail } from "./GroupThumbnail";

interface DuplicateGroupCardProps {
  group: DuplicateGroup;
  inspectedFileId: number | null;
  deletingFileId: number | null;
  onToggleFile: (groupId: string, fileId: number) => void;
  onInspectFile: (file: DuplicateFileItem) => void;
  onOpenFile: (fileId: number) => void;
  onRevealFile: (fileId: number) => void;
  onQuickDeleteFile: (groupId: string, file: DuplicateFileItem) => void;
}

export function DuplicateGroupCard({
  group,
  inspectedFileId,
  deletingFileId,
  onToggleFile,
  onInspectFile,
  onOpenFile,
  onRevealFile,
  onQuickDeleteFile,
}: DuplicateGroupCardProps) {
  const allSelected = group.files.every((f) => f.selectedForDelete);
  const selectedCount = group.files.filter((f) => f.selectedForDelete).length;
  const repFile = group.files[0];

  return (
    <section className="bg-white border border-[#E1E3E1] rounded-2xl overflow-hidden shadow-[0_1px_2px_rgba(0,0,0,0.03)]">
      {/* Group Header with Shared Smart Thumbnail */}
      <div className="px-4 py-2.5 bg-[#F8FAFD] border-b border-[#E1E3E1] flex items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0">
          {repFile && (
            <button
              type="button"
              onClick={() => onInspectFile(repFile)}
              onDoubleClick={() => onOpenFile(repFile.id)}
              className="focus:outline-none hover:opacity-90 transition-opacity"
              title="Click to inspect · Double-click to open"
            >
              <GroupThumbnail
                filePath={repFile.displayPath}
                category={group.category}
                extension={group.extension}
              />
            </button>
          )}
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="text-[11px] font-semibold uppercase tracking-wide text-[#444746] bg-white border border-[#E1E3E1] px-2 py-0.5 rounded-md">
                .{group.extension || "file"}
              </span>
              <span className="text-xs font-semibold text-[#1F1F1F] tabular-nums">
                {formatBytes(group.sizeBytes)}
              </span>
              <span className="text-xs text-[#747775]">
                • {group.files.length} identical copies
              </span>
            </div>
            {repFile && (
              <BidiText
                text={repFile.fileName}
                className="text-xs text-[#5E5E5E] truncate block mt-0.5 max-w-md"
              />
            )}
          </div>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {allSelected ? (
            <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#FEF7E0] text-[#B06000] text-[11px] font-medium">
              <AlertTriangle className="w-3 h-3" />
              All copies selected
            </span>
          ) : (
            <span className="text-[11px] text-[#5E5E5E]">
              {selectedCount} marked •{" "}
              <strong className="text-[#137333] tabular-nums">
                {formatBytes(group.sizeBytes * selectedCount)}
              </strong>
            </span>
          )}
        </div>
      </div>

      {/* Group File Rows */}
      <div className="divide-y divide-[#F0F4F9]">
        {group.files.map((file) => {
          const isInspected = inspectedFileId === file.id;
          const isDelete = file.selectedForDelete;
          const isDeletingThis = deletingFileId === file.id;

          return (
            <div
              key={file.id}
              onClick={() => onInspectFile(file)}
              onDoubleClick={() => onOpenFile(file.id)}
              title="Double-click to open file"
              className={`px-4 py-3 flex items-start gap-3 cursor-pointer transition-colors ${
                isInspected
                  ? "bg-[#EDF3FC]/75"
                  : isDelete
                  ? "bg-white hover:bg-[#F8FAFD]"
                  : "bg-[#F6FBF7]/60 hover:bg-[#EDF7F0]/70"
              }`}
            >
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onToggleFile(group.groupId, file.id);
                }}
                onDoubleClick={(e) => e.stopPropagation()}
                aria-label={isDelete ? "Uncheck to keep file" : "Check to delete file"}
                className={`mt-0.5 w-5 h-5 rounded-md border flex items-center justify-center shrink-0 transition-colors ${
                  isDelete
                    ? "bg-[#C5221F] border-[#C5221F] text-white"
                    : "bg-white border-[#747775] hover:border-[#0B57D0]"
                }`}
              >
                {isDelete && <Check className="w-3.5 h-3.5 stroke-[3]" />}
              </button>

              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 flex-wrap">
                  <BidiText
                    text={file.fileName}
                    className={`text-sm font-medium truncate max-w-full ${
                      isDelete ? "text-[#444746]" : "text-[#1F1F1F]"
                    }`}
                  />

                  {!isDelete ? (
                    <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-[#E6F4EA] text-[#137333] text-[11px] font-medium shrink-0">
                      <Sparkles className="w-3 h-3" />
                      <span>Keep</span>
                      {file.keepReason && (
                        <span className="text-[#137333]/80 font-normal">
                          · {file.keepReason}
                        </span>
                      )}
                    </span>
                  ) : (
                    <span className="inline-flex items-center px-2 py-0.5 rounded-full bg-[#FCE8E6] text-[#C5221F] text-[11px] font-medium shrink-0">
                      Recycle Bin
                    </span>
                  )}
                </div>

                <div className="mt-1 text-xs text-[#5E5E5E]">
                  <BidiPath path={file.parentDir} />
                </div>

                <div className="mt-1 flex items-center gap-3 text-[11px] text-[#747775] flex-wrap">
                  <span>Modified: {formatTimestamp(file.modifiedTs)}</span>
                  {Object.entries(file.metadata.details)
                    .slice(0, 2)
                    .map(([k, v]) => (
                      <span key={k} className="inline-flex items-center gap-1">
                        <span className="text-[#9AA0A6]">•</span>
                        <span>{k}:</span>
                        <BidiText text={v} className="text-[#444746]" />
                      </span>
                    ))}
                </div>
              </div>

              {/* Per-Row File Size + Quick Delete + Open in Explorer */}
              <div className="flex items-center gap-1.5 shrink-0 self-center">
                <span
                  title={`${file.sizeBytes.toLocaleString()} bytes`}
                  className="px-2.5 py-1 rounded-lg bg-[#F0F4F9] text-[#1F1F1F] text-xs font-semibold tabular-nums mr-0.5"
                >
                  {formatBytes(file.sizeBytes)}
                </span>

                <button
                  type="button"
                  disabled={deletingFileId !== null}
                  onClick={(e) => {
                    e.stopPropagation();
                    onQuickDeleteFile(group.groupId, file);
                  }}
                  onDoubleClick={(e) => e.stopPropagation()}
                  title="Move this file to Recycle Bin now"
                  className="p-1.5 rounded-lg text-[#5E5E5E] hover:text-[#C5221F] hover:bg-[#FCE8E6] disabled:opacity-40 transition-colors"
                >
                  {isDeletingThis ? (
                    <Loader2 className="w-4 h-4 animate-spin text-[#C5221F]" />
                  ) : (
                    <Trash2 className="w-4 h-4" />
                  )}
                </button>

                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onRevealFile(file.id);
                  }}
                  onDoubleClick={(e) => e.stopPropagation()}
                  title="Show in File Explorer"
                  className="p-1.5 rounded-lg text-[#5E5E5E] hover:text-[#0B57D0] hover:bg-[#D3E3FD]/50 transition-colors"
                >
                  <ExternalLink className="w-4 h-4" />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}