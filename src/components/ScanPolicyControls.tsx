import { useEffect, useState } from "react";
import { Check, SlidersHorizontal } from "lucide-react";
import type { FileCategory, ScanPolicy } from "../types";

interface ScanPolicyControlsProps {
  policy: ScanPolicy;
  mode: "pre-scan" | "live";
  onApply: (next: ScanPolicy) => void;
}

const MIN_SIZE_OPTIONS: { label: string; bytes: number }[] = [
  { label: "All sizes", bytes: 0 },
  { label: ">= 100 KB", bytes: 100 * 1024 },
  { label: ">= 1 MB", bytes: 1024 * 1024 },
  { label: ">= 10 MB", bytes: 10 * 1024 * 1024 },
  { label: ">= 100 MB", bytes: 100 * 1024 * 1024 },
];

const MAX_SIZE_OPTIONS: { label: string; bytes: number | null }[] = [
  { label: "No limit", bytes: null },
  { label: "<= 500 MB", bytes: 500 * 1024 * 1024 },
  { label: "<= 2 GB", bytes: 2 * 1024 * 1024 * 1024 },
];

const CATEGORY_OPTIONS: { id: FileCategory; label: string }[] = [
  { id: "image", label: "Images" },
  { id: "video", label: "Videos" },
  { id: "audio", label: "Audio" },
  { id: "document", label: "Docs" },
  { id: "archive", label: "Archives" },
  { id: "executable", label: "Apps" },
  { id: "other", label: "Other" },
];

function parseExtInput(raw: string): string[] {
  return raw
    .split(/[,;\s]+/)
    .map((s) => s.trim().replace(/^\./, "").toLowerCase())
    .filter(Boolean);
}

function policiesEqual(a: ScanPolicy, b: ScanPolicy): boolean {
  return (
    a.minSizeBytes === b.minSizeBytes &&
    a.maxSizeBytes === b.maxSizeBytes &&
    a.skipDevAndCache === b.skipDevAndCache &&
    a.fastVerifyLarge === b.fastVerifyLarge &&
    a.excludedCategories.join(",") === b.excludedCategories.join(",") &&
    a.excludedExtensions.join(",") === b.excludedExtensions.join(",")
  );
}

