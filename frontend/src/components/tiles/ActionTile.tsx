import { useRef, useState } from 'react';
import { HeadphoneOff, MicOff, VolumeX } from 'lucide-react';
import { getTileIcon } from '../../lib/icons';
import { evaluateCondition, interpolateVariables } from '../../lib/variables';
import { useDeckStore } from '../../store/useDeckStore';
import type { ClientAction, TileConfig } from '../../types/deck';

interface ActionTileProps {
  tile: TileConfig;
}

export function ActionTile({ tile }: ActionTileProps) {
  const discord = useDeckStore((s) => s.discord);
  const audio = useDeckStore((s) => s.audio);
  const variables = useDeckStore((s) => s.variables);
  const sendAction = useDeckStore((s) => s.sendAction);
  const switchProfile = useDeckStore((s) => s.switchProfile);
  const feedback = useDeckStore((s) => s.tileFeedback[tile.id]);

  const [pressed, setPressed] = useState(false);
  const downPos = useRef<{ x: number; y: number } | null>(null);

  const action = tile.action;
  const isDiscordMute = action?.kind === 'DISCORD_TOGGLE_MUTE';
  const isDiscordDeafen = action?.kind === 'DISCORD_TOGGLE_DEAFEN';
  const isAudioMute = action?.kind === 'AUDIO_TOGGLE_MUTE';

  const condMatched = evaluateCondition(tile.condition, variables);
  const isAlert =
    (isDiscordMute && discord.mute) ||
    (isDiscordDeafen && discord.deaf) ||
    (isAudioMute && audio.muted) ||
    (condMatched && Boolean(tile.condition?.alertStyle));

  const isDiscordLive =
    (isDiscordMute || isDiscordDeafen) && discord.connected && discord.authenticated;

  const recentFeedback = feedback && Date.now() - feedback.ts < 2400 ? feedback : null;

  let IconComponent = getTileIcon(tile.icon);
  if (isDiscordMute && discord.mute) IconComponent = MicOff;
  if (isDiscordDeafen && discord.deaf) IconComponent = HeadphoneOff;
  if (isAudioMute && audio.muted) IconComponent = VolumeX;

  const resolvedLabel = interpolateVariables(tile.label, variables);
  let displaySublabel = interpolateVariables(tile.sublabel, variables);

  if (isDiscordMute) {
    displaySublabel = discord.mute
      ? 'Muted'
      : isDiscordLive
        ? 'Live'
        : discord.configured
          ? 'Offline'
          : 'Fallback';
  } else if (isDiscordDeafen) {
    displaySublabel = discord.deaf
      ? 'Deafened'
      : isDiscordLive
        ? 'Live'
        : discord.configured
          ? 'Offline'
          : 'Fallback';
  } else if (isAudioMute) {
    displaySublabel = audio.muted ? 'Muted' : `${audio.volume}%`;
  } else if (recentFeedback?.message) {
    displaySublabel = recentFeedback.message;
  }

  const fireAction = () => {
    if (!action) return;
    if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
      try {
        navigator.vibrate(10);
      } catch {
        // ignore
      }
    }

    if (action.kind === 'SWITCH_PROFILE') {
      switchProfile(action.profileId);
      return;
    }

    const clientAction: ClientAction =
      action.kind === 'WEBHOOK'
        ? {
            kind: 'WEBHOOK',
            url: action.url,
            method: action.method ?? 'POST',
            headers: action.headers ?? {},
            body: action.body ?? null,
            tileId: tile.id,
          }
        : action.kind === 'RUN_SCRIPT'
          ? {
              kind: 'RUN_SCRIPT',
              shell: action.shell ?? 'powershell',
              script: action.script,
              tileId: tile.id,
            }
          : action.kind === 'MULTI_ACTION'
            ? {
                kind: 'MULTI_ACTION',
                steps: action.steps,
                tileId: tile.id,
              }
            : action;

    sendAction(clientAction);
  };

  let ledColor: string | null = null;
  if (isAlert) ledColor = 'bg-[#E11D48]';
  else if (isDiscordLive) ledColor = 'bg-emerald-500/80';
  else if (recentFeedback) ledColor = recentFeedback.ok ? 'bg-emerald-500' : 'bg-[#E11D48]';
  else if (condMatched) ledColor = 'bg-emerald-500';

  const customStyle: React.CSSProperties = {};
  if (!isAlert && tile.bgColor) customStyle.backgroundColor = tile.bgColor;
  if (!isAlert && condMatched && tile.condition?.activeColor) {
    customStyle.borderColor = tile.condition.activeColor;
  } else if (!isAlert && tile.accentColor) {
    customStyle.borderColor = tile.accentColor;
  }

  return (
    <button
      type="button"
      style={customStyle}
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
          fireAction();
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
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          fireAction();
        }
      }}
      className={`deck-tile relative flex h-full w-full flex-col items-center justify-center gap-2 overflow-hidden rounded-[10px] px-3 py-2.5 text-center focus:outline-none focus-visible:ring-1 focus-visible:ring-[#52525B] ${
        isAlert ? 'deck-tile-alert' : ''
      } ${pressed ? 'deck-tile-pressed' : ''}`}
    >
      {ledColor && (
        <span className={`absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full ${ledColor}`} />
      )}

      {tile.customIcon ? (
        <img
          src={`/api/icons/${encodeURIComponent(tile.customIcon)}`}
          alt=""
          className="h-7 w-7 shrink-0 object-contain sm:h-8 sm:w-8"
        />
      ) : (
        <IconComponent
          style={!isAlert && tile.accentColor ? { color: tile.accentColor } : undefined}
          className={`h-6 w-6 shrink-0 stroke-[1.5] transition-colors sm:h-7 sm:w-7 ${
            isAlert ? 'text-[#E11D48]' : 'text-[#E4E4E7]'
          }`}
        />
      )}

      <div className="flex max-w-full flex-col items-center gap-0.5">
        <span
          className={`max-w-full truncate text-[13px] font-medium leading-tight tracking-[-0.01em] sm:text-[14px] ${
            isAlert ? 'text-[#FFE4E6]' : 'text-[#F4F4F5]'
          }`}
        >
          {resolvedLabel}
        </span>

        {displaySublabel && (
          <span
            className={`max-w-full truncate font-mono text-[10px] leading-tight tracking-tight ${
              isAlert
                ? 'text-[#FDA4AF]'
                : recentFeedback && !recentFeedback.ok
                  ? 'text-[#E11D48]'
                  : 'text-[#71717A]'
            }`}
          >
            {displaySublabel}
          </span>
        )}
      </div>
    </button>
  );
}
