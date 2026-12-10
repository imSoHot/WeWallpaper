import { OLDEST_DATE, todayString } from "../constants";

interface DateBarProps {
  date: string;
  canOlder: boolean;
  canNewer: boolean;
  loading: boolean;
  busy: boolean;
  onOlder: () => void;
  onNewer: () => void;
  onToday: () => void;
  onDateChange: (date: string) => void;
  onRefresh: () => void;
}

export default function DateBar({
  date,
  canOlder,
  canNewer,
  loading,
  busy,
  onOlder,
  onNewer,
  onToday,
  onDateChange,
  onRefresh,
}: DateBarProps) {
  const disabled = loading || busy;

  return (
    <div className="flex min-w-0 flex-wrap items-center justify-end gap-2">
      <button type="button" className="btn" onClick={onOlder} disabled={disabled || !canOlder}>
        更早一张
      </button>
      <button type="button" className="btn" onClick={onNewer} disabled={disabled || !canNewer}>
        较新一张
      </button>
      <button type="button" className="btn" onClick={onToday} disabled={disabled}>
        回到今日
      </button>
      <input
        type="date"
        className="input h-8 w-[136px]"
        value={date}
        min={OLDEST_DATE}
        max={todayString()}
        disabled={disabled}
        onChange={(event) => onDateChange(event.currentTarget.value)}
      />
      <button type="button" className="btn-ghost" onClick={onRefresh} disabled={disabled}>
        刷新清单
      </button>
    </div>
  );
}
