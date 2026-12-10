import type { WallpaperItem } from "../types";

interface WallpaperInfoProps {
  item: WallpaperItem | null;
  total: number;
  index: number;
}

export default function WallpaperInfo({ item, total, index }: WallpaperInfoProps) {
  if (!item) {
    return (
      <div className="text-[12px] text-neutral-600">清单加载后会在这里显示壁纸标题与版权说明。</div>
    );
  }

  return (
    <div className="min-w-0">
      <div className="flex flex-wrap items-center gap-2">
        <h2 className="truncate text-[14px] font-medium text-neutral-100">{item.title || "未命名壁纸"}</h2>
        <span className="rounded bg-sky-500/15 px-1.5 py-0.5 text-[10px] text-sky-300">必应壁纸</span>
        <span className="rounded bg-neutral-800 px-1.5 py-0.5 text-[10px] text-neutral-400">
          {index + 1} / {total}
        </span>
      </div>
      <p className="mt-1 text-[12px] leading-5 text-neutral-400">
        发布日期 {item.date}
        {item.copyright ? ` · ${item.copyright}` : ""}
      </p>
      <p className="mt-1 truncate text-[11px] text-neutral-600" title={item.url}>
        {item.url}
      </p>
    </div>
  );
}
