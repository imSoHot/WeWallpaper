import { useCallback, useEffect, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";

import * as api from "./api";
import ActionBar from "./components/ActionBar";
import DateBar from "./components/DateBar";
import LogoSettings from "./components/LogoSettings";
import PreviewCanvas from "./components/PreviewCanvas";
import SettingsPanel from "./components/SettingsPanel";
import WallpaperInfo from "./components/WallpaperInfo";
import { DEFAULT_LOGO } from "./constants";
import { useWallpapers } from "./hooks/useWallpapers";
import { isTauriRuntime } from "./runtime";
import type { AppSettings, LogoConfig } from "./types";

const FALLBACK_CATALOG = "https://bing.wdbyte.com/images.json";

export default function App() {
  const { items, index, current, loading, error, selectIndex, selectDate, refresh } = useWallpapers();

  const [logo, setLogo] = useState<LogoConfig>(DEFAULT_LOGO);
  const [logoDataUrl, setLogoDataUrl] = useState<string | null>(null);
  const [syncLockScreen, setSyncLockScreen] = useState(false);
  const [autoUpdate, setAutoUpdate] = useState(true);
  const [autoStart, setAutoStart] = useState(false);
  const [catalogUrl, setCatalogUrl] = useState(FALLBACK_CATALOG);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("准备就绪");
  const hydrated = useRef(false);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const settings = await api.loadSettings();
        if (cancelled) return;
        setLogo(settings.logo);
        setSyncLockScreen(settings.sync_lock_screen);
        setAutoUpdate(settings.auto_update);
        setCatalogUrl(settings.catalog_url || FALLBACK_CATALOG);
        let logoPath = settings.logo.logo_path;
        if (!logoPath) {
          // 用户从未选过 LOGO：回落到内置水印，界面立即有可拖拽的默认水印
          try {
            logoPath = await api.ensureDefaultLogo();
            if (!cancelled) setLogo((prev) => ({ ...prev, logo_path: logoPath }));
          } catch {
            logoPath = null;
          }
        }
        if (logoPath) {
          try {
            const dataUrl = await api.readLogoDataUrl(logoPath);
            if (!cancelled) setLogoDataUrl(dataUrl);
          } catch {
            if (!cancelled) setStatus("上次使用的 LOGO 文件已不可读，请重新选择。");
          }
        }
        const registered = await api.getAutoStart();
        if (!cancelled) setAutoStart(registered);
      } catch (err) {
        if (!cancelled) setStatus(`读取设置失败：${String(err)}`);
      } finally {
        hydrated.current = true;
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!hydrated.current) return;
    const settings: AppSettings = {
      logo,
      sync_lock_screen: syncLockScreen,
      auto_start: autoStart,
      auto_update: autoUpdate,
      catalog_url: catalogUrl || FALLBACK_CATALOG,
    };
    void api.saveSettings(settings).catch((err) => setStatus(`保存设置失败：${String(err)}`));
  }, [logo, syncLockScreen, autoStart, autoUpdate, catalogUrl]);

  const patchLogo = useCallback((patch: Partial<LogoConfig>) => {
    setLogo((prev) => ({ ...prev, ...patch }));
  }, []);

  const pickLogo = useCallback(async () => {
    try {
      if (!isTauriRuntime()) {
        const dataUrl = await api.readLogoDataUrl("demo");
        setLogoDataUrl(dataUrl);
        setStatus("浏览器预览模式：已载入内置示例 LOGO，真实文件选择需在 Tauri 中运行。");
        return;
      }
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{ name: "LOGO 图片", extensions: ["png", "jpg", "jpeg", "bmp", "webp"] }],
      });
      if (typeof selected !== "string") return;
      const dataUrl = await api.readLogoDataUrl(selected);
      setLogoDataUrl(dataUrl);
      patchLogo({ logo_path: selected, enabled: true });
      setStatus("已载入 LOGO，可在预览中拖动或缩放。");
    } catch (err) {
      setStatus(`载入 LOGO 失败：${String(err)}`);
    }
  }, [patchLogo]);

  const resetLogo = useCallback(() => {
    patchLogo({
      x_ratio: DEFAULT_LOGO.x_ratio,
      y_ratio: DEFAULT_LOGO.y_ratio,
      width_ratio: DEFAULT_LOGO.width_ratio,
    });
  }, [patchLogo]);

  const handleDateChange = useCallback(
    (date: string) => {
      if (!date) return;
      if (!selectDate(date)) setStatus(`${date} 没有可用壁纸，请换一天。`);
    },
    [selectDate],
  );

  const toggleAutoStart = useCallback(async (value: boolean) => {
    try {
      const applied = await api.setAutoStart(value);
      setAutoStart(applied);
      setStatus(applied ? "已设置开机自启。" : "已取消开机自启。");
    } catch (err) {
      setStatus(`设置开机自启失败：${String(err)}`);
    }
  }, []);

  const apply = useCallback(
    async (saveOnly: boolean) => {
      if (!current) return;
      setBusy(true);
      try {
        let outputPath: string | null = null;
        if (saveOnly) {
          if (isTauriRuntime()) {
            const target = await save({
              defaultPath: `WeWallpaper-${current.date}.jpg`,
              filters: [{ name: "JPEG 图片", extensions: ["jpg", "jpeg"] }],
            });
            if (!target) {
              setStatus("已取消保存。");
              return;
            }
            outputPath = target;
          } else {
            outputPath = "浏览器预览模式.jpg";
          }
        }
        setStatus(saveOnly ? "正在合成并写入文件…" : "正在下载、合成并应用壁纸…");
        const result = await api.saveAndApplyWallpaper({
          wallpaper: current,
          logo,
          set_desktop: !saveOnly,
          set_lock_screen: !saveOnly && syncLockScreen,
          output_path: outputPath,
        });
        const parts = [`${result.width}×${result.height}`, result.output_path];
        if (result.applied_desktop) parts.push("桌面已更新");
        if (result.applied_lock_screen) parts.push("锁屏已更新");
        setStatus(parts.join(" · "));
      } catch (err) {
        setStatus(`操作失败：${String(err)}`);
      } finally {
        setBusy(false);
      }
    },
    [current, logo, syncLockScreen],
  );

  return (
    <div className="flex h-full flex-col bg-neutral-950 text-neutral-200">
      <header className="flex flex-wrap items-center gap-3 border-b border-neutral-800 px-5 py-3">
        <div className="mr-auto flex items-baseline gap-3">
          <h1 className="whitespace-nowrap text-[15px] font-medium text-neutral-100">每日壁纸 Welleast</h1>
          <span className="whitespace-nowrap text-[11px] text-neutral-500">Tauri 2 · React · Rust</span>
        </div>
        <DateBar
          date={current?.date ?? ""}
          canOlder={index < items.length - 1}
          canNewer={index > 0}
          loading={loading}
          busy={busy}
          onOlder={() => selectIndex(index + 1)}
          onNewer={() => selectIndex(index - 1)}
          onToday={() => selectIndex(0)}
          onDateChange={handleDateChange}
          onRefresh={() => void refresh(true)}
        />
      </header>

      <main className="flex min-h-0 flex-1">
        <section className="flex min-w-0 flex-1 flex-col gap-3 p-5">
          <div className="min-h-0 flex-1">
            <PreviewCanvas
              item={current}
              logo={logo}
              logoDataUrl={logoDataUrl}
              disabled={busy}
              onLogoChange={patchLogo}
            />
          </div>
          <div className="flex items-start justify-between gap-4">
            <WallpaperInfo item={current} total={items.length} index={index} />
            {error ? (
              <span className="shrink-0 rounded bg-amber-500/10 px-2 py-1 text-[11px] text-amber-400">
                清单：{error}
              </span>
            ) : null}
          </div>
        </section>

        <aside className="w-[330px] shrink-0 space-y-3 overflow-y-auto border-l border-neutral-800 p-4">
          <LogoSettings
            logo={logo}
            logoDataUrl={logoDataUrl}
            busy={busy}
            onPatch={patchLogo}
            onPick={() => void pickLogo()}
            onReset={resetLogo}
          />
          <SettingsPanel
            syncLockScreen={syncLockScreen}
            autoUpdate={autoUpdate}
            autoStart={autoStart}
            catalogUrl={catalogUrl}
            onSyncLockScreen={setSyncLockScreen}
            onAutoUpdate={setAutoUpdate}
            onAutoStart={(value) => void toggleAutoStart(value)}
          />
        </aside>
      </main>

      <ActionBar
        busy={busy || loading}
        canApply={Boolean(current)}
        status={status}
        onSaveOnly={() => void apply(true)}
        onApply={() => void apply(false)}
      />
    </div>
  );
}
