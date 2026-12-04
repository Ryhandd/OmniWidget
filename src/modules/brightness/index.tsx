import { useEffect, useRef, useState } from 'preact/hooks';
import { bridge } from '../../core/bridge';
import './styles.css';

const PRESETS = [25, 50, 75, 100];
const SET_DEBOUNCE_MS = 140;
const VOLUME_REFRESH_MS = 4000;

type Vol = { level: number; muted: boolean };

/** Nilai tampil seketika; tulis ke perangkat setelah jeda singkat agar slider tidak membanjiri WMI/COM. */
function useDebouncedWriter(write: (v: number) => Promise<unknown>) {
  const timer = useRef<number>();
  useEffect(() => () => window.clearTimeout(timer.current), []);
  return (v: number, immediate = false) => {
    window.clearTimeout(timer.current);
    if (immediate) void write(v);
    else timer.current = window.setTimeout(() => void write(v), SET_DEBOUNCE_MS);
  };
}

const clamp = (v: number) => Math.min(100, Math.max(0, Math.round(v)));

function SunIcon() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4L6 18M18 6l1.4-1.4" />
    </svg>
  );
}

function SpeakerIcon({ level, muted }: Vol) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path class="fill" d="M4 9.5h3.2L12 5.5v13l-4.8-4H4z" />
      {muted || level === 0 ? (
        <path d="M16 9.5l5 5M21 9.5l-5 5" />
      ) : (
        <>
          <path d="M15.5 9.2a4 4 0 0 1 0 5.6" />
          {level > 50 && <path d="M18.2 6.6a7.6 7.6 0 0 1 0 10.8" />}
        </>
      )}
    </svg>
  );
}

type SliderProps = {
  label: string;
  value: number;
  dim?: boolean;
  onChange: (v: number, immediate?: boolean) => void;
};

/** Slider bergaya kontrol sistem modern: trek tebal yang terisi, nilai di ujung, tombol -/+ 5. */
function Slider({ label, value, dim, onChange }: SliderProps) {
  return (
    <div class="ctl__slider" data-dim={dim ? '' : undefined}>
      <button type="button" class="ctl__step" aria-label={`Kurangi ${label.toLowerCase()}`} onClick={() => onChange(clamp(value - 5), true)}>−</button>
      <input
        type="range"
        min={0}
        max={100}
        step={1}
        value={value}
        aria-label={label}
        style={`--fill:${value}%`}
        onInput={(e) => onChange(Number((e.currentTarget as HTMLInputElement).value))}
        onKeyDown={(e) => { if (e.key === 'PageUp' || e.key === 'PageDown') e.stopPropagation(); }}
      />
      <button type="button" class="ctl__step" aria-label={`Tambah ${label.toLowerCase()}`} onClick={() => onChange(clamp(value + 5), true)}>+</button>
    </div>
  );
}

function Presets({ value, onPick, label }: { value: number; onPick: (v: number) => void; label: string }) {
  return (
    <div class="ctl__presets" aria-label={label}>
      {PRESETS.map((p) => (
        <button key={p} type="button" class="ctl__preset" aria-pressed={value === p} onClick={() => onPick(p)}>{p}%</button>
      ))}
    </div>
  );
}

// ---------------------------------------------------------------- Kecerahan
/**
 * Kecerahan hardware monitor lewat WMI (`WmiMonitorBrightnessMethods`). Banyak monitor eksternal
 * tidak mengekspos kelas ini: `brightness_get` mengembalikan null dan kartu menjelaskan alasannya.
 */
function BrightnessCard() {
  const [level, setLevel] = useState(60);
  const [supported, setSupported] = useState<boolean | null>(null);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let alive = true;
    bridge.invoke<number | null>('brightness_get')
      .then((v) => {
        if (!alive) return;
        if (v === null) { setSupported(false); return; }
        setLevel(v);
        setSupported(true);
      })
      .catch((e) => { if (alive) { setErr(String(e)); setSupported(false); } });
    return () => { alive = false; };
  }, []);

  const write = useDebouncedWriter((v) => {
    setBusy(true);
    return bridge.invoke('brightness_set', { level: v }).catch((e) => setErr(String(e))).finally(() => setBusy(false));
  });
  const apply = (v: number, immediate = false) => { const n = clamp(v); setLevel(n); setErr(''); write(n, immediate); };

  if (supported === null) return <div class="ctl ctl--loading"><i class="skel" /><i class="skel skel--short" /></div>;

  if (!supported) {
    return (
      <div class="ctl ctl--off">
        <div class="ctl__head">
          <span class="ctl__icon"><SunIcon /></span>
          <div class="ctl__meta">
            <strong>Kecerahan</strong>
            <span class="muted">Tidak didukung monitor ini</span>
          </div>
        </div>
        <p class="ctl__why muted">
          Windows tidak menyediakan kontrol kecerahan untuk monitor ini (umumnya monitor eksternal).
          Gunakan tombol fisik atau menu OSD monitor.
        </p>
        {err && !/0x80004005/i.test(err) && <div class="err ctl__err">{err}</div>}
      </div>
    );
  }

  return (
    <div class="ctl" style={`--lvl:${level / 100}`}>
      <div class="ctl__head">
        <span class={`ctl__icon ctl__icon--sun${busy ? ' is-busy' : ''}`}><SunIcon /></span>
        <div class="ctl__meta">
          <strong>Kecerahan</strong>
          <span class="muted">Layar · hardware</span>
        </div>
        <output class="ctl__pct" aria-live="polite">{level}<small>%</small></output>
      </div>
      <Slider label="Kecerahan" value={level} onChange={apply} />
      <Presets label="Preset kecerahan" value={level} onPick={(p) => apply(p, true)} />
      {err && <div class="err ctl__err">{err}</div>}
    </div>
  );
}

