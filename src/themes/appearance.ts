// Kustomisasi warna & opacity di atas tema aktif. Nilai ditulis sebagai inline style pada <html>,
// jadi selalu menang atas token tema, dan "Reset" cukup menghapus properti tersebut.

export type TokenId =
  | 'bg' | 'surface' | 'surface-2' | 'text' | 'text-dim'
  | 'accent' | 'accent-text' | 'accent-2' | 'danger' | 'border-c';

export const TOKENS: Array<{ id: TokenId; label: string; group: 'Dasar' | 'Teks' | 'Aksen' }> = [
  { id: 'bg', label: 'Latar', group: 'Dasar' },
  { id: 'surface', label: 'Kartu', group: 'Dasar' },
  { id: 'surface-2', label: 'Kartu (hover)', group: 'Dasar' },
  { id: 'border-c', label: 'Garis tepi', group: 'Dasar' },
  { id: 'text', label: 'Teks utama', group: 'Teks' },
  { id: 'text-dim', label: 'Teks redup', group: 'Teks' },
  { id: 'accent-text', label: 'Teks di aksen', group: 'Teks' },
  { id: 'accent', label: 'Aksen', group: 'Aksen' },
  { id: 'accent-2', label: 'Aksen status', group: 'Aksen' },
  { id: 'danger', label: 'Peringatan', group: 'Aksen' },
];

/** Aksen siap pakai: palet populer 2025–2026 yang tetap terbaca di latar gelap maupun terang. */
export const ACCENTS = ['#8b9dff', '#5b8def', '#22d3ee', '#34d399', '#a3e635', '#fbbf24', '#fb923c', '#f472b6', '#c084fc', '#f8fafc'];

export type Appearance = { colors: Partial<Record<TokenId, string>>; opacity: number };

const KEY = 'omniwidget.appearance';
export const DEFAULT_OPACITY = 1;
export const MIN_OPACITY = 0.35;

const HEX = /^#[0-9a-f]{6}$/i;

export function readAppearance(): Appearance {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? '{}');
    const colors: Appearance['colors'] = {};
    for (const t of TOKENS) if (typeof raw.colors?.[t.id] === 'string' && HEX.test(raw.colors[t.id])) colors[t.id] = raw.colors[t.id];
    const o = Number(raw.opacity);
    return { colors, opacity: Number.isFinite(o) ? Math.min(1, Math.max(MIN_OPACITY, o)) : DEFAULT_OPACITY };
  } catch {
    return { colors: {}, opacity: DEFAULT_OPACITY };
  }
}

/** Kecerahan relatif (WCAG) untuk memilih teks hitam/putih di atas aksen. */
function luminance(hex: string) {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}
export const readableOn = (hex: string) => (luminance(hex) > 0.4 ? '#0b0c0f' : '#ffffff');

export function applyAppearance(a: Appearance) {
  const s = document.documentElement.style;
  for (const t of TOKENS) {
    const v = a.colors[t.id];
    if (v) s.setProperty(`--${t.id}`, v);
    else s.removeProperty(`--${t.id}`);
  }
  // Turunan aksen ikut berubah agar sorotan/tab aktif senada dengan aksen pilihan.
  if (a.colors.accent) s.setProperty('--accent-soft', `color-mix(in srgb, ${a.colors.accent} 18%, transparent)`);
  else s.removeProperty('--accent-soft');
  if (a.colors.accent && !a.colors['accent-text']) s.setProperty('--accent-text', readableOn(a.colors.accent));
  s.setProperty('--alpha', String(a.opacity));
}

export function saveAppearance(a: Appearance) {
  applyAppearance(a);
  try { localStorage.setItem(KEY, JSON.stringify(a)); } catch { /* abaikan */ }
}

export function loadAppearance() {
  applyAppearance(readAppearance());
}

/** Nilai token yang sedang berlaku (tema + kustom) sebagai #rrggbb, untuk mengisi color picker. */
export function currentHex(id: TokenId): string {
  const raw = getComputedStyle(document.documentElement).getPropertyValue(`--${id}`).trim();
  return toHex(raw) ?? '#000000';
}

let ctx: CanvasRenderingContext2D | null = null;
export function toHex(color: string): string | null {
  if (!color) return null;
  if (HEX.test(color)) return color.toLowerCase();
  ctx ??= document.createElement('canvas').getContext('2d');
  if (!ctx) return null;
  ctx.fillStyle = '#000';
  ctx.fillStyle = color;
  const v = String(ctx.fillStyle);
  if (HEX.test(v)) return v.toLowerCase();
  const m = v.match(/rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)/);
  if (!m) return null;
  return '#' + m.slice(1, 4).map((n) => Number(n).toString(16).padStart(2, '0')).join('');
}
