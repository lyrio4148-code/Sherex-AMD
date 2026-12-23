/**
 * SHEREXXX 3.0.28: the Appearance page. The colours (theme and accent) are the launcher's config, shared with the menus
 * over the game (F9, F10); the rest of the look (glow, brand mark, corners, spacing, animations) is this launcher's own
 * and stays in its storage. Every surface takes its colour from the theme's tokens: nothing keeps the orange once another
 * colour is picked.
 */
import { invoke } from '@tauri-apps/api/core'
import { icons } from './controls'
import { beatOf, coloursOf, MINE, MOVES, type MoveId, readMine, renderColours, setColours, SPEEDS } from './cores'
import { t } from './i18n'
import { contrastInkForHex, detectActivePreset, getPreset, PALETTE_PRESETS, resolveEffectiveTokens } from './palette'
import type { PresetId, Theme } from './types'

export interface Look {
  glow: 'strong' | 'soft' | 'off'
  brand: boolean
  corners: 'round' | 'square'
  density: 'normal' | 'compact'
  motion: boolean
  /** F9 and F10 wear the moving colours, the glow and the corners; off, only the theme and its still colour. */
  f9: boolean
  /** Colours that move (cores.ts), their speed and the player's own three. */
  move: MoveId
  speed: number
  mine: [string, string, string]
}

const KEY = 'sherex.look'
export const DEFAULT_LOOK: Look = { glow: 'soft', brand: true, corners: 'round', density: 'normal', motion: true, f9: true, move: 'off', speed: 5, mine: MINE }

function readLook(): Look {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Look>
    return {
      glow: saved.glow === 'strong' || saved.glow === 'off' ? saved.glow : 'soft',
      brand: saved.brand !== false,
      corners: saved.corners === 'square' ? 'square' : 'round',
      density: saved.density === 'compact' ? 'compact' : 'normal',
      motion: saved.motion !== false,
      f9: saved.f9 !== false,
      move: MOVES.some(m => m.id === saved.move) ? (saved.move as MoveId) : 'off',
      speed: Math.min(SPEEDS, Math.max(1, Math.round(Number(saved.speed) || 5))),
      mine: readMine(saved.mine),
    }
  } catch {
    return { ...DEFAULT_LOOK }
  }
}

export let look = readLook()

export function applyLook(): void {
  const root = document.documentElement
  root.dataset.glow = look.glow
  root.dataset.corners = look.corners
  root.dataset.density = look.density
  root.toggleAttribute('data-no-brand', !look.brand)
  root.toggleAttribute('data-no-motion', !look.motion)
  setColours(look)
  window.clearTimeout(f9Timer)
  f9Timer = window.setTimeout(tellF9, 150)
}

let f9Timer = 0

/** Hands the look to F9 and F10, that read it again also with the game open (`f9look.rs`). A slider being dragged sends one. */
function tellF9(): void {
  const move = MOVES.find(m => m.id === look.move) ?? MOVES[0]
  const sent = {
    on: look.f9,
    colours: coloursOf(look.move, look.mine),
    beat: beatOf(move, look.speed),
    hold: move.hold,
    glow: look.glow,
    corners: look.corners,
  }
  void invoke('overlay_look', { look: sent }).catch(error => console.warn('F9/F10:', error))
}

export function setLook(change: Partial<Look>): void {
  look = { ...look, ...change }
  try {
    localStorage.setItem(KEY, JSON.stringify(look))
  } catch {
    // no storage: the look lasts for this session
  }
  applyLook()
}

/** The accents to pick from; the first is Sherex's own. */
export const ACCENTS: [string, string, string][] = [
  ['#f97316', 'Sherex orange', 'Laranja Sherex'],
  ['#ff4848', 'Red', 'Vermelho'],
  ['#fbbf24', 'Yellow', 'Amarelo'],
  ['#4ade80', 'Green', 'Verde'],
  ['#22d3ee', 'Cyan', 'Ciano'],
  ['#5b8cff', 'Blue', 'Azul'],
  ['#a78bfa', 'Purple', 'Roxo'],
  ['#f472b6', 'Pink', 'Rosa'],
]

const THEME_TEXT: Record<PresetId, [string, string, string, string]> = {
  ember: ['Sherex', 'Black and orange', 'Sherex', 'Preto e laranja'],
  obsidian: ['Obsidian', 'Matte black and white', 'Obsidiana', 'Preto fosco e branco'],
  ink: ['Ink', 'Pure black, high contrast', 'Nanquim', 'Preto puro, contraste alto'],
  zinc: ['Zinc', 'Cool dark gray', 'Zinco', 'Cinza escuro frio'],
  paper: ['Paper', 'Warm white', 'Papel', 'Branco quente'],
  chalk: ['Chalk', 'Light gray', 'Giz', 'Cinza claro'],
  pulso: ['Pulso', 'White and black, red X', 'Pulso', 'Branco e preto, X vermelho'],
}

