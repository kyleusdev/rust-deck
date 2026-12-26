import { useRef, useState } from 'react';
import { Volume1, Volume2, VolumeX } from 'lucide-react';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface VolumeWidgetProps {
  tile: TileConfig;
}

export function VolumeWidget({ tile }: VolumeWidgetProps) {
  const audio = useDeckStore((s) => s.audio);
  const audioSessions = useDeckStore((s) => s.audioSessions);
  const focusedProcess = useDeckStore((s) => s.focusedProcess);
  const setAudioLocal = useDeckStore((s) => s.setAudioLocal);
  const setAppAudioLocal = useDeckStore((s) => s.setAppAudioLocal);
  const sendAction = useDeckStore((s) => s.sendAction);

  const trackRef = useRef<HTMLDivElement | null>(null);
  const draggingRef = useRef(false);
  const lastSentRef = useRef(0);
  const [dragging, setDragging] = useState(false);

  const mode = tile.volumeMode === 'app' || tile.volumeMode === 'focused' ? tile.volumeMode : 'master';
  const targetProc = mode === 'focused' ? focusedProcess : tile.targetApp ?? '';
  const matchedSession =
    mode === 'master'
      ? null
      : audioSessions.find(
          (s) => s.processName.toLowerCase() === targetProc.trim().toLowerCase(),
        ) ?? null;

  const isUnavailable = mode !== 'master' && !matchedSession;
  const volume = mode === 'master' ? audio.volume : matchedSession?.volume ?? 0;
  const muted = mode === 'master' ? audio.muted : matchedSession?.muted ?? false;

  const displayTitle =
    mode === 'focused'
      ? `Focus · ${
          matchedSession?.displayName ||
          (focusedProcess ? focusedProcess.replace(/\.exe$/i, '') : tile.label || 'App')
        }`
      : tile.label || (mode === 'app' ? targetProc.replace(/\.exe$/i, '') : 'Master');

  const isVertical =
    tile.orientation === 'vertical' ||
    (tile.orientation !== 'horizontal' && tile.rowSpan > tile.colSpan);

  const computePercent = (clientX: number, clientY: number): number => {
    const el = trackRef.current;
    if (!el) return volume;
    const rect = el.getBoundingClientRect();
    if (isVertical) {
      const ratio = 1 - (clientY - rect.top) / Math.max(1, rect.height);
      return Math.max(0, Math.min(100, Math.round(ratio * 100)));
    }
    const ratio = (clientX - rect.left) / Math.max(1, rect.width);
    return Math.max(0, Math.min(100, Math.round(ratio * 100)));
  };

  const commitVolume = (val: number, forceSend = false) => {
    if (isUnavailable) return;
    if (mode === 'master') {
      setAudioLocal(val);
    } else if (targetProc) {
      setAppAudioLocal(targetProc, val);
    }

    const now = performance.now();
    if (forceSend || now - lastSentRef.current >= 40) {
      lastSentRef.current = now;
      if (mode === 'master') {
        sendAction({ kind: 'AUDIO_SET_VOLUME', value: val });
      } else if (mode === 'focused') {
        sendAction({ kind: 'AUDIO_SET_FOCUSED_VOLUME', value: val });
      } else if (targetProc) {
        sendAction({ kind: 'AUDIO_SET_APP_VOLUME', processName: targetProc, value: val });
      }
    }
  };

  const handleTrackPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.stopPropagation();
    if (isUnavailable) return;
    draggingRef.current = true;
    setDragging(true);
    e.currentTarget.setPointerCapture(e.pointerId);
    commitVolume(computePercent(e.clientX, e.clientY), true);
  };

  const handleTrackPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    e.stopPropagation();
    commitVolume(computePercent(e.clientX, e.clientY), false);
  };

  const handleTrackPointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    e.stopPropagation();
    draggingRef.current = false;
    setDragging(false);
    commitVolume(computePercent(e.clientX, e.clientY), true);
    try {
      e.currentTarget.releasePointerCapture(e.pointerId);
    } catch {
      // ignore
    }
  };

  const handleToggleMute = (e: React.MouseEvent | React.PointerEvent) => {
    e.stopPropagation();
    if (isUnavailable) return;
    if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
      try {
        navigator.vibrate(8);
      } catch {
        // ignore
      }
    }
    if (mode === 'master') {
      sendAction({ kind: 'AUDIO_TOGGLE_MUTE' });
    } else if (mode === 'focused') {
      sendAction({ kind: 'AUDIO_TOGGLE_FOCUSED_MUTE' });
    } else if (targetProc) {
      sendAction({ kind: 'AUDIO_TOGGLE_APP_MUTE', processName: targetProc });
    }
  };

  const VolumeIcon = muted || volume === 0 ? VolumeX : volume < 45 ? Volume1 : Volume2;
  const fillClass = muted
    ? 'bg-[#E11D48]/55'
    : mode === 'focused'
      ? 'bg-sky-400/80'
      : mode === 'app'
        ? 'bg-emerald-400/75'
        : 'bg-[#D4D4D8]/85';

  if (isVertical) {
    return (
      <div
        className={`deck-tile relative flex h-full w-full flex-col items-center justify-between overflow-hidden rounded-[10px] p-3 ${
          muted ? 'deck-tile-alert' : ''
        } ${isUnavailable ? 'opacity-50' : ''}`}
      >
        <button
          type="button"
          onPointerDown={(e) => e.stopPropagation()}
          onClick={handleToggleMute}
          aria-label={muted ? `Unmute ${displayTitle}` : `Mute ${displayTitle}`}
          className="flex h-8 w-full shrink-0 items-center justify-center rounded-md transition-colors hover:bg-white/[0.04] active:scale-95"
        >
          <VolumeIcon
            className={`h-4 w-4 stroke-[1.6] ${muted ? 'text-[#E11D48]' : 'text-[#D4D4D8]'}`}
          />
        </button>

        <div
          ref={trackRef}
          onPointerDown={handleTrackPointerDown}
          onPointerMove={handleTrackPointerMove}
          onPointerUp={handleTrackPointerUp}
          onPointerCancel={handleTrackPointerUp}
          className={`relative my-2 flex w-full flex-1 touch-none items-end justify-center px-2 ${
            isUnavailable ? 'cursor-not-allowed' : 'cursor-ns-resize'
          }`}
        >
          <div className="relative h-full w-7 overflow-hidden rounded-md border border-[#222227] bg-[#0B0B0E]">
            <div className="pointer-events-none absolute inset-x-1.5 top-1/4 h-px bg-[#1E1E24]" />
            <div className="pointer-events-none absolute inset-x-1.5 top-2/4 h-px bg-[#1E1E24]" />
            <div className="pointer-events-none absolute inset-x-1.5 top-3/4 h-px bg-[#1E1E24]" />

            <div
              className={`absolute inset-x-0 bottom-0 transition-[height] ${
                dragging ? 'duration-0' : 'duration-75'
              } ${fillClass}`}
              style={{ height: `${isUnavailable ? 0 : volume}%` }}
            />

            {!isUnavailable && (
              <div
                className="pointer-events-none absolute inset-x-0 h-[2px] bg-[#FAFAFA]"
                style={{ bottom: `calc(${volume}% - 1px)` }}
              />
            )}
          </div>
        </div>

        <div className="flex w-full flex-col items-center">
          <span
            className={`font-mono text-[12px] font-medium tabular-nums ${
              muted ? 'text-[#FDA4AF]' : 'text-[#F4F4F5]'
            }`}
          >
            {isUnavailable ? 'IDLE' : muted ? 'MUTE' : `${volume}%`}
          </span>
          <span className="max-w-full truncate text-[10px] text-[#71717A]">{displayTitle}</span>
        </div>
      </div>
    );
  }

  return (
    <div
      className={`deck-tile relative flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] px-4 py-3 ${
        muted ? 'deck-tile-alert' : ''
      } ${isUnavailable ? 'opacity-50' : ''}`}
    >
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          onPointerDown={(e) => e.stopPropagation()}
          onClick={handleToggleMute}
          className="flex min-w-0 items-center gap-2 rounded-md py-0.5 pr-2 text-left transition-colors hover:bg-white/[0.04] active:scale-95"
        >
          <VolumeIcon
            className={`h-4 w-4 shrink-0 stroke-[1.6] ${muted ? 'text-[#E11D48]' : 'text-[#D4D4D8]'}`}
          />
          <span className="truncate text-[13px] font-medium text-[#F4F4F5]">{displayTitle}</span>
        </button>

        <span
          className={`shrink-0 font-mono text-[13px] font-medium tabular-nums ${
            muted ? 'text-[#FDA4AF]' : 'text-[#E4E4E7]'
          }`}
        >
          {isUnavailable ? 'IDLE' : muted ? 'MUTE' : `${volume}%`}
        </span>
      </div>

      <div
        ref={trackRef}
        onPointerDown={handleTrackPointerDown}
        onPointerMove={handleTrackPointerMove}
        onPointerUp={handleTrackPointerUp}
        onPointerCancel={handleTrackPointerUp}
        className={`relative flex h-9 w-full touch-none items-center ${
          isUnavailable ? 'cursor-not-allowed' : 'cursor-ew-resize'
        }`}
      >
        <div className="relative h-5 w-full overflow-hidden rounded-md border border-[#222227] bg-[#0B0B0E]">
          <div className="pointer-events-none absolute inset-y-1 left-1/4 w-px bg-[#1E1E24]" />
          <div className="pointer-events-none absolute inset-y-1 left-2/4 w-px bg-[#1E1E24]" />
          <div className="pointer-events-none absolute inset-y-1 left-3/4 w-px bg-[#1E1E24]" />

          <div
            className={`absolute inset-y-0 left-0 transition-[width] ${
              dragging ? 'duration-0' : 'duration-75'
            } ${fillClass}`}
            style={{ width: `${isUnavailable ? 0 : volume}%` }}
          />
          {!isUnavailable && (
            <div
              className="pointer-events-none absolute inset-y-0 w-[2px] bg-[#FAFAFA]"
              style={{ left: `calc(${volume}% - 1px)` }}
            />
          )}
        </div>
      </div>
    </div>
  );
}
