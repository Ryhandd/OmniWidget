import { useEffect, useRef, useState } from 'preact/hooks';
import { bridge } from '../../core/bridge';
import { music, useNowPlaying } from '../../core/nowplaying';
import type { MusicSource } from '../music/logic';
import { AiSection } from './AiSection';
import { AppearanceSection } from './Appearance';
import { ZoneSection } from './ZoneSection';
import './styles.css';

export default function SettingsModule() {
  const musicSource = useNowPlaying().source;
  const [sleepMin, setSleepMin] = useState(5);
  const [sleepNote, setSleepNote] = useState('');
  const [autostart, setAutostart] = useState(false);
  const [islandBehavior, setIslandBehavior] = useState<'auto' | 'hover'>('hover');
  // Pengguna sudah memilih sebelum snapshot tiba: snapshot basi jangan menimpa.
  const islandTouched = useRef(false);

  // Nilai awal berasal dari Rust (sumber kebenaran), bukan dari state lokal.
  useEffect(() => {
    bridge.invoke<{ sleepAfterMin: number; islandBehavior: string }>('shell_get_state')
      .then((s) => {
        setSleepMin(s.sleepAfterMin);
        if (islandTouched.current) return;
        const v = s.islandBehavior === 'island_auto_open' ? 'auto' : 'hover';
        setIslandBehavior(v);
        // Samakan cermin localStorage yang dibaca shell dengan nilai tersimpan di Rust.
        try {
          if (localStorage.getItem('omniwidget.island.behavior') !== v) {
            localStorage.setItem('omniwidget.island.behavior', v);
            window.dispatchEvent(new CustomEvent('omni:island-behavior', { detail: v }));
          }
        } catch { /* abaikan */ }
      })
      .catch(() => {});
    bridge.invoke<boolean>('app_autostart_get').then(setAutostart).catch(() => {});
  }, []);

  const toggleAutostart = (v: boolean) => {
    setAutostart(v);
    bridge.invoke<boolean>('app_autostart_set', { enabled: v }).then(setAutostart).catch(() => setAutostart(!v));
  };

  const pickSleep = (m: number) => { setSleepMin(m); bridge.invoke('shell_set_sleep_after', { minutes: m }).catch(() => {}); };

  const pickIslandBehavior = (v: 'auto' | 'hover') => {
    islandTouched.current = true;
    setIslandBehavior(v);
    try { localStorage.setItem('omniwidget.island.behavior', v); } catch { /* abaikan */ }
    window.dispatchEvent(new CustomEvent('omni:island-behavior', { detail: v }));
    bridge.invoke('shell_set_island_behavior', { behavior: v === 'auto' ? 'island_auto_open' : 'island_hover_only' }).catch(() => {});
  };

  // Rust menolak tidur (false) selama konversi berjalan; WebView tetap hidup dan pengguna diberi tahu.
  const sleepNow = () => {
    setSleepNote('');
    bridge.invoke<boolean>('shell_deep_sleep')
      .then((ok) => { if (!ok) setSleepNote('Tidak bisa tidur: konversi masih berjalan. Coba lagi setelah selesai.'); })
      .catch(() => {});
  };


  return (
    <div class="set">
      <AppearanceSection />

      <ZoneSection />

      <section>
        <h4>Island saat ciut</h4>
        <div class="seg" role="radiogroup" aria-label="Tampilan island saat ciut">
          <button type="button" role="radio" aria-checked={islandBehavior === 'hover'} aria-pressed={islandBehavior === 'hover'} onClick={() => pickIslandBehavior('hover')}>Jam saja</button>
          <button type="button" role="radio" aria-checked={islandBehavior === 'auto'} aria-pressed={islandBehavior === 'auto'} onClick={() => pickIslandBehavior('auto')}>Semua menu</button>
        </div>
        <div class="set__note muted">
          {islandBehavior === 'hover' ? 'Hanya jam yang terlihat; menu muncul saat kursor di atas widget.' : 'Semua ikon menu selalu terlihat.'}
          {' '}Saat lagu diputar (posisi atas/bawah), island menampilkan jam + judul lagu.
        </div>
      </section>

      <section>
        <h4>Startup</h4>
        <label class="set__row set__row--switch">
          <span class="grow">Jalankan OmniWidget saat laptop menyala</span>
          <input type="checkbox" class="switch" checked={autostart} onChange={(e) => toggleAutostart((e.target as HTMLInputElement).checked)} />
        </label>
        <div class="set__note muted">Hotkey: Ctrl+Alt+Space (bila bentrok dengan aplikasi lain: Ctrl+Alt+W). Klik dua kali pada jam untuk menempel ulang.</div>
      </section>

      <section>
        <h4>Hemat memori</h4>
        <label class="set__row">
          <span class="grow">Deep Sleep otomatis saat tidak dipakai</span>
          <select class="field" style={{ width: 'auto' }} value={sleepMin} onChange={(e) => pickSleep(Number((e.target as HTMLSelectElement).value))}>
            <option value={0}>Mati</option>
            <option value={1}>1 menit</option>
            <option value={5}>5 menit</option>
            <option value={15}>15 menit</option>
            <option value={30}>30 menit</option>
          </select>
        </label>
        <div class="set__row" style={{ marginTop: 10 }}>
          <button class="btn btn--ghost" onClick={sleepNow}>Tidur sekarang</button>
        </div>
        {sleepNote && <div class="set__note err">{sleepNote}</div>}
        <div class="set__note muted">WebView dihancurkan; hanya tray dan hotkey yang aktif. Bangun lewat hotkey atau klik ikon tray.</div>
      </section>

      <section>
        <h4>Musik</h4>
        <div class="seg" role="radiogroup" aria-label="Sumber musik">
          {([['spotify', 'Spotify'], ['ytmusic', 'YouTube Music'], ['online', 'Online di widget']] as Array<[MusicSource, string]>).map(([id, name]) => (
            <button key={id} type="button" role="radio" aria-checked={musicSource === id} aria-pressed={musicSource === id} onClick={() => music.setSource(id)}>{name}</button>
          ))}
        </div>
        <div class="set__note muted">
          {musicSource === 'online'
            ? 'Musik diputar langsung di widget tanpa aplikasi atau tab lain: lagu penuh dari Audius dan ribuan radio internet (termasuk radio Indonesia). Gratis, tanpa akun.'
            : musicSource === 'ytmusic'
            ? 'YouTube Music diputar di browser bawaan Anda, gratis dengan iklan dan tanpa Premium. Biarkan tabnya terbuka; play/jeda, lompat lagu, seek, dan volume dikontrol dari modul Musik.'
            : 'Spotify dibaca dari aplikasi desktop lewat sesi media Windows. Akun Free cukup.'}
        </div>
      </section>

      <section>
        <h4>AI (Anatomy Prompt)</h4>
        <AiSection />
      </section>
    </div>
  );
}
