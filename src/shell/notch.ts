import type { Edge } from '../core/dock';

/** Lebar lengkung "flare" yang menyambungkan notch ke tepi layar (gaya Anchored). */
export const FLARE = 12;
/** Radius sudut luar notch saat ciut dan saat mekar. */
const R_PILL = 14;
const R_OPEN = 22;

type Shape = {
  /** Ukuran jendela (CSS px). */
  w: number; h: number;
  edge: Edge;
  /** Panjang badan pill (tanpa flare) dan ketebalannya. */
  len: number; thick: number;
  open: boolean;
};

/**
 * clip-path `path()` untuk gaya Anchored: badan notch menempel ke sisi layar, dua sudut luar
 * membulat, dan dua lengkung cekung (flare) di pangkalnya agar menyatu dengan tepi layar seperti
 * notch perangkat keras. Struktur perintah sama untuk ciut & mekar, jadi CSS bisa menganimasikannya.
 *
 * Dihitung di bingkai kanonik "atas" (u = sepanjang tepi, v = jarak dari tepi), lalu dipetakan.
 */
export function notchPath({ w, h, edge, len, thick, open }: Shape): string {
  const vertical = edge === 'left' || edge === 'right';
  const along = vertical ? h : w;
  const deep = vertical ? w : h;
  const F = FLARE;
  const a = open ? F : Math.max(F, (along - len) / 2);
  const b = open ? along - F : Math.min(along - F, a + len);
  const d = open ? deep : Math.min(deep, thick);
  const r = Math.max(0, Math.min(open ? R_OPEN : R_PILL, d / 2, (b - a) / 2));

  // Pemetaan bingkai kanonik -> jendela. Bawah & kiri adalah pencerminan: arah sapuan busur dibalik.
  const map = (u: number, v: number): [number, number] => {
    switch (edge) {
      case 'bottom': return [u, h - v];
      case 'left': return [v, u];
      case 'right': return [w - v, u];
      default: return [u, v];
    }
  };
  const flip = edge === 'bottom' || edge === 'left';
  const sw = (s: 0 | 1) => (flip ? 1 - s : s);
  const P = (u: number, v: number) => map(u, v).map((n) => +n.toFixed(2)).join(' ');
  const A = (rad: number, s: 0 | 1, u: number, v: number) => `A ${rad} ${rad} 0 0 ${sw(s)} ${P(u, v)}`;

  return `path('${[
    `M ${P(a - F, 0)}`,
    A(F, 1, a, F),
    `L ${P(a, d - r)}`,
    A(r, 0, a + r, d),
    `L ${P(b - r, d)}`,
    A(r, 0, b, d - r),
    `L ${P(b, F)}`,
    A(F, 1, b + F, 0),
    'Z',
  ].join(' ')}')`;
}
