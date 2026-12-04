// Pemutar online di dalam widget: satu <audio> untuk seluruh shell, hidup selama WebView hidup
// (tidak ikut ter-unmount saat tab berganti). Store now-playing membaca snapshot dari sini saat
// sumber musik = 'online', jadi pill, MiniPlayer, dan modul Musik bekerja tanpa kode khusus.
import type { Snapshot } from '../modules/music/logic';
import {
  audiusSearchUrl,
  audiusTrendingUrl,
  nextIndex,
  onlineKey,
  parseAudius,
  parseRadio,
  radioSearchPath,
  RADIO_MIRRORS,
  type OnlineItem,
  type RadioQuery,
  type Repeat,
} from '../modules/music/online';

const VOL_KEY = 'omniwidget.music.online.volume.v1';

let audio: HTMLAudioElement | null = null;
let queue: OnlineItem[] = [];
let index = -1;
let shuffle = false;
let repeat: Repeat = 'off';
let buffering = false;
let onChange: () => void = () => {};
let onError: (msg: string) => void = () => {};
/** Gagal berturut-turut: berhenti melompat otomatis agar tidak berputar tanpa akhir. */
let failStreak = 0;

function el(): HTMLAudioElement {
  if (audio) return audio;
  const a = new Audio();
  a.preload = 'none';
  let v = 0.8;
  try {
    const raw = Number(localStorage.getItem(VOL_KEY));
    if (localStorage.getItem(VOL_KEY) !== null && Number.isFinite(raw)) v = Math.max(0, Math.min(1, raw));
  } catch { /* abaikan */ }
  a.volume = v;
  const changed = () => onChange();
  a.addEventListener('play', changed);
  a.addEventListener('pause', changed);
  a.addEventListener('playing', () => { buffering = false; failStreak = 0; changed(); });
  a.addEventListener('waiting', () => { buffering = true; changed(); });
  a.addEventListener('loadedmetadata', changed);
  a.addEventListener('ended', () => { void step(1, true); });
  a.addEventListener('error', () => {
    buffering = false;
    const cur = queue[index];
    if (!cur || !a.src) return;
    failStreak += 1;
    onError(cur.kind === 'radio'
      ? `Stasiun "${cur.title}" sedang tidak bisa diputar. Coba stasiun lain.`
      : `Lagu "${cur.title}" tidak bisa diputar, lanjut ke berikutnya.`);
    if (cur.kind === 'track' && failStreak < 3 && queue.length > 1) void step(1, false);
    else changed();
  });
  audio = a;
  return a;
}

async function load(i: number) {
  const it = queue[i];
  if (!it) return;
  index = i;
  const a = el();
  buffering = true;
  a.src = it.streamUrl;
  onChange();
  try {
    await a.play();
  } catch (e) {
    // AbortError = diganti lagu lain sebelum sempat mulai; bukan galat bagi pengguna.
    if (!(e instanceof DOMException && e.name === 'AbortError')) {
      buffering = false;
      onChange();
    }
  }
  if (it.kind === 'radio') countRadioClick(it.id);
}

async function step(dir: 1 | -1, auto: boolean) {
  const a = el();
  // "Sebelumnya" setelah 3 detik = ulang dari awal, seperti pemutar pada umumnya.
  if (dir === -1 && !auto && a.currentTime > 3 && queue[index]?.kind === 'track') {
    a.currentTime = 0;
    return;
  }
  const n = nextIndex(queue.length, index, { dir, shuffle, repeat, auto });
  if (n === null) {
    a.pause();
    onChange();
    return;
  }
  if (n === index) {
    a.currentTime = 0;
    void a.play().catch(() => {});
    return;
  }
  await load(n);
}

async function getJson(url: string): Promise<unknown> {
  const ctl = new AbortController();
  const t = window.setTimeout(() => ctl.abort(), 12_000);
  try {
    const r = await fetch(url, { signal: ctl.signal, headers: { Accept: 'application/json' } });
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    return await r.json();
  } finally {
    window.clearTimeout(t);
  }
}

/** Radio Browser punya beberapa mirror; coba berurutan, mulai dari yang terakhir berhasil. */
let mirror = 0;
async function radioGet(path: string): Promise<unknown> {
  let last: unknown;
  for (let k = 0; k < RADIO_MIRRORS.length; k++) {
    const m = (mirror + k) % RADIO_MIRRORS.length;
    try {
      const j = await getJson(RADIO_MIRRORS[m] + path);
      mirror = m;
      return j;
    } catch (e) {
      last = e;
    }
  }
  throw last;
}

