import { useEffect, useState } from 'preact/hooks';

// Zona waktu jam di island. '' = ikuti zona sistem Windows.
const KEY = 'omniwidget.tz';
const subs = new Set<(tz: string) => void>();

export const systemZone = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

function valid(tz: string) {
  if (!tz) return true;
  try { new Intl.DateTimeFormat([], { timeZone: tz }); return true; } catch { return false; }
}

let zone = (() => { try { const v = localStorage.getItem(KEY) ?? ''; return valid(v) ? v : ''; } catch { return ''; } })();

export const getZone = () => zone;
export function setZone(tz: string) {
  if (!valid(tz)) return;
  zone = tz;
  try { localStorage.setItem(KEY, tz); } catch { /* abaikan */ }
  subs.forEach((f) => f(tz));
}
export function useZone() {
  const [z, setZ] = useState(zone);
  useEffect(() => { subs.add(setZ); setZ(zone); return () => { subs.delete(setZ); }; }, []);
  return z;
}

const opt = (tz: string) => (tz ? { timeZone: tz } : {});

/** "GMT+7", "GMT-3:30", "GMT" untuk zona `tz` pada saat `d`. */
export function offsetLabel(tz: string, d = new Date()) {
  try {
    const p = new Intl.DateTimeFormat('en-US', { ...opt(tz), timeZoneName: 'shortOffset' }).formatToParts(d);
    return p.find((x) => x.type === 'timeZoneName')?.value ?? '';
  } catch { return ''; }
}

/** Menit selisih dari UTC, untuk mengurutkan hasil pencarian. */
export function offsetMinutes(tz: string, d = new Date()) {
  const m = offsetLabel(tz, d).match(/GMT([+-])(\d+)(?::(\d+))?/);
  return m ? (m[1] === '-' ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3] ?? 0)) : 0;
}

export type ClockParts = {
  time: string;
  hh: string; mm: string;
  /** Ringkas: "Sab, 5 Des 2026" (mengikuti bahasa Windows). */
  date: string;
  day: string; mon: string; year: string;
  /** Untuk tooltip: tanggal panjang + zona. */
  long: string;
};

