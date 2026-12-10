interface ActionBarProps {
  busy: boolean;
  canApply: boolean;
  status: string;
  onSaveOnly: () => void;
  onApply: () => void;
}

export default function ActionBar({ busy, canApply, status, onSaveOnly, onApply }: ActionBarProps) {
  return (
    <footer className="flex items-center gap-4 border-t border-neutral-800 px-5 py-3">
      <p className="min-w-0 flex-1 truncate text-[12px] text-neutral-400" title={status}>
        {status}
      </p>
      <button type="button" className="btn" onClick={onSaveOnly} disabled={busy || !canApply}>
        保存当前壁纸
      </button>
      <button type="button" className="btn-primary" onClick={onApply} disabled={busy || !canApply}>
        {busy ? "处理中…" : "保存并生效"}
      </button>
    </footer>
  );
}
