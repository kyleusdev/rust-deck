import { useEffect } from 'react';
import { DeckGrid } from '../components/DeckGrid';
import { PinOverlay } from '../components/PinOverlay';
import { ReconnectBanner } from '../components/ReconnectBanner';
import { ToastOverlay } from '../components/ToastOverlay';
import { TopBar } from '../components/TopBar';
import { useWakeLock } from '../lib/wakeLock';
import { useDeckStore } from '../store/useDeckStore';

interface DeckPageProps {
  onNavigateSetup: () => void;
}

export function DeckPage({ onNavigateSetup }: DeckPageProps) {
  const connect = useDeckStore((s) => s.connect);
  const connectionStatus = useDeckStore((s) => s.connectionStatus);
  const { active: wakeLockActive } = useWakeLock(true);

  useEffect(() => {
    connect();
  }, [connect]);

  return (
    <div className="deck-surface flex h-dvh w-screen flex-col overflow-hidden bg-[#09090B]">
      <TopBar wakeLockActive={wakeLockActive} onOpenSetup={onNavigateSetup} />
      <DeckGrid />
      <ReconnectBanner />
      <ToastOverlay />
      {connectionStatus === 'auth_required' && <PinOverlay />}
    </div>
  );
}
