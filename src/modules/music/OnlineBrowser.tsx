import { useEffect, useState } from 'preact/hooks';
import { music, useNowPlaying } from '../../core/nowplaying';
import { online } from '../../core/online';
import { fmtTime } from './logic';
import type { OnlineItem } from './online';
import { NoteIcon, RadioIcon, SearchIcon } from './icons';

type Tab = 'track' | 'radio';
type Scope = 'ID' | '';
type Result = { key: string; items: OnlineItem[] };

// Hasil terakhir disimpan di luar komponen: pindah tab/modul tidak memuat ulang daftar.
const cache = new Map<string, OnlineItem[]>();
let lastTab: Tab = 'track';
let lastQuery: Record<Tab, string> = { track: '', radio: '' };
let lastScope: Scope = 'ID';

const keyOf = (tab: Tab, q: string, scope: Scope) => `${tab}|${scope}|${q.trim().toLowerCase()}`;

/** Penjelajah lagu Audius & radio internet; klik satu baris untuk memutarnya langsung di widget. */
export function OnlineBrowser() {
  useNowPlaying(); // render ulang saat lagu berganti (sorotan baris aktif)
  const [tab, setTab] = useState<Tab>(lastTab);
  const [input, setInput] = useState(lastQuery[lastTab]);
  const [scope, setScope] = useState<Scope>(lastScope);
  const [res, setRes] = useState<Result | null>(() => {
    const k = keyOf(lastTab, lastQuery[lastTab], lastScope);
    return cache.has(k) ? { key: k, items: cache.get(k)! } : null;
  });
  const [loading, setLoading] = useState(false);
  const [err, setErr] = useState('');

  const run = async (t: Tab, q: string, sc: Scope, force = false) => {
    const k = keyOf(t, q, sc);
    lastTab = t;
    lastQuery = { ...lastQuery, [t]: q };
    lastScope = sc;
    if (!force && cache.has(k)) {
      setRes({ key: k, items: cache.get(k)! });
      setErr('');
      return;
    }
    setLoading(true);
    setErr('');
    try {
      const items = t === 'track'
        ? await online.searchTracks(q)
        : await online.searchRadio({ name: q, countryCode: sc || undefined });
      cache.set(k, items);
      // Abaikan jawaban basi bila pengguna sudah pindah tab/pencarian.
      if (keyOf(lastTab, lastQuery[lastTab], lastScope) === k) setRes({ key: k, items });
    } catch (e) {
      setErr(e instanceof Error ? e.message : 'Gagal memuat.');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (!res) void run(tab, input, scope);
    // Hanya saat pertama kali tampil; selanjutnya dipicu oleh aksi pengguna.
  }, []);

  const pickTab = (t: Tab) => {
    if (t === tab) return;
    setTab(t);
    setInput(lastQuery[t]);
    setRes(null);
    void run(t, lastQuery[t], scope);
  };

  const pickScope = (sc: Scope) => {
    setScope(sc);
    void run('radio', input, sc);
  };

  const submit = (e: Event) => {
    e.preventDefault();
    void run(tab, input, scope);
  };

  const cur = online.current();
  const items = res?.items ?? [];
  const q = (lastQuery[tab] || '').trim();
  const heading = tab === 'track'
    ? (q ? `Lagu untuk "${q}"` : 'Trending di Audius')
    : (q ? `Radio "${q}"${scope ? ' di Indonesia' : ''}` : scope ? 'Radio populer di Indonesia' : 'Radio populer di dunia');

  return (
    <div class="mus__online">
      <div class="mus__tabs" role="tablist" aria-label="Pemutar online">
        <button type="button" role="tab" aria-selected={tab === 'track'} class="mus__tab" onClick={() => pickTab('track')}>
          <NoteIcon /> Lagu
        </button>
        <button type="button" role="tab" aria-selected={tab === 'radio'} class="mus__tab" onClick={() => pickTab('radio')}>
          <RadioIcon /> Radio
        </button>
      </div>

      <form class="mus__addrow" onSubmit={submit} role="search">
        <input
          class="field"
          type="search"
          placeholder={tab === 'track' ? 'Cari lagu atau artis di Audius…' : 'Cari stasiun radio…'}
          value={input}
          maxLength={80}
          aria-label={tab === 'track' ? 'Cari lagu' : 'Cari radio'}
          onInput={(e) => setInput((e.currentTarget as HTMLInputElement).value)}
        />
        <button type="submit" class="mus__addbtn" title="Cari" aria-label="Cari"><SearchIcon /></button>
      </form>

      {tab === 'radio' && (
        <div class="mus__chips" role="radiogroup" aria-label="Wilayah radio">
          <button type="button" role="radio" class="mus__chip" aria-checked={scope === 'ID'} onClick={() => pickScope('ID')}>Indonesia</button>
          <button type="button" role="radio" class="mus__chip" aria-checked={scope === ''} onClick={() => pickScope('')}>Seluruh dunia</button>
        </div>
      )}

      <div class="mus__list">
        <div class="mus__listhead">
          <span>{heading}</span>
          {!loading && <button type="button" class="mus__link" onClick={() => void run(tab, lastQuery[tab], scope, true)}>Muat ulang</button>}
        </div>

        {loading && !items.length ? (
          <ul class="mus__rows" aria-busy="true">
            {[0, 1, 2, 3].map((i) => <li key={i} class="mus__skel"><i class="skel" /><i class="skel skel--short" /></li>)}
          </ul>
        ) : err ? (
          <div class="mus__list--empty">
            <p class="err">{err}</p>
            <button type="button" class="mus__link" onClick={() => void run(tab, lastQuery[tab], scope, true)}>Coba lagi</button>
          </div>
        ) : !items.length ? (
          <div class="mus__list--empty"><p>Tidak ada hasil. Coba kata kunci lain.</p></div>
        ) : (
          <ol class="mus__rows" aria-busy={loading}>
            {items.map((it, i) => {
              const current = cur?.id === it.id && cur.kind === it.kind;
              return (
                <li key={`${it.kind}-${it.id}`}>
                  <button
                    type="button"
                    class="mus__row"
                    data-current={current ? '' : undefined}
                    title={`Putar ${it.title}`}
                    onClick={() => music.playOnline(items, i)}
                  >
                    <Thumb item={it} />
                    <span class="mus__rowmeta">
                      <span class="mus__rowtitle">{it.title}</span>
                      <span class="mus__rowsub">{[it.artist, it.note].filter(Boolean).join(' · ')}</span>
                    </span>
                    <span class="mus__rowtime">
                      {it.kind === 'radio' ? <span class="mus__live">LIVE</span> : it.durationMs ? fmtTime(it.durationMs) : ''}
                    </span>
                  </button>
                </li>
              );
            })}
          </ol>
        )}
      </div>

      <p class="mus__hint">
        Diputar langsung di widget, gratis tanpa akun. Lagu dari Audius (diunggah sendiri oleh musisinya),
        radio dari direktori radio-browser.info.
      </p>
    </div>
  );
}

function Thumb({ item }: { item: OnlineItem }) {
  const [broken, setBroken] = useState(false);
  return (
    <span class="mus__thumb" aria-hidden="true">
      {item.art && !broken
        ? <img src={item.art} alt="" loading="lazy" draggable={false} onError={() => setBroken(true)} />
        : item.kind === 'radio' ? <RadioIcon /> : <NoteIcon />}
    </span>
  );
}