export function themeName(id: PresetId): string {
  const [en, , pt] = THEME_TEXT[id]
  return t(en, pt)
}

export function themeTagline(id: PresetId): string {
  const [, en, , pt] = THEME_TEXT[id]
  return t(en, pt)
}

/** `theme` with the accent `hex` (null: the theme's own), its text readable on it. */
export function withAccent(theme: Theme, hex: string | null): Theme {
  const colors = { ...theme.colors }
  if (hex === null) {
    const own = getPreset(detectActivePreset(theme))
    if (detectActivePreset(theme) === 'ink') {
      colors.accent = own.tokens.accent
      colors['accent-fg'] = own.tokens['accent-fg']
    } else {
      delete colors.accent
      delete colors['accent-fg']
    }
  } else {
    colors.accent = hex.toLowerCase()
    colors['accent-fg'] = contrastInkForHex(hex)
  }
  return { ...theme, colors }
}

/** What was typed as `#rrggbb` (with or without the #, or in the short form); nothing while it is not a colour yet. */
export function typedColour(text: string): string | undefined {
  const digits = text.trim().replace(/^#/, '').toLowerCase()
  if (/^[0-9a-f]{6}$/.test(digits)) return `#${digits}`
  return /^[0-9a-f]{3}$/.test(digits) ? `#${[...digits].map(d => d + d).join('')}` : undefined
}

function row(label: string, desc: string, control: string): string {
  return `
    <div class="setting-row">
      <div class="setting-info">
        <div class="setting-label-row"><span class="setting-label">${label}</span></div>
        <p class="setting-desc">${desc}</p>
      </div>
      <div class="setting-control-cell">${control}</div>
    </div>`
}

function choices(key: keyof Look, list: [string, string][]): string {
  return `<div class="segmented" role="radiogroup">${list
    .map(([value, label]) => `<button type="button" class="seg-btn" data-look="${key}" data-look-value="${value}" aria-pressed="${String(look[key]) === value}">${label}</button>`)
    .join('')}</div>`
}

function toggle(key: 'brand' | 'motion' | 'f9', label: string): string {
  return `<label class="switch"><input type="checkbox" data-look-toggle="${key}" aria-label="${label}"${look[key] ? ' checked' : ''}><span class="switch-track"></span></label>`
}

export function renderAppearance(theme: Theme, uiScale: string): string {
  const active = detectActivePreset(theme)
  const tokens = resolveEffectiveTokens(theme)
  const own = getPreset(active).tokens.accent
  const accent = tokens.accent
  const known = ACCENTS.some(([hex]) => hex === accent)
  const swatches = ACCENTS.map(([hex, en, pt]) => {
    const name = t(en, pt)
    return `<button type="button" class="accent-dot" data-accent="${hex}" style="--dot:${hex}" aria-pressed="${hex === accent}" title="${name}" aria-label="${name}">${icons.check}</button>`
  }).join('')
  const ownDot = ACCENTS.some(([hex]) => hex === own)
    ? ''
    : `<button type="button" class="accent-dot" data-accent="own" style="--dot:${own}" aria-pressed="${own === accent}" title="${t("The theme's own", 'A do tema')}" aria-label="${t("The theme's own", 'A do tema')}">${icons.check}</button>`
  const themes = PALETTE_PRESETS.map(p => {
    const c = p.tokens
    return `
      <button type="button" class="theme-card" data-preset="${p.id}" aria-pressed="${p.id === active}">
        <span class="theme-mini" aria-hidden="true" style="--m-bg:${c.bg};--m-page:${c['bg-elevated']};--m-card:${c.surface};--m-fg:${c.fg};--m-accent:${p.id === active ? accent : c.accent}">
          <i class="m-rail"></i><i class="m-line a"></i><i class="m-line b"></i><i class="m-btn"></i>
        </span>
        <span class="theme-card-text"><strong>${themeName(p.id)}</strong><small>${themeTagline(p.id)}</small></span>
      </button>`
  }).join('')
  return `
    <div class="look-page" data-no-i18n>
      <section class="adv-section">
        <h3 class="adv-section-title">${t('Colour', 'Cor')}</h3>
        <div class="flat-rows look-colour">
          <p class="setting-desc">${t(
            'Changes the buttons, the glow and the menus over the game (F9 and F10).',
            'Muda os botões, o brilho e também os menus por cima do jogo (F9 e F10).',
          )}</p>
          <div class="accent-row">
            ${ownDot}${swatches}
            <label class="accent-dot custom" title="${t('Pick any colour', 'Escolher qualquer cor')}" data-on="${!known && accent !== own}" style="--dot:${accent}">
              <input type="color" id="accent-custom" value="${accent}" aria-label="${t('Pick any colour', 'Escolher qualquer cor')}">
              <span>${icons.palette}</span>
            </label>
            <label class="accent-code"><span>${t('Code', 'Código')}</span><input type="text" class="input" id="accent-hex" value="${accent}" maxlength="7" pattern="#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6})" spellcheck="false" autocomplete="off"></label>
          </div>
        </div>
      </section>
      <section class="adv-section">
        <h3 class="adv-section-title">${t('Colours that move', 'Cores em movimento')}</h3>
        <p class="setting-desc">${t('The logo, the buttons and the glow change together.', 'A logo, os botões e o brilho mudam juntos.')}</p>
        <div id="look-moves">${renderColours(look, accent)}</div>
      </section>
      <section class="adv-section">
        <h3 class="adv-section-title">${t('Theme', 'Tema')}</h3>
        <div class="theme-cards">${themes}</div>
      </section>
      <section class="adv-section">
        <h3 class="adv-section-title">${t('Look', 'Visual')}</h3>
        <div class="flat-rows">
          ${row(t('Glow at the corners', 'Brilho nos cantos'), t('Follows the colour you picked.', 'Segue a cor que você escolheu.'), choices('glow', [['strong', t('Strong', 'Forte')], ['soft', t('Soft', 'Suave')], ['off', t('Off', 'Desligado')]]))}
          ${row(t('SHEREXXX in the background', 'SHEREXXX no fundo'), t('The big name behind the page title.', 'O nome grande atrás do título da página.'), toggle('brand', t('SHEREXXX in the background', 'SHEREXXX no fundo')))}
          ${row(t('Corners', 'Cantos'), t('Of the buttons and boxes.', 'Dos botões e das caixas.'), choices('corners', [['round', t('Round', 'Redondos')], ['square', t('Straight', 'Retos')]]))}
          ${row(t('Spacing', 'Espaço'), t('Compact shows more on the screen at once.', 'O compacto mostra mais coisa de uma vez.'), choices('density', [['normal', t('Comfortable', 'Confortável')], ['compact', t('Compact', 'Compacto')]]))}
          ${row(t('Animations', 'Animações'), t('They always stop while you play.', 'Elas sempre param enquanto você joga.'), toggle('motion', t('Animations', 'Animações')))}
          ${row(t('Effects in F9 and F10', 'Efeitos no F9 e no F10'), t('The colours, the glow and the corners in the panels over the game too, even with it open. Off, only the still colour.', 'As cores, o brilho e os cantos também nos painéis por cima do jogo, até com ele aberto. Desligado, fica só a cor parada.'), toggle('f9', t('Effects in F9 and F10', 'Efeitos no F9 e no F10')))}
          ${row(t('Interface size', 'Tamanho da interface'), t('Automatic grows with the window.', 'O automático acompanha o tamanho da janela.'), uiScale)}
        </div>
      </section>
      <section class="adv-section">
        <div class="look-foot">
          <button type="button" class="btn sm" id="palette-trigger" data-action="open-palette" aria-haspopup="dialog" aria-controls="palette-drawer">${icons.palette}<span>${t('Adjust each colour', 'Ajustar cada cor')}</span></button>
          <button type="button" class="btn sm" data-action="look-reset">${icons.revert}<span>${t('Back to the Sherex look', 'Voltar ao visual do Sherex')}</span></button>
        </div>
      </section>
    </div>`
}

const COLOUR: Record<string, string> = {
  bg: 'Fundo', 'bg-elevated': 'Fundo das janelas', surface: 'Caixas', 'surface-hover': 'Caixa com o mouse em cima', border: 'Linhas',
  'border-strong': 'Linhas fortes', fg: 'Texto', 'fg-muted': 'Texto secundário', 'fg-subtle': 'Texto apagado', accent: 'Cor principal',
  'accent-fg': 'Texto sobre a cor principal', ok: 'Tudo certo', warn: 'Aviso', danger: 'Erro',
}

/** What a colour paints, in the language shown. */
export function colourName(key: string, label: string): string {
  return t(label, COLOUR[key] ?? label)
}
