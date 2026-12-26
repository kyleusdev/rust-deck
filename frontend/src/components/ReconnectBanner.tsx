import { WifiOff } from 'lucide-react';
import { useDeckStore } from '../store/useDeckStore';

export function ReconnectBanner() {
  const connectionStatus = useDeckStore((s) => s.connectionStatus);

  if (connectionStatus !== 'reconnecting') {
    return null;
  }

  return (
    <div className="pointer-events-none fixed inset-x-0 bottom-5 z-40 flex justify-center px-4">
      <div className="flex items-center gap-2.5 rounded-full border border-[#2A2A32] bg-[#111114]/95 px-4 py-2 backdrop-blur-md">
        <WifiOff className="h-3.5 w-3.5 stroke-[1.6] text-amber-500" />
        <span className="text-[12px] font-medium text-[#D4D4D8]">Reconnecting to host…</span>
      </div>
    </div>
  );
}
