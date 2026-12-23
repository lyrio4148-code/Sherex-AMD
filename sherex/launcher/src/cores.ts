/**
 * SHEREXXX 3.0.28: colours that move. The accent (and a second one, for the far corner's glow) walks through a list of
 * colours: the RGB wheel, three of the player's own, or one of the themes. Everything already takes its colour from
 * `--accent`, so the logo, the buttons and the glow go together. It only runs with the launcher in front and the game
 * closed; the saved accent stays as it was. F9 and F10 walk through the same colours by themselves
 * (`larp-overlay/src/look.rs` does the same sums): a change here goes there too.
 */
import { t } from './i18n'
import { contrastInkForHex, isValidHex } from './palette'

export type MoveId = 'off' | 'rgb' | 'mine' | 'vice' | 'siren' | 'sunset' | 'trio' | 'ember' | 'brasil' | 'yacht' | 'ghost' | 'robin'

interface Move {
  id: MoveId
  name: [string, string]
  about: [string, string]
  colours: string[]
  /** Seconds on each colour at the middle speed. */
  beat: number
  /** How much of the beat stays still on the colour (0: always sliding; 0.8: almost a switch). */
  hold: number
}

export const MOVES: Move[] = [
  { id: 'off', name: ['Still', 'Parada'], about: ['Only the colour above', 'Só a cor escolhida acima'], colours: [], beat: 0, hold: 0 },
  { id: 'rgb', name: ['RGB', 'RGB'], about: ['All the colours, going round', 'Todas as cores, dando a volta'], colours: ['#ff3b3b', '#ffb020', '#4ade40', '#22d3ee', '#5b7bff', '#e04bff'], beat: 1.6, hold: 0 },
  { id: 'mine', name: ['My three colours', 'As minhas três cores'], about: ['You pick them', 'Você escolhe quais'], colours: [], beat: 2.4, hold: 0.35 },
  { id: 'vice', name: ['Vice City neon', 'Neon de Vice City'], about: ['Pink, cyan and purple at night', 'Rosa, ciano e roxo da noite'], colours: ['#ff4fa3', '#22d3ee', '#a855f7'], beat: 2.6, hold: 0.3 },
  { id: 'siren', name: ['Police lights', 'Giroflex'], about: ['Red and blue, pull over', 'Vermelho e azul, encosta aí'], colours: ['#ff2b3d', '#2f6bff'], beat: 0.8, hold: 0.6 },
  { id: 'sunset', name: ['Leonida sunset', 'Pôr do sol de Leonida'], about: ['From orange to purple, slowly', 'Do laranja ao roxo, sem pressa'], colours: ['#ffb347', '#ff7a3d', '#ff4f7b', '#a05cff'], beat: 3.4, hold: 0.1 },
  { id: 'trio', name: ['Trio Elétrico', 'Trio Elétrico'], about: ['Changes on the beat, like Carnival', 'Troca na batida, igual Carnaval'], colours: ['#ff3d9a', '#ffd60a', '#22d36b', '#25a8ff', '#ff6a1f'], beat: 0.75, hold: 0.7 },
  { id: 'ember', name: ['Sherex embers', 'Brasa do Sherex'], about: ['The orange, breathing like fire', 'O laranja, respirando feito fogo'], colours: ['#f97316', '#ffa040', '#e2520c', '#ff8a1f'], beat: 1.5, hold: 0 },
  { id: 'brasil', name: ['Brazil', 'Brasil'], about: ['Green and yellow', 'Verde e amarelo'], colours: ['#19c25f', '#ffd60a'], beat: 2.4, hold: 0.35 },
  { id: 'yacht', name: ['Party on the yacht', 'Festa no iate'], about: ['The sea and the gold', 'O azul do mar e o dourado'], colours: ['#1ea7ff', '#22d3c5', '#ffc94d'], beat: 2.8, hold: 0.25 },
  { id: 'ghost', name: ['Clingy ghost', 'Espírito obsessor'], about: ['Follows you in every save', 'Segue você em todo save'], colours: ['#8b5cf6', '#59f2a7', '#6d5bff'], beat: 3, hold: 0.1 },
  { id: 'robin', name: ['Robin Hood', 'Robin Hood'], about: ['Of the weak graphics cards', 'Das placas de vídeo fracas'], colours: ['#2fae5d', '#e3b23c'], beat: 2.8, hold: 0.3 },
]

