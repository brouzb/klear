import { useState } from "react";
import { AlertTriangle, RotateCcw, Trash2 } from "lucide-react";
import { formatBytes } from "../utils/format";

interface ActionBarProps {
  selectedCount: number;
  selectedBytes: number;
  fullySelectedGroupsCount: number;
  isDeleting: boolean;
  onResetSelection: () => void;
  onConfirmTrash: (allowDeleteAll: boolean) => Promise<void>;
}

export function ActionBar({
  selectedCount,
  selectedBytes,
  fullySelectedGroupsCount,
  isDeleting,
  onResetSelection,
  onConfirmTrash,
}: ActionBarProps) {
  const [showConfirm, setShowConfirm] = useState(false);
  const [ackDeleteAll, setAckDeleteAll] = useState(false);

  const openModal = () => {
    setAckDeleteAll(false);
    setShowConfirm(true);
  };

  const handleConfirm = async () => {
    await onConfirmTrash(fullySelectedGroupsCount > 0 && ackDeleteAll);
    setShowConfirm(false);
  };

  const canSubmit =
    !isDeleting && (fullySelectedGroupsCount === 0 || ackDeleteAll);

  return (
    <>
      <footer className="h-16 px-5 bg-white border-t border-[#E1E3E1] flex items-center justify-between gap-4 shrink-0">
        <div className="flex items-center gap-3 text-sm">
          <div>
            <span className="font-semibold text-[#1F1F1F]">
              {selectedCount.toLocaleString()}
            </span>{" "}
            <span className="text-[#5E5E5E]">files selected for Recycle Bin</span>
          </div>
          <span className="text-[#C7CDD4]">•</span>
          <div className="font-semibold text-[#137333]">
            {formatBytes(selectedBytes)} will be freed
          </div>
          {fullySelectedGroupsCount > 0 && (
            <span className="hidden sm:inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#FEF7E0] text-[#B06000] text-xs font-medium">
              <AlertTriangle className="w-3.5 h-3.5" />
              {fullySelectedGroupsCount} group(s) have all copies checked
            </span>
          )}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onResetSelection}
            disabled={isDeleting}
            className="h-10 px-4 rounded-full text-sm font-medium text-[#444746] hover:bg-[#F0F4F9] transition-colors inline-flex items-center gap-1.5"
          >
            <RotateCcw className="w-4 h-4" />
            <span>Reset Smart Keep</span>
          </button>

          <button
            type="button"
            disabled={selectedCount === 0 || isDeleting}
            onClick={openModal}
            className="h-10 px-5 rounded-full bg-[#C5221F] hover:bg-[#A50E0E] disabled:bg-[#E1E3E1] disabled:text-[#747775] text-white text-sm font-medium transition-colors inline-flex items-center gap-2 shadow-xs"
          >
            <Trash2 className="w-4 h-4" />
            <span>
              {isDeleting
                ? "Moving to Recycle Bin..."
                : `Move ${selectedCount.toLocaleString()} to Recycle Bin`}
            </span>
          </button>
        </div>
      </footer>

      {showConfirm && (
        <div className="fixed inset-0 z-50 bg-black/35 backdrop-blur-[1px] flex items-center justify-center p-4">
          <div className="w-full max-w-md bg-white rounded-3xl p-6 shadow-xl border border-[#E1E3E1]">
            <h3 className="text-lg font-semibold text-[#1F1F1F]">
              Move {selectedCount.toLocaleString()} files to Recycle Bin?
            </h3>
            <p className="text-sm text-[#5E5E5E] mt-2 leading-relaxed">
              This will free{" "}
              <strong className="text-[#1F1F1F]">
                {formatBytes(selectedBytes)}
              </strong>
              . Files are not permanently erased and can be restored from the
              Windows Recycle Bin.
            </p>

            {fullySelectedGroupsCount > 0 && (
              <div className="mt-4 p-3.5 rounded-2xl bg-[#FEF7E0] border border-[#F9AB00]/40">
                <div className="flex items-start gap-2 text-xs text-[#8D4D00]">
                  <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
                  <span>
                    Warning: You selected <strong>all copies</strong> in{" "}
                    {fullySelectedGroupsCount} duplicate group(s), leaving no
                    original copy behind.
                  </span>
                </div>
                <label className="mt-3 flex items-center gap-2 text-xs font-medium text-[#1F1F1F] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={ackDeleteAll}
                    onChange={(e) => setAckDeleteAll(e.target.checked)}
                    className="rounded accent-[#C5221F]"
                  />
                  <span>I understand and want to move all copies to Trash</span>
                </label>
              </div>
            )}

            <div className="mt-6 flex items-center justify-end gap-2">
              <button
                type="button"
                disabled={isDeleting}
                onClick={() => setShowConfirm(false)}
                className="h-9 px-4 rounded-full text-sm font-medium text-[#444746] hover:bg-[#F0F4F9]"
              >
                Cancel
              </button>
              <button
                type="button"
                disabled={!canSubmit}
                onClick={handleConfirm}
                className="h-9 px-5 rounded-full bg-[#C5221F] hover:bg-[#A50E0E] disabled:bg-[#E1E3E1] disabled:text-[#747775] text-white text-sm font-medium"
              >
                {isDeleting ? "Moving..." : "Move to Recycle Bin"}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}