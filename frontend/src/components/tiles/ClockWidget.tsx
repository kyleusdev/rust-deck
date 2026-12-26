import { useEffect, useState } from 'react';
import type { TileConfig } from '../../types/deck';

interface ClockWidgetProps {
  tile: TileConfig;
}

export function ClockWidget({ tile }: ClockWidgetProps) {
  const [now, setNow] = useState(() => new Date());
  const use24h = tile.clock24h !== false;
  const showSeconds = Boolean(tile.showSeconds);

  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), showSeconds ? 1000 : 10_000);
    return () => window.clearInterval(id);
  }, [showSeconds]);

  const timeText = now.toLocaleTimeString([], {
    hour: '2-digit',
    minute: '2-digit',
    second: showSeconds ? '2-digit' : undefined,
    hour12: !use24h,
  });

  const dateText = now.toLocaleDateString([], {
    weekday: 'short',
    month: 'short',
    day: 'numeric',
  });

  return (
    <div className="deck-tile flex h-full w-full flex-col items-center justify-center gap-1 overflow-hidden rounded-[10px] p-3 text-center">
      <span
        className={`font-mono font-medium tracking-tight text-[#F4F4F5] tabular-nums ${
          tile.colSpan >= 2 ? 'text-[28px] sm:text-[34px]' : 'text-[21px] sm:text-[24px]'
        }`}
      >
        {timeText}
      </span>
      <span className="text-[11px] font-medium text-[#71717A]">{dateText}</span>
    </div>
  );
}
