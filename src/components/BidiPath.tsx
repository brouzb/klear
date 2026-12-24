interface BidiTextProps {
  text: string;
  className?: string;
}

export function BidiText({ text, className = "" }: BidiTextProps) {
  return (
    <bdi dir="auto" className={className}>
      {text}
    </bdi>
  );
}

interface BidiPathProps {
  path: string;
  className?: string;
}

/**
 * Renders Windows paths containing mixed Persian (RTL) and English (LTR)
 * folders without scrambling backslashes or parentheses.
 */
export function BidiPath({ path, className = "" }: BidiPathProps) {
  const segments = path.split("\\").filter((seg) => seg.length > 0);
  const isUnc = path.startsWith("\\\\");

  return (
    <span dir="ltr" className={`inline-flex flex-wrap items-center break-all ${className}`}>
      {isUnc && <span className="text-[#747775]">\\</span>}
      {segments.map((seg, idx) => (
        <span key={`${idx}-${seg}`} className="inline-flex items-center">
          <bdi dir="auto">{seg}</bdi>
          {idx < segments.length - 1 && (
            <span className="mx-0.5 text-[#9AA0A6] select-none">\</span>
          )}
        </span>
      ))}
    </span>
  );
}