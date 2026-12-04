import { bridge } from '../core/bridge';

const snap = () => bridge.invoke('window_snap').catch(() => {});

type HeaderProps = {
  icon: string;
  title: string;
  pinned: boolean;
  onPin: () => void;
  onCollapse: () => void;
};

export function Header({ icon, title, pinned, onPin, onCollapse }: HeaderProps) {
  return (
    <div class="ihead" data-tauri-drag-region onDblClick={snap}>
      <span class="ihead__icon" data-tauri-drag-region aria-hidden="true">{icon}</span>
      <span class="ihead__title" data-tauri-drag-region>{title}</span>
      <button
        type="button"
        class="ibtn"
        aria-pressed={pinned}
        aria-label="Sematkan panel"
        title={pinned ? 'Lepas sematan (ciut otomatis lagi)' : 'Sematkan (tetap terbuka)'}
        onClick={onPin}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M9.5 2.5l4 4-2 1-2.5 2.5.5 2.5-1 1-6-6 1-1 2.5.5L8.5 4.5z" />
          <path d="M5 11l-2.5 2.5" />
        </svg>
      </button>
      <button type="button" class="ibtn ibtn--collapse" aria-label="Ciutkan" title="Ciutkan (Esc)" onClick={onCollapse}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 10l4.5-4.5 4.5 4.5" /></svg>
      </button>
    </div>
  );
}
