import { useMemo, useState } from 'preact/hooks';
import { cityOf, clockParts, offsetLabel, regionOf, searchZones, setZone, systemZone, useZone } from '../../core/clock';

/** Zona waktu jam di island: ikut sistem, atau pilih kota mana pun di dunia lewat pencarian. */
export function ZoneSection() {
  const zone = useZone();
  const [q, setQ] = useState('');
  const results = useMemo(() => searchZones(q), [q]);
  const sys = systemZone();
  const active = zone || sys;
  const now = clockParts(zone);

  const pick = (tz: string) => { setZone(tz === sys && !zone ? '' : tz); setQ(''); };

  return (
    <section>
      <h4>Zona waktu</h4>
      <div class="tz__now">
        <div class="tz__clock">
          <strong>{now.time}</strong>
          <span class="muted">{now.date}</span>
        </div>
        <div class="tz__where">
          <span>{cityOf(active)}</span>
          <span class="muted">{zone ? `${regionOf(active)} · ${offsetLabel(active)}` : `Ikuti Windows · ${offsetLabel(active)}`}</span>
        </div>
      </div>

      <div class="tz__search">
        <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5L14 14" /></svg>
        <input
          class="field"
          type="search"
          placeholder="Cari kota, negara, atau GMT+7…"
          value={q}
          aria-label="Cari zona waktu"
          onInput={(e) => setQ((e.currentTarget as HTMLInputElement).value)}
          onKeyDown={(e) => { if (e.key === 'Enter' && results[0]) pick(results[0]); }}
        />
      </div>

      {q.trim() && (
        <ul class="tz__list" role="listbox" aria-label="Hasil zona waktu">
          {results.length === 0 && <li class="tz__empty muted">Tidak ditemukan. Coba nama kota besar terdekat.</li>}
          {results.map((tz) => (
            <li key={tz}>
              <button type="button" role="option" aria-selected={tz === active} class="tz__item" onClick={() => pick(tz)}>
                <span class="tz__city">{cityOf(tz)}<small class="muted">{regionOf(tz)}</small></span>
                <span class="tz__off muted">{offsetLabel(tz)}</span>
                <span class="tz__time">{clockParts(tz).time}</span>
              </button>
            </li>
          ))}
        </ul>
      )}

      {zone && (
        <button type="button" class="linkbtn tz__reset" onClick={() => setZone('')}>Kembali ke zona Windows ({cityOf(sys)})</button>
      )}
    </section>
  );
}
