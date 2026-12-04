// Logika murni pemutar online di dalam widget: Audius (lagu penuh, gratis, legal) dan radio internet
// dari direktori Radio Browser. Tanpa DOM/Tauri supaya teruji di `npm run test:web`.

export type OnlineKind = 'track' | 'radio';

export type OnlineItem = {
  kind: OnlineKind;
  id: string;
  title: string;
  artist: string;
  /** URL sampul/ikon (https), atau '' bila tidak ada. */
  art: string;
  durationMs: number;
  streamUrl: string;
  /** Keterangan kecil di daftar (mis. genre / kota / bitrate). */
  note: string;
};

export const AUDIUS_API = 'https://api.audius.co/v1';
export const APP_NAME = 'OmniWidget';
export const RADIO_MIRRORS = [
  'https://de1.api.radio-browser.info',
  'https://de2.api.radio-browser.info',
  'https://fi1.api.radio-browser.info',
];

const str = (v: unknown) => (typeof v === 'string' ? v.trim() : '');
const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);
const https = (v: unknown) => {
  const s = str(v);
  return /^https:\/\//i.test(s) ? s : '';
};

export function audiusSearchUrl(query: string, limit = 30): string {
  return `${AUDIUS_API}/tracks/search?query=${encodeURIComponent(query.trim())}&limit=${limit}&app_name=${APP_NAME}`;
}

export function audiusTrendingUrl(limit = 30): string {
  return `${AUDIUS_API}/tracks/trending?limit=${limit}&app_name=${APP_NAME}`;
}

/** Endpoint stream resmi: dialihkan (302) ke node konten dengan tanda tangan baru setiap kali diputar. */
export function audiusStreamUrl(id: string): string {
  return `${AUDIUS_API}/tracks/${encodeURIComponent(id)}/stream?app_name=${APP_NAME}`;
}

/** Ubah respons `/tracks/search` atau `/tracks/trending` jadi daftar putar. Lagu berbayar/terkunci dibuang. */
export function parseAudius(json: unknown): OnlineItem[] {
  const data = (json as { data?: unknown })?.data;
  if (!Array.isArray(data)) return [];
  const out: OnlineItem[] = [];
  for (const t of data) {
    if (!t || typeof t !== 'object') continue;
    const r = t as Record<string, any>;
    const id = str(r.id);
    const title = str(r.title);
    if (!id || !title || !/^[A-Za-z0-9]+$/.test(id)) continue;
    if (r.is_delete || r.is_unlisted) continue;
    // Lagu dengan syarat akses (beli/ikuti/token) tidak bisa diputar bebas.
    if (r.stream_conditions) continue;
    if (r.access && r.access.stream === false) continue;
    const art = r.artwork && typeof r.artwork === 'object' ? https(r.artwork['480x480']) || https(r.artwork['150x150']) : '';
    out.push({
      kind: 'track',
      id,
      title,
      artist: str(r.user?.name) || str(r.user?.handle) || 'Audius',
      art,
      durationMs: Math.max(0, num(r.duration)) * 1000,
      streamUrl: audiusStreamUrl(id),
      note: str(r.genre),
    });
  }
  return out;
}

export type RadioQuery = { name?: string; countryCode?: string; limit?: number };

export function radioSearchPath(q: RadioQuery): string {
  const p = new URLSearchParams();
  if (q.name?.trim()) p.set('name', q.name.trim());
  if (q.countryCode?.trim()) p.set('countrycode', q.countryCode.trim().toUpperCase());
  p.set('order', 'clickcount');
  p.set('reverse', 'true');
  p.set('hidebroken', 'true');
  p.set('limit', String(q.limit ?? 40));
  return `/json/stations/search?${p.toString()}`;
}

/** Ubah respons Radio Browser jadi daftar stasiun yang bisa diputar WebView (tanpa HLS, URL http/https). */
export function parseRadio(json: unknown): OnlineItem[] {
  if (!Array.isArray(json)) return [];
  const out: OnlineItem[] = [];
  const seen = new Set<string>();
  for (const s of json) {
    if (!s || typeof s !== 'object') continue;
    const r = s as Record<string, any>;
    const id = str(r.stationuuid);
    const name = str(r.name);
    const url = str(r.url_resolved) || str(r.url);
    if (!id || !name || !/^https?:\/\//i.test(url)) continue;
    if (r.hls === 1 || /\.m3u8(\?|$)/i.test(url)) continue; // WebView tidak memutar HLS tanpa pustaka tambahan
    if (r.lastcheckok === 0) continue;
    const key = `${name.toLowerCase()}|${url}`;
    if (seen.has(key)) continue;
    seen.add(key);
    const tags = str(r.tags).split(',').map((x) => x.trim()).filter(Boolean).slice(0, 2).join(', ');
    const where = [str(r.state), str(r.countrycode)].filter(Boolean).join(', ');
    const bitrate = num(r.bitrate) > 0 ? `${num(r.bitrate)} kbps` : '';
    out.push({
      kind: 'radio',
      id,
      title: name,
      artist: where || 'Radio',
      art: https(r.favicon),
      durationMs: 0,
      streamUrl: url,
      note: [tags, bitrate].filter(Boolean).join(' · '),
    });
  }
  return out;
}

export type Repeat = 'off' | 'list' | 'track';

/**
 * Indeks berikutnya dalam antrean. `dir` 1 = maju, -1 = mundur. `auto` = lagu selesai sendiri
 * (ulangi-lagu memutar ulang; tanpa ulangi, berhenti di akhir antrean). `rand` untuk acak (0..1).
 */
export function nextIndex(
  len: number,
  i: number,
  opts: { dir: 1 | -1; shuffle: boolean; repeat: Repeat; auto: boolean; rand?: number },
): number | null {
  if (len <= 0) return null;
  if (opts.auto && opts.repeat === 'track') return i;
  if (opts.shuffle && len > 1) {
    const r = Math.floor((opts.rand ?? Math.random()) * (len - 1));
    return r >= i ? r + 1 : r; // tidak pernah lagu yang sama
  }
  const n = i + opts.dir;
  if (n >= 0 && n < len) return n;
  if (opts.repeat === 'list' || !opts.auto) return (n + len) % len;
  return null;
}

/** Kunci identitas untuk riwayat/sampul, sejalan dengan `artKey` dari sesi media Windows. */
export function onlineKey(it: OnlineItem): string {
  return `online:${it.kind}|${it.title}|${it.artist}|${it.id}`;
}
