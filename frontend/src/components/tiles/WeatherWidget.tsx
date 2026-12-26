import {
  Cloud,
  CloudFog,
  CloudLightning,
  CloudRain,
  CloudSnow,
  CloudSun,
  Moon,
  Sun,
} from 'lucide-react';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface WeatherWidgetProps {
  tile: TileConfig;
}

function getWeatherIcon(code?: number | null, isDay = true) {
  if (code == null) return Cloud;
  if (code === 0 || code === 1) return isDay ? Sun : Moon;
  if (code === 2) return CloudSun;
  if (code === 3) return Cloud;
  if (code === 45 || code === 48) return CloudFog;
  if ((code >= 51 && code <= 67) || (code >= 80 && code <= 82)) return CloudRain;
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return CloudSnow;
  if (code >= 95) return CloudLightning;
  return Cloud;
}

export function WeatherWidget({ tile }: WeatherWidgetProps) {
  const weather = useDeckStore((s) => s.weather);
  const Icon = getWeatherIcon(weather.weatherCode, weather.isDay);
  const isWide = tile.colSpan >= 2;

  return (
    <div className="deck-tile flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 text-left">
      <div className="flex items-center justify-between gap-2">
        <span className="truncate text-[11px] font-medium text-[#A1A1AA]">
          {weather.city || tile.label || 'Weather'}
        </span>
        <Icon className="h-4 w-4 shrink-0 stroke-[1.5] text-[#D4D4D8]" />
      </div>

      <div className="mt-1 flex items-baseline justify-between gap-2">
        <span className="font-mono text-[22px] font-medium tracking-tight text-[#F4F4F5] tabular-nums sm:text-[25px]">
          {weather.temperature != null ? `${Math.round(weather.temperature)}${weather.tempUnit}` : '—'}
        </span>
        {isWide && weather.high != null && weather.low != null && (
          <span className="font-mono text-[11px] text-[#71717A] tabular-nums">
            H:{Math.round(weather.high)}° L:{Math.round(weather.low)}°
          </span>
        )}
      </div>

      <div className="flex items-center justify-between gap-2 text-[11px] text-[#71717A]">
        <span className="truncate">{weather.condition}</span>
        {isWide && weather.humidity != null && (
          <span className="shrink-0 font-mono text-[10px] tabular-nums">
            {weather.humidity}% RH
          </span>
        )}
      </div>
    </div>
  );
}
