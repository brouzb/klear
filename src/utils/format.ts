export function formatBytes(bytes: number): string {
  if (bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const idx = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1
  );
  const val = bytes / Math.pow(1024, idx);
  return `${val >= 100 || idx === 0 ? val.toFixed(0) : val.toFixed(2)} ${units[idx]}`;
}

export function formatTimestamp(ts: number | null): string {
  if (!ts) return "Unknown";
  const d = new Date(ts * 1000);
  return d.toLocaleString("en-US", {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
}

export function formatDurationMs(ms: number): string {
  if (ms < 1000) return `${ms} ms`;
  const secs = ms / 1000;
  if (secs < 60) return `${secs.toFixed(1)}s`;
  const mins = Math.floor(secs / 60);
  const rem = Math.round(secs % 60);
  return `${mins}m ${rem}s`;
}

export function stageLabel(stage: string): string {
  switch (stage) {
    case "scanning":
      return "Scanning folders & file sizes";
    case "hashing_partial":
      return "Fast-checking matching sizes";
    case "hashing_full":
      return "Verifying exact file contents (BLAKE3)";
    case "analyzing":
      return "Reading properties & ranking originals";
    default:
      return "Processing";
  }
}