export function ScanPolicyControls({
  policy,
  mode,
  onApply,
}: ScanPolicyControlsProps) {
  const [draft, setDraft] = useState<ScanPolicy>(policy);
  const [extText, setExtText] = useState(policy.excludedExtensions.join(", "));
  const [justApplied, setJustApplied] = useState(false);

  useEffect(() => {
    setDraft(policy);
    setExtText(policy.excludedExtensions.join(", "));
  }, [policy]);

  const commit = (next: ScanPolicy) => {
    setDraft(next);
    if (mode === "pre-scan") {
      onApply(next);
    }
  };

  const toggleCategory = (cat: FileCategory) => {
    const isExcluded = draft.excludedCategories.includes(cat);
    const nextCats = isExcluded
      ? draft.excludedCategories.filter((c) => c !== cat)
      : [...draft.excludedCategories, cat];
    commit({ ...draft, excludedCategories: nextCats });
  };

  const handleExtChange = (val: string) => {
    setExtText(val);
    commit({ ...draft, excludedExtensions: parseExtInput(val) });
  };

  const handleLiveApply = () => {
    const finalPolicy: ScanPolicy = {
      ...draft,
      excludedExtensions: parseExtInput(extText),
    };
    onApply(finalPolicy);
    setJustApplied(true);
    window.setTimeout(() => setJustApplied(false), 2200);
  };

  const hasPendingChanges =
    mode === "live" &&
    !policiesEqual(policy, {
      ...draft,
      excludedExtensions: parseExtInput(extText),
    });

  return (
    <div className="space-y-3.5 text-left">
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
        <div>
          <div className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-1.5">
            Minimum File Size
          </div>
          <div className="flex flex-wrap gap-1.5">
            {MIN_SIZE_OPTIONS.map((opt) => {
              const active = draft.minSizeBytes === opt.bytes;
              return (
                <button
                  key={opt.label}
                  type="button"
                  onClick={() => commit({ ...draft, minSizeBytes: opt.bytes })}
                  className={`h-7 px-2.5 rounded-full text-xs font-medium transition-colors ${
                    active
                      ? "bg-[#0B57D0] text-white"
                      : "bg-[#F0F4F9] text-[#444746] hover:bg-[#E1E7F0]"
                  }`}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>

        <div>
          <div className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-1.5">
            Skip Huge Files
          </div>
          <div className="flex flex-wrap gap-1.5">
            {MAX_SIZE_OPTIONS.map((opt) => {
              const active = draft.maxSizeBytes === opt.bytes;
              return (
                <button
                  key={opt.label}
                  type="button"
                  onClick={() => commit({ ...draft, maxSizeBytes: opt.bytes })}
                  className={`h-7 px-2.5 rounded-full text-xs font-medium transition-colors ${
                    active
                      ? "bg-[#0B57D0] text-white"
                      : "bg-[#F0F4F9] text-[#444746] hover:bg-[#E1E7F0]"
                  }`}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>
      </div>

      <div>
        <div className="text-[11px] font-semibold uppercase tracking-wider text-[#5E5E5E] mb-1.5">
          Include File Categories
        </div>
        <div className="flex flex-wrap gap-1.5">
          {CATEGORY_OPTIONS.map((cat) => {
            const included = !draft.excludedCategories.includes(cat.id);
            return (
              <button
                key={cat.id}
                type="button"
                onClick={() => toggleCategory(cat.id)}
                className={`h-7 px-3 rounded-full text-xs font-medium transition-colors inline-flex items-center gap-1 ${
                  included
                    ? "bg-[#D3E3FD] text-[#041E49]"
                    : "bg-white border border-[#E1E3E1] text-[#747775] line-through hover:bg-[#F8FAFD]"
                }`}
              >
                {included && <Check className="w-3 h-3 text-[#0B57D0]" />}
                <span>{cat.label}</span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
        <div className="flex flex-wrap items-center gap-3 flex-1 min-w-[240px]">
          <input
            type="text"
            value={extText}
            onChange={(e) => handleExtChange(e.target.value)}
            placeholder="Exclude extensions (e.g. eot, woff, dll, tmp)"
            className="h-8 flex-1 min-w-[200px] px-3 rounded-full bg-white border border-[#E1E3E1] text-xs text-[#1F1F1F] placeholder:text-[#747775] focus:outline-none focus:border-[#0B57D0]"
          />

          <label
            title="Uses 16 evenly-spaced 64 KB BLAKE3 samples (1 MB total) for files over 100 MB (databases/VM disks still full-hashed)"
            className="inline-flex items-center gap-1.5 text-xs text-[#444746] cursor-pointer select-none"
          >
            <input
              type="checkbox"
              checked={draft.fastVerifyLarge}
              onChange={(e) =>
                commit({ ...draft, fastVerifyLarge: e.target.checked })
              }
              className="rounded accent-[#0B57D0]"
            />
            <span>Fast verify &gt;100 MB</span>
          </label>

          <label className="inline-flex items-center gap-1.5 text-xs text-[#444746] cursor-pointer select-none">
            <input
              type="checkbox"
              checked={draft.skipDevAndCache}
              onChange={(e) =>
                commit({ ...draft, skipDevAndCache: e.target.checked })
              }
              className="rounded accent-[#0B57D0]"
            />
            <span>Skip dev &amp; cache</span>
          </label>
        </div>

        {mode === "live" && (
          <button
            type="button"
            onClick={handleLiveApply}
            disabled={!hasPendingChanges && !justApplied}
            className={`h-8 px-4 rounded-full text-xs font-medium transition-colors inline-flex items-center gap-1.5 shrink-0 ${
              justApplied
                ? "bg-[#E6F4EA] text-[#137333]"
                : hasPendingChanges
                ? "bg-[#0B57D0] hover:bg-[#0842A0] text-white shadow-xs"
                : "bg-[#E8EDF5] text-[#747775]"
            }`}
          >
            {justApplied ? (
              <>
                <Check className="w-3.5 h-3.5" />
                <span>Applied Live</span>
              </>
            ) : (
              <>
                <SlidersHorizontal className="w-3.5 h-3.5" />
                <span>Apply Filter</span>
              </>
            )}
          </button>
        )}
      </div>

      {mode === "live" && (
        <p className="text-[11px] text-[#747775]">
          Applying stricter filters immediately skips remaining matching files (including huge files mid-read).
        </p>
      )}
    </div>
  );
}