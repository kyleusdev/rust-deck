import { useState } from 'react';
import { Bot } from 'lucide-react';
import { refreshAiAgents } from '../../lib/api';
import { getTileIcon } from '../../lib/icons';
import { useDeckStore } from '../../store/useDeckStore';
import type { AiAgentStatus, TileConfig } from '../../types/deck';

interface AiAgentWidgetProps {
  tile: TileConfig;
}

const STATUS_META: Record<
  AiAgentStatus,
  { label: string; dot: string; bar: string; badgeText: string }
> = {
  running: {
    label: 'Running',
    dot: 'bg-emerald-500 animate-pulse',
    bar: 'bg-emerald-500',
    badgeText: 'text-emerald-400',
  },
  idle: {
    label: 'Idle',
    dot: 'bg-emerald-500/75',
    bar: 'bg-[#D4D4D8]',
    badgeText: 'text-[#A1A1AA]',
  },
  waiting: {
    label: 'Waiting',
    dot: 'bg-amber-500 animate-pulse',
    bar: 'bg-amber-500',
    badgeText: 'text-amber-400',
  },
  rate_limited: {
    label: 'Rate Limited',
    dot: 'bg-[#E11D48]',
    bar: 'bg-[#E11D48]',
    badgeText: 'text-[#FDA4AF]',
  },
  offline: {
    label: 'Offline',
    dot: 'bg-[#52525B]',
    bar: 'bg-[#52525B]',
    badgeText: 'text-[#71717A]',
  },
  unconfigured: {
    label: 'Setup',
    dot: 'bg-[#3F3F46]',
    bar: 'bg-[#3F3F46]',
    badgeText: 'text-[#71717A]',
  },
};

function formatCountdown(resetsAt?: string | null): string | null {
  if (!resetsAt) return null;
  const parsed = Date.parse(resetsAt);
  if (Number.isNaN(parsed)) return resetsAt;
  const diffSec = Math.max(0, Math.floor((parsed - Date.now()) / 1000));
  if (diffSec < 60) return `resets ${diffSec}s`;
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `resets ${mins}m`;
  const hrs = Math.floor(mins / 60);
  return `resets ${hrs}h ${mins % 60}m`;
}

export function AiAgentWidget({ tile }: AiAgentWidgetProps) {
  const aiAgents = useDeckStore((s) => s.aiAgents);
  const pushToast = useDeckStore((s) => s.pushToast);
  const [pressed, setPressed] = useState(false);

  const agent =
    aiAgents.find((a) => a.id === tile.aiProviderId) ??
    aiAgents.find((a) => a.kind === tile.aiProviderId) ??
    aiAgents[0] ??
    null;

  const status: AiAgentStatus = agent?.status ?? 'offline';
  const meta = STATUS_META[status] ?? STATUS_META.offline;
  const Icon = tile.icon ? getTileIcon(tile.icon) : Bot;
  const isWide = tile.colSpan >= 2;
  const isAlert = status === 'rate_limited';

  const usedPct =
    agent?.usedPercent !== undefined && agent?.usedPercent !== null
      ? Math.max(0, Math.min(100, agent.usedPercent))
      : null;

  const countdown = formatCountdown(agent?.resetsAt);

  const handleRefresh = () => {
    void refreshAiAgents()
      .then(() =>
        pushToast({ kind: 'info', title: `Refreshed ${tile.label || agent?.name || 'AI'}` }),
      )
      .catch(() => {});
  };

  return (
    <button
      type="button"
      onPointerDown={() => setPressed(true)}
      onPointerUp={() => {
        setPressed(false);
        handleRefresh();
      }}
      onPointerCancel={() => setPressed(false)}
      onPointerLeave={() => setPressed(false)}
      className={`deck-tile relative flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 text-left focus:outline-none ${
        isAlert ? 'deck-tile-alert' : ''
      } ${pressed ? 'deck-tile-pressed' : ''}`}
    >
      <div className="flex w-full items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <Icon className="h-4 w-4 shrink-0 stroke-[1.6] text-[#D4D4D8]" />
          <span className="truncate text-[13px] font-medium text-[#F4F4F5]">
            {tile.label || agent?.name || 'AI Agent'}
          </span>
        </div>
        <span
          className={`inline-flex shrink-0 items-center gap-1.5 text-[10px] font-medium ${meta.badgeText}`}
        >
          <span className={`h-1.5 w-1.5 rounded-full ${meta.dot}`} />
          {isWide && meta.label}
        </span>
      </div>

      <div className="mt-2 flex w-full flex-col gap-1.5">
        {usedPct !== null ? (
          <>
            <div className="flex items-baseline justify-between gap-2">
              <span className="font-mono text-[15px] font-medium text-[#F4F4F5] tabular-nums">
                {Math.round(usedPct)}%
                <span className="ml-1 text-[10px] text-[#71717A]">used</span>
              </span>
              {agent?.remaining != null && (
                <span className="truncate font-mono text-[10px] text-[#A1A1AA] tabular-nums">
                  {agent.remaining.toFixed(agent.remaining < 10 ? 1 : 0)} {agent.unit || 'left'}
                </span>
              )}
            </div>
            <div className="h-[3px] w-full overflow-hidden rounded-full bg-[#1C1C22]">
              <div
                className={`h-full rounded-full transition-[width] duration-300 ${
                  usedPct >= 85 ? 'bg-[#E11D48]' : meta.bar
                }`}
                style={{ width: `${usedPct}%` }}
              />
            </div>
          </>
        ) : (
          <div className="flex flex-col gap-0.5">
            <span className="truncate font-mono text-[13px] font-medium text-[#E4E4E7]">
              {agent?.activity || meta.label}
            </span>
            {agent?.sessionCount != null && agent.sessionCount > 0 && (
              <span className="font-mono text-[10px] text-[#71717A] tabular-nums">
                {agent.sessionCount} tracked sessions
              </span>
            )}
          </div>
        )}

        {(countdown || (isWide && agent?.model)) && (
          <div className="flex items-center justify-between text-[10px] text-[#71717A]">
            <span className="truncate font-mono">{agent?.model || agent?.activity || ''}</span>
            {countdown && <span className="shrink-0 font-mono">{countdown}</span>}
          </div>
        )}
      </div>
    </button>
  );
}
