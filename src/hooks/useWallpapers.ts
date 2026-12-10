import { useCallback, useEffect, useState } from "react";

import { getWallpapers } from "../api";
import type { WallpaperItem } from "../types";

export function useWallpapers() {
  const [items, setItems] = useState<WallpaperItem[]>([]);
  const [index, setIndex] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (force = false) => {
    setLoading(true);
    try {
      const list = await getWallpapers(force);
      setItems(list);
      setIndex((prev) => Math.min(prev, Math.max(list.length - 1, 0)));
      setError(null);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh(false);
  }, [refresh]);

  const selectIndex = useCallback(
    (next: number) => {
      setIndex(clampIndex(next, items.length));
    },
    [items.length],
  );

  const selectDate = useCallback(
    (date: string) => {
      const found = items.findIndex((item) => item.date === date);
      if (found < 0) return false;
      setIndex(found);
      return true;
    },
    [items],
  );

  return {
    items,
    index,
    loading,
    error,
    current: items[index] ?? null,
    selectIndex,
    selectDate,
    refresh,
  };
}

function clampIndex(value: number, size: number): number {
  if (size <= 0) return 0;
  return Math.min(Math.max(value, 0), size - 1);
}
