import { useEffect, useState } from 'react';
import { ArrowDown, ArrowUp, Cpu, Gamepad2, Gauge, MemoryStick, Thermometer } from 'lucide-react';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface SystemWidgetProps {
  tile: TileConfig;
}

function formatNet(kbps: number): string {
  if (kbps >= 1024) return `${(kbps / 1024).toFixed(1)} MB/s`;
  return `${Math.round(kbps)} KB/s`;
}

function formatDuration(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function SystemWidget({ tile }: SystemWidgetProps) {
  const system = useDeckStore((s) => s.system);
  const [gpuHistory, setGpuHistory] = useState<number[]>([]);

  const mode = tile.telemetryMode || 'system';
  const isWide = tile.colSpan >= 2;
  const isTall = tile.rowSpan >= 2;

  useEffect(() => {
    if (mode !== 'game') return;
    const sample = system.game.gpuPercent ?? system.gpuPercent ?? system.cpu;
    setGpuHistory((prev) => [...prev.slice(-23), Math.max(0, Math.min(100, sample))]);
  }, [mode, system.cpu, system.gpuPercent, system.game.gpuPercent]);

  const cpuPct = Math.max(0, Math.min(100, system.cpu));
  const ramPct = Math.max(0, Math.min(100, system.ramPercent));
  const gpuPct = system.gpuPercent !== null && system.gpuPercent !== undefined
    ? Math.max(0, Math.min(100, system.gpuPercent))
    : null;

  // Game Performance mode (inspired by Macro Deck 3's Game Performance widget)
  if (mode === 'game') {
    const game = system.game;
    const activeGpu = game.gpuPercent ?? gpuPct;
    const activeVram = game.vramMb ?? system.vramUsedMb;

    return (
      <div className="deck-tile flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 sm:p-4">
        <div className="flex items-center justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2">
            <Gamepad2
              className={`h-4 w-4 shrink-0 stroke-[1.6] ${
                game.running ? 'text-emerald-400' : 'text-[#52525B]'
              }`}
            />
            <span className="truncate text-[13px] font-medium text-[#F4F4F5]">
              {game.running ? game.name : tile.label || 'Game Performance'}
            </span>
          </div>
          <span className="shrink-0 font-mono text-[11px] text-[#71717A] tabular-nums">
            {game.running ? formatDuration(game.sessionSeconds) : 'Idle'}
          </span>
        </div>

        <div className="mt-2 grid grid-cols-2 gap-2.5">
          <div className="rounded-lg border border-[#1E1E25] bg-[#0B0B0E] p-2.5">
            <div className="flex items-center justify-between text-[10px] text-[#71717A]">
              <span>GPU</span>
              {system.gpuTempC != null && (
                <span className="inline-flex items-center gap-0.5 font-mono text-[#A1A1AA]">
                  <Thermometer className="h-2.5 w-2.5" />
                  {Math.round(system.gpuTempC)}°
                </span>
              )}
            </div>
            <div className="mt-1 font-mono text-[19px] font-medium text-[#F4F4F5] tabular-nums">
              {activeGpu != null ? `${Math.round(activeGpu)}%` : '—'}
            </div>
          </div>

          <div className="rounded-lg border border-[#1E1E25] bg-[#0B0B0E] p-2.5">
            <div className="flex items-center justify-between text-[10px] text-[#71717A]">
              <span>{game.fps != null ? 'FPS' : 'VRAM'}</span>
              <span className="font-mono text-[#71717A]">CPU {Math.round(cpuPct)}%</span>
            </div>
            <div className="mt-1 font-mono text-[19px] font-medium text-[#F4F4F5] tabular-nums">
              {game.fps != null
                ? Math.round(game.fps)
                : activeVram != null
                  ? `${(activeVram / 1024).toFixed(1)}G`
                  : `${system.ramUsedGb.toFixed(1)}G`}
            </div>
          </div>
        </div>

        {isTall && (
          <div className="mt-2.5 flex flex-1 flex-col justify-end gap-1.5">
            <div className="flex items-center justify-between text-[10px] text-[#71717A]">
              <span>{system.gpuName || 'GPU / Load History'}</span>
              <span className="font-mono tabular-nums">
                RAM {system.ramUsedGb.toFixed(1)} / {system.ramTotalGb.toFixed(0)} GB
              </span>
            </div>
            <div className="flex h-12 items-end gap-[3px] rounded-lg border border-[#1B1B21] bg-[#0B0B0E] px-2 py-1.5">
              {Array.from({ length: 24 }).map((_, i) => {
                const val = gpuHistory[gpuHistory.length - 24 + i] ?? 0;
                return (
                  <div
                    key={i}
                    className={`flex-1 rounded-t-[2px] transition-[height] duration-200 ${
                      val >= 85 ? 'bg-[#E11D48]/85' : 'bg-emerald-500/75'
                    }`}
                    style={{ height: `${Math.max(6, val)}%` }}
                  />
                );
              })}
            </div>
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="deck-tile flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 sm:p-4">
      <div className="flex items-center justify-between gap-2">
        <span className="truncate text-[12px] font-medium tracking-[-0.01em] text-[#A1A1AA]">
          {tile.label || 'System'}
        </span>
        {isWide ? (
          <div className="flex items-center gap-2.5 font-mono text-[10px] text-[#71717A] tabular-nums">
            <span className="inline-flex items-center gap-0.5">
              <ArrowDown className="h-2.5 w-2.5 text-emerald-500/80" />
              {formatNet(system.netDownKbps)}
            </span>
            <span className="inline-flex items-center gap-0.5">
              <ArrowUp className="h-2.5 w-2.5 text-sky-400/80" />
              {formatNet(system.netUpKbps)}
            </span>
          </div>
        ) : (
          <span className="font-mono text-[10px] text-[#52525B] tabular-nums">
            {system.gpuTempC != null ? `${Math.round(system.gpuTempC)}°C` : `${system.ramTotalGb.toFixed(0)}G`}
          </span>
        )}
      </div>

      <div
        className={`mt-2 grid gap-2.5 ${
          isWide && gpuPct != null
            ? 'grid-cols-3 items-end'
            : isWide
              ? 'grid-cols-2 items-end'
              : 'grid-cols-1 gap-1.5'
        }`}
      >
        {/* CPU */}
        <div className="flex flex-col gap-1">
          <div className="flex items-baseline justify-between gap-1">
            <span className="inline-flex items-center gap-1 text-[10px] text-[#71717A]">
              <Cpu className="h-3 w-3 stroke-[1.5]" />
              CPU
            </span>
            <span className="font-mono text-[14px] font-medium text-[#F4F4F5] tabular-nums sm:text-[15px]">
              {cpuPct.toFixed(0)}
              <span className="ml-0.5 text-[10px] text-[#71717A]">%</span>
            </span>
          </div>
          <div className="h-[3px] w-full overflow-hidden rounded-full bg-[#1C1C22]">
            <div
              className={`h-full rounded-full transition-[width] duration-300 ${
                cpuPct >= 85 ? 'bg-[#E11D48]' : 'bg-[#D4D4D8]'
              }`}
              style={{ width: `${cpuPct}%` }}
            />
          </div>
        </div>

        {/* RAM */}
        <div className="flex flex-col gap-1">
          <div className="flex items-baseline justify-between gap-1">
            <span className="inline-flex items-center gap-1 text-[10px] text-[#71717A]">
              <MemoryStick className="h-3 w-3 stroke-[1.5]" />
              RAM
            </span>
            <span className="font-mono text-[14px] font-medium text-[#F4F4F5] tabular-nums sm:text-[15px]">
              {system.ramUsedGb.toFixed(1)}
              <span className="ml-0.5 text-[10px] text-[#71717A]">G</span>
            </span>
          </div>
          <div className="h-[3px] w-full overflow-hidden rounded-full bg-[#1C1C22]">
            <div
              className={`h-full rounded-full transition-[width] duration-300 ${
                ramPct >= 88 ? 'bg-[#E11D48]' : 'bg-[#A1A1AA]'
              }`}
              style={{ width: `${ramPct}%` }}
            />
          </div>
        </div>

        {/* GPU (when available & wide) */}
        {isWide && gpuPct != null && (
          <div className="flex flex-col gap-1">
            <div className="flex items-baseline justify-between gap-1">
              <span className="inline-flex items-center gap-1 text-[10px] text-[#71717A]">
                <Gauge className="h-3 w-3 stroke-[1.5]" />
                GPU
              </span>
              <span className="font-mono text-[14px] font-medium text-[#F4F4F5] tabular-nums sm:text-[15px]">
                {gpuPct.toFixed(0)}
                <span className="ml-0.5 text-[10px] text-[#71717A]">%</span>
                {system.gpuTempC != null && (
                  <span className="ml-1 text-[10px] text-[#71717A]">
                    {Math.round(system.gpuTempC)}°
                  </span>
                )}
              </span>
            </div>
            <div className="h-[3px] w-full overflow-hidden rounded-full bg-[#1C1C22]">
              <div
                className={`h-full rounded-full transition-[width] duration-300 ${
                  gpuPct >= 90 ? 'bg-[#E11D48]' : 'bg-emerald-500/80'
                }`}
                style={{ width: `${gpuPct}%` }}
              />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
