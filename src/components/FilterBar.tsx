import { Search, SlidersHorizontal, X } from "lucide-react";
import type { CategoryFilter, SelectionRule } from "../types";

interface FilterBarProps {
  category: CategoryFilter;
  categoryCounts: Record<CategoryFilter, number>;
  searchQuery: string;
  activeRule: SelectionRule;
  onCategoryChange: (cat: CategoryFilter) => void;
  onSearchChange: (q: string) => void;
  onApplyRule: (rule: SelectionRule) => void;
}

const CATEGORIES: { id: CategoryFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "image", label: "Images" },
  { id: "video", label: "Videos" },
  { id: "audio", label: "Audio" },
  { id: "document", label: "Docs" },
  { id: "archive", label: "Archives" },
  { id: "other", label: "Other" },
];

export function FilterBar({
  category,
  categoryCounts,
  searchQuery,
  activeRule,
  onCategoryChange,
  onSearchChange,
  onApplyRule,
}: FilterBarProps) {
  return (
    <div className="px-5 py-3 bg-[#F8FAFD] border-b border-[#E1E3E1] flex flex-wrap items-center justify-between gap-3 shrink-0">
      <div className="flex items-center gap-1.5 flex-wrap">
        {CATEGORIES.map((c) => {
          const count = categoryCounts[c.id] ?? 0;
          if (c.id !== "all" && count === 0) return null;
          const active = category === c.id;
          return (
            <button
              key={c.id}
              type="button"
              onClick={() => onCategoryChange(c.id)}
              className={`h-8 px-3.5 rounded-full text-xs font-medium transition-colors inline-flex items-center gap-1.5 ${
                active
                  ? "bg-[#D3E3FD] text-[#041E49]"
                  : "bg-white border border-[#E1E3E1] text-[#444746] hover:bg-[#F0F4F9]"
              }`}
            >
              <span>{c.label}</span>
              <span
                className={`text-[11px] ${
                  active ? "text-[#0B57D0] font-semibold" : "text-[#747775]"
                }`}
              >
                {count}
              </span>
            </button>
          );
        })}
      </div>

      <div className="flex items-center gap-2.5">
        <div className="relative">
          <Search className="w-4 h-4 text-[#747775] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            type="text"
            dir="auto"
            value={searchQuery}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Filter by filename or folder..."
            className="h-9 w-60 pl-9 pr-8 rounded-full bg-white border border-[#E1E3E1] text-xs text-[#1F1F1F] placeholder:text-[#747775] focus:outline-none focus:border-[#0B57D0] transition-colors"
          />
          {searchQuery && (
            <button
              type="button"
              onClick={() => onSearchChange("")}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 text-[#747775] hover:text-[#1F1F1F]"
              title="Clear filter"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          )}
        </div>

        <div className="inline-flex items-center gap-1.5 bg-white border border-[#E1E3E1] rounded-full h-9 px-3">
          <SlidersHorizontal className="w-3.5 h-3.5 text-[#5E5E5E]" />
          <span className="text-[11px] text-[#5E5E5E]">Auto-Keep:</span>
          <select
            value={activeRule}
            onChange={(e) => onApplyRule(e.target.value as SelectionRule)}
            className="text-xs font-medium text-[#1F1F1F] bg-transparent focus:outline-none cursor-pointer"
          >
            <option value="smart">Smart Ranking</option>
            <option value="deepest_path">Deepest Subfolder</option>
            <option value="oldest">Oldest Copy</option>
            <option value="newest">Newest Copy</option>
            <option value="shortest_path">Shortest Path</option>
          </select>
        </div>
      </div>
    </div>
  );
}