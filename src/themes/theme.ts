// Hanya CSS tema aktif yang dimuat: ganti tema = ganti href <link> + atribut data-theme.
type ThemeDef = {
  name: string;
  base: 'light' | 'dark';
  /** Pratinjau di pemilih tema: [latar, kartu, aksen]. */
  swatch: [string, string, string];
  load?: () => Promise<{ default: string }>;
};

export const THEMES: Record<string, ThemeDef> = {
  default: { name: 'Midnight', base: 'dark', swatch: ['#0e0f13', '#23262e', '#8b9dff'] },
  graphite: { name: 'Graphite', base: 'dark', swatch: ['#000000', '#1d1d1f', '#f5f5f7'], load: () => import('./graphite.css?url') },
  daylight: { name: 'Daylight', base: 'light', swatch: ['#f6f7f9', '#ffffff', '#3b6cf6'], load: () => import('./daylight.css?url') },
  'glass-dark': { name: 'Glass Dark', base: 'dark', swatch: ['#14161c', '#2a2d35', '#6ea8ff'], load: () => import('./glass-dark.css?url') },
  'neo-brutalism': { name: 'Neo-Brutalism', base: 'light', swatch: ['#fff7e0', '#ffffff', '#ff5c8a'], load: () => import('./neo-brutalism.css?url') },
  retro: { name: 'Retro', base: 'dark', swatch: ['#1b1a17', '#33302a', '#ff7a00'], load: () => import('./retro.css?url') },
};

const KEY = 'omniwidget.theme';

export async function applyTheme(id: string) {
  const def = THEMES[id] ?? THEMES.default;
  const key = THEMES[id] ? id : 'default';
  const link = document.getElementById('theme-css') as HTMLLinkElement;
  if (def.load) {
    const url = (await def.load()).default;
    await new Promise<void>((res) => {
      link.onload = () => res();
      link.onerror = () => res();
      link.href = url;
    });
  } else {
    link.removeAttribute('href');
  }
  document.documentElement.dataset.theme = key;
  document.documentElement.style.colorScheme = def.base;
  // Sementara memakai localStorage; pindahkan ke storage Rust (kv) saat modul SQLite siap.
  try { localStorage.setItem(KEY, key); } catch { /* storage bisa kosong/dimatikan */ }
}

export async function loadSavedTheme() {
  let id = 'default';
  try { id = localStorage.getItem(KEY) ?? 'default'; } catch { /* abaikan */ }
  await applyTheme(id);
}
