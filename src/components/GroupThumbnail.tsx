import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Archive, Cpu, File, FileText, Film, Image, Music, Play } from "lucide-react";
import type { FileCategory } from "../types";

interface GroupThumbnailProps {
  filePath: string;
  category: FileCategory;
  extension: string;
}

const IMAGE_WEB_EXTS = new Set(["jpg", "jpeg", "png", "webp", "gif", "bmp", "ico", "svg"]);
const VIDEO_WEB_EXTS = new Set(["mp4", "webm", "mov", "m4v"]);

function FallbackIcon({ category, extension }: { category: FileCategory; extension: string }) {
  if (extension === "pdf") {
    return (
      <div className="w-full h-full bg-[#FCE8E6] text-[#C5221F] flex flex-col items-center justify-center">
        <FileText className="w-4 h-4" />
        <span className="text-[9px] font-bold leading-none mt-0.5">PDF</span>
      </div>
    );
  }
  const cls = "w-5 h-5 text-[#0B57D0]";
  const icon = (() => {
    switch (category) {
      case "image": return <Image className={cls} />;
      case "video": return <Film className={cls} />;
      case "audio": return <Music className={cls} />;
      case "document": return <FileText className={cls} />;
      case "archive": return <Archive className={cls} />;
      case "executable": return <Cpu className={cls} />;
      default: return <File className={cls} />;
    }
  })();
  return (
    <div className="w-full h-full bg-[#D3E3FD]/70 flex items-center justify-center">
      {icon}
    </div>
  );
}

export function GroupThumbnail({ filePath, category, extension }: GroupThumbnailProps) {
  const [failed, setFailed] = useState(false);
  const [videoReady, setVideoReady] = useState(false);

  const canImage = category === "image" && IMAGE_WEB_EXTS.has(extension);
  const canVideo = category === "video" && VIDEO_WEB_EXTS.has(extension);

  // Debounce video metadata load so fast scrolling stays 60fps
  useEffect(() => {
    setFailed(false);
    setVideoReady(false);
    if (!canVideo) return;
    const timer = window.setTimeout(() => setVideoReady(true), 180);
    return () => window.clearTimeout(timer);
  }, [filePath, canVideo]);

  const assetUrl = convertFileSrc(filePath);

  return (
    <div className="relative w-11 h-11 rounded-xl overflow-hidden border border-[#E1E3E1] bg-[#F0F4F9] shrink-0">
      {canImage && !failed ? (
        <img
          src={assetUrl}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setFailed(true)}
          className="w-full h-full object-cover"
        />
      ) : canVideo && videoReady && !failed ? (
        <>
          <video
            src={`${assetUrl}#t=0.5`}
            muted
            playsInline
            preload="metadata"
            onError={() => setFailed(true)}
            className="w-full h-full object-cover bg-black"
          />
          <div className="absolute inset-0 bg-black/20 flex items-center justify-center pointer-events-none">
            <Play className="w-4 h-4 text-white fill-white drop-shadow" />
          </div>
        </>
      ) : (
        <FallbackIcon category={category} extension={extension} />
      )}
    </div>
  );
}