import { useCallback, useEffect, useRef, useState } from 'react';
import { getTileIcon } from '../../lib/icons';
import { pollHttpEndpoint } from '../../lib/api';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface HttpWidgetProps {
  tile: TileConfig;
}

export function HttpWidget({ tile }: HttpWidgetProps) {
  const sendAction = useDeckStore((s) => s.sendAction);
  const feedback = useDeckStore((s) => s.tileFeedback[tile.id]);

  const [polledValue, setPolledValue] = useState<string | null>(null);
  const [pollOk, setPollOk] = useState<boolean | null>(null);
  const [pressed, setPressed] = useState(false);
  const downPos = useRef<{ x: number; y: number } | null>(null);

  const poll = tile.httpPoll;
  const IconComponent = getTileIcon(tile.icon || 'webhook');

  const runPoll = useCallback(async () => {
    if (!poll?.url) return;
    try {
      const res = await pollHttpEndpoint({
        url: poll.url,
        method: poll.method ?? 'GET',
        headers: poll.headers ?? {},
        body: poll.body ?? null,
        jsonPath: poll.jsonPath ?? null,
      });
      setPollOk(res.ok);
      if (res.ok && res.value !== undefined && res.value !== null) {
        setPolledValue(res.value);
      } else if (!res.ok) {
        setPolledValue(res.error ?? 'Error');
      }
    } catch {
      setPollOk(false);
      setPolledValue('Offline');
    }
  }, [poll?.url, poll?.method, poll?.body, poll?.jsonPath, poll?.headers]);

  useEffect(() => {
    if (!poll?.url) return;
    void runPoll();
    const intervalMs = Math.max(5, poll.intervalSeconds || 30) * 1000;
    const id = window.setInterval(() => {
      void runPoll();
    }, intervalMs);
    return () => window.clearInterval(id);
  }, [poll?.url, poll?.intervalSeconds, runPoll]);

  const handleTap = () => {
    if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
      try {
        navigator.vibrate(8);
      } catch {
        // ignore
      }
    }
    if (tile.action && tile.action.kind === 'WEBHOOK') {
      sendAction({
        kind: 'WEBHOOK',
        url: tile.action.url,
        method: tile.action.method ?? 'POST',
        headers: tile.action.headers ?? {},
        body: tile.action.body ?? null,
        tileId: tile.id,
      });
    }
    if (poll?.url) void runPoll();
  };

  const recentFeedback = feedback && Date.now() - feedback.ts < 2500 ? feedback : null;
  const displayMetric =
    polledValue !== null
      ? `${poll?.prefix ?? ''}${polledValue}${poll?.unit ?? ''}`
      : recentFeedback?.message ?? tile.sublabel ?? 'Tap to trigger';

  const statusDot =
    recentFeedback !== null
      ? recentFeedback.ok
        ? 'bg-emerald-500'
        : 'bg-[#E11D48]'
      : pollOk === true
        ? 'bg-emerald-500/80'
        : pollOk === false
          ? 'bg-[#E11D48]'
          : 'bg-[#3F3F46]';

  return (
    <button
      type="button"
      onPointerDown={(e) => {
        downPos.current = { x: e.clientX, y: e.clientY };
        setPressed(true);
      }}
      onPointerMove={(e) => {
        if (!downPos.current) return;
        if (
          Math.abs(e.clientX - downPos.current.x) > 14 ||
          Math.abs(e.clientY - downPos.current.y) > 14
        ) {
          downPos.current = null;
          setPressed(false);
        }
      }}
      onPointerUp={() => {
        if (downPos.current) {
          downPos.current = null;
          setPressed(false);
          handleTap();
        } else {
          setPressed(false);
        }
      }}
      onPointerCancel={() => {
        downPos.current = null;
        setPressed(false);
      }}
      onPointerLeave={() => {
        downPos.current = null;
        setPressed(false);
      }}
      className={`deck-tile relative flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 text-left focus:outline-none ${
        pressed ? 'deck-tile-pressed' : ''
      }`}
    >
      <div className="flex w-full items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <IconComponent className="h-4 w-4 shrink-0 stroke-[1.5] text-[#A1A1AA]" />
          <span className="truncate text-[13px] font-medium text-[#F4F4F5]">{tile.label}</span>
        </div>
        <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${statusDot}`} />
      </div>

      <div className="mt-2 flex flex-col gap-0.5">
        <span className="truncate font-mono text-[15px] font-medium tracking-tight text-[#E4E4E7] tabular-nums sm:text-[17px]">
          {displayMetric}
        </span>
        {tile.sublabel && polledValue !== null && (
          <span className="truncate text-[11px] text-[#71717A]">{tile.sublabel}</span>
        )}
      </div>
    </button>
  );
}