export const MINE: [string, string, string] = ['#f97316', '#ff4fa3', '#22d3ee']
export const SPEEDS = 10

/** Seconds on each colour for `speed` (1 to 10; 5 is the theme's own). Two colours never swap more than three times a
 *  second: faster than that hurts the eyes, and flashes can be dangerous for who has epilepsy. */
export function beatOf(move: Pick<Move, 'beat'>, speed: number): number {
  return Math.max(0.34, move.beat * 1.32 ** (5 - speed))
}

type Lab = [number, number, number]

function toLab(hex: string): Lab {
  const [r, g, b] = [1, 3, 5].map(i => {
    const c = Number.parseInt(hex.slice(i, i + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s]
}

function toHex([L, A, B]: Lab): string {
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3
  const rgb = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s]
  return `#${rgb
    .map(c => {
      const v = Math.min(1, Math.max(0, c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055))
      return Math.round(v * 255).toString(16).padStart(2, '0')
    })
    .join('')}`
}

/** The colour of `colours` at `turn` (1 = one colour ahead), sliding through the eye's own scale: no muddy middle. */
export function colourAt(colours: string[], turn: number, hold: number): string {
  const at = ((turn % colours.length) + colours.length) % colours.length
  const i = Math.floor(at)
  const raw = Math.max(0, (at - i - hold) / (1 - hold))
  if (raw === 0) return colours[i]
  const k = raw * raw * (3 - 2 * raw)
  const [a, b] = [toLab(colours[i]), toLab(colours[(i + 1) % colours.length])]
  return toHex([0, 1, 2].map(n => a[n] + (b[n] - a[n]) * k) as Lab)
}

export function coloursOf(id: MoveId, mine: string[]): string[] {
  return id === 'mine' ? mine : (MOVES.find(m => m.id === id)?.colours ?? [])
}

let id: MoveId = 'off'
let mine: string[] = [...MINE]
let speed = 5
let allowed: () => boolean = () => true
let back: () => void = () => {}
let turn = 0
let last = 0
let timer = 0
let pace = 80

/** Each step makes the whole page take its colour again: never more often than this, and on a page that takes long to
 *  repaint the steps space out, so that the movement stays under a tenth of one core. */
const STEP_MS = 80
const STEP_MAX_MS = 240

function step(): void {
  timer = 0
  if (id === 'off') return
  if (document.hidden || !document.hasFocus() || !allowed()) return
  const move = MOVES.find(m => m.id === id)
  const colours = coloursOf(id, mine)
  if (!move || colours.length < 2) return
  const now = performance.now()
  turn += Math.min(0.5, (now - last) / 1000) / beatOf(move, speed)
  last = now
  const root = document.documentElement.style
  const accent = colourAt(colours, turn, move.hold)
  if (root.getPropertyValue('--accent') !== accent) {
    root.setProperty('--accent', accent)
    root.setProperty('--accent-fg', contrastInkForHex(accent))
    root.setProperty('--accent-2', colourAt(colours, turn + 1, move.hold))
    void document.body.offsetWidth
    pace = Math.min(STEP_MAX_MS, Math.max(STEP_MS, (performance.now() - now) * 16))
  }
  timer = window.setTimeout(step, pace)
}

/** Goes on if it should be running and is not: the window came to the front, the game closed. */
export function wakeColours(): void {
  if (timer || id === 'off') return
  last = performance.now()
  step()
}

/** What the player picked. `still` puts the saved accent back on the page. */
export function setColours(next: { move: MoveId; speed: number; mine: string[] }): void {
  const was = id
  if (next.move !== id) turn = 0
  ;({ move: id, speed, mine } = next)
  document.documentElement.toggleAttribute('data-colour-move', id !== 'off')
  if (id === 'off') {
    window.clearTimeout(timer)
    timer = 0
    document.documentElement.style.removeProperty('--accent-2')
    if (was !== 'off') back()
  } else {
    wakeColours()
  }
}

/** `canRun`: the game is not open. `still`: paints the page with the saved colours. */
export function startColours(canRun: () => boolean, still: () => void): void {
  allowed = canRun
  back = still
  window.addEventListener('focus', wakeColours)
  document.addEventListener('visibilitychange', wakeColours)
  wakeColours()
}

export function readMine(saved: unknown): [string, string, string] {
  const list = Array.isArray(saved) ? saved : []
  return MINE.map((own, i) => (typeof list[i] === 'string' && isValidHex(list[i]) ? (list[i] as string).toLowerCase() : own)) as [string, string, string]
}

/** The colours side by side, twice: the strip walks one length and starts again without a jump. */
export function stripOf(list: string[]): string {
  return `linear-gradient(90deg, ${[...list, ...list, list[0]].join(', ')})`
}

/** The cards to pick from, the speed and the three colours; `still` is the saved accent. */
export function renderColours(now: { move: MoveId; speed: number; mine: string[] }, still: string): string {
  const cards = MOVES.map(m => {
    const list = coloursOf(m.id, now.mine)
    return `
      <button type="button" class="move-card" data-move="${m.id}" aria-pressed="${m.id === now.move}">
        <span class="move-strip" aria-hidden="true"><i style="background:${list.length ? stripOf(list) : still}"></i></span>
        <span class="theme-card-text"><strong>${t(...m.name)}</strong><small>${t(...m.about)}</small></span>
      </button>`
  }).join('')
  const pickers = now.mine
    .map((hex, i) => {
      const name = t(`Colour ${i + 1}`, `Cor ${i + 1}`)
      return `<label class="move-pick"><span class="accent-dot custom" style="--dot:${hex}" data-on="true"><input type="color" data-move-colour="${i}" value="${hex}" aria-label="${name}"></span><input type="text" class="input" data-move-code="${i}" value="${hex}" maxlength="7" spellcheck="false" autocomplete="off" aria-label="${name} (${t('code', 'código')})"></label>`
    })
    .join('')
  return `
    <div class="move-cards">${cards}</div>
    <div class="flat-rows move-rows"${now.move === 'off' ? ' hidden' : ''}>
      <div class="setting-row" id="move-mine"${now.move === 'mine' ? '' : ' hidden'}>
        <div class="setting-info">
          <div class="setting-label-row"><span class="setting-label">${t('Your colours', 'As suas cores')}</span></div>
          <p class="setting-desc">${t('Click a colour to change it, or type its code.', 'Clique numa cor para trocar, ou escreva o código dela.')}</p>
        </div>
        <div class="move-picks">${pickers}</div>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <div class="setting-label-row"><span class="setting-label">${t('Speed', 'Velocidade')}</span></div>
          <p class="setting-desc">${t('Here it stops while you play or with the launcher behind another window; in F9 and F10 it goes on.', 'Aqui para sozinho enquanto você joga ou com o launcher atrás de outra janela; no F9 e no F10 continua.')}</p>
        </div>
        <div class="setting-control-cell">
          <div class="slider-control">
            <input type="range" class="slider-input" id="move-speed" min="1" max="${SPEEDS}" step="1" value="${now.speed}" style="--fill:${((now.speed - 1) / (SPEEDS - 1)) * 100}%" aria-label="${t('Speed', 'Velocidade')}">
            <span class="slider-readout" id="move-speed-text">${now.speed}</span>
          </div>
        </div>
      </div>
    </div>`
}
