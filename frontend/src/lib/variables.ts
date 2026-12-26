import type { TileCondition } from '../types/deck';

export const KNOWN_VARIABLES: Array<{ key: string; label: string; group: string }> = [
  { key: 'sys.cpu', label: 'CPU %', group: 'System' },
  { key: 'sys.ram', label: 'RAM GB', group: 'System' },
  { key: 'sys.ram_pct', label: 'RAM %', group: 'System' },
  { key: 'sys.gpu', label: 'GPU %', group: 'System' },
  { key: 'sys.gpu_temp', label: 'GPU °C', group: 'System' },
  { key: 'net.down', label: 'Net Down KB/s', group: 'System' },
  { key: 'net.up', label: 'Net Up KB/s', group: 'System' },
  { key: 'game.name', label: 'Active Game', group: 'Game' },
  { key: 'audio.volume', label: 'Master Vol', group: 'Audio' },
  { key: 'audio.muted', label: 'Audio Muted', group: 'Audio' },
  { key: 'audio.device', label: 'Output Device', group: 'Audio' },
  { key: 'discord.mute', label: 'Discord Mute', group: 'Discord' },
  { key: 'discord.deaf', label: 'Discord Deaf', group: 'Discord' },
  { key: 'media.title', label: 'Track Title', group: 'Media' },
  { key: 'media.artist', label: 'Track Artist', group: 'Media' },
  { key: 'window.process', label: 'Focused App', group: 'Window' },
  { key: 'weather.temp', label: 'Weather Temp', group: 'Weather' },
  { key: 'weather.condition', label: 'Weather Cond', group: 'Weather' },
  { key: 'ai.antigravity.status', label: 'Antigravity Status', group: 'AI' },
  { key: 'ai.claude.status', label: 'Claude Status', group: 'AI' },
  { key: 'ai.openai.status', label: 'OpenAI Status', group: 'AI' },
];

export function interpolateVariables(
  template: string | null | undefined,
  variables: Record<string, string>,
): string {
  if (!template) return '';
  return template.replace(/\{([a-zA-Z0-9_.-]+)\}/g, (full, key: string) => {
    const val = variables[key];
    return val !== undefined && val !== '' ? val : full;
  });
}

export function evaluateCondition(
  cond: TileCondition | null | undefined,
  variables: Record<string, string>,
): boolean {
  if (!cond || !cond.variable.trim()) return false;
  const raw = variables[cond.variable.trim()] ?? '';
  const target = cond.value ?? '';

  switch (cond.operator) {
    case 'eq':
      return raw.toLowerCase() === target.toLowerCase();
    case 'neq':
      return raw.toLowerCase() !== target.toLowerCase();
    case 'gt': {
      const a = Number(raw);
      const b = Number(target);
      return Number.isFinite(a) && Number.isFinite(b) && a > b;
    }
    case 'lt': {
      const a = Number(raw);
      const b = Number(target);
      return Number.isFinite(a) && Number.isFinite(b) && a < b;
    }
    case 'contains':
      return raw.toLowerCase().includes(target.toLowerCase());
    case 'truthy':
    default: {
      const norm = raw.trim().toLowerCase();
      return norm !== '' && norm !== 'false' && norm !== '0' && norm !== 'off';
    }
  }
}
