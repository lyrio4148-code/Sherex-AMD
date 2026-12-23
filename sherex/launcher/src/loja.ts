/**
 * SHEREXXX 3.0.28: the Mods page (the store, what is installed, the car radio) and the story saves of the Save page. The
 * package carries only Kerosene, its hooks and Lafy; everything else is downloaded from here, from each author's own page
 * on GitHub. The work is the launcher's (`modstore.rs`, `mods.rs`, `saves.rs`); this file only shows and asks.
 */
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { ask, esc, toast } from './avisos'
import { icons } from './controls'
import { lang, num, t } from './i18n'
import { pageEnters, slideStrip } from './rolagem'
import type {
  Config, ModInstallReport, ModItem, ModResetReport, ModsState, SavesMine, SaveSource, StoreCatalog, StoreHere, StoreMod,
  StoreProgress, StoreSave,
} from './types'

export interface Host {
  config(): Config
  saveConfig(label?: string): Promise<void>
  running(): boolean
  field(key: string): string
  lafy(): string
  /** Draws the page again if it is the one shown. */
  redraw(tab: 'Mods' | 'Saves'): void
  savesChanged(): Promise<void>
}

export type ModsView = 'store' | 'mine' | 'music'
export type SavesView = 'story' | 'pc'

let host: Host
export let modsView: ModsView = 'store'
export let savesView: SavesView = 'story'

let catalog: StoreCatalog | undefined
let here: Record<string, StoreHere> = {}
let mods: ModsState | undefined
let modsError: string | undefined
let loading = false
let busy = false
let checking = false

let category = 'all'
let search = ''
let sort: 'best' | 'stars' | 'new' | 'name' | 'small' = 'best'

/** What waits to be installed, in order; the first is being installed. */
let queue: string[] = []
const failed = new Map<string, string>()
let progress: StoreProgress | undefined

let mine: SavesMine | undefined
let saveWorking: string | null = null

const byId = (id: string): StoreMod | undefined => catalog?.mods.find(m => m.id === id)

export function startStore(it: Host): Promise<unknown> {
  host = it
  return listen<StoreProgress>('store-progress', ({ payload }) => {
    progress = payload
    drawProgress()
  })
}

const errorText = (error: unknown): string =>
  String(error) === 'game-running' ? t('Close the game first.', 'Feche o jogo antes.') : String(error)

/* ---------------------------------------------------------------------------
 * What is here
 * ------------------------------------------------------------------------ */

export async function refreshMods(): Promise<void> {
  loading = true
  modsError = undefined
  const larpExe = host.config().paths.larpExe
  try {
    catalog ??= await invoke<StoreCatalog>('store_catalog')
    ;[mods, here] = await Promise.all([
      invoke<ModsState>('mods_list', { larpExe }),
      invoke<Record<string, StoreHere>>('store_installed', { larpExe }),
    ])
  } catch (error) {
    modsError = String(error)
  } finally {
    loading = false
  }
  host.redraw('Mods')
  const badge = document.getElementById('nav-badge-mods')
  if (badge) {
    badge.hidden = modUpdates() === 0
    badge.textContent = String(modUpdates())
  }
}

/** The four the package itself carries go by their options; the co-op is an option too, once downloaded. */
function isOn(id: string): boolean {
  const launch = host.config().launch
  if (id === 'kerosene') return Boolean(launch.kerosene)
  if (id === 'lafy') return Boolean(launch.lafyMusic)
  if (!here[id]) return false
  return id === 'coop' ? Boolean(launch.coop) : here[id].enabled
}

function nameOf(id: string): string {
  if (id === 'kerosene') return 'Kerosene'
  if (id === 'lafy') return 'Lafy Music'
  return byId(id)?.name ?? id
}

/** How many of the installed mods have a newer version in the list. */
export function modUpdates(): number {
  return outdatedMods().length
}

const outdatedMods = (): StoreMod[] => (catalog?.mods ?? []).filter(outdated)

/** Looks for newer versions of the mods. The list is ours and comes apart from the launcher's own updates: only versions
 * tried against this engine are in it. */
export async function checkModUpdates(asked: boolean): Promise<void> {
  let problem: string | undefined
  try {
    if (await invoke<boolean>('store_refresh')) catalog = undefined
  } catch (error) {
    problem = errorText(error)
  }
  await refreshMods()
  const names = outdatedMods().map(mod => mod.name)
  if (names.length) {
    toast(
      names.length === 1
        ? t(`${names[0]} has a new version. It is in Mods, Installed.`, `${names[0]} tem versão nova. Está em Mods, Instalados.`)
        : t(`${names.length} of your mods have a new version. They are in Mods, Installed.`, `${names.length} dos seus mods têm versão nova. Estão em Mods, Instalados.`),
    )
  } else if (asked) {
    toast(problem ?? t('Your mods are up to date.', 'Os seus mods estão na última versão.'), Boolean(problem))
  }
}

async function work(job: () => Promise<void>): Promise<void> {
  if (busy) return
  busy = true
  host.redraw('Mods')
  try {
    await job()
  } catch (error) {
    toast(errorText(error), true)
  } finally {
    busy = false
  }
  await refreshMods()
}

async function setOn(id: string, on: boolean): Promise<void> {
  const config = host.config()
  if (id === 'kerosene' || id === 'lafy' || id === 'coop') {
    const key = id === 'lafy' ? 'lafyMusic' : id
    Object.assign(config.launch, { [key]: on })
    await host.saveConfig(`${nameOf(id)}: ${on ? t('on', 'ligado') : t('off', 'desligado')}`)
    return
  }
  const item = here[id]
  if (item) mods = await invoke<ModsState>('mods_set_enabled', { larpExe: config.paths.larpExe, id: item.id, on })
}

/* ---------------------------------------------------------------------------
 * Installing
 * ------------------------------------------------------------------------ */

