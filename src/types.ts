export type FileCategory =
  | "image"
  | "video"
  | "audio"
  | "document"
  | "archive"
  | "executable"
  | "other";

export type CategoryFilter = "all" | FileCategory;

export type SelectionRule =
  | "smart"
  | "deepest_path"
  | "oldest"
  | "newest"
  | "shortest_path";

export interface ScanPolicy {
  minSizeBytes: number;
  maxSizeBytes: number | null;
  excludedCategories: FileCategory[];
  excludedExtensions: string[];
  skipDevAndCache: boolean;
  fastVerifyLarge: boolean;
}

export const DEFAULT_SCAN_POLICY: ScanPolicy = {
  minSizeBytes: 0,
  maxSizeBytes: null,
  excludedCategories: [],
  excludedExtensions: [],
  skipDevAndCache: true,
  fastVerifyLarge: true,
};

export interface FileMetadata {
  details: Record<string, string>;
  richnessScore: number;
  contentTimestamp: number | null;
}

export interface DuplicateFileItem {
  id: number;
  fileName: string;
  parentDir: string;
  displayPath: string;
  extension: string;
  category: FileCategory;
  sizeBytes: number;
  createdTs: number | null;
  modifiedTs: number | null;
  metadata: FileMetadata;
  score: number;
  scoreBreakdown: string[];
  recommendedKeep: boolean;
  selectedForDelete: boolean;
  keepReason: string | null;
}

export interface DuplicateGroup {
  groupId: string;
  category: FileCategory;
  extension: string;
  sizeBytes: number;
  reclaimableBytes: number;
  files: DuplicateFileItem[];
}

export interface ScanSummary {
  totalFilesScanned: number;
  skippedCloudFiles: number;
  skippedHardlinks: number;
  skippedByPolicy: number;
  skippedErrors: number;
  stoppedEarly: boolean;
  duplicateGroupsCount: number;
  duplicateFilesCount: number;
  totalReclaimableBytes: number;
  elapsedMs: number;
  groups: DuplicateGroup[];
}

export interface ScanProgressEvent {
  stage: string;
  processed: number;
  total: number | null;
  bytesProcessed: number;
  bytesTotal: number | null;
  speedBytesPerSec: number;
  confirmedGroupsSoFar: number;
  skippedByPolicy: number;
  currentItem: string;
}

export interface TrashResult {
  deletedIds: number[];
  failed: [number, string][];
  reclaimedBytes: number;
  batchId: number | null;
  undoCount: number;
}

export interface UndoResult {
  batchId: number;
  restoredIds: number[];
  failed: [number, string][];
  remainingUndoCount: number;
}

export interface RefreshResult {
  removedIds: number[];
  resolvedGroupsCount: number;
  remainingGroupsCount: number;
  elapsedMs: number;
}