import { useEffect, useMemo, useRef } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { CheckCircle2 } from "lucide-react";
import type { DuplicateFileItem, DuplicateGroup } from "../types";
import { DuplicateGroupCard } from "./DuplicateGroupCard";

interface ResultsListProps {
  groups: DuplicateGroup[];
  inspectedFileId: number | null;
  deletingFileId: number | null;
  hasActiveFilters: boolean;
  onToggleFile: (groupId: string, fileId: number) => void;
  onInspectFile: (file: DuplicateFileItem) => void;
  onOpenFile: (fileId: number) => void;
  onRevealFile: (fileId: number) => void;
  onQuickDeleteFile: (groupId: string, file: DuplicateFileItem) => void;
}

export function ResultsList({
  groups,
  inspectedFileId,
  deletingFileId,
  hasActiveFilters,
  onToggleFile,
  onInspectFile,
  onOpenFile,
  onRevealFile,
  onQuickDeleteFile,
}: ResultsListProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);

  const layoutKey = useMemo(
    () => groups.reduce((sum, g) => sum + g.files.length, 0),
    [groups]
  );

  const virtualizer = useVirtualizer({
    count: groups.length,
    getScrollElement: () => scrollRef.current,
    getItemKey: (index) => groups[index].groupId,
    estimateSize: (index) => {
      const filesCount = groups[index]?.files.length ?? 2;
      return 64 + filesCount * 82 + 12;
    },
    overscan: 6,
  });

  useEffect(() => {
    virtualizer.measure();
  }, [groups, layoutKey, virtualizer]);

  if (groups.length === 0) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-10 text-center">
        <div className="w-14 h-14 rounded-2xl bg-[#E6F4EA] text-[#137333] flex items-center justify-center mb-4">
          <CheckCircle2 className="w-7 h-7" />
        </div>
        <h3 className="text-base font-semibold text-[#1F1F1F] mb-1">
          {hasActiveFilters ? "No matching duplicate groups" : "No duplicates found"}
        </h3>
        <p className="text-xs text-[#5E5E5E] max-w-sm">
          {hasActiveFilters
            ? "Try clearing your search text or selecting another file category."
            : "Your selected folder is completely clean!"}
        </p>
      </div>
    );
  }

  return (
    <div ref={scrollRef} className="flex-1 overflow-y-auto px-5 py-4">
      <div
        style={{
          height: `${virtualizer.getTotalSize()}px`,
          width: "100%",
          position: "relative",
        }}
      >
        {virtualizer.getVirtualItems().map((vRow) => {
          const group = groups[vRow.index];
          return (
            <div
              key={group.groupId}
              data-index={vRow.index}
              ref={virtualizer.measureElement}
              style={{
                position: "absolute",
                top: 0,
                left: 0,
                width: "100%",
                transform: `translateY(${vRow.start}px)`,
                paddingBottom: "12px",
              }}
            >
              <DuplicateGroupCard
                group={group}
                inspectedFileId={inspectedFileId}
                deletingFileId={deletingFileId}
                onToggleFile={onToggleFile}
                onInspectFile={onInspectFile}
                onOpenFile={onOpenFile}
                onRevealFile={onRevealFile}
                onQuickDeleteFile={onQuickDeleteFile}
              />
            </div>
          );
        })}
      </div>
    </div>
  );
}