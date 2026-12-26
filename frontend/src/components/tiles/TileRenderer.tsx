import type { TileConfig } from '../../types/deck';
import { ActionTile } from './ActionTile';
import { AiAgentWidget } from './AiAgentWidget';
import { ClockWidget } from './ClockWidget';
import { FolderTile } from './FolderTile';
import { HttpWidget } from './HttpWidget';
import { MediaWidget } from './MediaWidget';
import { SystemWidget } from './SystemWidget';
import { VolumeWidget } from './VolumeWidget';
import { WeatherWidget } from './WeatherWidget';

interface TileRendererProps {
  tile: TileConfig;
}

export function TileRenderer({ tile }: TileRendererProps) {
  switch (tile.kind) {
    case 'folder':
      return <FolderTile tile={tile} />;
    case 'media':
      return <MediaWidget tile={tile} />;
    case 'volume':
      return <VolumeWidget tile={tile} />;
    case 'system':
      return <SystemWidget tile={tile} />;
    case 'aiAgent':
      return <AiAgentWidget tile={tile} />;
    case 'clock':
      return <ClockWidget tile={tile} />;
    case 'weather':
      return <WeatherWidget tile={tile} />;
    case 'http':
      return <HttpWidget tile={tile} />;
    case 'action':
    default:
      return <ActionTile tile={tile} />;
  }
}
