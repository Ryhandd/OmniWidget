import { useEffect, useState } from 'preact/hooks';
import { listen } from '@tauri-apps/api/event';
import { bridge } from './bridge';

/** Sisi layar tempat widget menempel. Tidak ada posisi bebas. */
export type Edge = 'top' | 'right' | 'bottom' | 'left';
/** floating = pulau berjarak dari tepi; anchored = menempel rapat ke tepi layar. */
export type DockLayout = 'floating' | 'anchored';
export type Dock = { edge: Edge; layout: DockLayout };

const EDGES: Edge[] = ['top', 'right', 'bottom', 'left'];
const KEY = 'omniwidget.dock';

export const isEdge = (v: unknown): v is Edge => EDGES.includes(v as Edge);
export const isVertical = (e: Edge) => e === 'left' || e === 'right';

function readCache(): Dock {
  try {
    const d = JSON.parse(localStorage.getItem(KEY) ?? '{}');
    return { edge: isEdge(d.edge) ? d.edge : 'top', layout: d.layout === 'anchored' ? 'anchored' : 'floating' };
  } catch {
    return { edge: 'top', layout: 'floating' };
  }
}

let current: Dock = readCache();
const subs = new Set<(d: Dock) => void>();

/** Atribut di <html> menggerakkan seluruh tata letak CSS (lihat base.css). */
function paint(d: Dock) {
  const r = document.documentElement;
  r.dataset.edge = d.edge;
  r.dataset.layout = d.layout;
}

function set(d: Dock) {
  if (d.edge === current.edge && d.layout === current.layout) return;
  current = d;
  paint(d);
  try { localStorage.setItem(KEY, JSON.stringify(d)); } catch { /* abaikan */ }
  subs.forEach((f) => f(d));
}

const normalize = (d: { edge?: string; layout?: string }): Dock => ({
  edge: isEdge(d.edge) ? d.edge : current.edge,
  layout: d.layout === 'anchored' || d.layout === 'floating' ? d.layout : current.layout,
});

/** Dipanggil sekali saat startup: cat dari cache (tanpa kedip), lalu sinkron dengan Rust. */
export function startDock() {
  paint(current);
  bridge.invoke<Dock>('window_get_dock').then((d) => set(normalize(d))).catch(() => {});
  listen<Dock>('shell://dock', (e) => set(normalize(e.payload))).catch(() => {});
}

export function getDock() { return current; }

/** Pindah sisi dan/atau gaya. Rust menyimpan, mengukur ulang, lalu menempelkan jendela. */
export function setDock(patch: Partial<Dock>) {
  const next = { ...current, ...patch };
  set(next);
  return bridge.invoke<Dock>('window_set_dock', patch).then((d) => set(normalize(d))).catch(() => {});
}

export function useDock() {
  const [d, setD] = useState(current);
  useEffect(() => {
    subs.add(setD);
    setD(current);
    return () => { subs.delete(setD); };
  }, []);
  return d;
}