/** Hitungan klik membantu direktori Radio Browser menjaga daftar stasiun populer; tidak wajib. */
function countRadioClick(uuid: string) {
  if (!/^[0-9a-f-]{36}$/i.test(uuid)) return;
  void getJson(`${RADIO_MIRRORS[mirror]}/json/url/${uuid}`).catch(() => {});
}

function netError(e: unknown): Error {
  if (e instanceof DOMException && e.name === 'AbortError') return new Error('Server terlalu lama merespons. Coba lagi.');
  return new Error('Tidak bisa terhubung. Periksa koneksi internet lalu coba lagi.');
}

export const online = {
  /** Dipanggil sekali oleh store now-playing. */
  bind(change: () => void, error: (msg: string) => void) {
    onChange = change;
    onError = error;
  },

  async searchTracks(query: string): Promise<OnlineItem[]> {
    try {
      return parseAudius(await getJson(query.trim() ? audiusSearchUrl(query) : audiusTrendingUrl()));
    } catch (e) {
      throw netError(e);
    }
  },

  async searchRadio(q: RadioQuery): Promise<OnlineItem[]> {
    try {
      return parseRadio(await radioGet(radioSearchPath(q)));
    } catch (e) {
      throw netError(e);
    }
  },

  /** Putar `items[i]` dan jadikan `items` antrean (next/prev/acak/ulangi bergerak di dalamnya). */
  playList(items: OnlineItem[], i: number) {
    if (!items[i]) return;
    queue = items.slice();
    failStreak = 0;
    void load(i);
  },

  current(): OnlineItem | null {
    return queue[index] ?? null;
  },

  active(): boolean {
    return !!audio && !!audio.src && !!queue[index];
  },

  snapshot(): Snapshot {
    const it = queue[index];
    const a = audio;
    if (!it || !a || !a.src) {
      return {
        available: false, app: '', title: '', artist: '', album: '', playing: false,
        positionMs: 0, durationMs: 0, shuffle, repeat,
        canPlay: false, canPause: false, canNext: false, canPrev: false, canSeek: false,
        canShuffle: false, canRepeat: false, artKey: '', art: null,
      };
    }
    const track = it.kind === 'track';
    const dur = track ? (Number.isFinite(a.duration) && a.duration > 0 ? a.duration * 1000 : it.durationMs) : 0;
    const many = queue.length > 1;
    return {
      available: true,
      app: `online:${it.kind}`,
      title: it.title,
      artist: it.artist,
      album: buffering ? 'Memuat…' : it.note,
      playing: !a.paused,
      positionMs: track ? a.currentTime * 1000 : 0,
      durationMs: dur,
      shuffle,
      repeat,
      canPlay: true,
      canPause: true,
      canNext: many,
      canPrev: many || track,
      canSeek: track && dur > 0,
      canShuffle: many,
      canRepeat: track,
      artKey: onlineKey(it),
      art: it.art || null,
    };
  },

  control(action: 'toggle' | 'play' | 'pause' | 'next' | 'prev') {
    const a = el();
    if (action === 'next') return step(1, false);
    if (action === 'prev') return step(-1, false);
    const play = action === 'play' || (action === 'toggle' && a.paused);
    if (play) {
      // Radio: sambung ulang ke siaran langsung, bukan melanjutkan buffer lama.
      const it = queue[index];
      if (it?.kind === 'radio') return load(index);
      return a.play().catch(() => {});
    }
    a.pause();
    return Promise.resolve();
  },

  seek(ms: number) {
    const a = el();
    if (Number.isFinite(a.duration)) a.currentTime = Math.max(0, Math.min(a.duration, ms / 1000));
  },

  setShuffle(on: boolean) { shuffle = on; onChange(); },
  setRepeat(mode: Repeat) { repeat = mode; onChange(); },

  volume(): number {
    return el().volume;
  },

  setVolume(level: number) {
    const v = Math.max(0, Math.min(1, level));
    el().volume = v;
    try { localStorage.setItem(VOL_KEY, String(v)); } catch { /* abaikan */ }
    return v;
  },

  /** Hentikan total (mis. pengguna pindah ke sumber Spotify/YouTube Music). */
  stop() {
    if (!audio) return;
    audio.pause();
    audio.removeAttribute('src');
    audio.load();
    queue = [];
    index = -1;
    buffering = false;
    onChange();
  },
};
