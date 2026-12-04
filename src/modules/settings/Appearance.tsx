import { useState } from 'preact/hooks';
import { setDock, useDock, type DockLayout, type Edge } from '../../core/dock';
import { THEMES, applyTheme } from '../../themes/theme';
import {
  ACCENTS, MIN_OPACITY, TOKENS, currentHex, readAppearance, saveAppearance,
  type Appearance, type TokenId,
} from '../../themes/appearance';

const EDGE_LABEL: Record<Edge, string> = { top: 'Atas', right: 'Kanan', bottom: 'Bawah', left: 'Kiri' };
const LAYOUTS: Array<{ id: DockLayout; name: string; hint: string }> = [
  { id: 'floating', name: 'Floating island', hint: 'Mengambang dengan jarak dari tepi, sudut bulat penuh.' },
  { id: 'anchored', name: 'Anchored', hint: 'Menempel rapat ke tepi layar seperti bagian dari sistem.' },
];

/** Ikon kecil gaya tampilan: layar dengan pulau mengambang / menempel. */
function LayoutGlyph({ id }: { id: DockLayout }) {
  return (
    <svg class="look__glyph" viewBox="0 0 28 18" aria-hidden="true">
      <rect x="0.5" y="0.5" width="27" height="17" rx="3" />
      {id === 'floating' ? <rect class="on" x="9" y="2.5" width="10" height="3.5" rx="1.75" /> : <path class="on" d="M8 1h12v3.2a1.6 1.6 0 0 1-1.6 1.6H9.6A1.6 1.6 0 0 1 8 4.2z" />}
    </svg>
  );
}

/** Pemilih posisi: miniatur layar dengan empat sisi yang bisa diklik. */
function EdgePicker({ edge, layout, onPick }: { edge: Edge; layout: DockLayout; onPick: (e: Edge) => void }) {
  return (
    <div class="edgepick" data-layout={layout} role="radiogroup" aria-label="Posisi widget">
      <div class="edgepick__screen" aria-hidden="true"><i /></div>
      {(['top', 'right', 'bottom', 'left'] as Edge[]).map((e) => (
        <button
          key={e}
          type="button"
          role="radio"
          aria-checked={edge === e}
          class={`edgepick__slot edgepick__slot--${e}`}
          title={EDGE_LABEL[e]}
          aria-label={`Tempel di ${EDGE_LABEL[e].toLowerCase()}`}
          onClick={() => onPick(e)}
        />
      ))}
      <span class="edgepick__label">{EDGE_LABEL[edge]}</span>
    </div>
  );
}