async function install(id: string): Promise<void> {
  const mod = byId(id)
  if (!mod || mod.blocked || queue.includes(id)) return
  if (host.running()) {
    toast(t('Close the game first.', 'Feche o jogo antes.'), true)
    return
  }
  if (mod.special === 'logos') {
    const yes = await ask({
      title: mod.name,
      text: t(
        "This one runs its author's own program on your PC: it builds the real brands from your copy of the game. It takes a few minutes and 3 GB free. No game file changes.",
        'Este roda o programa do próprio autor no seu PC: ele monta as marcas reais a partir da sua cópia do jogo. Leva alguns minutos e precisa de 3 GB livres. Nenhum arquivo do jogo muda.',
      ),
      yes: t('Download and run', 'Baixar e rodar'),
    })
    if (!yes) return
  }
  failed.delete(id)
  queue.push(id)
  host.redraw('Mods')
  if (queue.length === 1) void runQueue()
}

async function runQueue(): Promise<void> {
  while (queue.length) {
    const id = queue[0]
    const mod = byId(id)
    progress = undefined
    drawProgress()
    try {
      const { paths } = host.config()
      const done = await invoke<{ message: string; added: string[] }>('store_install', { larpExe: paths.larpExe, gameDir: paths.gameDir, id })
      if (mod?.special === 'coop') await setOn('coop', true)
      toast(`${mod?.name ?? id}: ${done.message}`)
    } catch (error) {
      failed.set(id, errorText(error))
      toast(`${mod?.name ?? id}: ${errorText(error)}`, true)
    }
    queue = queue.slice(1)
    progress = undefined
    await refreshMods()
  }
}

const mb = (bytes: number): string => {
  const size = bytes / 1048576
  return size < 0.95 ? `${num(Math.max(1, Math.round(bytes / 1024)))} KB` : `${num(size, size < 10 ? 1 : 0)} MB`
}

function progressHtml(id: string): string {
  const waiting = queue[0] !== id
  const p = progress?.id === id || (!waiting && progress) ? progress : undefined
  let text = waiting ? t('Waiting its turn', 'Na fila') : t('Starting', 'Começando')
  let pct: number | null = null
  if (!waiting && p) {
    if (p.stage === 'download') {
      pct = p.total ? Math.min(100, Math.floor((p.bytes / p.total) * 100)) : null
      text = p.total ? t(`Downloading: ${mb(p.bytes)} of ${mb(p.total)}`, `Baixando: ${mb(p.bytes)} de ${mb(p.total)}`) : t('Downloading', 'Baixando')
    } else if (p.stage === 'build') {
      text = t("The author's program is working. It takes a few minutes.", 'O programa do autor está trabalhando. Leva alguns minutos.')
    } else {
      text = t('Putting the files in place', 'Pondo os arquivos no lugar')
    }
  }
  return `<div class="mod-progress-text"><span>${esc(text)}</span>${pct === null ? '' : `<b>${pct}%</b>`}</div>
    <div class="ver-progress-track${pct === null && !waiting ? ' indeterminate' : ''}"><div class="ver-progress-fill" style="width:${waiting ? 0 : (pct ?? 30)}%"></div></div>`
}

/** Only the bars change while a download runs. */
function drawProgress(): void {
  for (const id of queue) {
    for (const box of document.querySelectorAll<HTMLElement>(`[data-progress="${CSS.escape(id)}"]`)) box.innerHTML = progressHtml(id)
  }
  const save = document.querySelector<HTMLElement>('[data-save-progress]')
  if (save && saveWorking && progress) {
    const pct = progress.stage === 'download' && progress.total ? `${Math.floor((progress.bytes / progress.total) * 100)}%` : ''
    save.textContent = progress.stage === 'download' ? `${t('Downloading', 'Baixando')} ${pct}` : t('Changing the save', 'Trocando o save')
  }
}

/* ---------------------------------------------------------------------------
 * The store
 * ------------------------------------------------------------------------ */

