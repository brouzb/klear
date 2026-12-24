import type { DuplicateFileItem, DuplicateGroup, SelectionRule } from "../types";

function getEffectiveTs(file: DuplicateFileItem): number {
  return (
    file.metadata.contentTimestamp ??
    file.createdTs ??
    file.modifiedTs ??
    Number.MAX_SAFE_INTEGER
  );
}

function getPathDepth(path: string): number {
  return path.split("\\").filter(Boolean).length;
}

function pickWinner(
  files: DuplicateFileItem[],
  rule: SelectionRule
): { winnerId: number; reason: string } {
  if (rule === "deepest_path") {
    const best = [...files].sort(
      (a, b) =>
        getPathDepth(b.parentDir) - getPathDepth(a.parentDir) ||
        b.score - a.score
    )[0];
    return { winnerId: best.id, reason: "Deepest subfolder kept" };
  }
  if (rule === "oldest") {
    const best = [...files].sort(
      (a, b) => getEffectiveTs(a) - getEffectiveTs(b)
    )[0];
    return { winnerId: best.id, reason: "Oldest file kept" };
  }
  if (rule === "newest") {
    const best = [...files].sort(
      (a, b) => (b.modifiedTs ?? 0) - (a.modifiedTs ?? 0)
    )[0];
    return { winnerId: best.id, reason: "Newest modified kept" };
  }
  if (rule === "shortest_path") {
    const best = [...files].sort(
      (a, b) => a.displayPath.length - b.displayPath.length
    )[0];
    return { winnerId: best.id, reason: "Shortest path kept" };
  }
  const best = [...files].sort((a, b) => b.score - a.score)[0];
  return {
    winnerId: best.id,
    reason: best.keepReason ?? "Best remaining copy",
  };
}

export function applyRuleToGroup(
  group: DuplicateGroup,
  rule: SelectionRule
): DuplicateGroup {
  if (group.files.length <= 1) return group;
  const { winnerId, reason } = pickWinner(group.files, rule);

  const updatedFiles = group.files.map((f) => {
    const isWinner = f.id === winnerId;
    return {
      ...f,
      recommendedKeep: isWinner,
      selectedForDelete: !isWinner,
      keepReason: isWinner ? reason : null,
    };
  });

  updatedFiles.sort(
    (a, b) => Number(b.recommendedKeep) - Number(a.recommendedKeep)
  );

  return { ...group, files: updatedFiles };
}

export function applySelectionRule(
  groups: DuplicateGroup[],
  rule: SelectionRule
): DuplicateGroup[] {
  return groups.map((group) => applyRuleToGroup(group, rule));
}

/**
 * If a file was deleted externally or via quick delete and no kept copy remains
 * in the group, promote the best surviving copy so user data stays protected.
 */
export function ensureGroupHasKeeper(
  group: DuplicateGroup,
  rule: SelectionRule
): DuplicateGroup {
  if (group.files.length <= 1) return group;
  const hasKeptCopy = group.files.some((f) => !f.selectedForDelete);
  if (hasKeptCopy) return group;
  return applyRuleToGroup(group, rule);
}

export function countFullySelectedGroups(groups: DuplicateGroup[]): number {
  return groups.filter(
    (g) => g.files.length > 0 && g.files.every((f) => f.selectedForDelete)
  ).length;
}