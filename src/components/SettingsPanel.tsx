import { Section, Toggle } from "./Ui";

interface SettingsPanelProps {
  syncLockScreen: boolean;
  autoUpdate: boolean;
  autoStart: boolean;
  catalogUrl: string;
  onSyncLockScreen: (value: boolean) => void;
  onAutoUpdate: (value: boolean) => void;
  onAutoStart: (value: boolean) => void;
}

export default function SettingsPanel({
  syncLockScreen,
  autoUpdate,
  autoStart,
  catalogUrl,
  onSyncLockScreen,
  onAutoUpdate,
  onAutoStart,
}: SettingsPanelProps) {
  return (
    <Section title="系统行为">
      <Toggle
        checked={syncLockScreen}
        label="同时设置锁屏背景"
        description="桌面与锁屏共用同一张合成图"
        onChange={onSyncLockScreen}
      />
      <Toggle
        checked={autoUpdate}
        label="登录后自动更新"
        description="占位：定时调度尚未接入，仅持久化开关状态"
        onChange={onAutoUpdate}
      />
      <Toggle
        checked={autoStart}
        label="开机自启"
        description="写入 HKCU Run 项，值为当前可执行文件路径"
        onChange={onAutoStart}
      />
      <div className="rounded border border-neutral-800 bg-neutral-950 px-2 py-1.5">
        <div className="text-[11px] text-neutral-500">上游清单地址</div>
        <div className="mt-0.5 break-all text-[11px] text-neutral-400">
          {catalogUrl || "https://bing.wdbyte.com/images.json"}
        </div>
      </div>
    </Section>
  );
}