export function clockParts(tz: string, d = new Date()): ClockParts {
  const o = opt(tz);
  const time = d.toLocaleTimeString([], { ...o, hour: '2-digit', minute: '2-digit' });
  const h24 = new Intl.DateTimeFormat([], { ...o, hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).formatToParts(d);
  const get = (parts: Intl.DateTimeFormatPart[], t: string) => parts.find((p) => p.type === t)?.value ?? '';
  const dp = new Intl.DateTimeFormat([], { ...o, day: 'numeric', month: 'short', year: 'numeric' }).formatToParts(d);
  const long = d.toLocaleDateString([], { ...o, weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
  return {
    time,
    hh: get(h24, 'hour').padStart(2, '0'),
    mm: get(h24, 'minute').padStart(2, '0'),
    date: d.toLocaleDateString([], { ...o, weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }),
    day: get(dp, 'day'),
    mon: get(dp, 'month').replace('.', ''),
    year: get(dp, 'year'),
    long: tz ? `${long} · ${cityOf(tz)} (${offsetLabel(tz, d)})` : long,
  };
}

/** Jam berdetak tiap pergantian menit, hanya saat `on`. Ikut berubah bila zona diganti. */
export function useClock(on: boolean) {
  const tz = useZone();
  const [parts, setParts] = useState(() => clockParts(tz));
  useEffect(() => {
    setParts(clockParts(tz));
    if (!on) return;
    let t: number;
    const tick = () => {
      setParts(clockParts(tz));
      t = window.setTimeout(tick, 60_000 - (Date.now() % 60_000) + 50);
    };
    tick();
    return () => clearTimeout(t);
  }, [on, tz]);
  return parts;
}

// ---------------------------------------------------------------- Pencarian zona

/** "America/Argentina/Buenos_Aires" -> "Buenos Aires". */
export const cityOf = (tz: string) => (tz.split('/').pop() ?? tz).replace(/_/g, ' ');
export const regionOf = (tz: string) => tz.split('/').slice(0, -1).join(' / ').replace(/_/g, ' ');

/**
 * Nama negara/daerah & singkatan populer -> zona IANA. Nama zona sendiri sudah memuat kota besar,
 * tabel ini menambah pencarian per negara (mis. "indonesia", "jepang") dan singkatan (WIB, PST).
 */
const ALIASES: Record<string, string> = {
  'Asia/Jakarta': 'indonesia wib jawa sumatra bandung surabaya semarang yogyakarta medan palembang',
  'Asia/Pontianak': 'indonesia wib kalimantan barat',
  'Asia/Makassar': 'indonesia wita bali denpasar sulawesi makassar balikpapan lombok ntb ntt kupang',
  'Asia/Jayapura': 'indonesia wit papua maluku ambon',
  'Asia/Singapore': 'singapura singapore sgt',
  'Asia/Kuala_Lumpur': 'malaysia kl myt',
  'Asia/Bangkok': 'thailand ict',
  'Asia/Ho_Chi_Minh': 'vietnam saigon hanoi',
  'Asia/Manila': 'filipina philippines pht',
  'Asia/Tokyo': 'jepang japan jst osaka kyoto',
  'Asia/Seoul': 'korea selatan south korea kst',
  'Asia/Shanghai': 'china tiongkok beijing cst',
  'Asia/Hong_Kong': 'hong kong hkt',
  'Asia/Taipei': 'taiwan',
  'Asia/Kolkata': 'india ist mumbai delhi new delhi bangalore calcutta',
  'Asia/Karachi': 'pakistan pkt',
  'Asia/Dubai': 'uni emirat arab uae emirates gst abu dhabi',
  'Asia/Riyadh': 'arab saudi saudi arabia mekkah makkah madinah ast',
  'Asia/Tehran': 'iran',
  'Asia/Jerusalem': 'israel palestina',
  'Europe/Istanbul': 'turki turkey',
  'Europe/London': 'inggris uk united kingdom britain gmt bst',
  'Europe/Paris': 'prancis france cet',
  'Europe/Berlin': 'jerman germany cet',
  'Europe/Amsterdam': 'belanda netherlands',
  'Europe/Madrid': 'spanyol spain',
  'Europe/Rome': 'italia italy',
  'Europe/Moscow': 'rusia russia msk',
  'Africa/Cairo': 'mesir egypt',
  'Africa/Lagos': 'nigeria',
  'Africa/Johannesburg': 'afrika selatan south africa',
  'America/New_York': 'amerika serikat usa us est eastern washington boston miami',
  'America/Chicago': 'amerika serikat usa us cst central texas dallas houston',
  'America/Denver': 'amerika serikat usa us mst mountain',
  'America/Los_Angeles': 'amerika serikat usa us pst pacific california san francisco seattle',
  'America/Anchorage': 'alaska',
  'Pacific/Honolulu': 'hawaii',
  'America/Toronto': 'kanada canada',
  'America/Vancouver': 'kanada canada',
  'America/Mexico_City': 'meksiko mexico',
  'America/Sao_Paulo': 'brasil brazil',
  'America/Argentina/Buenos_Aires': 'argentina',
  'Australia/Sydney': 'australia aest melbourne canberra',
  'Australia/Perth': 'australia awst',
  'Pacific/Auckland': 'selandia baru new zealand nzst',
  'UTC': 'utc gmt universal koordinat',
};

let ALL: string[] | null = null;
export function allZones(): string[] {
  if (ALL) return ALL;
  let list: string[] = [];
  try { list = (Intl as any).supportedValuesOf?.('timeZone') ?? []; } catch { /* WebView lama */ }
  if (!list.length) list = Object.keys(ALIASES);
  ALL = Array.from(new Set([...list, 'UTC']));
  return ALL;
}

const norm = (s: string) => s.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[_/]/g, ' ');

/** Cari zona menurut kota, negara, singkatan, atau offset ("gmt+7", "+7"). */
export function searchZones(q: string, limit = 8): string[] {
  const query = norm(q.trim());
  if (!query) return [];
  const off = query.match(/^(?:gmt|utc)?\s*([+-])\s*(\d{1,2})(?::?(\d{2}))?$/);
  const now = new Date();
  const scored: Array<[number, string]> = [];
  for (const tz of allZones()) {
    let score = -1;
    if (off) {
      const want = (off[1] === '-' ? -1 : 1) * (Number(off[2]) * 60 + Number(off[3] ?? 0));
      if (offsetMinutes(tz, now) === want) score = 1;
    } else {
      const city = norm(cityOf(tz));
      const hay = `${norm(tz)} ${ALIASES[tz] ?? ''}`;
      if (city === query) score = 4;
      else if (city.startsWith(query)) score = 3;
      else if ((ALIASES[tz] ?? '').split(' ').includes(query)) score = 3;
      else if (hay.includes(query)) score = 1;
    }
    if (score > 0) scored.push([score + (ALIASES[tz] ? 0.5 : 0), tz]);
  }
  return scored.sort((a, b) => b[0] - a[0] || a[1].localeCompare(b[1])).slice(0, limit).map((x) => x[1]);
}
