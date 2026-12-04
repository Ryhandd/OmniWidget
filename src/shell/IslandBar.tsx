import type { Ref } from 'preact';
import { useState } from 'preact/hooks';
import { bridge } from '../core/bridge';
import { useIndicators } from '../core/indicators';
import { useNowPlaying } from '../core/nowplaying';
import { MODULES } from '../core/registry';
import { useClock } from '../core/clock';

const snap = () => bridge.invoke('window_snap').catch(() => {});

type Props = {
  /** Tab yang sudah dipilih (disimpan). */
  active: string;
  /** Tab yang sedang ditampilkan (bisa berbeda karena hover). */
  shown: string;
  /** false saat widget masih ciut: jam tetap berdetak, label tidak melebar. */
  live: boolean;
  /** Saat ciut dan ada lagu diputar: cukup jam + judul lagu, island modul disembunyikan. */
  compact: boolean;
  measureRef: Ref<HTMLDivElement>;
  /** Hover island: tampilkan modul itu tanpa mengubah pilihan tersimpan. */
  onHover: (id: string) => void;
  /** Klik island: simpan pilihan lalu buka panel. */
  onSelect: (id: string) => void;
  /** Klik island jam saat widget ciut. */
  onOpen: () => void;
  /** 'auto' = semua island modul selalu tampil; 'hover' = saat ciut hanya jam sampai kursor di atas widget. */
  behavior: 'auto' | 'hover';
  /** Menempel di sisi kiri/kanan: baris vertikal, tanpa judul lagu (tidak muat). */
  vertical?: boolean;
};

/**
 * Deretan island modul di atas layar. Saat ciut hanya ikon yang terlihat; mengarahkan kursor ke
 * salah satu island membuka panel modul tersebut. Klik menyimpan pilihan ke localStorage.
 */
export function IslandBar({ active, shown, live, compact, behavior, vertical = false, measureRef, onHover, onSelect, onOpen }: Props) {
  const clk = useClock(live);
  const items = useIndicators();
  const np = useNowPlaying();
  const playing = np.snap?.available && np.snap.title ? np.snap : null;
  // Saat ciut, lagu yang diputar mengambil alih baris: hanya jam + lagu.
  const tight = compact && !!playing && !vertical;

  const liveOf = (id: string) => items.find((i) => i.tab === id || i.id === id);
  const badge = (id: string) => !!liveOf(id) || (id === 'music' && !!playing);
  // Teks live-activity (mis. hitung mundur Pomodoro) ditampilkan sebagai tooltip island & jam.
  const liveText = items.map((i) => `${i.icon ? `${i.icon} ` : ''}${i.label}`).join(' · ');
  const tip = (m: { id: string; title: string }) => { const i = liveOf(m.id); return i ? `${m.title} — ${i.label}` : m.title; };

  const [hovered, setHovered] = useState(false);
  const showModules = behavior === 'auto' || !compact || hovered;

  return (
    <div
      ref={measureRef}
      class={`islebar${tight ? ' islebar--tight' : ''}`}
      role="tablist"
      aria-label="Modul OmniWidget"
      aria-orientation={vertical ? 'vertical' : 'horizontal'}
      onPointerEnter={() => setHovered(true)}
      onPointerLeave={() => setHovered(false)}
    >
      <div
        class="isle isle--clock"
        data-tauri-drag-region
        title={liveText ? `${clk.long}\n${liveText}` : clk.long}
        onDblClick={snap}
        onClick={onOpen}
      >
        <i class={`isle__dot${items.length || playing ? ' is-live' : ''}`} data-tauri-drag-region aria-hidden="true" />
        {vertical ? (
          // Kolom sempit: jam & menit ditumpuk (24 jam), lalu tanggal-bulan dan tahun kecil.
          <span class="isle__time isle__time--stack" data-tauri-drag-region>
            <b data-tauri-drag-region>{clk.hh}</b>
            <b data-tauri-drag-region>{clk.mm}</b>
            <small data-tauri-drag-region>{clk.day} {clk.mon}</small>
            <small data-tauri-drag-region>{clk.year}</small>
          </span>
        ) : (
          // Dua baris ringkas: jam besar, tanggal-bulan-tahun kecil di bawahnya.
          <span class="isle__dt" data-tauri-drag-region>
            <span class="isle__time" data-tauri-drag-region>{clk.time}</span>
            <span class="isle__date" data-tauri-drag-region>{clk.date}</span>
          </span>
        )}
        {playing && (
          <span
            class="isle__eq"
            data-playing={np.snap?.playing ? '' : undefined}
            data-tauri-drag-region
            aria-hidden="true"
          ><i /><i /><i /><i /></span>
        )}
      </div>

      {tight && playing ? (
        <button
          type="button"
          class="isle isle--song"
          title={`${playing.title}${playing.artist ? ` — ${playing.artist}` : ''}`}
          aria-label={`Buka Musik: ${playing.title}`}
          onPointerEnter={() => onHover('music')}
          onFocus={() => onHover('music')}
          onClick={() => onSelect('music')}
        >
          <span class="isle__song">{playing.title}</span>
          {playing.artist && <span class="isle__artist">{playing.artist}</span>}
        </button>
      ) : (
        showModules ? (
          MODULES.map((m) => (
            <button
              key={m.id}
              type="button"
              role="tab"
              class="isle"
              aria-selected={m.id === active}
              aria-label={tip(m)}
              title={tip(m)}
              data-shown={m.id === shown ? '' : undefined}
              onPointerEnter={() => onHover(m.id)}
              onFocus={() => onHover(m.id)}
              onClick={() => onSelect(m.id)}
            >
              <span class="isle__icon" aria-hidden="true">{m.icon}</span>
              {badge(m.id) && <i class="isle__badge" aria-hidden="true" />}
            </button>
          ))
        ) : null
      )}

    </div>
  );
}
