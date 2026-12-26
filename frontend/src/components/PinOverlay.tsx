import { useState } from 'react';
import { Delete, Lock } from 'lucide-react';
import { verifyPin } from '../lib/api';
import { useDeckStore } from '../store/useDeckStore';

export function PinOverlay() {
  const setTokenAndReconnect = useDeckStore((s) => s.setTokenAndReconnect);
  const [pin, setPin] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const appendDigit = (digit: string) => {
    if (pin.length >= 6 || submitting) return;
    setError(null);
    setPin((prev) => prev + digit);
  };

  const backspace = () => {
    if (submitting) return;
    setError(null);
    setPin((prev) => prev.slice(0, -1));
  };

  const submit = async () => {
    if (pin.length < 4 || submitting) return;
    setSubmitting(true);
    setError(null);
    try {
      const res = await verifyPin(pin);
      if (res.ok && res.token) {
        setTokenAndReconnect(res.token);
      } else {
        setError(res.error ?? 'Incorrect PIN');
        setPin('');
      }
    } catch {
      setError('Unable to reach host');
    } finally {
      setSubmitting(false);
    }
  };

  const keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9'];

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-[#09090B]/95 p-6 backdrop-blur-sm">
      <div className="w-full max-w-[300px] rounded-[12px] border border-[#222227] bg-[#111114] p-6">
        <div className="flex flex-col items-center gap-2 text-center">
          <div className="flex h-9 w-9 items-center justify-center rounded-lg border border-[#222227] bg-[#16161B]">
            <Lock className="h-4 w-4 stroke-[1.6] text-[#D4D4D8]" />
          </div>
          <h1 className="text-[15px] font-medium text-[#F4F4F5]">Enter deck PIN</h1>
          <p className="text-[12px] text-[#71717A]">Required once per device</p>
        </div>

        <div className="my-5 flex items-center justify-center gap-2.5">
          {Array.from({ length: 6 }).map((_, idx) => (
            <span
              key={idx}
              className={`h-2.5 w-2.5 rounded-full border transition-colors ${
                idx < pin.length
                  ? 'border-[#F4F4F5] bg-[#F4F4F5]'
                  : 'border-[#2E2E36] bg-transparent'
              }`}
            />
          ))}
        </div>

        {error && <p className="mb-3 text-center text-[12px] text-[#E11D48]">{error}</p>}

        <div className="grid grid-cols-3 gap-2">
          {keys.map((digit) => (
            <button
              key={digit}
              type="button"
              onClick={() => appendDigit(digit)}
              className="flex h-12 items-center justify-center rounded-lg border border-[#222227] bg-[#16161A] font-mono text-[16px] text-[#F4F4F5] transition-transform duration-100 hover:border-[#2E2E36] active:scale-95 active:bg-[#1E1E24]"
            >
              {digit}
            </button>
          ))}

          <button
            type="button"
            onClick={backspace}
            aria-label="Delete"
            className="flex h-12 items-center justify-center rounded-lg border border-[#222227] bg-[#111114] text-[#A1A1AA] transition-transform duration-100 hover:border-[#2E2E36] active:scale-95"
          >
            <Delete className="h-4 w-4 stroke-[1.6]" />
          </button>

          <button
            type="button"
            onClick={() => appendDigit('0')}
            className="flex h-12 items-center justify-center rounded-lg border border-[#222227] bg-[#16161A] font-mono text-[16px] text-[#F4F4F5] transition-transform duration-100 hover:border-[#2E2E36] active:scale-95 active:bg-[#1E1E24]"
          >
            0
          </button>

          <button
            type="button"
            disabled={pin.length < 4 || submitting}
            onClick={() => void submit()}
            className="flex h-12 items-center justify-center rounded-lg border border-[#2E2E36] bg-[#F4F4F5] text-[13px] font-medium text-[#09090B] transition-all duration-100 disabled:border-[#222227] disabled:bg-[#16161A] disabled:text-[#52525B] active:scale-95"
          >
            Unlock
          </button>
        </div>
      </div>
    </div>
  );
}