// ---------------------------------------------------------------- Volume
/** Volume master Windows (perangkat output default), sama dengan slider volume di taskbar. */
function VolumeCard() {
  const [vol, setVol] = useState<Vol | null>(null);
  const [state, setState] = useState<'loading' | 'ok' | 'none'>('loading');
  const [err, setErr] = useState('');
  const dragging = useRef(false);

  const refresh = () => bridge.invoke<Vol | null>('system_volume_get')
    .then((v) => {
      if (dragging.current) return;
      if (v) { setVol(v); setState('ok'); } else setState('none');
    })
    .catch((e) => { setErr(String(e)); setState('none'); });

  useEffect(() => {
    void refresh();
    // Volume bisa diubah dari tombol keyboard/taskbar: sinkron berkala selama kartu terlihat.
    const t = window.setInterval(() => { if (document.visibilityState === 'visible') void refresh(); }, VOLUME_REFRESH_MS);
    window.addEventListener('focus', refresh);
    return () => { window.clearInterval(t); window.removeEventListener('focus', refresh); };
  }, []);

  const write = useDebouncedWriter((v) =>
    bridge.invoke<Vol>('system_volume_set', { level: v })
      .then((r) => { dragging.current = false; setVol(r); })
      .catch((e) => { dragging.current = false; setErr(String(e)); }));

  const apply = (v: number, immediate = false) => {
    const n = clamp(v);
    dragging.current = true;
    setErr('');
    setVol((p) => ({ level: n, muted: n > 0 ? false : (p?.muted ?? false) }));
    write(n, immediate);
  };

  const toggleMute = () => {
    if (!vol) return;
    const next = !vol.muted;
    setVol({ ...vol, muted: next });
    bridge.invoke<Vol>('system_volume_mute', { muted: next }).then(setVol).catch((e) => setErr(String(e)));
  };

  if (state === 'loading') return <div class="ctl ctl--loading"><i class="skel" /><i class="skel skel--short" /></div>;

  if (state === 'none' || !vol) {
    return (
      <div class="ctl ctl--off">
        <div class="ctl__head">
          <span class="ctl__icon"><SpeakerIcon level={0} muted /></span>
          <div class="ctl__meta">
            <strong>Volume</strong>
            <span class="muted">Tidak ada perangkat audio output</span>
          </div>
        </div>
        {err && <div class="err ctl__err">{err}</div>}
      </div>
    );
  }

  const shown = vol.muted ? 0 : vol.level;

  return (
    <div class="ctl" data-muted={vol.muted ? '' : undefined}>
      <div class="ctl__head">
        <button
          type="button"
          class="ctl__icon ctl__icon--btn"
          aria-pressed={vol.muted}
          aria-label={vol.muted ? 'Bunyikan' : 'Bisukan'}
          title={vol.muted ? 'Bunyikan' : 'Bisukan'}
          onClick={toggleMute}
        >
          <SpeakerIcon {...vol} />
        </button>
        <div class="ctl__meta">
          <strong>Volume</strong>
          <span class="muted">{vol.muted ? 'Dibisukan' : 'Sistem · output default'}</span>
        </div>
        <output class="ctl__pct" aria-live="polite">{shown}<small>%</small></output>
      </div>
      <Slider label="Volume" value={shown} dim={vol.muted} onChange={apply} />
      <Presets label="Preset volume" value={shown} onPick={(p) => apply(p, true)} />
      {err && <div class="err ctl__err">{err}</div>}
    </div>
  );
}

export default function BrightnessModule() {
  return (
    <div class="ctls">
      <BrightnessCard />
      <VolumeCard />
    </div>
  );
}
