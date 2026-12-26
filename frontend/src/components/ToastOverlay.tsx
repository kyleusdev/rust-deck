import { useDeckStore } from '../store/useDeckStore';

export function ToastOverlay() {
  const toast = useDeckStore((s) => s.toast);

  if (!toast) return null;

  const dotColor =
    toast.kind === 'success'
      ? 'bg-emerald-500'
      : toast.kind === 'error'
        ? 'bg-[#E11D48]'
        : toast.kind === 'warning'
          ? 'bg-amber-500'
          : 'bg-sky-400';

  return (
    <div className="pointer-events-none fixed inset-x-0 bottom-5 z-50 flex justify-center px-4">
      <div className="animate-folder-enter flex max-w-md items-center gap-2.5 rounded-full border border-white/10 bg-[#121216]/95 px-4 py-2 shadow-2xl backdrop-blur-md">
        <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${dotColor}`} />
        <span className="truncate text-[12px] font-medium text-[#F4F4F5]">{toast.title}</span>
        {toast.detail && (
          <span className="hidden truncate font-mono text-[11px] text-[#71717A] sm:inline">
            {toast.detail}
          </span>
        )}
      </div>
    </div>
  );
}