const drawn = (body: string): string =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`

const CATEGORY_ICON: Record<string, string> = {
  carros: drawn('<path d="M4 16v-3l2-5h12l2 5v3"/><path d="M3 13h18"/><path d="M5 16v2M19 16v2"/><circle cx="7.5" cy="16" r="1"/><circle cx="16.5" cy="16" r="1"/>'),
  visual: drawn('<path d="M4 5h10l6 7-6 7H4z"/><circle cx="9" cy="12" r="1.4"/>'),
  modos: drawn('<rect x="3" y="8" width="18" height="9" rx="4.5"/><path d="M8 11v3M6.5 12.5h3"/><circle cx="16" cy="12.5" r="1"/>'),
  policia: drawn('<path d="M12 3 5 6v5c0 4.5 3 8 7 10 4-2 7-5.500 7-10V6z"/><path d="m9.500 12 1.800 1.800L15 10"/>'),
  negocios: drawn('<circle cx="12" cy="12" r="8.500"/><path d="M14.500 9.200C14 8.300 13 8 12 8c-1.500 0-2.500.800-2.500 2s1 1.700 2.500 2 2.500.800 2.500 2-1 2-2.500 2c-1.100 0-2.100-.400-2.600-1.300M12 6.500V8M12 16v1.500"/>'),
  casas: drawn('<path d="m4 11 8-7 8 7"/><path d="M6 10v10h12V10"/><path d="M10 20v-5h4v5"/>'),
  roupas: drawn('<path d="m8 4-5 3 2 4 2-1v10h10V10l2 1 2-4-5-3c-.500 1.500-2 2.500-4 2.500S8.500 5.500 8 4z"/>'),
  radio: drawn('<path d="M9 18V6l10-2v12"/><circle cx="6.500" cy="18" r="2.500"/><circle cx="16.500" cy="16" r="2.500"/>'),
  interface: drawn('<path d="m3 6 6-2 6 2 6-2v14l-6 2-6-2-6 2z"/><path d="M9 4v14M15 6v14"/>'),
  camera: drawn('<path d="M4 8h3l2-3h6l2 3h3v11H4z"/><circle cx="12" cy="13" r="3.500"/>'),
  vida: drawn('<circle cx="7" cy="10" r="1.700"/><circle cx="12" cy="7.500" r="1.700"/><circle cx="17" cy="10" r="1.700"/><path d="M12 12c-3 0-5 2.500-5 4.500S9 19 12 19s5-.500 5-2.500S15 12 12 12z"/>'),
  conforto: drawn('<path d="M5 4h11l3 3v13H5z"/><path d="M8 4v5h7V4M8 20v-6h8v6"/>'),
  ferramentas: drawn('<path d="M14.500 6.500a4 4 0 0 0-5.200 5.200L4 17l3 3 5.300-5.300a4 4 0 0 0 5.200-5.200L15 12l-3-3z"/>'),
}

const LINK = '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 3h4v4M13 3 7.500 8.500M11 9.500V13H3V5h3.500"/></svg>'
const STAR = '<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="m8 1.800 1.900 3.900 4.300.600-3.100 3 .700 4.300L8 11.600l-3.800 2 .700-4.300-3.100-3 4.300-.600z"/></svg>'

function author(mod: StoreMod): string {
  return mod.special === 'coop' ? 'vyksav' : mod.repo.split('/')[0]
}

function score(mod: StoreMod): number {
  if (mod.blocked) return -1000
  const [ok, total] = mod.works ?? [0, 0]
  return mod.stars + ok * 3 - (total - ok) * 4 + (mod.br ? 14 : 0) + (mod.special ? 25 : 0) + (mod.clash?.includes('kerosene') ? -60 : 0)
}

const plain = (text: string): string => text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase()

function shown(): StoreMod[] {
  const words = plain(search).split(/\s+/).filter(Boolean)
  const list = (catalog?.mods ?? []).filter(mod => {
    if (category === 'br' && !mod.br) return false
    if (category === 'on' && !here[mod.id]) return false
    if (!['all', 'br', 'on'].includes(category) && mod.cat !== category) return false
    if (!words.length) return true
    const cat = catalog?.categories.find(c => c.id === mod.cat)?.name ?? ''
    const text = plain(`${mod.name} ${mod.desc} ${mod.repo} ${cat}${mod.br ? ' brasil brasileiro br' : ''}`)
    return words.every(word => text.includes(word))
  })
  const order: Record<typeof sort, (a: StoreMod, b: StoreMod) => number> = {
    best: (a, b) => score(b) - score(a),
    stars: (a, b) => b.stars - a.stars,
    new: (a, b) => b.date.localeCompare(a.date),
    name: (a, b) => a.name.localeCompare(b.name, lang === 'pt' ? 'pt-BR' : 'en'),
    small: (a, b) => (a.size || Infinity) - (b.size || Infinity),
  }
  return list.sort(order[sort])
}

function outdated(mod: StoreMod): boolean {
  const item = here[mod.id]
  return Boolean(item?.version && item.version !== mod.version && !mod.blocked)
}

function clashHtml(mod: StoreMod): string {
  return (mod.clash ?? [])
    .filter(isOn)
    .map(
      id => `<div class="mod-note warn"><span>${esc(
        here[mod.id] && isOn(mod.id)
          ? t(`Does not go with ${nameOf(id)}, also on: pick one.`, `Não combina com ${nameOf(id)}, que também está ligado: escolha um.`)
          : t(`Does not go with ${nameOf(id)}, which is on: pick one.`, `Não combina com ${nameOf(id)}, que está ligado: escolha um.`),
      )}</span><button type="button" class="link-btn" data-action="store-off" data-mod="${esc(id)}">${esc(t(`Turn off ${nameOf(id)}`, `Desligar ${nameOf(id)}`))}</button></div>`,
    )
    .join('')
}

function storeButtons(mod: StoreMod): string {
  const id = esc(mod.id)
  const page = `<button type="button" class="btn sm icon-only ghost" data-action="store-page" data-mod="${id}" title="${esc(mod.page ? t("See the author's page", 'Ver a página do autor') : t(`See ${mod.repo} on GitHub`, `Ver ${mod.repo} no GitHub`))}" aria-label="${esc(mod.page ? t("See the author's page", 'Ver a página do autor') : t('See on GitHub', 'Ver no GitHub'))}">${LINK}</button>`
  if (mod.blocked) return page
  if (mod.page && !here[mod.id]) {
    return `<button type="button" class="btn sm primary grow" data-action="store-page" data-mod="${id}">${LINK}<span>${esc(t("Open the author's page", 'Abrir a página do autor'))}</span></button>`
  }
  if (queue.includes(mod.id)) return `<div class="mod-progress" data-progress="${id}">${progressHtml(mod.id)}</div>`
  if (!here[mod.id]) {
    return `<button type="button" class="btn sm primary grow" data-action="store-install" data-mod="${id}">${icons.download}<span>${esc(failed.has(mod.id) ? t('Try again', 'Tentar de novo') : t('Download and install', 'Baixar e instalar'))}</span></button>${page}`
  }
  const on = isOn(mod.id)
  return `
    <label class="switch-text"><span class="switch"><input type="checkbox" data-store-toggle="${id}"${on ? ' checked' : ''}${busy ? ' disabled' : ''} aria-label="${esc(mod.name)}"><span class="switch-track"></span></span><span>${esc(on ? t('On', 'Ligado') : t('Off', 'Desligado'))}</span></label>
    ${outdated(mod) ? `<button type="button" class="btn sm primary" data-action="store-install" data-mod="${id}">${esc(t('Update', 'Atualizar'))}</button>` : ''}
    <span class="grow"></span>
    ${mod.special === 'coop' ? '' : `<button type="button" class="btn sm icon-only ghost" data-action="store-reset" data-mod="${id}" title="${esc(t('Reset this mod', 'Resetar este mod'))}" aria-label="${esc(t('Reset this mod', 'Resetar este mod'))}">${icons.revert}</button>`}
    <button type="button" class="btn sm icon-only ghost" data-action="store-remove" data-mod="${id}" title="${esc(t('Remove', 'Remover'))}" aria-label="${esc(t('Remove', 'Remover'))}">${icons.close}</button>
    ${page}`
}

function card(mod: StoreMod): string {
  const keys = mod.keysNew ?? mod.keys
  const facts = [
    esc(author(mod)),
    mod.stars > 0 ? `<span class="mod-stars">${STAR}${esc(num(mod.stars))}</span>` : '',
    mod.size ? esc(mb(mod.size)) : '',
    esc(mod.version),
  ].filter(Boolean)
  const works = mod.works
    ? t(`${mod.works[0]} of ${mod.works[1]} players said it works`, `${mod.works[0]} de ${mod.works[1]} jogadores disseram que funciona`)
    : ''
  const needs = (mod.needs ?? []).filter(id => !here[id]).map(nameOf)
  return `
    <article class="mod-card${here[mod.id] ? ' is-here' : ''}${mod.blocked ? ' is-blocked' : ''}">
      <header>
        <span class="mod-icon">${CATEGORY_ICON[mod.cat] ?? CATEGORY_ICON.ferramentas}</span>
        <div class="mod-head">
          <h3>${esc(mod.name)}</h3>
          <p>${facts.join('<i></i>')}</p>
        </div>
        ${mod.br ? '<span class="mod-tag">BR</span>' : ''}
      </header>
      <p class="mod-desc">${esc(mod.desc)}</p>
      ${mod.page && !mod.blocked && !here[mod.id] ? `<p class="mod-keys"><b>${esc(t('How to install', 'Como instalar'))}</b>${esc(t('It is not on GitHub: download the .zip on the page and pick it in Installed > "Install from a .zip".', 'Não está no GitHub: baixe o .zip na página e escolha ele em Instalados > "Instalar de um .zip".'))}</p>` : ''}
      ${mod.start ? `<p class="mod-keys"><b>${esc(t('How to start', 'Como começar'))}</b>${esc(mod.start)}</p>` : ''}
      ${keys ? `<p class="mod-keys"><b>${esc(t('Keys', 'Teclas'))}</b>${esc(keys)}</p>` : ''}
      ${mod.note ? `<p class="mod-note">${esc(mod.note)}</p>` : ''}
      ${works && mod.works && mod.works[0] < mod.works[1] ? `<p class="mod-note">${esc(works)}</p>` : works ? `<p class="mod-works">${esc(works)}</p>` : ''}
      ${needs.length ? `<p class="mod-note">${esc(t(`Also installs ${needs.join(', ')}.`, `Instala junto: ${needs.join(', ')}.`))}</p>` : ''}
      ${mod.blocked ? `<p class="mod-note warn">${esc(mod.blocked)}</p>` : ''}
      ${failed.has(mod.id) ? `<p class="mod-note bad">${esc(failed.get(mod.id))}</p>` : ''}
      ${clashHtml(mod)}
      <footer>${storeButtons(mod)}</footer>
    </article>`
}

function gridHtml(): string {
  const list = shown()
  if (!list.length) return `<div class="empty-state">${esc(t('No mod with that name here.', 'Nenhum mod com esse nome por aqui.'))}</div>`
  return `<div class="mod-grid">${list.map(card).join('')}</div>`
}

function chip(id: string, label: string, count: number): string {
  return `<button type="button" class="chip" data-store-cat="${esc(id)}" aria-pressed="${category === id}">${esc(label)}<span>${count}</span></button>`
}

function renderStore(): string {
  if (!catalog) return `<p class="setting-desc">${esc(modsError ?? t('Opening the store…', 'Abrindo a loja…'))}</p>`
  const all = catalog.mods
  const chips = [
    chip('all', t('All', 'Todos'), all.length),
    chip('br', t('Brazilian', 'Brasileiros'), all.filter(m => m.br).length),
    ...catalog.categories.map(c => chip(c.id, c.name, all.filter(m => m.cat === c.id).length)),
  ]
  if (Object.keys(here).length) chips.splice(1, 0, chip('on', t('Installed', 'Instalados'), Object.keys(here).length))
  const sorts: [typeof sort, string][] = [
    ['best', t('Best first', 'Melhores primeiro')],
    ['stars', t('Most stars', 'Mais estrelas')],
    ['new', t('Newest', 'Mais novos')],
    ['name', t('By name', 'Por nome')],
    ['small', t('Smallest', 'Menores')],
  ]
  return `
    <div class="store-bar">
      <div class="search-wrap">
        <span class="search-icon">${icons.search}</span>
        <input type="text" class="input" id="store-search" value="${esc(search)}" placeholder="${esc(t('Search: zombie, police, car…', 'Procurar: zumbi, polícia, carro…'))}" autocomplete="off" spellcheck="false" aria-label="${esc(t('Search mods', 'Procurar mods'))}">
      </div>
      <div class="select-wrap store-sort">
        <select class="select-native" id="store-sort" aria-label="${esc(t('Order', 'Ordem'))}">${sorts.map(([value, label]) => `<option value="${value}"${sort === value ? ' selected' : ''}>${esc(label)}</option>`).join('')}</select>
        <span class="select-chevron">${icons.chevron}</span>
      </div>
    </div>
    ${slideStrip(chips.join(''), 'chips', `role="group" aria-label="${esc(t('Categories', 'Categorias'))}"`)}
    <div id="store-grid">${gridHtml()}</div>
    <p class="setting-desc store-foot">${esc(
      t(
        "Every mod is made by its own author and comes straight from the author's page on GitHub, in the version we checked. Nothing changes the game's files.",
        'Cada mod é do seu autor e vem direto da página dele no GitHub, na versão que a gente conferiu. Nada muda os arquivos do jogo.',
      ),
    )}</p>`
}

/* ---------------------------------------------------------------------------
 * What is installed
 * ------------------------------------------------------------------------ */

const KIND: Record<string, [string, string]> = {
  vicehook: ['ViceHook mod', 'Mod do ViceHook'],
  vise: ['VISE plugin', 'Plugin do VISE'],
  luau: ['VISE script', 'Script do VISE'],
  troca: ['Textures', 'Texturas'],
}

/** Mods measured as trouble in our own logs, by a part of their name (lower case). */
const HEAVY: [string, string, string][] = [
  ['extendedshops', 'crashed the game twice together with Kerosene. Better off while Kerosene is on.', 'derrubou o jogo duas vezes junto com o Kerosene. Melhor deixar desligado com o Kerosene ligado.'],
]

function mineRow(item: ModItem): string {
  const id = esc(item.id)
  const mod = item.store ? byId(item.store) : undefined
  const kind = KIND[item.kind]
  const heavy = HEAVY.find(([part]) => item.name.toLowerCase().includes(part))
  const facts = [kind ? t(kind[0], kind[1]) : item.kind, t(`${num(item.files)} file(s)`, item.files === 1 ? '1 arquivo' : `${num(item.files)} arquivos`)]
  if (item.store && here[item.store]?.version) facts.push(here[item.store].version)
  return `
    <div class="mine-row">
      <span class="mod-icon">${CATEGORY_ICON[mod?.cat ?? 'ferramentas'] ?? CATEGORY_ICON.ferramentas}</span>
      <div class="mine-info"><strong title="${esc(item.name)}">${esc(mod?.name ?? item.name)}</strong><small>${esc(facts.join(', '))}</small>${
        heavy ? `<small class="warn">${esc(t(heavy[1], heavy[2]))}</small>` : ''
      }${mod ? clashHtml(mod) : ''}</div>
      <div class="mine-actions">
        ${mod && outdated(mod) ? `<button type="button" class="btn sm primary" data-action="store-install" data-mod="${esc(mod.id)}">${esc(t('Update', 'Atualizar'))}</button>` : ''}
        <button type="button" class="btn sm ghost" data-action="mods-reset-one" data-mod-id="${id}"${busy ? ' disabled' : ''}>${icons.revert}<span>${esc(t('Reset', 'Resetar'))}</span></button>
        <button type="button" class="btn sm ghost" data-action="mods-remove" data-mod-id="${id}"${busy ? ' disabled' : ''}>${icons.close}<span>${esc(t('Remove', 'Remover'))}</span></button>
        <label class="switch"><input type="checkbox" data-mod-toggle="${id}"${item.enabled ? ' checked' : ''}${busy ? ' disabled' : ''} aria-label="${esc(mod?.name ?? item.name)}"><span class="switch-track"></span></label>
      </div>
    </div>`
}

function coopRow(): string {
  const mod = byId('coop')
  if (!mod || !mods?.coop) return ''
  return `
    <div class="mine-row">
      <span class="mod-icon">${CATEGORY_ICON.modos}</span>
      <div class="mine-info"><strong>${esc(mod.name)}</strong><small>${esc(mod.keys ?? '')}</small></div>
      <div class="mine-actions">
        <button type="button" class="btn sm ghost" data-action="store-remove" data-mod="coop"${busy ? ' disabled' : ''}>${icons.close}<span>${esc(t('Remove', 'Remover'))}</span></button>
        <label class="switch"><input type="checkbox" data-store-toggle="coop"${isOn('coop') ? ' checked' : ''}${busy ? ' disabled' : ''} aria-label="${esc(mod.name)}"><span class="switch-track"></span></label>
      </div>
    </div>`
}

function renderMine(): string {
  const items = (mods?.items ?? []).filter(item => !item.managed)
  const rows = coopRow() + items.map(mineRow).join('')
  const updates = outdatedMods().filter(mod => !queue.includes(mod.id)).length
  const list = modsError
    ? `<p class="setting-desc">${esc(t(`Could not read the mods: ${modsError}`, `Não deu para ler os mods: ${modsError}`))}</p>`
    : loading && !mods
      ? `<p class="setting-desc">${esc(t('Reading the mods…', 'Lendo os mods…'))}</p>`
      : rows || `<div class="empty-state">${esc(t('No mod yet. Pick one in the store.', 'Nenhum mod ainda. Escolha um na loja.'))}</div>`
  return `
    <section class="adv-section">
      <h3 class="adv-section-title">${esc(t('Come with SHEREXXX', 'Vêm com o SHEREXXX'))}</h3>
      <p class="setting-desc">${esc(t('These update together with SHEREXXX.', 'Estes se atualizam junto com o SHEREXXX.'))}</p>
      <div class="flat-rows">${host.field('kerosene')}${host.field('keroseneFresh')}${host.field('lafyMusic')}</div>
    </section>
    <section class="adv-section">
      <div class="section-line">
        <h3 class="adv-section-title">${esc(t('Your mods', 'Seus mods'))}</h3>
        <div class="section-tools">
          ${updates > 1 ? `<button type="button" class="btn sm primary" data-action="mods-update-all">${icons.download}<span>${esc(t(`Update all (${updates})`, `Atualizar todos (${updates})`))}</span></button>` : ''}
          <button type="button" class="btn sm" data-action="mods-install"${busy ? ' disabled' : ''}>${icons.folder}<span>${esc(t('Install from a .zip', 'Instalar de um .zip'))}</span></button>
          <button type="button" class="btn sm" data-action="mods-check"${checking ? ' disabled' : ''}>${icons.refresh}<span>${esc(checking ? t('Looking…', 'Procurando…') : t('Look for updates', 'Procurar atualizações'))}</span></button>
        </div>
      </div>
      <div class="flat-rows">${list}</div>
    </section>
    <section class="adv-section">
      <h3 class="adv-section-title">${esc(t('Menus in the game', 'Menus no jogo'))}</h3>
      <div class="flat-rows keys-list">
        <div><span>Kerosene</span><b>F4</b><b>RB + ${esc(t('left arrow', 'seta esquerda'))}</b></div>
        <div><span>VISE</span><b>F5</b><b>LB + ${esc(t('right arrow', 'seta direita'))}</b></div>
        ${mods?.coop ? `<div><span>Co-op</span><b>F8</b><b>LB + ${esc(t('left arrow', 'seta esquerda'))}</b></div>` : ''}
      </div>
    </section>
    <section class="adv-section">
      <h3 class="adv-section-title">${esc(t('Something odd with the mods?', 'Mod com problema?'))}</h3>
      <div class="flat-rows">
        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">${esc(t('Reset every mod', 'Resetar todos os mods'))}</span></div>
            <p class="setting-desc">${esc(t(
              'Leaves them as just installed: cache, settings and progress go to zero, with a copy kept. The game save, your songs and the radio links do not change.',
              'Deixa como recém-instalados: cache, configurações e progresso voltam ao zero, com uma cópia guardada. O save do jogo, as suas músicas e os links da rádio não mudam.',
            ))}</p>
          </div>
          <div class="setting-control-cell"><button type="button" class="btn sm" data-action="mods-reset"${busy ? ' disabled' : ''}>${icons.revert}<span>${esc(t('Reset', 'Resetar'))}</span></button></div>
        </div>
      </div>
    </section>`
}

/* ---------------------------------------------------------------------------
 * The Mods page
 * ------------------------------------------------------------------------ */

function viewTabs(list: [string, string][], current: string, attr: string, label: string): string {
  return `<div class="tabs-row">${slideStrip(
    list.map(([id, text]) => `<button type="button" class="underline-tab" role="tab" data-${attr}="${id}" aria-selected="${current === id}">${esc(text)}</button>`).join(''),
    'underline-tabs',
    `role="tablist" aria-label="${esc(label)}"`,
  )}</div>`
}

export function renderMods(): string {
  if (!mods && !loading && !modsError) void refreshMods()
  const body = modsView === 'store' ? renderStore() : modsView === 'mine' ? renderMine() : host.lafy()
  return `
    <div class="mods-page">
      <div data-no-i18n>${viewTabs([['store', t('Store', 'Loja')], ['mine', t('Installed', 'Instalados')], ['music', 'Lafy Music']], modsView, 'mods-view', t('Mods', 'Mods'))}</div>
      <div class="settings-content" id="mods-content"${modsView === 'music' ? '' : ' data-no-i18n'}>${body}</div>
    </div>`
}

/* ---------------------------------------------------------------------------
 * Story saves
 * ------------------------------------------------------------------------ */

export async function refreshMine(): Promise<void> {
  const { dataDir } = host.config().paths
  if (!dataDir) return
  try {
    catalog ??= await invoke<StoreCatalog>('store_catalog')
    mine = await invoke<SavesMine>('saves_mine', { dataDir })
  } catch (error) {
    toast(errorText(error), true)
  }
  host.redraw('Saves')
}

function when(source: SaveSource | null | undefined): string {
  if (!source?.newest) return t('unknown date', 'data desconhecida')
  return new Date(source.newest * 1000).toLocaleString(lang === 'pt' ? 'pt-BR' : 'en-US', { dateStyle: 'short', timeStyle: 'short' })
}

const savePoint = (id: string | null | undefined): StoreSave | undefined => catalog?.saves.find(s => s.id === id)

function myCard(): string {
  const borrowed = mine?.borrowed ? savePoint(mine.borrowed) : undefined
  const lent = Boolean(mine?.borrowed)
  const kept = mine?.kept
  const current = mine?.current
  const off = saveWorking || host.running() ? ' disabled' : ''
  const title = lent ? t('You are playing a story save', 'Você está num save da história') : t('Your current save', 'Seu save atual')
  const about = lent
    ? (borrowed?.name ?? t('A save from the store', 'Um save da loja'))
    : current
      ? t(`Last played ${when(current)}`, `Jogado por último em ${when(current)}`)
      : t('The game has no save yet.', 'O jogo ainda não tem save.')
  const keptLine = kept
    ? t(`Your save is kept: the copy is from ${when(kept)}.`, `O seu save está guardado: a cópia é de ${when(kept)}.`)
    : t('No copy yet. Before any change the launcher keeps one by itself.', 'Ainda sem cópia. Antes de qualquer troca, o launcher guarda uma sozinho.')
  const back = kept
    ? `<button type="button" class="btn ${lent ? 'primary' : ''}" data-action="mine-back"${off}>${icons.revert}<span>${esc(saveWorking === 'back' ? t('Going back…', 'Voltando…') : t('Back to my save', 'Voltar para o meu save'))}</span></button>`
    : ''
  const keep = current
    ? `<button type="button" class="btn ${lent ? '' : 'primary'}" data-action="mine-keep"${off}>${icons.save}<span>${esc(
        saveWorking === 'keep' ? t('Keeping…', 'Guardando…') : lent ? t('Keep this one as mine', 'Ficar com este como meu') : t('Back up now', 'Fazer backup agora'),
      )}</span></button>`
    : ''
  return `
    <section class="my-save${lent ? ' is-lent' : ''}">
      <span class="my-save-icon">${icons.save}</span>
      <div class="my-save-info">
        <h2>${esc(title)}</h2>
        <p>${esc(about)}</p>
        <small>${esc(keptLine)}</small>
      </div>
      <div class="my-save-actions">${lent ? back + keep : keep + back}</div>
    </section>`
}

function pointCard(point: StoreSave): string {
  const used = mine?.borrowed === point.id
  const working = saveWorking === point.id
  const off = saveWorking || host.running() ? ' disabled' : ''
  const mission = point.chapter ? t(`Mission ${point.mission} of 91`, `Missão ${point.mission} de 91`) : t('Modified save', 'Save modificado')
  return `
    <article class="point-card${used ? ' is-used' : ''}">
      <h3>${esc(point.name)}</h3>
      <div class="point-bar" role="img" aria-label="${point.percent}%"><i style="width:${Math.max(2, point.percent)}%"></i></div>
      <p class="point-facts"><span>${esc(mission)}</span><b>${t('about', 'cerca de')} ${point.percent}%</b></p>
      <p class="mod-desc">${esc(point.next)}</p>
      <footer>${
        used
          ? `<span class="point-used">${icons.check}${esc(t('In use', 'Em uso'))}</span>`
          : `<button type="button" class="btn sm grow" data-action="point-use" data-point="${esc(point.id)}"${off}>${icons.download}<span${working ? ' data-save-progress' : ''}>${esc(working ? t('Downloading', 'Baixando') : t('Download and play from here', 'Baixar e jogar daqui'))}</span></button>`
      }</footer>
    </article>`
}

function renderStory(): string {
  if (!catalog || !mine) {
    void refreshMine()
    return `<p class="setting-desc">${esc(t('Reading your save…', 'Lendo o seu save…'))}</p>`
  }
  const chapters = [...new Set(catalog.saves.map(s => s.chapter))].sort((a, b) => (a || 99) - (b || 99))
  return `
    ${myCard()}
    ${chapters
      .map(
        n => `
      <section class="adv-section">
        <h3 class="adv-section-title">${esc(n ? t(`Chapter ${n}`, `Capítulo ${n}`) : t('Extras', 'Extras'))}</h3>
        <div class="point-grid">${catalog!.saves.filter(s => s.chapter === n).map(pointCard).join('')}</div>
      </section>`,
      )
      .join('')}
    <p class="setting-desc store-foot">${esc(
      t(
        `The saves come from ${catalog.savesRepo} on GitHub. The end of chapter 3, the middle and end of 4 and the start and middle of 5 are missing: nobody has published them yet.`,
        `Os saves vêm de ${catalog.savesRepo}, no GitHub. Faltam o fim do capítulo 3, o meio e o fim do 4 e o começo e o meio do 5: ninguém publicou ainda.`,
      ),
    )}</p>`
}

export function renderSavesPage(pc: () => string): string {
  return `
    <div class="saves-page" data-no-i18n>
      ${viewTabs([['story', t('Your save and the story', 'Seu save e a história')], ['pc', t('Saves on this PC', 'Saves deste PC')]], savesView, 'saves-view', t('Saves', 'Saves'))}
      <div class="settings-content">${savesView === 'story' ? renderStory() : pc()}</div>
    </div>`
}

async function saveWork(id: string, job: () => Promise<string>): Promise<void> {
  if (saveWorking) return
  saveWorking = id
  progress = undefined
  host.redraw('Saves')
  try {
    toast(await job())
  } catch (error) {
    toast(errorText(error), true)
  } finally {
    saveWorking = null
    progress = undefined
  }
  await refreshMine()
  await host.savesChanged()
}

/* ---------------------------------------------------------------------------
 * What the pages' buttons do. True when the click was one of these.
 * ------------------------------------------------------------------------ */

export async function storeAction(name: string, button?: HTMLElement): Promise<boolean> {
  const id = button?.dataset.mod ?? ''
  const { larpExe, dataDir } = host.config().paths
  switch (name) {
    case 'store-install':
      await install(id)
      return true
    case 'store-off':
      await work(() => setOn(id, false))
      return true
    case 'store-page':
      await invoke<void>('store_page', { id }).catch(error => toast(errorText(error), true))
      return true
    case 'store-reset':
      if (here[id]) await resetOne(here[id].id, nameOf(id))
      return true
    case 'mods-reset-one': {
      const item = mods?.items.find(i => i.id === button?.dataset.modId)
      if (item) await resetOne(item.id, (item.store && byId(item.store)?.name) || item.name)
      return true
    }
    case 'store-remove': {
      const yes = await ask({
        title: t(`Remove ${nameOf(id)}?`, `Remover ${nameOf(id)}?`),
        text: t('Its files leave the game folder. You can download it again later.', 'Os arquivos dele saem da pasta do jogo. Dá para baixar de novo depois.'),
        yes: t('Remove', 'Remover'),
        danger: true,
      })
      if (!yes) return true
      await work(async () => {
        if (id === 'coop') {
          await invoke<void>('store_remove_coop', { larpExe })
          await setOn('coop', false)
        } else if (here[id]) {
          mods = await invoke<ModsState>('mods_remove', { larpExe, id: here[id].id })
        }
        toast(t(`${nameOf(id)}: removed.`, `${nameOf(id)}: removido.`))
      })
      return true
    }
    case 'mods-remove': {
      const item = mods?.items.find(i => i.id === button?.dataset.modId)
      if (!item) return true
      const label = (item.store && byId(item.store)?.name) || item.name
      const yes = await ask({
        title: t(`Remove ${label}?`, `Remover ${label}?`),
        text: t('Its files leave the game folder.', 'Os arquivos dele saem da pasta do jogo.'),
        yes: t('Remove', 'Remover'),
        danger: true,
      })
      if (!yes) return true
      await work(async () => {
        mods = await invoke<ModsState>('mods_remove', { larpExe, id: item.id })
        toast(t(`${label}: removed.`, `${label}: removido.`))
      })
      return true
    }
    case 'mods-check':
      checking = true
      host.redraw('Mods')
      await checkModUpdates(true)
      checking = false
      host.redraw('Mods')
      return true
    case 'mods-update-all':
      for (const mod of outdatedMods()) await install(mod.id)
      return true
    case 'mods-install': {
      const zip = await open({ title: t("Pick the mod's .zip", 'Escolha o .zip do mod'), multiple: false, directory: false, filters: [{ name: 'Mod (.zip)', extensions: ['zip'] }] })
      if (typeof zip !== 'string' || !zip) return true
      await work(async () => {
        const report = await invoke<ModInstallReport>('mods_install', { larpExe, zip })
        toast(`${report.name}: ${report.message}`, !report.installed)
      })
      return true
    }
    case 'mods-reset': {
      const yes = await ask({
        title: t('Reset every mod?', 'Resetar todos os mods?'),
        text: t(
          'Settings and progress of all of them go back to zero, as just installed. A copy is kept. The game save does not change.',
          'As configurações e o progresso de todos voltam ao zero, como recém-instalados. Fica uma cópia guardada. O save do jogo não muda.',
        ),
        yes: t('Reset all', 'Resetar todos'),
        danger: true,
      })
      if (yes) await work(async () => resetReport(t('Mods', 'Mods'), await invoke<ModResetReport>('mods_reset', { larpExe })))
      return true
    }
    case 'mine-keep': {
      if (mine?.borrowed) {
        const yes = await ask({
          title: t('Keep this save as yours?', 'Ficar com este save como seu?'),
          text: t(
            '"Back to my save" will bring this one from now on. The save you had before stays in the library.',
            'O botão "Voltar para o meu save" passa a trazer este. O save que você tinha antes continua na biblioteca.',
          ),
          yes: t('Keep this one', 'Ficar com este'),
        })
        if (!yes) return true
      }
      await saveWork('keep', async () => {
        mine = await invoke<SavesMine>('saves_keep_mine', { dataDir })
        return t('Save kept. You can come back to it any time.', 'Save guardado. Dá para voltar para ele quando quiser.')
      })
      return true
    }
    case 'mine-back': {
      if (!mine?.borrowed) {
        const yes = await ask({
          title: t('Go back to the copy?', 'Voltar para a cópia guardada?'),
          text: t(
            `You are already on your own save. This brings the copy of ${when(mine?.kept)} back; what you played after it goes to the library.`,
            `Você já está no seu save. Isto traz de volta a cópia de ${when(mine?.kept)}; o que você jogou depois dela vai para a biblioteca.`,
          ),
          yes: t('Go back', 'Voltar'),
        })
        if (!yes) return true
      }
      await saveWork('back', async () => {
        await invoke<unknown>('saves_back_to_mine', { dataDir })
        return t('Your save is back.', 'O seu save voltou.')
      })
      return true
    }
    case 'point-use': {
      const point = savePoint(button?.dataset.point)
      if (!point) return true
      const yes = await ask({
        title: point.name,
        text: t(
          'Your current save is kept first and comes back with one click. The game will open at this point of the story.',
          'O seu save atual fica guardado antes e volta com um clique. O jogo vai abrir neste ponto da história.',
        ),
        yes: t('Download and use', 'Baixar e usar'),
      })
      if (!yes) return true
      await saveWork(point.id, async () => {
        await invoke<unknown>('store_save', { dataDir, id: point.id })
        return t(`Ready: ${point.name}. Your save is kept.`, `Pronto: ${point.name}. O seu save está guardado.`)
      })
      return true
    }
  }
  return false
}

function resetReport(name: string, report: ModResetReport): void {
  if (report.failed.length) {
    toast(t(`${name}: ${report.failed.length} file(s) could not be reset. Is the game open?`, `${name}: não deu para resetar ${report.failed.length} arquivo(s). O jogo está aberto?`), true)
  } else if (!report.removed.length) {
    toast(t(`${name}: nothing to reset, it is already clean.`, `${name}: nada para resetar, já está limpo.`))
  } else {
    toast(t(`${name}: reset, as just installed. A copy was kept.`, `${name}: resetado, como recém-instalado. Ficou uma cópia guardada.`))
  }
}

async function resetOne(id: string, name: string): Promise<void> {
  const yes = await ask({
    title: t(`Reset ${name}?`, `Resetar ${name}?`),
    text: t('Its settings and progress go back to zero, as just installed. A copy is kept.', 'As configurações e o progresso dele voltam ao zero, como recém-instalado. Fica uma cópia guardada.'),
    yes: t('Reset', 'Resetar'),
    danger: true,
  })
  if (!yes) return
  await work(async () => resetReport(name, await invoke<ModResetReport>('mods_reset_one', { larpExe: host.config().paths.larpExe, id })))
}

/** A click on one of the pages' own switches and filters (not a named action). True when it was one. */
export function storeClick(button: HTMLElement): boolean {
  if (button.dataset.modsView) {
    modsView = button.dataset.modsView as ModsView
    host.redraw('Mods')
    pageEnters()
    return true
  }
  if (button.dataset.savesView) {
    savesView = button.dataset.savesView as SavesView
    host.redraw('Saves')
    pageEnters()
    return true
  }
  if (button.dataset.storeCat) {
    category = button.dataset.storeCat
    for (const other of document.querySelectorAll<HTMLElement>('[data-store-cat]')) other.setAttribute('aria-pressed', String(other.dataset.storeCat === category))
    drawGrid()
    pageEnters()
    return true
  }
  return false
}

export function showModsView(view: ModsView): void {
  modsView = view
}

function drawGrid(): void {
  const grid = document.getElementById('store-grid')
  if (grid) grid.innerHTML = gridHtml()
}

/** A change on the pages' inputs. True when it was one of theirs. */
export function storeInput(target: HTMLInputElement | HTMLSelectElement, final: boolean): boolean {
  if (target.id === 'store-search') {
    search = target.value
    drawGrid()
    return true
  }
  if (!final) return false
  if (target.id === 'store-sort') {
    sort = target.value as typeof sort
    drawGrid()
    return true
  }
  const [store, item] = [target.dataset.storeToggle, target.dataset.modToggle]
  if (!store && !item) return false
  const on = (target as HTMLInputElement).checked
  void work(async () => {
    if (store) await setOn(store, on)
    else mods = await invoke<ModsState>('mods_set_enabled', { larpExe: host.config().paths.larpExe, id: item, on })
  })
  return true
}