export function AppearanceSection() {
  const dock = useDock();
  const [theme, setTheme] = useState(document.documentElement.dataset.theme ?? 'default');
  const [look, setLook] = useState<Appearance>(readAppearance);
  const [allColors, setAllColors] = useState(false);
  // Naik setiap tema berganti agar color picker membaca ulang nilai token yang berlaku.
  const [, setRev] = useState(0);

  const update = (next: Appearance) => { setLook(next); saveAppearance(next); };
  const setColor = (id: TokenId, v: string) => update({ ...look, colors: { ...look.colors, [id]: v } });

  const pickTheme = async (id: string) => {
    setTheme(id);
    // Tema baru = warna tema itu sendiri; opacity pilihan pengguna tetap dipertahankan.
    update({ ...look, colors: {} });
    await applyTheme(id);
    setRev((r) => r + 1);
  };

  const resetColors = () => { update({ colors: {}, opacity: 1 }); setRev((r) => r + 1); };
  const customized = Object.keys(look.colors).length > 0 || look.opacity < 1;
  const accentNow = look.colors.accent ?? currentHex('accent');
  const groups = ['Dasar', 'Teks', 'Aksen'] as const;

  return (
    <>
      <section>
        <h4>Gaya tampilan</h4>
        <div class="seg seg--tall" role="radiogroup" aria-label="Gaya tampilan">
          {LAYOUTS.map((l) => (
            <button key={l.id} type="button" role="radio" aria-checked={dock.layout === l.id} aria-pressed={dock.layout === l.id} onClick={() => setDock({ layout: l.id })}>
              <LayoutGlyph id={l.id} />
              <span>{l.name}</span>
            </button>
          ))}
        </div>
        <div class="set__note muted">{LAYOUTS.find((l) => l.id === dock.layout)?.hint}</div>
      </section>

      <section>
        <h4>Posisi</h4>
        <div class="set__pos">
          <EdgePicker edge={dock.edge} layout={dock.layout} onPick={(e) => setDock({ edge: e })} />
          <div class="set__note muted">
            Widget selalu menempel di tengah salah satu sisi. Menyeret widget memindahkannya ke sisi terdekat,
            tidak bisa diletakkan bebas.
          </div>
        </div>
      </section>

      <section>
        <h4>Tema</h4>
        <div class="themes" role="radiogroup" aria-label="Tema">
          {Object.entries(THEMES).map(([id, t]) => (
            <button key={id} type="button" role="radio" aria-checked={theme === id} class="theme" onClick={() => pickTheme(id)}>
              <span class="theme__chip" style={{ background: t.swatch[0] }} aria-hidden="true">
                <i style={{ background: t.swatch[1] }} />
                <b style={{ background: t.swatch[2] }} />
              </span>
              <span class="theme__name">{t.name}</span>
            </button>
          ))}
        </div>
      </section>

      <section>
        <div class="set__head">
          <h4>Warna & opacity</h4>
          {customized && <button type="button" class="linkbtn" onClick={resetColors}>Reset</button>}
        </div>

        <label class="set__lbl">
          <span class="set__row"><span class="grow">Opacity latar</span><output class="set__val">{Math.round(look.opacity * 100)}%</output></span>
          <input
            type="range"
            class="range"
            min={MIN_OPACITY * 100}
            max={100}
            value={Math.round(look.opacity * 100)}
            style={`--fill:${((look.opacity - MIN_OPACITY) / (1 - MIN_OPACITY)) * 100}%`}
            onInput={(e) => update({ ...look, opacity: Number((e.currentTarget as HTMLInputElement).value) / 100 })}
          />
        </label>

        <div class="set__lbl" style={{ marginTop: 12 }}>
          <span>Warna aksen</span>
          <div class="swatches" role="radiogroup" aria-label="Warna aksen">
            {ACCENTS.map((c) => (
              <button
                key={c}
                type="button"
                role="radio"
                aria-checked={accentNow.toLowerCase() === c}
                aria-label={`Aksen ${c}`}
                class="swatch"
                style={{ '--c': c } as any}
                onClick={() => setColor('accent', c)}
              />
            ))}
            <label class="swatch swatch--custom" title="Pilih warna sendiri">
              <input type="color" value={accentNow} aria-label="Warna aksen kustom" onInput={(e) => setColor('accent', (e.currentTarget as HTMLInputElement).value)} />
            </label>
          </div>
        </div>

        <button type="button" class="set__more" aria-expanded={allColors} onClick={() => setAllColors((v) => !v)}>
          <span>Semua warna</span>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
        </button>
        {allColors && (
          <div class="colors">
            {groups.map((g) => (
              <div key={g} class="colors__group">
                <span class="colors__title">{g}</span>
                {TOKENS.filter((t) => t.group === g).map((t) => (
                  <label key={t.id} class="colors__row">
                    <span class="grow">{t.label}</span>
                    {look.colors[t.id] && <i class="colors__dirty" title="Diubah" />}
                    <input
                      type="color"
                      value={look.colors[t.id] ?? currentHex(t.id)}
                      onInput={(e) => setColor(t.id, (e.currentTarget as HTMLInputElement).value)}
                    />
                  </label>
                ))}
              </div>
            ))}
          </div>
        )}
        <div class="set__note muted">Mengganti tema mengembalikan warna ke bawaan tema; opacity tetap.</div>
      </section>
    </>
  );
}
