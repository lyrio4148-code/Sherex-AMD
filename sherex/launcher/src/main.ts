import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'
import {
  type FieldGroup,
  advancedGroup,
  advancedGroups,
  autoCenterOptions,
  gameTabPathKeys,
  controlFields,
  playstationFields,
  repeatedSettings,
  settingsGroups,
  icons,
  isBinarySwitchDef,
  keybindGroups,
  launchFields,
  pathFields,
  promptStyleOptions,
  segmentedTitleControls,
  settingsTabs,
  sprintModeOptions,
  type LaunchFieldMeta,
  type SegmentedOption,
} from './controls'
import {
  applyThemeToDocument,
  buildThemeForPreset,
  contrastInkForHex,
  CORE_TOKEN_KEYS,
  detectActivePreset,
  getPreset,
  hasCustomTokenOverrides,
  isValidHex,
  normalizeHex,
  resolveEffectiveTokens,
  THEME_TOKENS,
} from './palette'
import type {
  AutoCenterMode,
  Bindings,
  BindingsPayload,
  Bootstrap,
  Config,
  Definition,
  Hardware,
  LastCrash,
  LafySettings,
  LaunchOptions,
  LiveTelemetry,
  LogFilter,
  LogLine,
  Package,
  PathCheckState,
  Paths,
  PresetId,
  ProcessKind,
  ProcessStatus,
  PromptStyle,
  RuntimeProgress,
  SaveOverview,
  SaveSource,
  SetupCheck,
  SettingsTab,
  ShaderStats,
  SprintMode,
  StoredLogLine,
  Tab,
  UpdateInfo,
  ReleaseEntry,
  UpdateProgress,
  Values, TrueKeyLine } from './types'
import { applyLook, DEFAULT_LOOK, renderAppearance, setLook, themeName, themeTagline, colourName, typedColour, withAccent, look, type Look } from './aparencia'
import { type MoveId, renderColours, SPEEDS, startColours, stripOf, wakeColours } from './cores'
import { ask, toast } from './avisos'
import { lang, langPref, num, setLangPref, startTranslating, t, tr, type LangPref } from './i18n'
import { modsView, renderMods, renderSavesPage, checkModUpdates, startStore, storeAction, storeClick, storeInput } from './loja'
import { followPicked, pageEnters, slideStrip, startSlides } from './rolagem'
import { optionText } from './textos'
import './theme.css'
import './style.css'
import './shell.css'
import './pulso.css'
import './sherexxx.css'

const TABS: { id: Tab; label: string; icon: string }[] = [
  { id: 'Play', label: 'Play', icon: icons.play },
  // Sherex AMD: shown only while shaders are being prepared (`updatePrepNav`).
  { id: 'Shaders', label: 'Shaders', icon: icons.shaders },
  { id: 'Mods', label: 'Mods', icon: icons.mods },
  { id: 'Saves', label: 'Saves', icon: icons.save },
  { id: 'Settings', label: 'Settings', icon: icons.settings },
  { id: 'Setup', label: 'My PC', icon: icons.setup },
  { id: 'Runtimes', label: 'Files', icon: icons.runtimes },
  { id: 'Console', label: 'Console', icon: icons.console },
]

const TITLE_CASE: Values = {
  default: 'Auto',
  borderless: 'Borderless',
  windowed: 'Windowed',
  dlss: 'DLSS',
  fsr: 'FSR',
  xess: 'XeSS',
  rcas: 'RCAS',
  cas: 'CAS',
  off: 'Off',
  on: 'On',
  boost: 'Boost',
  hardware: 'Hardware',
  native: 'Native / DLAA (Experimental)',
  quality: 'Quality',
  balanced: 'Balanced',
  performance: 'Perf',
  'ultra quality': 'Ultra Quality (Experimental)',
  'ultra performance': 'Ultra Perf',
  '2x': '2×',
  '3x': '3×',
  '4x': '4×',
  low: 'Low',
  medium: 'Medium',
  high: 'High',
  ultra: 'Ultra',
  full: 'Full',
}

const MAX_LOG_LINES = 8000
/** The VODKA release the Sherex engine was last brought up to (its credit, in the version card). */
const VODKA_BASE = '0.8.1'
const BRAND = 'SHEREXXX'
const app = document.querySelector<HTMLDivElement>('#app')!

/* Application State */
let boot: Bootstrap
let config: Config
let tab: Tab = 'Play'
let hardware: Hardware | undefined
let values: Values = {}
let definitions = new Map<string, Definition>()
let process: ProcessStatus | undefined
let starting = false
let stopping = false
let runtimeBusy = false
let runtimeLoading = false
let runtimeProgress: RuntimeProgress | undefined
let updateInfo: UpdateInfo | undefined
let updateChecking = false
let updateInstalling = false
let updateProgress: UpdateProgress | undefined
let updateDismissed = false
let packages: Package[] = []
let runtimesChecked = false
let runtimeRequest = 0
let settingsRequest = 0
let configQueue: Promise<void> = Promise.resolve()
let settingsQueue: Promise<void> = Promise.resolve()
let pendingSettingWrites: Values = {}
let settingFlushTimer: number | undefined
let savingCount = 0
let saveFlashText = ''
let saveFlashTimer: number | undefined
let ready = false
let pathStates: Record<keyof Paths, PathCheckState> = {
  gameDir: { state: 'missing', detail: 'Checking…' },
  larpExe: { state: 'missing', detail: 'Checking…' },
  dataDir: { state: 'missing', detail: 'Checking…' },
  cacheDir: { state: 'missing', detail: 'Checking…' },
  bindings: { state: 'optional', detail: 'Optional' },
  shaderReplace: { state: 'optional', detail: 'Auto' },
}
type NoticeAction = { label: string; action: string; primary?: boolean }
let notice: { text: string; error: boolean; actions?: NoticeAction[] } | undefined
let logLines: StoredLogLine[] = []
let logFilter: LogFilter = 'all'
let autoScroll = true
let search = ''
let settingsTab: SettingsTab = 'graphics'
let untestedOpen = false
let paletteOpen = false
let tokensOpen = false
let colorSaveTimer: number | undefined
let bindingsState: Bindings | undefined
// Sherex AMD 1.17: the Lafy Music page (launcher `lafy.rs`).
let lafyState: LafySettings | undefined
/** What the files said when they were last read: only what you change here is written over them. */
let lafyBase: LafySettings | undefined
let lafyLoading = false
let lafyError: string | undefined
let lafyNote = ''
// The page saves itself as it changes (every other setting does): a link pasted and then Play used to
// stay on the screen only, behind a Salvar button (12/12, the user's YouTube playlist).
let lafySaveTimer: number | undefined
let lafyDirty = false
/** The Lafy command (its `radio.ini` name) waiting for its new key. */
let lafyCapturing: string | undefined
let lafyEdits = 0
let lafySaving: Promise<void> = Promise.resolve()
let bindingsPath = ''
let bindingsExists = false
let bindingsLoading = false
let bindingsError: string | undefined
let bindingsSaveTimer: number | undefined
let capturingBind: { action: string; index: number | null } | null = null
// Sherex AMD 2.1.28: TrueKeys' key editor (the Controls tab with TrueKeys on).
let tkLines: TrueKeyLine[] | null = null
let tkError: string | undefined
let tkLoading = false
let tkSection = 'foot'
let tkCapturing: TrueKeyLine | null = null
let lookKeysOpen = false

let telemetry: LiveTelemetry = { startedAt: null, fps: null, frameMs: null }
let shaderStats: ShaderStats = { translated: null, total: null, cached: null, pipelines: null }
let shaderPipelineSum = 0

/* ============================================================================
 * Utilities
 * ============================================================================ */

function el<T extends HTMLElement = HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null
}

function esc(value: unknown): string {
  return String(value ?? '').replace(/[&<>"']/g, ch => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  })[ch]!)
}

function displayToken(value: string): string {
  return TITLE_CASE[value] ?? value
}

function baseName(path: string): string {
  const clean = path.replace(/[\\/]+$/, '')
  return clean.split(/[\\/]/).pop() || clean
}

function formatBytes(bytes: number): string {
  if (bytes >= 1024 ** 3) return (bytes / 1024 ** 3).toFixed(1).replace(/\.0$/, '') + ' GiB'
  if (bytes >= 1024 ** 2) return (bytes / 1024 ** 2).toFixed(1).replace(/\.0$/, '') + ' MiB'
  if (bytes >= 1024) return Math.round(bytes / 1024) + ' KiB'
  return bytes + ' B'
}

function formatDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(totalSec / 3600)
  const mins = Math.floor((totalSec % 3600) / 60)
  const secs = totalSec % 60
  const pad = (n: number) => String(n).padStart(2, '0')
  return hours > 0 ? `${pad(hours)}:${pad(mins)}:${pad(secs)}` : `${pad(mins)}:${pad(secs)}`
}

function formatTimestamp(): string {
  const d = new Date()
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

function compactGpuName(gpu: string | null | undefined): string {
  if (!gpu) return hardware ? 'No GPU reported' : 'Detecting…'
  return gpu
    .replace(/\bNVIDIA\s+GeForce\s+/i, '')
    .replace(/\bAMD\s+Radeon\s+/i, 'Radeon ')
    .replace(/\bIntel\(R\)\s+/i, 'Intel ')
    .replace(/\(TM\)|\(R\)/g, '')
    .replace(/\s+/g, ' ')
    .trim()
}

function isNvidiaGpu(): boolean {
  return !hardware?.gpu || /nvidia|geforce|rtx|gtx/i.test(hardware.gpu)
}

function isIntelGpu(): boolean {
  return Boolean(hardware?.gpu && /\bintel\b|\barc\b/i.test(hardware.gpu))
}

/** Whether this card gets XeSS past 2x from the unlocker (an AMD one: Intel's own go to 4x, NVIDIA has its own switch). */
function xessUnlocks(): boolean {
  return Boolean(hardware?.gpu) && !isNvidiaGpu() && !isIntelGpu()
}

/** The multiplier picked: settings.ini stops at 4x, so 5x and 6x are kept by the launcher (`xemfgFrames`). */
function frameGenerationValue(): string {
  const fg = settingValue('frame_generation')
  const frames = config.launch.xemfgFrames
  return fg === '4x' && settingValue('frame_generator') === 'xess' && xessUnlocks() && config.launch.useMfgUnlocker && frames > 4
    ? `${Math.min(6, Math.round(frames))}x`
    : fg
}

function frameGenerationOptions(): SegmentedOption[] {
  const gen = settingValue('frame_generator')
  const base = segmentedTitleControls.frame_generation
  if (gen === 'xess' && xessUnlocks()) {
    return [...base, { value: '5x', label: '5×' }, { value: '6x', label: '6×' }]
  }
  const xessHeld = gen === 'xess' && !isIntelGpu()
  if (!xessHeld && gen !== 'fsr') return base
  const reason = xessHeld
    ? t('On NVIDIA, XeSS makes 2× unless the switch above is on.', 'Na NVIDIA, o XeSS gera 2×, a não ser que a opção de cima esteja ligada.')
    : t('FSR makes 2×; past that Sherex draws the other frames (experimental).', 'O FSR gera 2×; acima disso o Sherex monta os outros quadros (experimental).')
  return base.map(opt => (opt.value === '3x' || opt.value === '4x' ? { ...opt, title: reason } : opt))
}

/** Saves the multiplier and, past 2x with XeSS on an AMD card, gets the file it needs. */
function saveFrameGeneration(value: string): void {
  const frames = Number.parseInt(value, 10)
  const unlock = settingValue('frame_generator') === 'xess' && xessUnlocks()
  if (xessUnlocks()) {
    config.launch.useMfgUnlocker = unlock && frames > 2
    if (frames > 2) config.launch.xemfgFrames = Math.min(6, frames)
    config.launch.sherexCustom = true
    void saveConfig().catch(() => undefined)
  }
  saveTitleSetting('frame_generation', frames > 4 ? '4x' : value)
  if (unlock && frames > 2) void getXessUnlock()
}

const xessUnlockMissing = (): boolean => packages.some(p => p.id === 'mfg' && p.status !== 'Verified')

async function getXessUnlock(): Promise<void> {
  if (!runtimesChecked) await refreshRuntimes(false)
  if (!xessUnlockMissing() || runtimeBusy) return
  toast(t('Getting the file XeSS 3× to 6× needs…', 'Baixando o arquivo que o XeSS 3× a 6× usa…'))
  await installRuntimeIds(['mfg'])
  refreshSettingsViewPreservingFocus()
}

function larpRootDir(): string {
  return config.paths.larpExe.replace(/[\\/][^\\/]+$/, '')
}

function isBusyProcess(): boolean {
  return starting || !!process?.active
}

function settingValue(key: string): string {
  return pendingSettingWrites[key] ?? values[key] ?? 'default'
}

function isTitleModified(key: string): boolean {
  return settingValue(key) !== 'default'
}

function isLaunchModified(key: keyof LaunchOptions): boolean {
  return config.launch[key] !== boot.defaultLaunch[key]
}

function isFieldModified(key: string): boolean {
  if (key === 'resolution') return config.launch.resolution !== boot.defaultLaunch.resolution
  const def = definitions.get(key)
  if (def && !def.launchOnly) return isTitleModified(key)
  return isLaunchModified(key as keyof LaunchOptions)
}

function dlssFgStackState(): {
  checked: boolean
  dlssReady: boolean
  streamlineReady: boolean
  mfgReady: boolean
  missingIds: string[]
} {
  if (!runtimesChecked || packages.length === 0) {
    return { checked: false, dlssReady: false, streamlineReady: false, mfgReady: false, missingIds: [] }
  }
  const ok = (id: string) => {
    const p = packages.find(pkg => pkg.id === id)
    return !!p && p.status !== 'Missing'
  }
  const dlssReady = ok('dlss')
  const streamlineReady = ok('streamline')
  const mfgReady = ok('mfg')
  const missingIds: string[] = []
  if (!dlssReady) missingIds.push('dlss')
  if (!streamlineReady) missingIds.push('streamline')
  if (!mfgReady) missingIds.push('mfg')
  return { checked: true, dlssReady, streamlineReady, mfgReady, missingIds }
}

/** Contextual dimming rules inspired by Downhill Revived (`when` + `offHint`). */
function getFieldDimState(key: string): { disabled: boolean; offHint?: string } {
  const up = settingValue('upscaler')
  const fg = settingValue('frame_generation')
  const fgOff = fg === 'default' || fg === 'off'
  const gen = settingValue('frame_generator')

  if (key === 'upscaler_mode' || key === 'upscaler_sharpening') {
    if (up === 'off') return { disabled: true, offHint: 'Only when Upscaler is enabled.' }
  }
  if (key === 'dlssPreset' || key === 'ray_reconstruction' || key === 'dlssInt8') {
    if (up === 'off' || up === 'fsr' || up === 'xess') {
      return { disabled: true, offHint: 'Only when Upscaler is set to DLSS or Auto.' }
    }
  }
  if (key === 'upscaler_sharpener') {
    if (up === 'off' || up === 'fsr' || up === 'xess') {
      return { disabled: true, offHint: 'Only when Upscaler is set to DLSS or Auto (FSR/XeSS handle sharpening).' }
    }
    const sharp = settingValue('upscaler_sharpening')
    if (sharp === 'off') {
      return { disabled: true, offHint: 'Turn on Upscaler Sharpening above to choose RCAS or CAS.' }
    }
  }
  if (key === 'frame_generator') {
    if (fgOff) return { disabled: true, offHint: 'Turn on Frame Generation above to choose DLSS, FSR, or XeSS.' }
  }
  if (key === 'useMfgUnlocker') {
    if (fgOff) return { disabled: true, offHint: t('Turn on frame generation above first.', 'Ligue a geração de quadros ali em cima primeiro.') }
    if (gen === 'fsr' || gen === 'xess') return { disabled: true, offHint: 'Only used with DLSS Frame Generation.' }
  }
  return { disabled: false }
}

/* ============================================================================
 * Notices & Instant Auto-Save Persistence
 * ============================================================================ */

function setNotice(text?: unknown, error = false, actions?: NoticeAction[]): void {
  notice = text === undefined || text === '' ? undefined : { text: String(text), error, actions }
  renderNotice()
}

function refineFailureNotice(raw: string): { text: string; actions: NoticeAction[] } {
  const isPagefileOom = /os error 1455|virtual memory \/ pagefile|paging file is too small/i.test(raw)
  const isGpuReset = /0x887a000[567]|gpu driver reset|device removed/i.test(raw)
  const isVramOrOom = !isPagefileOom && /0xc0000409|out of vram/i.test(raw)
  const missingFixes = setupChecks.filter(c => c.fix && c.id !== 'gpu' && c.id !== 'driver')
  const warnings = setupChecks.filter(c => (c.status === 'bad' || c.status === 'warn') && !c.fix)

  const actions: NoticeAction[] = []
  if (missingFixes.length > 0) {
    actions.push({ label: `Apply missing fixes (${missingFixes.length})`, action: 'setup-apply-all', primary: true })
    actions.push({ label: 'Open PC Setup', action: 'notice-open-setup' })
  }

  if (isPagefileOom) {
    const pf = setupChecks.find(c => c.id === 'pagefile')
    if (pf?.fix) {
      return {
        text: `Windows ran out of virtual memory / pagefile (os error 1455): ${pf.detail} Click below to set your pagefile to System Managed, then restart Windows.`,
        actions: [
          { label: 'Set Pagefile to System Managed', action: 'setup-apply-all', primary: true },
          { label: 'Open PC Setup', action: 'notice-open-setup' },
          { label: 'Open Logs Folder', action: 'open-logs' },
        ],
      }
    }
    const detail = pf?.status === 'warn' ? ` ${pf.detail}` : ' Free up 20+ GB on your Windows drive (or add a pagefile on another SSD) and close browsers/heavy apps.'
    return {
      text: `Windows ran out of virtual memory / pagefile (os error 1455): Commit limit was exhausted.${detail}`,
      actions: [
        { label: 'Open PC Setup', action: 'notice-open-setup' },
        { label: 'Open Logs Folder', action: 'open-logs' },
      ],
    }
  }

  // Sherex: a placa travada não é falta de memória; a mensagem do motor já diz o que fazer (`CARD_HUNG`).
  if (/placa de vídeo travou/i.test(raw)) {
    return { text: raw, actions: [{ label: 'Open Logs Folder', action: 'open-logs', primary: true }] }
  }

  if (isGpuReset || isVramOrOom) {
    const code = /0x887a0006/i.test(raw)
      ? '0x887A0006'
      : /0x887a0007/i.test(raw)
        ? '0x887A0007'
        : isVramOrOom
          ? '0xC0000409'
          : '0x887A0005'
    const prefix = isVramOrOom
      ? `Out of VRAM / memory (${code})`
      : `GPU Driver Reset / Device Removed (${code})`

    if (missingFixes.length > 0) {
      const names = missingFixes.map(c => c.title).join(', ')
      return {
        text: `${prefix}: ${missingFixes.length} PC Setup ${missingFixes.length === 1 ? 'fix is' : 'fixes are'} not applied yet (${names}). Apply them below and try again.`,
        actions: [...actions, { label: 'Open Logs Folder', action: 'open-logs' }],
      }
    }

    // All PC Setup fixes are already applied — only suggest settings not yet lowered.
    const tips: string[] = []
    const tex = String(settingValue('texture_detail') ?? 'default').toLowerCase()
    if (tex === 'default' || tex === 'full' || tex === '0') tips.push('lower Texture Detail (-1 or -2)')
    const fg = String(settingValue('frame_generation') ?? 'off').toLowerCase()
    if (fg !== 'off' && fg !== 'default' && fg !== '0') tips.push('try Frame Generation Off')
    const mode = String(settingValue('upscaler_mode') ?? '').toLowerCase()
    if (mode === 'native' || mode === 'ultra quality' || mode === 'quality') {
      tips.push('lower Upscaler Mode to Balanced or Performance')
    }
    if (config.launch.console === 'series-x') {
      tips.push('try Series S profile to cut VRAM usage')
    }
    if (warnings.length > 0) {
      tips.push(`check ${warnings.map(w => w.title).join(', ')} in PC Setup`)
    }
    tips.push('close browsers and overlays (Discord, GeForce Experience, RivaTuner)')

    const nextStep = tips.length > 0 ? `To reduce GPU memory pressure: ${tips.join('; ')}.` : ''
    return {
      text: `${prefix}: your PC Setup checks already pass. ${nextStep} If it keeps happening, share your logs from Open Logs Folder.`,
      actions: [
        { label: 'Open Graphics Settings', action: 'notice-open-graphics', primary: true },
        { label: 'Open Logs Folder', action: 'open-logs' },
      ],
    }
  }

  actions.push({ label: 'Open Logs Folder', action: 'open-logs' })
  return { text: raw, actions }
}

function renderNotice(): void {
  const host = el('notice')
  if (!host) return
  if (!notice) {
    host.hidden = true
    return
  }
  host.hidden = false
  host.classList.toggle('error', notice.error)
  const actionsHtml = notice.actions?.length
    ? `<div class="notice-actions">${notice.actions
        .map(a => `<button type="button" class="btn sm${a.primary ? ' primary' : ''}" data-action="${esc(a.action)}"><span>${esc(a.label)}</span></button>`)
        .join('')}</div>`
    : ''
  host.innerHTML = `<div class="notice-body"><span>${esc(notice.text)}</span>${actionsHtml}</div>
    <button type="button" class="notice-close" data-action="dismiss-notice" aria-label="Dismiss notice">${icons.close}</button>`
}

function flashSaved(label: string): void {
  saveFlashText = label
  window.clearTimeout(saveFlashTimer)
  updateSyncPill()
  saveFlashTimer = window.setTimeout(() => {
    saveFlashText = ''
    updateSyncPill()
  }, 2400)
}

function updateSyncPill(): void {
  const pill = el('settings-sync-pill')
  if (!pill) return
  if (savingCount > 0) {
    pill.classList.add('is-busy')
    pill.innerHTML = `<span class="dot live"></span><span>Saving…</span>`
  } else if (saveFlashText) {
    pill.classList.remove('is-busy')
    pill.innerHTML = `<span class="dot ok"></span><span>${esc(saveFlashText)}</span>`
  } else {
    pill.classList.remove('is-busy')
    pill.innerHTML = `<span class="dot ok"></span><span>Auto-saved</span>`
  }
  pill.classList.toggle('is-flash', savingCount === 0 && !!saveFlashText)
  pill.title = 'Changes save automatically'
}

function saveConfig(flashLabel?: string): Promise<void> {
  const snapshot = structuredClone(config)
  savingCount++
  updateSyncPill()
  const write = configQueue.then(() => invoke<void>('save_config', { config: snapshot }))
  configQueue = write
    .then(() => {
      if (flashLabel) flashSaved(`Saved · ${flashLabel}`)
    })
    .catch(error => setNotice(error, true))
    .finally(() => {
      savingCount = Math.max(0, savingCount - 1)
      updateSyncPill()
    })
  return write
}

function flushSettingWrites(flashLabel?: string): Promise<void> {
  window.clearTimeout(settingFlushTimer)
  settingFlushTimer = undefined
  const batch = { ...pendingSettingWrites }
  const keys = Object.keys(batch)
  if (!keys.length) return settingsQueue
  pendingSettingWrites = {}

  if (!config.paths.dataDir) {
    setNotice('Configure Data Directory in Settings → Game & Paths to save settings.ini.', true)
    return Promise.resolve()
  }

  savingCount++
  settingsRequest++
  updateSyncPill()
  const dataDir = config.paths.dataDir
  const write = settingsQueue.then(() => invoke<Values>('save_settings', { dataDir, changes: batch }))
  settingsQueue = write
    .then(result => {
      values = result
      if (flashLabel) flashSaved(`Saved · ${flashLabel}`)
    })
    .catch(error => {
      setNotice(error, true)
      void refreshSettings()
    })
    .finally(() => {
      savingCount = Math.max(0, savingCount - 1)
      updateSyncPill()
    })
  return settingsQueue
}

function saveTitleSetting(key: string, nextValue: string, label?: string, debounceMs = 0): void {
  if (!config.launch.sherexCustom && (RT_KEYS.has(key) || ['upscaler', 'upscaler_mode', 'scaling_mode', 'frame_generation', 'frame_generator'].includes(key))) {
    config.launch.sherexCustom = true
    void saveConfig(t('Custom', 'Personalizado')).catch(() => undefined)
  }
  if (nextValue === 'default') delete values[key]
  else values[key] = nextValue
  pendingSettingWrites[key] = nextValue

  // Sherex AMD: 3×/4× stay as picked with any generator (the engine makes what the GPU can).

  const readable = label ?? optionText(key, definitions.get(key)?.label ?? key, '').label
  const valLabel = nextValue === 'default' ? 'Auto' : formatChoiceLabel(nextValue)
  const flashMsg = `${readable}: ${valLabel}`

  if (debounceMs > 0) {
    window.clearTimeout(settingFlushTimer)
    settingFlushTimer = window.setTimeout(() => {
      void flushSettingWrites(flashMsg)
    }, debounceMs)
  } else {
    void flushSettingWrites(flashMsg)
  }
}

function scheduleColorSave(): void {
  window.clearTimeout(colorSaveTimer)
  colorSaveTimer = window.setTimeout(() => {
    void saveConfig().catch(() => undefined)
  }, 220)
}

/* ============================================================================
 * Live Process Log Parsing (FPS & Shader Prep Counters)
 * ============================================================================ */

function resetLiveMetrics(kind: ProcessKind): void {
  telemetry = { startedAt: Date.now(), fps: null, frameMs: null }
  if (kind === 'shaders') {
    shaderStats = { translated: null, total: null, cached: null, pipelines: null }
    shaderPipelineSum = 0
  }
}

/* Sherex AMD (test 143): behind the game the launcher took about a third of a core and never stopped: the theme's
 * breathing background repainted the whole window at every refresh, the settings files were read again every
 * 2.5 s and the console was counted at every line of the game's log. On a 6-core PC that time is the game's.
 * Out of focus nothing moves; with the game running too, only what the 5 s report brings is drawn. A preparation
 * keeps its bars moving. */
let quietWindow = false
let logBehind = false

function quietForGame(): boolean {
  return quietWindow && !!process?.active && process.kind === 'play'
}

function syncQuiet(): void {
  const busyWithOther = !!process?.active && process.kind !== 'play'
  const quiet = !document.hasFocus() && !busyWithOther
  if (quiet !== quietWindow) {
    quietWindow = quiet
    document.documentElement.toggleAttribute('data-quiet', quiet)
  }
  wakeColours()
  if (logBehind && !quietForGame()) {
    logBehind = false
    updateConsoleFilterCounts()
    if (tab === 'Console') renderPane()
  }
}

function ingestLogMetrics(line: LogLine): void {
  const text = line.text
  if (process?.active && process.kind === 'play') {
    const fpsMatch = text.match(/\b(\d+(?:\.\d+)?)\s*fps(?:,\s*(\d+(?:\.\d+)?)\s*ms\/frame)?/i)
    if (fpsMatch) {
      const fps = Number.parseFloat(fpsMatch[1])
      if (Number.isFinite(fps)) telemetry.fps = fps
      if (fpsMatch[2]) {
        const ms = Number.parseFloat(fpsMatch[2])
        if (Number.isFinite(ms)) telemetry.frameMs = ms
      }
      updateHeroLiveReadout()
      updateTopbarLiveChip()
    }
  }

  if (process?.active && process.kind === 'shaders') {
    let changed = false
    const prog = text.match(/PROGRESS\s+(\d+)\/(\d+)/i)
    if (prog) {
      shaderStats.translated = Number.parseInt(prog[1], 10)
      shaderStats.total = Number.parseInt(prog[2], 10)
      changed = true
    }
    const progs = text.match(/programs\s+(\d+)\s+translated\s+of\s+(\d+)/i)
    if (progs) {
      shaderStats.translated = Number.parseInt(progs[1], 10)
      shaderStats.total = Number.parseInt(progs[2], 10)
      changed = true
    }
    const cachedKv = text.match(/(?:cached|cache\s*hits?)[=:\s]+(\d+)/i)
    if (cachedKv) {
      shaderStats.cached = Number.parseInt(cachedKv[1], 10)
      changed = true
    } else {
      const dups = text.match(/containers\s+\d+\s+\((\d+)\s+duplicates?\s+skipped\)/i)
      if (dups) {
        shaderStats.cached = Number.parseInt(dups[1], 10)
        changed = true
      }
    }
    const pipeKv = text.match(/pipelines[=:\s]+(\d+)/i)
    if (pipeKv) {
      shaderStats.pipelines = Number.parseInt(pipeKv[1], 10)
      changed = true
    } else {
      const dxilPipe = text.match(/(\d+)\s+pipelines\b/i)
      if (dxilPipe) {
        shaderPipelineSum += Number.parseInt(dxilPipe[1], 10)
        shaderStats.pipelines = shaderPipelineSum
        changed = true
      }
    }
    if (changed) updateShaderDrawer()
  }
}

/* ============================================================================
 * Chrome, Navigation & Live Indicator Updates
 * ============================================================================ */

function getPageTitleHtml(): string {
  if (tab === 'Setup') return t('My <b>PC</b>', 'Meu <b>PC</b>')
  if (tab === 'Mods') return t('Your <b>mods</b>', 'Seus <b>mods</b>')
  if (tab === 'Runtimes') return t('Game <b>files</b>', 'Arquivos do <b>jogo</b>')
  if (tab === 'Shaders') return t('Preparing <b>shaders</b>', 'Preparando <b>shaders</b>')
  if (tab === 'Saves') return t('Your <b>saves</b>', 'Seus <b>saves</b>')
  if (tab === 'Settings') return t('Settings', 'Configurações')
  if (tab !== 'Play') return esc(tab)
  if (process?.active && process.kind === 'play') return t('Playing <b>GTA VI</b>', 'Jogando <b>GTA VI</b>')
  if (process?.active && process.kind === 'shaders') return t('Preparing <b>shaders</b>', 'Preparando <b>shaders</b>')
  if (!ready) return t('Set up <b>SHEREXXX</b>', 'Configure o <b>SHEREXXX</b>')
  return t('Ready to <b>play</b>', 'Pronto para <b>jogar</b>')
}

function getTopbarSubtitle(): string {
  switch (tab) {
    case 'Play':
      return ready
        ? t('What you change here saves by itself and applies when the game opens.', 'O que você muda aqui salva sozinho e vale quando o jogo abrir.')
        : t('Two steps: show where the game is and where vodka.exe is. The rest is set up for you.', 'Dois passos: mostre onde está o jogo e onde está o vodka.exe. O resto é configurado para você.')
    case 'Mods':
      return t(
        'Download, turn on and turn off with one click. Close the game first.',
        'Baixe, ligue e desligue com um clique. Feche o jogo antes.',
      )
    case 'Setup':
      return t('Looks for what usually causes crashes and low FPS, and fixes it in one click.', 'Procura o que costuma causar queda e FPS baixo, e conserta em um clique.')
    case 'Settings':
      return t('Everything saves by itself and applies the next time the game opens.', 'Tudo salva sozinho e vale na próxima vez que o jogo abrir.')
    case 'Runtimes':
      return t('What the game needs to run on your card. It comes with the package.', 'O que o jogo precisa para rodar na sua placa. Já vem no pacote.')
    case 'Console':
      return `${logLines.length.toLocaleString()} lines captured`
    case 'Saves':
      return t(
        'Go back to your save, start at another point of the story, or bring a save of this PC.',
        'Volte para o seu save, comece em outro ponto da história ou traga um save deste PC.',
      )
    case 'Shaders':
      return t(
        'Translating the shaders before playing saves the stutter of making them in game. Other tabs stay usable meanwhile.',
        'Traduzir os shaders antes de jogar evita as travadas de fazê-los no jogo. As outras abas continuam livres enquanto isso.',
      )
  }
}

function updateTopbarLiveChip(): void {
  const chip = el('topbar-live-chip')
  if (!chip) return
  if (process?.active) {
    chip.hidden = false
    const label = el('topbar-live-label')
    if (label) {
      if (process.kind === 'play') {
        const elapsed = telemetry.startedAt ? formatDuration(Date.now() - telemetry.startedAt) : '00:00'
        const fpsPart = telemetry.fps != null ? ` · ${telemetry.fps.toFixed(0)} FPS` : ''
        label.textContent = `Running ${elapsed}${fpsPart}`
      } else if (process.kind === 'shaders') {
        const partial = scan076(process.message)
        const pct = partial ? " · " + partial.pct + "%*" :
          process.done != null && process.total != null && process.total > 0
            ? ` ${Math.round((Math.min(process.done, process.total) / process.total) * 100)}%`
            : ''
        label.textContent = `Shaders${pct}`
      } else {
        label.textContent = 'NV Profile…'
      }
    }
  } else if (runtimeBusy) {
    chip.hidden = false
    const label = el('topbar-live-label')
    if (label) label.textContent = runtimeProgress?.message ? `Installing · ${runtimeProgress.message}` : 'Installing runtimes…'
  } else {
    chip.hidden = true
  }
}

function updateChrome(): void {
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-tab]')) {
    const selected = btn.dataset.tab === tab
    btn.setAttribute('aria-selected', String(selected))
    btn.tabIndex = selected ? 0 : -1
  }

  const runtimesBadge = el('nav-badge-runtimes')
  if (runtimesBadge) {
    const missing = packages.filter(p => p.status !== 'Verified' && runtimeNeed(p) === 'must').length
    if (!runtimesChecked || packages.length === 0 || missing === 0) {
      runtimesBadge.hidden = true
    } else {
      runtimesBadge.hidden = false
      runtimesBadge.textContent = String(missing)
    }
  }

  const consoleDot = el('nav-dot-console')
  if (consoleDot) consoleDot.hidden = !process?.active

  const statusDot = el('rail-status-dot')
  const statusText = el('rail-status-text')
  if (statusDot && statusText) {
    statusDot.className = 'dot'
    if (stopping) {
      statusDot.classList.add('warn')
      statusText.textContent = 'Stopping…'
    } else if (process?.active) {
      statusDot.classList.add('live')
      if (process.kind === 'play') {
        const elapsed = telemetry.startedAt ? formatDuration(Date.now() - telemetry.startedAt) : '00:00'
        statusText.textContent = `Running · ${elapsed}`
      } else if (process.kind === 'shaders') {
        const partial = scan076(process.message)
        const pct = partial ? " · " + partial.pct + "%*" :
          process.done != null && process.total != null && process.total > 0
            ? ` · ${Math.round((Math.min(process.done, process.total) / process.total) * 100)}%`
            : ''
        statusText.textContent = `Shaders${pct}`
      } else {
        statusText.textContent = 'NV Profile…'
      }
    } else if (starting) {
      statusDot.classList.add('live')
      statusText.textContent = 'Starting…'
    } else if (updateInstalling) {
      statusDot.classList.add('live')
      statusText.textContent = 'Updating…'
    } else if (runtimeBusy) {
      statusDot.classList.add('live')
      statusText.textContent = 'Installing…'
    } else if (process?.failed) {
      statusDot.classList.add('danger')
      statusText.textContent = 'Last run failed'
    } else if (ready) {
      statusDot.classList.add('ok')
      statusText.textContent = 'Ready to play'
    } else {
      statusDot.classList.add('warn')
      statusText.textContent = 'Setup required'
    }
  }

  const titleEl = el('topbar-title')
  const metaEl = el('topbar-meta')
  if (titleEl) titleEl.innerHTML = getPageTitleHtml()
  if (metaEl) metaEl.textContent = getTopbarSubtitle()
  updateTopbarLiveChip()

  const quickLaunch = el<HTMLButtonElement>('topbar-launch')
  if (quickLaunch) {
    const isRunning = !!process?.active
    const label = isRunning
      ? stopping
        ? process?.kind === 'play' ? 'Stopping…' : 'Canceling…'
        : process?.kind === 'play' ? 'Stop' : 'Cancel'
      : starting
        ? 'Starting…'
        : 'Play'
    quickLaunch.innerHTML = `${isRunning ? icons.stop : icons.play}<span>${label}</span>`
    quickLaunch.classList.toggle('is-running', isRunning)
    quickLaunch.disabled = stopping || starting || runtimeBusy || updateInstalling || (!isRunning && !ready)
    quickLaunch.title = !isRunning && !ready ? 'Finish setup on the Play page first' : ''
  }

  updateHeroButtons()
  updateShaderDrawer()
  updateSyncPill()
  drawUpdateUi()

  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-process]')) {
    btn.disabled = isBusyProcess() || runtimeBusy || updateInstalling || !config.paths.larpExe
  }
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-runtime]')) {
    btn.disabled = isBusyProcess() || runtimeBusy || updateInstalling || btn.dataset.unavailable === 'true'
  }
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-action="install-dlss-fg"]')) {
    btn.disabled = isBusyProcess() || runtimeBusy || updateInstalling || !config.paths.larpExe
  }
}

/* ============================================================================
 * Shared Control Renderers (Clean Flat Hairline Rows)
 * ============================================================================ */

function formatChoiceLabel(value: string): string {
  if (TITLE_CASE[value]) return TITLE_CASE[value]
  if (/^\d+x\d+$/.test(value)) return value.replace('x', '×')
  return value.charAt(0).toUpperCase() + value.slice(1)
}

function renderSegmentedHtml(
  kind: 'setting' | 'option',
  key: string,
  current: string,
  options: SegmentedOption[],
  disabled = false,
): string {
  return `<div class="segmented" role="radiogroup" aria-label="${esc(key)}">${options
    .map(opt => {
      const pressed = opt.matches ? opt.matches.includes(current) : current === opt.value
      const isDisabled = disabled || Boolean(opt.disabled)
      const titleAttr = opt.title ? ` title="${esc(opt.title)}"` : ''
      return `<button type="button" class="seg-btn" data-seg-kind="${kind}" data-seg-key="${esc(key)}" data-seg-value="${esc(opt.value)}" aria-pressed="${pressed}"${titleAttr}${isDisabled ? ' disabled' : ''}>${esc(opt.label)}</button>`
    })
    .join('')}</div>`
}

function formatSliderReadout(
  key: string,
  val: string,
): { text: string; isDefault: boolean; index: number; min: number; max: number; pct: number } {
  if (key === 'upscaler_sharpening') {
    const steps = ['off', '0.1', '0.2', '0.3', '0.4', '0.5', '0.6', '0.7', '0.8', '0.9', '1']
    if (val === 'default') return { text: 'Auto (0.2)', isDefault: true, index: 2, min: 0, max: 10, pct: 20 }
    if (val === 'off') return { text: 'Off', isDefault: false, index: 0, min: 0, max: 10, pct: 0 }
    const idx = Math.max(0, steps.indexOf(val))
    const numeric = Number.parseFloat(val)
    return {
      text: Number.isFinite(numeric) ? numeric.toFixed(1) : val,
      isDefault: false,
      index: idx,
      min: 0,
      max: 10,
      pct: (idx / 10) * 100,
    }
  }
  if (val === 'default') {
    return { text: 'Auto (2.40)', isDefault: true, index: 15, min: 0, max: 30, pct: 50 }
  }
  const num = Number.parseInt(val, 10)
  const clamped = Number.isFinite(num) ? Math.min(30, Math.max(0, num)) : 15
  const gammaVal = (clamped * 0.0533 + 1.6).toFixed(2)
  return {
    text: `${clamped} · ${gammaVal}γ`,
    isDefault: false,
    index: clamped,
    min: 0,
    max: 30,
    pct: (clamped / 30) * 100,
  }
}

function renderResolutionSelectHtml(id: string): string {
  const resDef = definitions.get('resolution')
  const choices = resDef?.choices ?? ['1280x720', '1600x900', '1920x1080', '2560x1440', '3840x2160']
  const current = config.launch.resolution
  const opts: [string, string][] = [
    ['default', 'Auto (Desktop)'],
    ...choices.map(c => [c, formatChoiceLabel(c)] as [string, string]),
  ]
  return `
    <div class="select-wrap">
      <select id="${id}" class="select-native" data-option="resolution">
        ${opts.map(([v, l]) => `<option value="${esc(v)}"${current === v ? ' selected' : ''}>${esc(l)}</option>`).join('')}
      </select>
      <span class="select-chevron">${icons.chevron}</span>
    </div>`
}

/** The game asserts at a native render size on Series S, so Native / DLAA is Series X only. */
function isSeriesS(): boolean {
  return config.launch.console === 'series-s'
}

/** A setting's choices as this console can take them. */
function choicesFor(key: string, choices: string[]): string[] {
  return key === 'upscaler_mode' && isSeriesS() ? choices.filter(c => c !== 'native') : choices
}

/** On Series S a saved Native / DLAA becomes Quality. */
function dropNativeOnSeriesS(): void {
  if (isSeriesS() && settingValue('upscaler_mode') === 'native') {
    saveTitleSetting('upscaler_mode', 'quality', 'Upscaler Mode (Native is Series X only)')
  }
}

function renderUpscalerModeSelectHtml(id: string, disabled = false): string {
  const def = definitions.get('upscaler_mode')
  const choices = choicesFor('upscaler_mode', def?.choices ?? ['native', 'ultra quality', 'quality', 'balanced', 'performance', 'ultra performance'])
  const current = settingValue('upscaler_mode')
  const opts: [string, string][] = [
    ['default', 'Auto'],
    ...choices.map(c => [c, formatChoiceLabel(c)] as [string, string]),
  ]
  return `
    <div class="select-wrap">
      <select id="${id}" class="select-native" data-setting="upscaler_mode"${disabled ? ' disabled' : ''}>
        ${opts.map(([v, l]) => `<option value="${esc(v)}"${current === v ? ' selected' : ''}>${esc(l)}</option>`).join('')}
      </select>
      <span class="select-chevron">${icons.chevron}</span>
    </div>`
}

/* ============================================================================
 * PLAY VIEW (First-Run 2-Step Setup OR Ready Quick-Launch + Quick Graphics)
 * ============================================================================ */

// The Play/Stop button lives in the footer (updateChrome); the Play page only shows live stats.
function updateHeroButtons(): void {
  updateHeroLiveReadout()
}

function updateHeroLiveReadout(): void {
  const box = el('hero-telemetry')
  if (!box) return
  const show = !!process?.active && process.kind === 'play'
  box.hidden = !show
  if (!show) return

  const elapsedEl = el('telemetry-elapsed')
  const fpsEl = el('telemetry-fps')
  const msEl = el('telemetry-ms')
  if (elapsedEl) {
    elapsedEl.textContent = telemetry.startedAt ? formatDuration(Date.now() - telemetry.startedAt) : '00:00'
  }
  if (fpsEl) {
    fpsEl.innerHTML = telemetry.fps != null ? `${telemetry.fps.toFixed(1)}<small>fps</small>` : '—'
  }
  if (msEl) {
    msEl.innerHTML = telemetry.frameMs != null ? `${telemetry.frameMs.toFixed(1)}<small>ms</small>` : '—'
  }
}

function scan076(message: string) {
  const m = /files scanned:\s*(\d+),\s*unique shaders:\s*(\d+),\s*processed:\s*(\d+)/i.exec(message)
  if (!m) return null
  const files = Number(m[1]), unique = Number(m[2]), processed = Number(m[3])
  if (![files, unique, processed].every(Number.isSafeInteger) || unique === 0) return null
  // Discovery and translation run concurrently. The denominator is still growing.
  return { files, unique, processed, pct: Math.min(99, Math.floor(100 * processed / unique)) }
}

function updateShaderDrawer(): void {
  const drawer = el('shader-drawer')
  if (!drawer) return
  const show = !!process?.active && process.kind === 'shaders'
  drawer.hidden = !show
  if (!show || !process) return

  const msgEl = el('shader-msg')
  const pctEl = el('shader-pct')
  const track = el('shader-track')
  const fill = el('shader-fill')
  const cTrans = el('shader-c-translated')
  const cCached = el('shader-c-cached')
  const cPipes = el('shader-c-pipelines')
  const cElapsed = el('shader-c-elapsed')
  const cancelBtn = el<HTMLButtonElement>('shader-cancel')

  const scan = scan076(process.message)
  const done = scan?.processed ?? process.done ?? shaderStats.translated
  const total = scan?.unique ?? process.total ?? shaderStats.total
  const hasDeterminate = done != null && total != null && total > 0
  const pct = scan?.pct ?? (hasDeterminate ? Math.min(100, Math.floor(100 * done / total)) : null)
  const labels = [cTrans, cCached, cPipes].map(c => c?.previousElementSibling)
  const names = scan ? [t('Processed','Processados'), t('Found','Encontrados'), t('Files','Arquivos')]
    : [t('Translated','Traduzidos'), t('Cached','Em cache'), 'Pipelines']
  labels.forEach((label,i) => { if (label && label.textContent !== names[i]) label.textContent = names[i] })
  if (msgEl) {
    if (scan) {
      msgEl.textContent = t('Partial · discovery in progress', 'Parcial · busca em andamento')
    } else if (hasDeterminate) {
      msgEl.textContent = t('Translating shaders', 'Traduzindo shaders') + ' · ' + num(done) + ' / ' + num(total)
    } else if (!process.message || /^preparing shaders$/i.test(process.message.trim()) || /^starting/i.test(process.message.trim())) {
      msgEl.textContent = t('Scanning game files…', 'Buscando nos arquivos do jogo…')
    } else {
      msgEl.textContent = process.message
    }
  }
  if (cancelBtn) cancelBtn.disabled = stopping

  if (pctEl) pctEl.textContent = pct != null ? `${pct}%` : '…'
  if (track && fill) {
    if (pct === null) track.removeAttribute('aria-valuenow')
    else track.setAttribute('aria-valuenow', String(pct))
    track.classList.toggle('indeterminate', !hasDeterminate)
    fill.style.width = pct != null ? `${pct}%` : '34%'
  }

  if (cTrans) {
    cTrans.textContent =
      done != null && total != null ? `${done.toLocaleString()} / ${total.toLocaleString()}` : done != null ? done.toLocaleString() : '—'
  }
  if (cCached) cCached.textContent = shaderStats.cached != null ? shaderStats.cached.toLocaleString() : '—'
  if (cPipes) cPipes.textContent = shaderStats.pipelines != null ? shaderStats.pipelines.toLocaleString() : '—'
  if (scan) {
    if (cTrans) cTrans.textContent = num(scan.processed)
    if (cCached) cCached.textContent = num(scan.unique)
    if (cPipes) cPipes.textContent = num(scan.files)
  }
  if (cElapsed) {
    cElapsed.textContent = telemetry.startedAt ? formatDuration(Date.now() - telemetry.startedAt) : '00:00'
  }
}

function renderFirstRunSetup(): string {
  const step1Done = pathStates.gameDir.state === 'ok'
  const step2Done = pathStates.larpExe.state === 'ok'
  const extraIssue =
    pathStates.dataDir.state !== 'ok'
      ? `Data directory: ${pathStates.dataDir.detail}`
      : pathStates.cacheDir.state !== 'ok'
        ? `Cache directory: ${pathStates.cacheDir.detail}`
        : ''

  return `
    <section class="onboarding-card" aria-label="First-time setup">
      <ol class="setup-steps">
        <li class="setup-step ${step1Done ? 'done' : 'now'}">
          <span class="step-num">${step1Done ? icons.check : '1'}</span>
          <div class="step-copy">
            <strong>Choose your game folder</strong>
            <small class="${pathStates.gameDir.state === 'error' ? 'bad' : ''}">${esc(
              step1Done ? config.paths.gameDir : pathStates.gameDir.state === 'error' ? pathStates.gameDir.detail : 'Folder containing game_scarlett_master.exe',
            )}</small>
          </div>
          <button type="button" class="btn ${step1Done ? 'sm' : 'primary sm'}" data-pick="gameDir">
            ${icons.folder}<span>${step1Done ? 'Change' : 'Choose Folder'}</span>
          </button>
        </li>
        <li class="setup-step ${step2Done ? 'done' : step1Done ? 'now' : ''}">
          <span class="step-num">${step2Done ? icons.check : '2'}</span>
          <div class="step-copy">
            <strong>Locate vodka.exe</strong>
            <small class="${pathStates.larpExe.state === 'error' ? 'bad' : ''}">${esc(
              step2Done ? config.paths.larpExe : pathStates.larpExe.state === 'error' ? pathStates.larpExe.detail : 'Found automatically when placed beside the launcher',
            )}</small>
          </div>
          <button type="button" class="btn ${step2Done ? 'sm' : step1Done ? 'primary sm' : 'sm'}" data-pick="larpExe">
            ${icons.folder}<span>${step2Done ? t('Change', 'Trocar') : t('Choose', 'Escolher')}</span>
          </button>
        </li>
      </ol>
      ${
        extraIssue
          ? `<div class="setup-extra-issue">
              <span class="dot warn"></span>
              <span>${esc(extraIssue)}</span>
              <button type="button" class="link-btn" data-jump-settings="game">Fix in Game &amp; Paths</button>
            </div>`
          : ''
      }
    </section>`
}

function renderMfgBannerOnPlay(): string {
  if (!isNvidiaGpu()) return ''
  const stack = dlssFgStackState()
  const fgVal = settingValue('frame_generation')
  const fgActive = fgVal !== 'default' && fgVal !== 'off'
  const genVal = settingValue('frame_generator')
  const usingDlssFg = fgActive && genVal !== 'fsr' && genVal !== 'xess'

  if (!stack.checked) return ''

  if (stack.streamlineReady && stack.mfgReady) {
    const enabled = config.launch.useMfgUnlocker
    return `
      <div class="mfg-inline-bar">
        <div class="mfg-inline-info">
          <span class="dot ${enabled ? 'ok' : 'hollow'}"></span>
          <span>
            <strong>MFG-Unlocker v1.7.3</strong>
            <span class="mfg-inline-sub">${
              enabled
                ? usingDlssFg
                  ? t('On: DLSS frame generation is unlocked on this card', 'Ligado: a geração de quadros do DLSS está liberada nesta placa')
                  : t('Ready: unlocks DLSS frame generation (2× to 4×) on RTX 20, 30 and 40', 'Pronto: libera a geração de quadros do DLSS (2× a 4×) nas RTX 20, 30 e 40')
                : t('Installed, but off', 'Instalado, mas desligado')
            }</span>
          </span>
        </div>
        <div class="mfg-inline-actions">
          ${
            !usingDlssFg
              ? `<button type="button" class="btn sm" data-action="apply-best-preset">${esc(t('Turn on DLSS 2×', 'Ligar o DLSS 2×'))}</button>`
              : ''
          }
          <label class="switch" title="${esc(t('Turn it on or off', 'Ligar ou desligar'))}">
            <input type="checkbox" data-option="useMfgUnlocker"${enabled ? ' checked' : ''}>
            <span class="switch-track"></span>
          </label>
        </div>
      </div>`
  }

  return `
    <div class="mfg-inline-bar is-missing">
      <div class="mfg-inline-info">
        <span class="dot warn"></span>
        <span>
          <strong>${esc(t('Free the DLSS frame generation', 'Liberar a geração de quadros do DLSS'))}</strong>
          <span class="mfg-inline-sub">${esc(t('Downloads what is missing, once. For RTX 20, 30 and 40.', 'Baixa o que falta, uma vez só. Para RTX 20, 30 e 40.'))}</span>
        </span>
      </div>
      <div class="mfg-inline-actions">
        <button type="button" class="btn sm primary" data-action="install-dlss-fg">
          ${icons.download}<span>${esc(t('Download and free it', 'Baixar e liberar'))}</span>
        </button>
      </div>
    </div>`
}

function renderXessBannerOnPlay(): string {
  if (!runtimesChecked) return ''
  const up = settingValue('upscaler')
  const fg = settingValue('frame_generation')
  const fgActive = fg !== 'default' && fg !== 'off'
  const gen = settingValue('frame_generator')
  const wantsXess = up === 'xess' || (fgActive && gen === 'xess')
  if (!wantsXess) return ''
  const missing = packages.some(pkg => pkg.id === 'xess' && pkg.status === 'Missing')
  if (!missing) return ''
  const unavailable = !config.paths.larpExe
  const disabled = unavailable || runtimeBusy || isBusyProcess() || updateInstalling
  return `
    <div class="mfg-inline-bar is-missing">
      <div class="mfg-inline-info">
        <span class="dot warn"></span>
        <span>
          <strong>${esc(t('XeSS is missing', 'Falta o XeSS'))}</strong>
          <span class="mfg-inline-sub">${esc(t("You chose an option that uses it. One click downloads it from Intel's page.", "Você escolheu uma opção que usa ele. Um clique baixa da página da Intel."))}</span>
        </span>
      </div>
      <div class="mfg-inline-actions">
        <button type="button" class="btn sm primary" data-runtime="xess" data-unavailable="${unavailable}"${disabled ? ' disabled' : ''}>
          ${icons.download}<span>${esc(t('Download', 'Baixar'))}</span>
        </button>
      </div>
    </div>`
}

function renderQuickGraphicsInner(): string {
  const up = settingValue('upscaler')
  const fg = settingValue('frame_generation')
  const fgOff = fg === 'default' || fg === 'off'
  const gen = settingValue('frame_generator')

  // The same names and sentences as in Settings: these are shortcuts to them.
  const row = (key: string, control: string, hint = optionText(key, key, '').about): string => `
      <div class="quick-item" data-no-i18n>
        <div class="quick-copy">
          <span class="quick-label">${esc(optionText(key, key, '').label)}</span>
          <small class="quick-hint">${esc(hint)}</small>
        </div>
        <div class="quick-pair">${control}</div>
      </div>`

  return `
    <div class="quick-grid">
      ${row('console', renderSegmentedHtml('option', 'console', config.launch.console, [
        { value: 'series-s', label: 'Series S' },
        { value: 'series-x', label: 'Series X' },
      ]))}
      ${row('keyboardMouse', renderSegmentedHtml('option', 'keyboardMouse', String(config.launch.keyboardMouse), [
        { value: 'false', label: t('Controller', 'Controle') },
        { value: 'true', label: t('Mouse & keyboard', 'Mouse e teclado') },
      ]))}
      ${config.launch.sherexCustom ? `${row('resolution', renderResolutionSelectHtml('quick-resolution'))}
      ${row(
        'upscaler',
        renderSegmentedHtml('setting', 'upscaler', up, segmentedTitleControls.upscaler) + renderUpscalerModeSelectHtml('quick-upscaler-mode', up === 'off'),
      )}
      ${row(
        'frame_generation',
        renderSegmentedHtml('setting', 'frame_generation', frameGenerationValue(), frameGenerationOptions()) +
          renderSegmentedHtml('setting', 'frame_generator', gen, segmentedTitleControls.frame_generator, fgOff),
        !fgOff && gen === 'xess' && xessUnlocks()
          ? t('2× is the lightest. 3× to 6× are experimental and weigh more on the card.', '2× é o mais leve. 3× a 6× são experimentais e pesam mais na placa.')
          : undefined,
      )}
      ` : ''}
      ${row('frame_rate', renderSegmentedHtml('setting', 'frame_rate', settingValue('frame_rate'), segmentedTitleControls.frame_rate))}
    </div>
    ${renderXessBannerOnPlay()}
    ${renderMfgBannerOnPlay()}`
}

function updateQuickGraphics(): void {
  const host = el('quick-graphics-body')
  if (host) host.innerHTML = renderQuickGraphicsInner()
  const presetHost = el('preset-body')
  if (presetHost) presetHost.innerHTML = renderPresetInner()
  updateChrome()
}

/* Sherex AMD: graphics presets (Máximo to Mínimo), from the launcher's `presets.rs`, as this PC's card gets them:
 * `launch` has the launcher options that go with each; `standardFits` is whether "Padrão Sherex" is the engine's fixed
 * profile here (else it is the card's own preset). */
type PresetTier = 'maximo' | 'ultra' | 'alto' | 'medio' | 'baixo' | 'minimo' | 'cidade' | 'cidade30'
let graphicsPresets: {
  recommended: PresetTier
  presets: [PresetTier, [string, string][]][]
  launch: [PresetTier, Partial<LaunchOptions>][]
  standardFits: boolean
} | null = null
const RT_KEYS = new Set(['rt_directional_shadows', 'rt_local_shadows', 'rt_lod_light_shadows', 'rt_dynamic_shadows', 'bvh_quality'])

function presetName(tier: PresetTier): string {
  return { maximo: t('Max', 'Máximo'), ultra: 'Ultra', alto: t('High', 'Alto'), medio: t('Medium', 'Médio'), baixo: t('Low', 'Baixo'), minimo: t('Minimum', 'Mínimo'), cidade: t('City · Near textures', 'Cidade · Texturas próximas'), cidade30: t('City · 30 FPS target', 'Cidade · Meta 30 FPS') }[tier]
}

function presetHint(tier: PresetTier): string {
  return {
    maximo: t('RX 6800 XT to 6950 XT, RX 7900 XT, RX 9070; RTX 3090, 4080, 5080 and up', 'RX 6800 XT a 6950 XT, RX 7900 XT, RX 9070; RTX 3090, 4080, 5080 e acima'),
    ultra: t('16 GB: RX 6800, RX 7800 XT, RX 7900 GRE; RTX 4070 Ti SUPER, 5070 Ti', '16 GB: RX 6800, RX 7800 XT, RX 7900 GRE; RTX 4070 Ti SUPER, 5070 Ti'),
    alto: t('12 GB: RX 6700 XT, 6750 XT, 7700 XT; RTX 3060, 4070. Also RX 7600 XT and 9060 XT 16 GB', '12 GB: RX 6700 XT, 6750 XT, 7700 XT; RTX 3060, 4070. Também RX 7600 XT e 9060 XT de 16 GB'),
    medio: t('8 GB: RX 6600, 6650 XT, 7600, 9060; RTX 4060, 5060. The settings the creator plays with', '8 GB: RX 6600, 6650 XT, 7600, 9060; RTX 4060, 5060. A configuração com que o criador joga'),
    baixo: t('6 GB or older cards: RX 5000, RX 500, GTX, RTX 2060, RTX 3050', '6 GB ou mais antigas: RX 5000, RX 500, GTX, RTX 2060, RTX 3050'),
    minimo: t('4 GB cards (RX 6500 XT) and graphics inside the processor', 'Placas de 4 GB (RX 6500 XT) e vídeo integrado do processador'),
    cidade: t('Radeon City (RX 7600 8 GB): city at 75%, textures one level down with the nearest kept whole, no frame generation', 'Radeon City (RX 7600 8 GB): cidade em 75%, textura um nível abaixo com a de perto inteira, sem geração de quadros'),
    cidade30: t('Radeon City: the same with FSR balanced, for 30 real fps', 'Radeon City: o mesmo com FSR equilibrado, para 30 fps de verdade'),
  }[tier]
}

/** The preset the current F10 values are, or null (custom). The ray-traced options are left out
 * while "Desativar ray tracing" holds them at their lowest. */
function currentPreset(): PresetTier | null {
  if (!graphicsPresets) return null
  const rtOff = Boolean(config?.launch?.rtOff)
  for (const [tier, list] of graphicsPresets.presets) {
    if (list.every(([k, v]) => (rtOff && RT_KEYS.has(k)) || settingValue(k) === v)) return tier
  }
  return null
}

function applyPreset(tier: PresetTier): void {
  const list = graphicsPresets?.presets.find(([p]) => p === tier)?.[1]
  if (!list || !graphicsPresets) return
  const rtOff = Boolean(config?.launch?.rtOff)
  const targetMap = new Map(list)
  const allPresetKeys = new Set<string>()
  for (const [, entries] of graphicsPresets.presets) {
    for (const [k] of entries) allPresetKeys.add(k)
  }
  // Clear keys belonging to other presets (e.g. RT/LOD/FG leftovers when switching Ultra -> Medium or Medium -> Low)
  for (const k of allPresetKeys) {
    if (rtOff && RT_KEYS.has(k)) continue
    if (!targetMap.has(k)) {
      values[k] = 'default'
      pendingSettingWrites[k] = 'default'
    }
  }
  for (const [k, v] of list) {
    if (rtOff && RT_KEYS.has(k)) continue
    values[k] = v
    pendingSettingWrites[k] = v
  }
  const launch = graphicsPresets.launch.find(([p]) => p === tier)?.[1]
  if (launch && Object.keys(launch).length) {
    Object.assign(config.launch, launch)
    void saveConfig().catch(() => undefined)
  }
  void flushSettingWrites(t(`Graphics preset: ${presetName(tier)}`, `Qualidade gráfica: ${presetName(tier)}`))
  updateQuickGraphics()
}

/** What "Padrão Sherex" is on this PC, in two short lines. */
function standardLines(): [string, string] {
  if (!graphicsPresets || graphicsPresets.standardFits) {
    return [`1920 × 1080 · ${t('RT Low', 'RT baixo')}`, `${t('FSR Quality', 'FSR Qualidade')} · XeSS FG 2×`]
  }
  const rec = graphicsPresets.recommended
  const list = new Map(graphicsPresets.presets.find(([p]) => p === rec)?.[1] ?? [])
  const scaler = { dlss: 'DLSS', fsr: 'FSR', xess: 'XeSS' }[list.get('upscaler') ?? 'fsr'] ?? 'FSR'
  const mode = {
    'ultra quality': t('Ultra Quality', 'Ultra Qualidade'),
    quality: t('Quality', 'Qualidade'),
    balanced: t('Balanced', 'Equilibrado'),
    performance: t('Performance', 'Desempenho'),
    'ultra performance': t('Ultra Performance', 'Ultra Desempenho'),
  }[list.get('upscaler_mode') ?? 'quality']
  const frames = list.get('frame_generation') === '2x' ? `${list.get('frame_generator') === 'dlss' ? 'DLSS' : 'XeSS'} FG 2×` : t('no generated frames', 'sem quadros gerados')
  return [`1920 × 1080 · ${t('made for your card', 'feito para a sua placa')}`, `${scaler} ${mode} · ${frames}`]
}

function renderPresetInner(): string {
  const custom = Boolean(config.launch.sherexCustom)
  const [first, second] = standardLines()
  return `<div class="preset-grid sherex-profiles" role="group" aria-label="${esc(t('Graphics profile', 'Perfil gráfico'))}">
    <button type="button" data-action="sherex-standard" aria-pressed="${!custom}" class="preset-btn${custom ? '' : ' active'}">
      <strong>${esc(t('Sherex default', 'Padrão Sherex'))}</strong>
      <small>${esc(first)}</small>
      <small>${esc(second)}</small>
    </button>
    <button type="button" data-action="sherex-custom" aria-pressed="${custom}" class="preset-btn${custom ? ' active' : ''}">
      <strong>${esc(t('Custom', 'Personalizado'))}</strong>
      <small>${esc(t('Your own settings, or a quality level.', 'Os seus ajustes, ou um nível de qualidade.'))}</small>
    </button>
  </div>${custom ? renderCustomPresets() : `<p class="preset-state">${esc(t('The balance we recommend for your card. Pick Custom to change it.', 'O equilíbrio que a gente recomenda para a sua placa. Para mudar, use o Personalizado.'))}</p>`}`
}

function renderCustomPresets(): string {
  if (!graphicsPresets) return `<p class="preset-wait">${esc(t('Reading your PC…', 'Lendo o seu PC…'))}</p>`
  const now = currentPreset()
  const rec = graphicsPresets.recommended
  const buttons = graphicsPresets.presets
    .map(
      ([tier]) => `
        <button type="button" class="preset-btn${now === tier ? ' active' : ''}${rec === tier ? ' rec' : ''}" data-action="apply-preset" data-tier="${tier}" aria-pressed="${now === tier}">
          <strong>${esc(presetName(tier))}</strong>
          <small>${esc(presetHint(tier))}</small>
          ${rec === tier ? `<span class="preset-rec">${esc(t('For your PC', 'Para o seu PC'))}</span>` : ''}
        </button>`,
    )
    .join('')
  const state = now
    ? t(`Now: ${presetName(now)}`, `Agora: ${presetName(now)}`)
    : t('Now: your own settings', 'Agora: os seus próprios ajustes')
  return `
    <div class="preset-grid">${buttons}</div>
    <p class="preset-state">${esc(state)} · ${esc(
      t(
        'What you change afterwards, here or in F10, stays as you left it.',
        'O que você mudar depois, aqui ou no F10, fica do seu jeito.',
      ),
    )}</p>`
}

function renderFactsBarInner(): string {
  const gpuShort = compactGpuName(hardware?.gpu)
  const vram = hardware?.vramBytes != null ? formatBytes(hardware.vramBytes) : ''
  const gpuLine = vram ? `${gpuShort} · ${vram}` : gpuShort
  const gameName = config.paths.gameDir ? baseName(config.paths.gameDir) : t('Game not chosen', 'Jogo não escolhido')
  const missing = packages.filter(p => p.status !== 'Verified' && runtimeNeed(p) === 'must').length
  const rtOk = runtimesChecked && missing === 0
  const rtLabel = !runtimesChecked
    ? t('Checking the files…', 'Conferindo os arquivos…')
    : rtOk
      ? t('All files here', 'Arquivos completos')
      : t(`${missing} file(s) missing: click to download`, missing === 1 ? 'Falta 1 arquivo: clique para baixar' : `Faltam ${missing} arquivos: clique para baixar`)

  return `
    <span class="fact-item" title="${esc(hardware?.gpu ?? '')}">
      <span class="dot ok"></span>
      <span>${esc(gpuLine)}</span>
    </span>
    <button type="button" class="fact-item clickable" data-jump-settings="game" title="${esc(config.paths.gameDir)}">
      ${icons.folder}
      <span>${esc(gameName)}</span>
    </button>
    <button type="button" class="fact-item clickable" data-tab="Runtimes">
      <span class="dot ${!runtimesChecked ? 'hollow' : rtOk ? 'ok' : 'warn'}"></span>
      <span>${esc(rtLabel)}</span>
    </button>`
}

function updateFactsBar(): void {
  const bar = el('play-facts')
  if (bar) bar.innerHTML = renderFactsBarInner()
}

function renderPlay(): string {
  if (!ready) {
    return `
      <div class="play-stack">
        ${renderFirstRunSetup()}
        <footer class="facts-bar" id="play-facts">${renderFactsBarInner()}</footer>
      </div>`
  }

  return `
    <div class="play-stack">
      <section class="live-panel" id="hero-telemetry" aria-label="Live game stats" hidden>
        <div class="live-stat">
          <span class="live-stat-label">Frame rate</span>
          <span class="live-stat-val" id="telemetry-fps">—</span>
        </div>
        <div class="live-stat">
          <span class="live-stat-label">Frame time</span>
          <span class="live-stat-val" id="telemetry-ms">—</span>
        </div>
        <div class="live-stat">
          <span class="live-stat-label">Session</span>
          <span class="live-stat-val" id="telemetry-elapsed">00:00</span>
        </div>
      </section>
        <div class="shader-drawer" id="shader-drawer" aria-label="Shader preparation" hidden>
          <div class="shader-drawer-top">
            <div class="shader-drawer-title">
              <span class="dot live"></span>
              <span>${esc(t('Preparing shaders', 'Preparando os shaders'))}</span>
              <span class="shader-drawer-msg" id="shader-msg">Starting…</span>
            </div>
            <div class="shader-drawer-right">
              <span class="shader-pct" id="shader-pct">…</span>
              <button type="button" class="btn sm" id="shader-cancel" data-action="stop-process">Cancel</button>
            </div>
          </div>
          <div class="progress-track indeterminate" id="shader-track" role="progressbar" aria-label="Shader preparation progress">
            <div class="progress-fill" id="shader-fill"></div>
          </div>
          <dl class="shader-counters">
            <div class="shader-counter"><dt>Translated</dt><dd id="shader-c-translated">—</dd></div>
            <div class="shader-counter"><dt>Cached</dt><dd id="shader-c-cached">—</dd></div>
            <div class="shader-counter"><dt>Pipelines</dt><dd id="shader-c-pipelines">—</dd></div>
            <div class="shader-counter"><dt>Elapsed</dt><dd id="shader-c-elapsed">00:00</dd></div>
          </dl>
        </div>

      <section class="quick-card gfx-preset" aria-label="Graphics presets" data-no-i18n>
        <div class="section-head">
          <h2 class="section-title">${esc(t('Graphics quality', 'Qualidade gráfica'))}</h2>
        </div>
        <div id="preset-body">${renderPresetInner()}</div>
      </section>

      <section class="quick-card" aria-label="Quick graphics settings">
        <div class="section-head">
          <h2 class="section-title">Quick settings</h2>
          <button type="button" class="link-btn" data-jump-settings="graphics">
            <span>All settings</span>${icons.arrowRight}
          </button>
        </div>
        <div id="quick-graphics-body">${renderQuickGraphicsInner()}</div>
      </section>

      <footer class="facts-bar" id="play-facts">${renderFactsBarInner()}</footer>
    </div>`
}

/* ============================================================================
 * SETTINGS VIEW (Downhill Revived Style: Clean Tabs, Flat Rows, Auto-Save)
 * ============================================================================ */

function renderTitleSettingRow(def: Definition): string {
  const isRes = def.launchOnly && def.key === 'resolution'
  const current = isRes ? config.launch.resolution : settingValue(def.key)
  const modified = isRes ? isLaunchModified('resolution') : isTitleModified(def.key)
  const dim = getFieldDimState(def.key)
  const id = 'setting-' + def.key
  const { label, about } = optionText(def.key, def.label, def.description)
  const desc = dim.disabled && dim.offHint ? dim.offHint : about

  let controlHtml = ''
  let cellClass = 'setting-control-cell'

  if (!isRes && (def.key === 'upscaler_sharpening' || def.key === 'gamma')) {
    const sl = formatSliderReadout(def.key, current)
    controlHtml = `
      <div class="slider-control">
        <input type="range" id="${id}" class="slider-input ${sl.isDefault ? 'is-default' : ''}"
          data-slider="${esc(def.key)}" min="${sl.min}" max="${sl.max}" step="1" value="${sl.index}"
          style="--fill:${sl.pct}%" aria-label="${esc(label)}"${dim.disabled ? ' disabled' : ''}>
        <span class="slider-readout ${sl.isDefault ? 'is-default' : ''}" id="slider-readout-${esc(def.key)}">${esc(sl.text)}</span>
      </div>`
  } else if (!isRes && (segmentedTitleControls[def.key]?.length ?? 0) > 6) {
    // Too many choices for a line of buttons: a list.
    cellClass += ' wide'
    controlHtml = `
      <div class="select-wrap">
        <select id="${id}" class="select-native" data-setting="${esc(def.key)}"${dim.disabled ? ' disabled' : ''}>
          ${segmentedTitleControls[def.key].map(o => `<option value="${esc(o.value)}"${(o.matches ?? [o.value]).includes(current) ? ' selected' : ''}>${esc(o.label)}</option>`).join('')}
        </select>
        <span class="select-chevron">${icons.chevron}</span>
      </div>`
  } else if (!isRes && segmentedTitleControls[def.key]) {
    const segOptions = def.key === 'frame_generation' ? frameGenerationOptions() : segmentedTitleControls[def.key]
    controlHtml = renderSegmentedHtml('setting', def.key, def.key === 'frame_generation' ? frameGenerationValue() : current, segOptions, dim.disabled)
  } else if (!isRes && isBinarySwitchDef(def)) {
    controlHtml = renderSegmentedHtml(
      'setting',
      def.key,
      current,
      [
        { value: 'default', label: 'Auto' },
        { value: 'off', label: 'Off' },
        { value: 'on', label: 'On' },
      ],
      dim.disabled,
    )
  } else {
    cellClass += ' wide'
    const defaultLabel = isRes
      ? 'Auto (Desktop)'
      : def.defaultDetail
        ? `Auto (${formatChoiceLabel(def.defaultDetail)})`
        : 'Auto'
    const opts: [string, string][] = [
      ['default', defaultLabel],
      ...choicesFor(def.key, def.choices).map(choice => [choice, formatChoiceLabel(choice)] as [string, string]),
    ]
    const attr = isRes ? 'data-option="resolution"' : `data-setting="${esc(def.key)}"`
    controlHtml = `
      <div class="select-wrap">
        <select id="${id}" class="select-native" ${attr}${dim.disabled ? ' disabled' : ''}>
          ${opts.map(([v, l]) => `<option value="${esc(v)}"${current === v ? ' selected' : ''}>${esc(l)}</option>`).join('')}
        </select>
        <span class="select-chevron">${icons.chevron}</span>
      </div>`
  }

  return `
    <div class="setting-row ${modified ? 'is-modified' : ''} ${dim.disabled ? 'is-dimmed' : ''}" data-row-key="${esc(def.key)}">
      <div class="setting-info">
        <div class="setting-label-row">
          <label class="setting-label" for="${id}">${esc(label)}</label>
          <span class="mod-dot" title="${esc(t('You changed this one', 'Você mudou este'))}"></span>
        </div>
        <p class="setting-desc">${esc(desc)}</p>
      </div>
      <div class="${cellClass}">
        <button type="button" class="btn sm icon-only ghost revert-btn"
          data-revert-kind="${isRes ? 'option' : 'setting'}" data-revert-key="${esc(def.key)}"
          title="${esc(t(`Put back: ${label}`, `Voltar ao padrão: ${tr(label)}`))}" aria-label="${esc(t(`Put back: ${label}`, `Voltar ao padrão: ${tr(label)}`))}"${dim.disabled ? ' disabled' : ''}>${icons.revert}</button>
        ${controlHtml}
      </div>
    </div>`
}

function renderLaunchFieldRow(field: LaunchFieldMeta): string {
  const id = field.control === 'dll' ? 'path-mfgUnlocker' : 'option-' + field.key
  const val = config.launch[field.key]
  const modified = isLaunchModified(field.key)
  const dim = getFieldDimState(field.key)

  const { label, about } = optionText(field.key, field.label, field.description)
  let desc = dim.disabled && dim.offHint ? dim.offHint : about
  let extraAction = ''

  if (field.key === 'useMfgUnlocker' && !dim.disabled) {
    const stack = dlssFgStackState()
    if (stack.checked) {
      if (stack.streamlineReady && stack.mfgReady) {
        desc = t('Ready: frees DLSS frame generation (2× to 4×) on RTX 20, 30 and 40.', 'Pronto: libera a geração de quadros do DLSS (2× a 4×) nas RTX 20, 30 e 40.')
      } else {
        desc = t('Frees DLSS frame generation on RTX 20, 30 and 40. Two files are missing: click to download them.', 'Libera a geração de quadros do DLSS nas RTX 20, 30 e 40. Faltam dois arquivos: clique para baixar.')
        extraAction = `<button type="button" class="btn sm primary" data-action="install-dlss-fg">${icons.download}<span>${esc(t('Download', 'Baixar'))}</span></button>`
      }
    }
  }

  if (field.control === 'dll') {
    const strVal = String(val ?? '')
    return `
      <div class="setting-row is-path-row ${modified ? 'is-modified' : ''}" data-row-key="${esc(field.key)}">
        <div class="setting-path-head">
          <div class="setting-info">
            <div class="setting-label-row">
              <label class="setting-label" for="${id}">${esc(label)}</label>
              <span class="mod-dot" title="${esc(t('You changed this one', 'Você mudou este'))}"></span>
            </div>
            <p class="setting-desc">${esc(desc)}</p>
          </div>
          <button type="button" class="btn sm icon-only ghost revert-btn"
            data-revert-kind="option" data-revert-key="${esc(field.key)}"
            title="${esc(t(`Clear: ${label}`, `Limpar: ${label}`))}" aria-label="${esc(t(`Clear: ${label}`, `Limpar: ${label}`))}">${icons.revert}</button>
        </div>
        <div class="path-input-group">
          <input class="input" id="${id}" data-path="mfgUnlocker" spellcheck="false"
            value="${esc(strVal)}" placeholder="${esc(t('Automatic: the one that comes with it', 'Automático: o que já vem junto'))}" title="${esc(strVal)}">
          ${strVal ? `<button type="button" class="btn sm icon-only ghost" data-clear-path="mfgUnlocker" title="${esc(t('Clear', 'Limpar'))}" aria-label="${esc(t('Clear', 'Limpar'))}">${icons.close}</button>` : ''}
          <button type="button" class="btn sm" data-pick="mfgUnlocker">${icons.folder}<span>${t('Choose', 'Escolher')}</span></button>
        </div>
      </div>`
  }

  let controlHtml = ''
  let cellClass = 'setting-control-cell'

  if (field.control === 'segmented' && field.choices) {
    controlHtml = renderSegmentedHtml(
      'option',
      field.key,
      String(val),
      field.choices.map(([v, l]) => ({ value: v, label: l })),
      dim.disabled,
    )
  } else if (field.control === 'select' && field.choices) {
    cellClass += ' wide'
    controlHtml = `
      <div class="select-wrap">
        <select id="${id}" class="select-native" data-option="${esc(field.key)}"${dim.disabled ? ' disabled' : ''}>
          ${field.choices.map(([v, l]) => `<option value="${esc(v)}"${String(val) === v ? ' selected' : ''}>${esc(l)}</option>`).join('')}
        </select>
        <span class="select-chevron">${icons.chevron}</span>
      </div>`
  } else if (field.control === 'toggle') {
    controlHtml = `
      ${extraAction}
      <label class="switch">
        <input id="${id}" type="checkbox" data-option="${esc(field.key)}"${val ? ' checked' : ''}${dim.disabled ? ' disabled' : ''}>
        <span class="switch-track"></span>
      </label>`
  } else {
    cellClass += ' num-cell'
    controlHtml = `
      <div class="num-wrap ${field.unit ? 'has-unit' : ''}">
        <input id="${id}" class="input" type="number" data-option="${esc(field.key)}"
          value="${val == null ? '' : esc(val)}"
          ${field.min != null ? `min="${field.min}"` : ''}
          ${field.max != null ? `max="${field.max}"` : ''}
          step="${field.control === 'integer' ? '1' : 'any'}"
          placeholder="${esc(field.placeholder ?? '')}"${dim.disabled ? ' disabled' : ''}>
        ${field.unit ? `<span class="num-unit">${esc(field.unit)}</span>` : ''}
      </div>`
  }

  return `
    <div class="setting-row ${modified ? 'is-modified' : ''} ${dim.disabled ? 'is-dimmed' : ''}" data-row-key="${esc(field.key)}">
      <div class="setting-info">
        <div class="setting-label-row">
          <label class="setting-label" for="${id}">${esc(label)}</label>
          <span class="mod-dot" title="${esc(t('You changed this one', 'Você mudou este'))}"></span>
        </div>
        <p class="setting-desc">${esc(desc)}</p>
      </div>
      <div class="${cellClass}">
        <button type="button" class="btn sm icon-only ghost revert-btn"
          data-revert-kind="option" data-revert-key="${esc(field.key)}"
          title="${esc(t(`Put back: ${label}`, `Voltar ao padrão: ${tr(label)}`))}" aria-label="${esc(t(`Put back: ${label}`, `Voltar ao padrão: ${tr(label)}`))}"${dim.disabled ? ' disabled' : ''}>${icons.revert}</button>
        ${controlHtml}
      </div>
    </div>`
}

function renderPathSettingRow(key: keyof Paths): string {
  const field = pathFields.find(f => f.key === key)!
  const { label, about } = optionText(key, field.label, field.help)
  const val = config.paths[key]
  const st = pathStates[key]
  const dotCls = st.state === 'ok' ? 'ok' : st.state === 'optional' ? 'hollow' : 'warn'
  const stateCls = st.state === 'ok' ? 'ok' : st.state === 'optional' ? '' : 'warn'
  const clearBtn =
    field.optional && val
      ? `<button type="button" class="btn sm icon-only ghost" data-clear-path="${field.key}" title="${esc(t(`Clear: ${label}`, `Limpar: ${label}`))}" aria-label="${esc(t(`Clear: ${label}`, `Limpar: ${label}`))}">${icons.close}</button>`
      : ''

  return `
    <div class="setting-row is-path-row" data-path-row="${field.key}">
      <div class="setting-path-head">
        <div class="setting-info">
          <div class="setting-label-row">
            <span class="dot ${dotCls}" id="path-dot-${field.key}"></span>
            <label class="setting-label" for="path-${field.key}">${esc(label)}</label>
            <span class="path-state-inline ${stateCls}" id="path-state-${field.key}">${esc(st.detail)}</span>
          </div>
          <p class="setting-desc">${esc(about)}</p>
        </div>
      </div>
      <div class="path-input-group">
        <input class="input" id="path-${field.key}" data-path="${field.key}" spellcheck="false"
          value="${esc(val)}" placeholder="${esc(about)}" title="${esc(val)}">
        ${clearBtn}
        <button type="button" class="btn sm" data-pick="${field.key}">${icons.folder}<span>${t('Choose', 'Escolher')}</span></button>
      </div>
    </div>`
}

function renderFieldByKey(key: string): string {
  const def = definitions.get(key)
  if (def) return renderTitleSettingRow(def)
  const lf = launchFields.find(f => f.key === key)
  if (lf) return renderLaunchFieldRow(lf)
  return ''
}

function renderUpscalingCallout(): string {
  const nvidia = isNvidiaGpu()
  const stack = dlssFgStackState()

  if (!nvidia) {
    const beyond = settingValue('frame_generator') === 'xess' && Number.parseInt(frameGenerationValue(), 10) > 2
    const missing = beyond && xessUnlockMissing()
    // A card of 4-6 GB or an old one: its own preset, with no generated frames.
    const light = graphicsPresets && ['baixo', 'minimo'].includes(graphicsPresets.recommended) ? graphicsPresets.recommended : null
    const text = beyond
      ? t(
          '<strong>XeSS 3× to 6×, experimental.</strong> Start with 3×. Each extra frame weighs on the card, and the controls answer a little later. 5× and 6× are only worth it on a 144 Hz screen or faster. If the game flickers or closes, go back to 2×.',
          '<strong>XeSS 3× a 6×, experimental.</strong> Comece pelo 3×. Cada quadro a mais pesa na placa, e o controle responde um pouco mais tarde. 5× e 6× só valem em tela de 144 Hz ou mais. Se o jogo piscar ou fechar, volte para o 2×.',
        )
      : light
        ? t(
            `<strong>Recommended for your card:</strong> ${esc(standardLines()[1])}. Generated frames ask for memory it needs for the game.`,
            `<strong>Recomendado para a sua placa:</strong> ${esc(standardLines()[1])}. Quadro gerado pede memória que ela precisa para o jogo.`,
          )
        : t(
            '<strong>Recommended for your card:</strong> FSR in Quality and XeSS frame generation at 2×.',
            '<strong>Recomendado para a sua placa:</strong> FSR em Qualidade e geração de quadros XeSS em 2×.',
          )
    const button = missing
      ? `<button type="button" class="btn sm primary" data-runtime="mfg" data-unavailable="${!config.paths.larpExe}"${runtimeBusy ? ' disabled' : ''}>${icons.download}<span>${t('Download the file it needs', 'Baixar o arquivo que falta')}</span></button>`
      : `<button type="button" class="btn sm" data-action="${light && !beyond ? 'apply-preset' : 'apply-best-preset'}"${light && !beyond ? ` data-tier="${light}"` : ''}>${t('Use the recommended', 'Usar o recomendado')}</button>`
    return `
      <div class="callout" role="note" data-no-i18n>
        <div class="callout-body">
          <span class="callout-icon">${icons.info}</span>
          <p class="callout-text">${text}</p>
        </div>
        <div class="callout-actions">${button}</div>
      </div>`
  }

  const needsInstall = stack.checked && (!stack.streamlineReady || !stack.mfgReady)
  // Sherex 2.3.28: XeSS frame generation 2x-6x on NVIDIA too (the AMD cards' XeMFG via OptiScaler).
  const xemfgNv = config.launch.xemfgNvidia
  const xemfgNvFrames = Math.min(6, Math.max(2, Math.round(config.launch.xemfgFrames || 3)))
  const xemfgNvSeg = xemfgNv
    ? renderSegmentedHtml(
        'option',
        'xemfgFrames',
        String(xemfgNvFrames),
        [2, 3, 4, 5, 6].map(n => ({ value: String(n), label: `${n}×` })),
      )
    : ''
  const xemfgNvCallout = `
    <div class="callout" role="note">
      <div class="callout-body">
        <span class="callout-icon">${icons.info}</span>
        <p class="callout-text">
          <strong>${esc(t('XeSS from 2× to 6×', 'XeSS de 2× a 6×'))}</strong> ${esc(t('Experimental on NVIDIA. It takes the place of the DLSS frame generation; DLSS keeps enlarging the picture. If the game flickers or closes, turn it off.', 'Experimental na NVIDIA. Entra no lugar da geração de quadros do DLSS; o DLSS continua aumentando a imagem. Se o jogo piscar ou fechar, desligue.'))}
        </p>
      </div>
      <div class="callout-actions" style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
        ${xemfgNvSeg}
        <label class="switch" title="${esc(t('Turn it on or off', 'Ligar ou desligar'))}">
          <input type="checkbox" data-option="xemfgNvidia"${xemfgNv ? ' checked' : ''}>
          <span class="switch-track"></span>
        </label>
      </div>
    </div>`
  return xemfgNvCallout + `
    <div class="callout" role="note">
      <div class="callout-body">
        <span class="callout-icon">${icons.spark}</span>
        <p class="callout-text">
          <strong>${esc(t('DLSS frame generation on any RTX', 'Geração de quadros do DLSS em qualquer RTX'))}</strong> ${esc(t('From 2× to 4×, with a cleaner picture than FSR.', 'De 2× a 4×, com imagem mais limpa que a do FSR.'))}
        </p>
      </div>
      <div class="callout-actions">
        ${
          needsInstall
            ? `<button type="button" class="btn sm primary" data-action="install-dlss-fg">${icons.download}<span>${esc(t('Download what is missing', 'Baixar o que falta'))}</span></button>`
            : ''
        }
        <button type="button" class="btn sm ${needsInstall ? '' : 'primary'}" data-action="apply-best-preset">${esc(t('Use the best for RTX', 'Usar o melhor para RTX'))}</button>
      </div>
    </div>`
}

function renderDlssRuntimeCallouts(): string {
  if (!runtimesChecked) return ''
  const dlssAvailable = !getFieldDimState('dlssInt8').disabled
  const fg = settingValue('frame_generation')
  const fgActive = fg !== 'default' && fg !== 'off'
  const wantsXess = settingValue('upscaler') === 'xess' || (fgActive && settingValue('frame_generator') === 'xess')
  const features = [
    { enabled: wantsXess, id: 'xess', label: 'Intel XeSS 3.0.2' },
    { enabled: dlssAvailable && settingValue('ray_reconstruction') === 'on', id: 'dlss-rr', label: 'DLSS Ray Reconstruction' },
    { enabled: dlssAvailable && config.launch.dlssInt8 !== 'off', id: 'dlss-int8', label: 'DLSS INT8 Accelerator' },
  ]
  const unavailable = !config.paths.larpExe
  const disabled = unavailable || runtimeBusy || isBusyProcess() || updateInstalling
  return features
    .filter(({ enabled, id }) => enabled && packages.some(pkg => pkg.id === id && pkg.status === 'Missing'))
    .map(({ id, label }) => `
      <div class="callout" role="note">
        <div class="callout-body">
          <span class="callout-icon">${icons.info}</span>
          <p class="callout-text">${t(`This option needs <strong>${esc(label)}</strong>. One click downloads it.`, `Esta opção precisa do <strong>${esc(label)}</strong>. Um clique baixa.`)}</p>
        </div>
        <div class="callout-actions">
          <button type="button" class="btn sm primary" data-runtime="${esc(id)}" data-unavailable="${unavailable}"${disabled ? ' disabled' : ''}>
            ${icons.download}<span>${esc(t('Download', 'Baixar'))}</span>
          </button>
        </div>
      </div>`)
    .join('')
}

function formatKeyLabel(token: string): string {
  const map: Record<string, string> = {
    Mouse1: 'LMB',
    Mouse2: 'RMB',
    Mouse3: 'MMB',
    Mouse4: 'MB4',
    Mouse5: 'MB5',
    WheelUp: 'Wheel ↑',
    WheelDown: 'Wheel ↓',
    CapsLock: 'Caps',
    Backspace: 'Bksp',
    Left: '←',
    Up: '↑',
    Right: '→',
    Down: '↓',
  }
  if (map[token]) return map[token]
  if (/^0x[0-9a-f]{2}$/i.test(token)) {
    const code = Number.parseInt(token.slice(2), 16)
    if (code >= 0x70 && code <= 0x7b) return `F${code - 0x6f}`
    if (code >= 0x60 && code <= 0x69) return `Num${code - 0x60}`
    const vkNames: Record<number, string> = {
      0x14: 'Caps',
      0x21: 'PgUp',
      0x22: 'PgDn',
      0x23: 'End',
      0x24: 'Home',
      0x2d: 'Ins',
      0x2e: 'Del',
      0xa0: 'LShift',
      0xa1: 'RShift',
      0xa2: 'LCtrl',
      0xa3: 'RCtrl',
      0xa4: 'LAlt',
      0xa5: 'RAlt',
      0xba: ';',
      0xbb: '=',
      0xbc: ',',
      0xbd: '-',
      0xbe: '.',
      0xbf: '/',
      0xc0: '`',
      0xdb: '[',
      0xdc: '\\',
      0xdd: ']',
      0xde: "'",
    }
    if (vkNames[code]) return vkNames[code]
  }
  return token
}

function domKeyToToken(event: KeyboardEvent): string | null {
  const { code, key } = event
  if (/^Key([A-Z])$/.test(code)) return code.slice(3)
  if (/^Digit([0-9])$/.test(code)) return code.slice(5)
  if (key.length === 1 && /^[a-z0-9]$/i.test(key)) return key.toUpperCase()
  const named: Record<string, string> = {
    Backspace: 'Backspace',
    Tab: 'Tab',
    Enter: 'Enter',
    NumpadEnter: 'Enter',
    ShiftLeft: 'Shift',
    ShiftRight: 'Shift',
    ControlLeft: 'Ctrl',
    ControlRight: 'Ctrl',
    AltLeft: 'Alt',
    AltRight: 'Alt',
    CapsLock: 'CapsLock',
    Space: 'Space',
    ArrowLeft: 'Left',
    ArrowUp: 'Up',
    ArrowRight: 'Right',
    ArrowDown: 'Down',
  }
  if (named[code]) return named[code]
  if (/^F([1-9]|1[0-2])$/.test(code)) {
    return code
  }
  if (/^Numpad([0-9])$/.test(code)) {
    return 'Num' + code.slice(6)
  }
  const extraVk: Record<string, number> = {
    CapsLock: 0x14,
    PageUp: 0x21,
    PageDown: 0x22,
    End: 0x23,
    Home: 0x24,
    Insert: 0x2d,
    Delete: 0x2e,
    Semicolon: 0xba,
    Equal: 0xbb,
    Comma: 0xbc,
    Minus: 0xbd,
    Period: 0xbe,
    Slash: 0xbf,
    Backquote: 0xc0,
    BracketLeft: 0xdb,
    Backslash: 0xdc,
    BracketRight: 0xdd,
    Quote: 0xde,
  }
  if (extraVk[code] != null) {
    return '0x' + extraVk[code].toString(16).toUpperCase().padStart(2, '0')
  }
  return null
}

function mouseButtonToToken(button: number): string | null {
  switch (button) {
    case 0:
      return 'Mouse1'
    case 2:
      return 'Mouse2'
    case 1:
      return 'Mouse3'
    case 3:
      return 'Mouse4'
    case 4:
      return 'Mouse5'
    default:
      return null
  }
}

/** Sherex AMD 1.17: files of the package an update by an older launcher left out (the kerosene and
 *  lafy folders): offer to install this version again, which now brings them. */
async function checkPackageMissing(): Promise<void> {
  let missing: string[] = []
  try {
    missing = await invoke<string[]>('package_missing')
  } catch {
    return
  }
  if (!missing.length || notice) return
  const folders = [...new Set(missing.map(p => p.split(/[\\/]/)[0].toLowerCase()))].join(', ')
  setNotice(
    `A atualização pelo launcher antigo não trouxe ${missing.length} arquivo(s) desta versão (${folders}: o menu Kerosene, o Lafy Music, a lista de pipelines e o núcleo NVIDIA precisam deles). Clique em "Completar instalação" para baixar de novo esta versão (v${boot?.appVersion ?? ''}) e pôr o que falta; as configurações e o save ficam.`,
    true,
    [{ label: 'Completar instalação', action: 'repair-package', primary: true }],
  )
}

/** Sherex AMD 2.0: after an update confirmed with the clean (the mark), the cache goes and the shaders are
 *  prepared at once; a config of a launcher before 2.0 (an older cache generation) with a cache is asked. */
async function checkCacheEpoch(): Promise<void> {
  let check: { mark: boolean; oldEpoch: boolean; hasCache: boolean; epoch: number }
  try {
    check = await invoke('cache_check', { config })
  } catch {
    return
  }
  cacheEpochNow = check.epoch
  if (check.mark) {
    await cleanCacheAndPrepare()
    return
  }
  if (!check.oldEpoch) return
  // Sherex AMD 2.0.28: another start notice (the package's missing files) goes first; this one asks at the next start.
  if (notice) return
  if (!check.hasCache) {
    config.launch.cacheEpoch = check.epoch
    await saveConfig()
    return
  }
  setNotice(
    `Esta versão do SHEREXXX (v${boot?.appVersion ?? ''}) traz um motor novo e precisa APAGAR O CACHE de shaders e pipelines e PREPARAR OS SHADERS DE NOVO para funcionar direito (a primeira preparação demora alguns minutos). Os seus saves, as configurações e o F10 ficam. Fazer agora?`,
    false,
    [
      { label: 'Limpar e preparar agora', action: 'cache-clean', primary: true },
      { label: 'Depois', action: 'dismiss-notice' },
    ],
  )
}

let cacheEpochNow = 0

/** Sherex AMD 2.0: the cache removed, the generation saved, and the shaders prepared. */
async function cleanCacheAndPrepare(): Promise<void> {
  if (isBusyProcess() || runtimeBusy) {
    setNotice('Feche o jogo para limpar o cache e preparar os shaders.', true)
    return
  }
  try {
    const report = await invoke<{ removed: string[]; failed: string[]; freed: number }>('clean_cache', { config })
    if (cacheEpochNow) config.launch.cacheEpoch = cacheEpochNow
    await saveConfig(`Cache apagado (${Math.round(report.freed / (1024 * 1024))} MB): preparando os shaders da versão nova`)
  } catch (error) {
    setNotice(error, true)
    return
  }
  openPrep(true)
  await launchProcess('shaders')
}

/** Sherex AMD 1.17: the paging file on a PC with little RAM (fixed 28 GB on the SSD), once a start
 *  of the launcher, until the player says "Agora não" for that same problem. */
const PAGEFILE_LATER_KEY = 'sherex.pagefileLater'
let pagefileNoticeKey = ''
async function checkPagefile(): Promise<void> {
  let check: SetupCheck
  try {
    check = await invoke<SetupCheck>('pagefile_check')
  } catch {
    return
  }
  if (check.status !== 'bad' && check.status !== 'warn') return
  pagefileNoticeKey = `${check.status}|${check.fix ?? ''}|${check.detail.slice(0, 40)}`
  if (localStorage.getItem(PAGEFILE_LATER_KEY) === pagefileNoticeKey || notice) return
  const actions: NoticeAction[] = []
  if (check.fix) actions.push({ label: check.fix, action: 'pagefile-fix', primary: true })
  actions.push({ label: 'Agora não', action: 'pagefile-later' })
  setNotice(
    `${check.title}: ${check.detail}${check.fix ? ' O botão pede permissão de administrador e vale depois de reiniciar o PC.' : ''}`,
    check.status === 'bad',
    actions,
  )
}

/** Shows `theme` at once and saves it (the menus over the game take it within a second). */
/** One of the player's own three moving colours, from its picker or its code. */
function setMoveColour(index: number, value: string): void {
  const colour = typedColour(value)
  if (!colour) return
  const mine = [...look.mine] as Look['mine']
  mine[index] = colour
  setLook({ mine })
  const picker = document.querySelector<HTMLInputElement>(`[data-move-colour="${index}"]`)
  const code = document.querySelector<HTMLInputElement>(`[data-move-code="${index}"]`)
  if (picker) {
    picker.value = colour
    picker.closest<HTMLElement>('.accent-dot')?.style.setProperty('--dot', colour)
  }
  if (code && document.activeElement !== code) code.value = colour
  const strip = document.querySelector<HTMLElement>('[data-move="mine"] .move-strip i')
  if (strip) strip.style.background = stripOf(mine)
}

async function useTheme(theme: Config['theme']): Promise<void> {
  config.theme = theme
  applyThemeToDocument(config.theme)
  drawPaletteDrawer()
  if (tab === 'Settings' && settingsTab === 'look') drawSettingsTabContent()
  await saveConfig()
}

/** Sherex AMD 1.17: reads the Lafy Music radio's settings beside vodka.exe. */
async function refreshLafy(): Promise<void> {
  lafyLoading = true
  lafyError = undefined
  try {
    lafyState = lafyBase = await invoke<LafySettings>('lafy_load', { larpExe: config.paths.larpExe })
  } catch (error) {
    lafyError = String(error)
  } finally {
    lafyLoading = false
  }
  if (tab === 'Mods' && modsView === 'music') renderPane()
}

/** Sherex AMD 1.17: what the Lafy Music page's fields say now. */
function lafyFromForm(): LafySettings | undefined {
  if (!lafyState) return undefined
  const value = (id: string): string => el<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>(id)?.value ?? ''
  const checked = (id: string): boolean => el<HTMLInputElement>(id)?.checked ?? false
  return {
    ...lafyState,
    musicDir: value('lafy-music-dir').trim(),
    links: value('lafy-links'),
    start: value('lafy-start'),
    spotify: checked('lafy-spotify'),
    spotifyLaunch: checked('lafy-spotify-launch'),
    youtubeAutoDownload: checked('lafy-yt-download'),
    ...(Object.fromEntries(LAFY_SLIDERS.map(s => [s.key, Number(value('lafy-' + s.key))])) as Record<LafySlider, number>),
    paredaoAlways: checked('lafy-wall-always'),
    shakeCar: checked('lafy-shake-car'),
    shakeCamera: checked('lafy-shake-camera'),
    shakePad: checked('lafy-shake-pad'),
    windScene: checked('lafy-wind-scene'),
    police: Number(value('lafy-police') || 0),
    crowd: Number(value('lafy-crowd') || 0),
    speakerBox: Number(value('lafy-speaker-box') || 1),
    speakerTurn: checked('lafy-speaker-turn'),
    remote: checked('lafy-remote'),
    keyIcons: value('lafy-key-icons') || 'auto',
  }
}

type LafySlider = 'volume' | 'boost' | 'eqBass' | 'eqMid' | 'eqTreble' | 'paredao' | 'streetVolume' | 'streetRange' | 'shake' | 'wind' | 'windClothes' | 'echo'
/** The Lafy page's sliders; `db`: shown as +3 dB; `step`: 1 where it isn't said. */
const LAFY_SLIDERS: { key: LafySlider; min: number; max: number; step?: number; unit: 'db' | '%' | ' m' | ''; en: string; pt: string; enAbout: string; ptAbout: string }[] = [
  { key: 'volume', min: 0, max: 100, step: 5, unit: '%', en: 'Volume', pt: 'Volume', enAbout: 'How loud the radio plays.', ptAbout: 'A altura da rádio.' },
  { key: 'boost', min: 0, max: 15, unit: 'db', en: 'Extra volume', pt: 'Volume extra', enAbout: 'Pushes the music past the game’s own radios. Too much squashes the sound.', ptAbout: 'Empurra a música acima das rádios do jogo. Demais, o som fica espremido.' },
  { key: 'eqBass', min: -12, max: 12, unit: 'db', en: 'Bass', pt: 'Grave', enAbout: 'The drum and the bass.', ptAbout: 'A batida e o baixo.' },
  { key: 'eqMid', min: -12, max: 12, unit: 'db', en: 'Middle', pt: 'Médio', enAbout: 'The voice and the guitar.', ptAbout: 'A voz e o violão.' },
  { key: 'eqTreble', min: -12, max: 12, unit: 'db', en: 'Treble', pt: 'Agudo', enAbout: 'The cymbals and the shine.', ptAbout: 'O prato e o brilho.' },
  { key: 'paredao', min: 0, max: 10, unit: '', en: 'Speaker wall (paredão)', pt: 'Paredão', enAbout: 'Heavy, rough bass in the car, like a wall of speakers. 0 turns it off.', ptAbout: 'Grave pesado e estourado no carro, tipo trio elétrico. 0 desliga.' },
  { key: 'streetVolume', min: 0, max: 100, step: 5, unit: '%', en: 'Sound in the street', pt: 'Som na rua', enAbout: 'How loud the car sounds to you outside: all of it with the trunk open, some with the windows down.', ptAbout: 'A altura do carro pra quem está fora: tudo com o porta-malas aberto, um pouco com os vidros abertos.' },
  { key: 'streetRange', min: 20, max: 300, step: 10, unit: ' m', en: 'How far it carries', pt: 'Até onde vai', enAbout: 'Up to how many metres from the car you hear it with the trunk open.', ptAbout: 'Até quantos metros do carro dá pra ouvir com o porta-malas aberto.' },
  { key: 'shake', min: 0, max: 10, unit: '', en: 'Shake', pt: 'Tremor', enAbout: 'With the paredão on, everything shakes to the beat: strong beside the car, less as you walk away. 0 turns it off.', ptAbout: 'Com o paredão ligado, tudo treme na batida: forte do lado do carro e menos conforme você se afasta. 0 desliga.' },
  { key: 'wind', min: 0, max: 20, unit: '', en: 'Wind in the hair', pt: 'Vento no cabelo', enAbout: 'The bass blows the hair of everyone near the car, away from where the sound comes from. Strongest behind the open trunk and inside the car. 0 turns it off.', ptAbout: 'O grave sopra o cabelo de todo mundo perto do carro, pra longe de onde o som vem. Mais forte atrás do porta-malas aberto e dentro do carro. 0 desliga.' },
  { key: 'windClothes', min: 0, max: 20, unit: '', en: 'Wind in the clothes', pt: 'Vento na roupa', enAbout: 'The same bass pulling the clothes, on its own setting. 0 turns it off.', ptAbout: 'O mesmo grave puxando a roupa, com a força separada do cabelo. 0 desliga.' },
  { key: 'echo', min: 0, max: 10, unit: '', en: 'Echo of the place', pt: 'Eco do lugar', enAbout: 'Outside the car, the place answers the sound by its size: a garage booms, a big shed rings, the street does neither. 0 turns it off.', ptAbout: 'Fora do carro, o lugar responde ao som conforme o tamanho: garagem estronda, galpão fica ecoando, na rua nada. 0 desliga.' },
]
const LAFY_PRESETS: { en: string; pt: string; eq: [number, number, number] }[] = [
  { en: 'Flat', pt: 'Normal', eq: [0, 0, 0] },
  { en: 'Funk', pt: 'Funk', eq: [9, -2, 4] },
  { en: 'Forró', pt: 'Forró', eq: [5, 2, 4] },
  { en: 'Country', pt: 'Sertanejo', eq: [3, 3, 2] },
  { en: 'Rock', pt: 'Rock', eq: [4, -2, 5] },
  { en: 'Rap', pt: 'Rap', eq: [7, 1, 2] },
  { en: 'Voice', pt: 'Voz', eq: [-4, 5, 2] },
]

function lafySliderText(unit: 'db' | '%' | ' m' | '', v: number): string {
  if (unit === 'db') return (v > 0 ? '+' : '') + v + ' dB'
  return v + unit
}

/** Puts a slider where `v` says, with its colour and its number. */
function setLafySlider(key: LafySlider, v: number): void {
  const def = LAFY_SLIDERS.find(s => s.key === key)
  const input = el<HTMLInputElement>('lafy-' + key)
  if (!def || !input) return
  input.value = String(v)
  input.style.setProperty('--fill', `${((v - def.min) / (def.max - def.min)) * 100}%`)
  const text = el('lafy-' + key + '-text')
  if (text) text.textContent = lafySliderText(def.unit, v)
}

function renderLafySlider(s: LafySettings, key: LafySlider): string {
  const d = LAFY_SLIDERS.find(x => x.key === key)!
  const v = Math.min(d.max, Math.max(d.min, Number(s[key]) || 0))
  const id = 'lafy-' + key
  return `
    <div class="setting-row" data-no-i18n>
      <div class="setting-info">
        <div class="setting-label-row"><label class="setting-label" for="${id}">${t(d.en, d.pt)}</label></div>
        <p class="setting-desc">${t(d.enAbout, d.ptAbout)}</p>
      </div>
      <div class="setting-control-cell">
        <div class="slider-control">
          <input type="range" class="slider-input" id="${id}" min="${d.min}" max="${d.max}" step="${d.step ?? 1}" value="${v}" style="--fill:${((v - d.min) / (d.max - d.min)) * 100}%">
          <span class="slider-readout" id="${id}-text">${lafySliderText(d.unit, v)}</span>
        </div>
      </div>
    </div>`
}

/** The sound: volume, equalizer, paredão and the remote control. */
function renderLafySound(s: LafySettings): string {
  const slider = (key: LafySlider): string => renderLafySlider(s, key)
  const speakers = Array.from({ length: 14 }, (_, i) => `<option value="${i}"${i === s.speakerBox ? ' selected' : ''}>${i === 0 ? t('None', 'Sem caixas') : i === 1 ? t('Automatic', 'Automático') : t('Model', 'Modelo') + ' ' + (i - 1)}</option>`).join('')
  const icon = (v: string, en: string, pt: string): string => `<option value="${v}"${v === s.keyIcons ? ' selected' : ''}>${t(en, pt)}</option>`
  return `
    <div class="adv-section">
      <h3 class="adv-section-title" data-no-i18n>${t('Sound and equalizer', 'Som e equalizador')}</h3>
      <p class="setting-desc" data-no-i18n>${t('Everything here counts at once, even with the game open.', 'Tudo aqui vale na hora, até com o jogo aberto.')}</p>
      <div class="lafy-presets" role="group" aria-label="${t('Ready-made equalizers', 'Equalizadores prontos')}" data-no-i18n>
        ${LAFY_PRESETS.map((p, i) => `<button type="button" class="btn sm" data-action="lafy-preset" data-preset="${i}">${t(p.en, p.pt)}</button>`).join('')}
      </div>
      <div class="flat-rows">
        ${slider('volume')}${slider('boost')}${slider('eqBass')}${slider('eqMid')}${slider('eqTreble')}${slider('paredao')}${slider('streetVolume')}${slider('streetRange')}${slider('shake')}${slider('wind')}${slider('windClothes')}${slider('echo')}
        ${renderLafySwitch('lafy-shake-car', t('The car shakes', 'O carro treme'), t('The parked car bounces on the beat. While you drive it stays firm.', 'O carro parado pula na batida. Andando, ele fica firme.'), s.shakeCar)}
        ${renderLafySwitch('lafy-shake-camera', t('The camera shakes', 'A câmera treme'), t('A light jolt on each beat, softer while you drive or aim.', 'Um tranco leve em cada batida, mais fraco dirigindo ou mirando.'), s.shakeCamera)}
        ${renderLafySwitch('lafy-shake-pad', t('The controller vibrates', 'O controle vibra'), t('Only felt with a real controller in your hands.', 'Só dá pra sentir jogando com um controle de verdade.'), s.shakePad)}
        ${renderLafySwitch('lafy-wind-scene', t('The scene feels the wind too', 'O vento pega no cenário também'), t('Near the car, the trees and the grass sway a little with the bass.', 'Perto do carro, as árvores e a grama balançam um pouco com o grave.'), s.windScene)}
        <div class="setting-row" data-no-i18n>
          <div class="setting-info">
            <div class="setting-label-row"><label class="setting-label" for="lafy-speaker-box">${t('Speakers in the trunk', 'Caixas de som no porta-malas')}</label></div>
            <p class="setting-desc">${t('They show up when you open the trunk. Automatic picks the biggest that fits in the car.', 'Aparecem quando você abre o porta-malas. Automático escolhe a maior que cabe no carro.')}</p>
          </div>
          <div class="setting-control-cell">
            <div class="select-wrap">
              <select class="select-native" id="lafy-speaker-box">${speakers}</select>
              <span class="select-chevron">${icons.chevron}</span>
            </div>
          </div>
        </div>
        ${renderLafySwitch('lafy-speaker-turn', t('Turn the speakers around', 'Virar as caixas'), t('Use it if they show their back.', 'Use se elas aparecerem de costas.'), s.speakerTurn)}
        <div class="setting-row" data-no-i18n>
          <div class="setting-info">
            <div class="setting-label-row"><label class="setting-label" for="lafy-police">${t('Neighbours', 'Vizinhos')}</label></div>
            <p class="setting-desc">${t('Parked near people with the sound too loud, one of them comes to curse at you, and then somebody calls the police. They tell you to turn it down and go: if you don’t, they take the car away, and getting in it starts a chase. Low enough, nobody minds: the equalizer in the game shows up to which volume.', 'Parado perto de gente com o som alto demais, alguém vem te xingar e, se continuar, chamam a polícia. Ela manda abaixar e vazar: se você não obedecer, recolhe o carro, e entrar nele vira perseguição. Com o som mais baixo ninguém reclama: o equalizador do jogo mostra até que volume tá de boa.')}</p>
          </div>
          <div class="setting-control-cell">
            <div class="select-wrap">
              <select class="select-native" id="lafy-police">${[['Never call', 'Nunca chamam'], ['Patient', 'Calmos (uns 4 min)'], ['Normal', 'Normais (uns 2 min)'], ['Short of patience', 'Chatos (1 min)']].map(([en, pt], i) => `<option value="${i}"${i === s.police ? ' selected' : ''}>${t(en, pt)}</option>`).join('')}</select>
              <span class="select-chevron">${icons.chevron}</span>
            </div>
          </div>
        </div>
        <div class="setting-row" data-no-i18n>
          <div class="setting-info">
            <div class="setting-label-row"><label class="setting-label" for="lafy-crowd">${t('People enjoying it', 'Galera curtindo')}</label></div>
            <p class="setting-desc">${t('With the sound out, people turn to look. Parked, the ones who like it cheer, film it and come to dance around the car, and the ones who don’t give you an ugly look.', 'Com o som na rua, o povo vira pra olhar. Parado, quem curte comemora, filma e vem dançar em volta do carro, e quem não curte fecha a cara.')}</p>
          </div>
          <div class="setting-control-cell">
            <div class="select-wrap">
              <select class="select-native" id="lafy-crowd">${[['Nobody', 'Ninguém'], ['A few', 'Pouca (até 2 dançando)'], ['Normal', 'Normal (até 4 dançando)'], ['Many', 'Muita (até 7 dançando)']].map(([en, pt], i) => `<option value="${i}"${i === s.crowd ? ' selected' : ''}>${t(en, pt)}</option>`).join('')}</select>
              <span class="select-chevron">${icons.chevron}</span>
            </div>
          </div>
        </div>
        ${renderLafySwitch('lafy-wall-always', t('Paredão on portable speakers too', 'Paredão também nas caixas de som'), t('Off: only in the car.', 'Desligado: só no carro.'), s.paredaoAlways)}
      </div>
    </div>
    <div class="adv-section">
      <h3 class="adv-section-title" data-no-i18n>${t('Remote control in the game', 'Controle remoto no jogo')}</h3>
      <div class="flat-rows">
        ${renderLafySwitch('lafy-remote', t('Remote control', 'Controle remoto'), t('A card on screen, in the car, near it on foot or next to a speaker: volume, songs, the radio, the trunk and the windows. The same key again: equalizer. Its keys are below.', 'Um cartão na tela, no carro, a pé perto dele ou ao lado de uma caixa de som: volume, músicas, rádio, porta-malas e vidros. A mesma tecla de novo: equalizador. As teclas dele estão logo abaixo.'), s.remote)}
        <div class="setting-row" data-no-i18n>
          <div class="setting-info">
            <div class="setting-label-row"><label class="setting-label" for="lafy-key-icons">${t('Buttons shown on screen', 'Botões que aparecem na tela')}</label></div>
            <p class="setting-desc">${t('Automatic shows keyboard keys when you play with the keyboard and controller buttons when you play with one.', 'Automático mostra as teclas quando você joga no teclado e os botões quando joga no controle.')}</p>
          </div>
          <div class="setting-control-cell">
            <div class="select-wrap">
              <select class="select-native" id="lafy-key-icons">${icon('auto', 'Automatic', 'Automático')}${icon('keyboard', 'Keyboard', 'Teclado')}${icon('controller', 'Controller', 'Controle')}</select>
              <span class="select-chevron">${icons.chevron}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
    <div class="adv-section" id="lafy-keys" data-no-i18n>${renderLafyKeys(s)}</div>`
}

/** The Lafy's keys. `card`: they only work while the remote is open, so they can repeat a key of the game. */
const LAFY_KEYS: { key: string; en: string; pt: string; was: string; card?: boolean }[] = [
  { key: 'key_remote', en: 'Open the remote', pt: 'Abrir o controle remoto', was: 'Y' },
  { key: 'key_windows', en: 'Car windows', pt: 'Abrir e fechar os vidros', was: '\\' },
  { key: 'key_trunk', en: 'Trunk', pt: 'Abrir e fechar o porta-malas', was: 'DELETE' },
  { key: 'key_pause', en: 'Pause', pt: 'Pausar', was: ';' },
  { key: 'key_prev_track', en: 'Previous song', pt: 'Música anterior', was: '[' },
  { key: 'key_next_track', en: 'Next song', pt: 'Próxima música', was: ']' },
  { key: 'key_vol_down', en: 'Volume down', pt: 'Abaixar o volume', was: '-' },
  { key: 'key_vol_up', en: 'Volume up', pt: 'Aumentar o volume', was: '=' },
  { key: 'key_next_source', en: 'Next source (folder, YouTube, Spotify)', pt: 'Próxima fonte (pasta, YouTube, Spotify)', was: '/' },
  { key: 'key_prev_source', en: 'Previous source', pt: 'Fonte anterior', was: '' },
  { key: 'key_card_up', en: 'Volume up / raise', pt: 'Aumentar', was: 'I', card: true },
  { key: 'key_card_down', en: 'Volume down / lower', pt: 'Diminuir', was: 'K', card: true },
  { key: 'key_card_prev', en: 'Previous', pt: 'Voltar (música ou linha)', was: 'J', card: true },
  { key: 'key_card_next', en: 'Next', pt: 'Avançar (música ou linha)', was: 'L', card: true },
  { key: 'key_card_pause', en: 'Pause / flatten', pt: 'Pausar / zerar', was: 'U', card: true },
  { key: 'key_card_radio', en: 'Car radio on or off', pt: 'Ligar e desligar a rádio', was: 'O', card: true },
]
/** Keys that already do something on the keyboard (TrueKeys on foot or driving, the engine's own panels). */
const LAFY_BUSY_KEYS = new Set([...'WASDQERTFGHXCVBNMZP123456789,.', 'TAB', 'CAPSLOCK', '0X10', '0X11', '0X12', '0X1B', '0X20', '0XD', 'F3', 'F7', 'F8', 'F9', 'F10', 'F11'])
const LAFY_KEY_NAMES: Record<number, string> = { 33: 'PGUP', 34: 'PGDN', 35: 'END', 36: 'HOME', 45: 'INSERT', 46: 'DELETE', 19: 'PAUSE' }

/** A pressed key as `radio.ini` writes it: the sign or letter printed on it, or else its Windows number. */
function lafyKeyOf(event: KeyboardEvent): string {
  const vk = event.keyCode
  if (LAFY_KEY_NAMES[vk]) return LAFY_KEY_NAMES[vk]
  if (vk >= 112 && vk <= 135) return 'F' + (vk - 111)
  if ((vk >= 48 && vk <= 57) || (vk >= 65 && vk <= 90)) return String.fromCharCode(vk)
  if (event.key.length === 1 && !event.shiftKey && !event.altKey && !(vk >= 96 && vk <= 111) && /^[!-/:-@[-`{-~]$/.test(event.key)) return event.key
  return vk > 0 && vk < 255 ? '0x' + vk.toString(16).toUpperCase() : ''
}

function lafyKeyLabel(value: string): string {
  if (!value) return t('None', 'Nenhuma')
  const names: Record<string, [string, string]> = { PGUP: ['Page Up', 'Page Up'], PGDN: ['Page Down', 'Page Down'], END: ['End', 'End'], HOME: ['Home', 'Home'], INSERT: ['Insert', 'Insert'], DELETE: ['Delete', 'Delete'], PAUSE: ['Pause', 'Pause'] }
  const vks: Record<number, [string, string]> = { 0x08: ['Backspace', 'Backspace'], 0x09: ['Tab', 'Tab'], 0x0d: ['Enter', 'Enter'], 0x10: ['Shift', 'Shift'], 0x11: ['Ctrl', 'Ctrl'], 0x12: ['Alt', 'Alt'], 0x14: ['Caps Lock', 'Caps Lock'], 0x20: ['Space', 'Espaço'], 0x25: ['Left arrow', 'Seta esquerda'], 0x26: ['Up arrow', 'Seta pra cima'], 0x27: ['Right arrow', 'Seta direita'], 0x28: ['Down arrow', 'Seta pra baixo'], 0xba: ['Ç', 'Ç'], 0xdb: ['´', '´'], 0xde: ['~', '~'], 0x6a: ['Num *', 'Num *'], 0x6b: ['Num +', 'Num +'], 0x6d: ['Num -', 'Num -'], 0x6e: ['Num .', 'Num .'], 0x6f: ['Num /', 'Num /'] }
  const upper = value.toUpperCase()
  if (names[upper]) return t(...names[upper])
  if (/^0X/.test(upper)) {
    const vk = parseInt(value, 16)
    if (vk >= 0x60 && vk <= 0x69) return 'Num ' + (vk - 0x60)
    return vks[vk] ? t(...vks[vk]) : t('Key ', 'Tecla ') + vk
  }
  return upper
}

/** What is wrong with a key, if anything: it is another command's too, or the game uses it. */
function lafyKeyTrouble(keys: Record<string, string>, def: (typeof LAFY_KEYS)[number]): string {
  const mine = (keys[def.key] ?? '').toUpperCase()
  if (!mine) return ''
  const always = (k: string): boolean => k === 'key_remote' || k === 'key_windows' || k === 'key_trunk'
  const twin = LAFY_KEYS.find(o => o.key !== def.key && (keys[o.key] ?? '').toUpperCase() === mine && (!!o.card === !!def.card || always(o.key) || always(def.key)))
  if (twin) return t(`Same key as “${twin.en}”.`, `Repetida: é a mesma de “${twin.pt}”.`)
  if (mine === 'INSERT') return t('Insert reloads all the mods (ViceHook) and may close the game: pick another.', 'O Insert recarrega todos os mods (ViceHook) e pode fechar o jogo: escolha outra.')
  if (LAFY_BUSY_KEYS.has(mine)) return def.card ? t('The game uses this key too: it will do both.', 'O jogo também usa essa tecla: vai fazer as duas coisas.') : t('The game already uses this key: it will do both.', 'O jogo já usa essa tecla: vai fazer as duas coisas.')
  return ''
}

function renderLafyKeys(s: LafySettings): string {
  const row = (def: (typeof LAFY_KEYS)[number]): string => {
    const waiting = lafyCapturing === def.key
    const trouble = lafyKeyTrouble(s.keys, def)
    return `
      <div class="lafy-key">
        <div class="lafy-key-name"><span>${t(def.en, def.pt)}</span>${trouble ? `<small>${esc(trouble)}</small>` : ''}</div>
        <button type="button" class="btn sm${waiting ? ' primary' : ''}" data-action="lafy-key" data-key="${def.key}" aria-label="${esc(t(def.en, def.pt))}: ${esc(lafyKeyLabel(s.keys[def.key] ?? ''))}">${waiting ? t('Press a key…', 'Aperte uma tecla…') : esc(lafyKeyLabel(s.keys[def.key] ?? ''))}</button>
      </div>`
  }
  const same = LAFY_KEYS.every(d => (s.keys[d.key] ?? '').toUpperCase() === d.was)
  return `
      <h3 class="adv-section-title">${t('Lafy keys', 'Teclas do Lafy')}</h3>
      <p class="setting-desc">${t('Click a key and press the new one. Backspace leaves it without a key, Esc cancels. It counts at once, even with the game open.', 'Clique na tecla e aperte a nova. Backspace deixa sem tecla, Esc cancela. Vale na hora, até com o jogo aberto.')}</p>
      <div class="lafy-keys">${LAFY_KEYS.filter(d => !d.card).map(row).join('')}</div>
      <h4 class="lafy-keys-title">${t('Only with the remote open', 'Só com o controle remoto aberto')}</h4>
      <div class="lafy-keys">${LAFY_KEYS.filter(d => d.card).map(row).join('')}</div>
      ${same ? '' : `<button type="button" class="btn sm lafy-keys-back" data-action="lafy-keys-default">${icons.refresh}<span>${t('Back to the original keys', 'Voltar pras teclas originais')}</span></button>`}`
}

function drawLafyKeys(): void {
  const box = el('lafy-keys')
  if (box && lafyState) box.innerHTML = renderLafyKeys(lafyState)
}

/** The key pressed for the command that is waiting for one. */
function lafyKeyPressed(event: KeyboardEvent): void {
  const command = lafyCapturing
  if (!command || !lafyState) return
  if (event.key !== 'Escape') {
    const value = event.key === 'Backspace' ? '' : lafyKeyOf(event)
    if (!value && event.key !== 'Backspace') return
    lafyState = { ...lafyState, keys: { ...lafyState.keys, [command]: value } }
    lafyCapturing = undefined
    lafyEdited(true)
  }
  lafyCapturing = undefined
  drawLafyKeys()
  document.querySelector<HTMLButtonElement>(`[data-action="lafy-key"][data-key="${command}"]`)?.focus()
}

/** Back in the launcher after the remote changed the sound in the game: shows what it says now. */
async function syncLafySound(): Promise<void> {
  if (!lafyState || lafyDirty || !el('lafy-volume')) return
  const edits = lafyEdits
  const now = await invoke<LafySettings>('lafy_load', { larpExe: config.paths.larpExe }).catch(() => undefined)
  if (!now || edits !== lafyEdits || !lafyState) return
  lafyBase = now
  for (const { key } of LAFY_SLIDERS) {
    if (now[key] !== lafyState[key]) setLafySlider(key, now[key])
    lafyState = { ...lafyState, [key]: now[key] }
  }
  // The speakers can be changed in the game's card too.
  const box = el<HTMLSelectElement>('lafy-speaker-box')
  if (box) box.value = String(now.speakerBox)
  const police = el<HTMLSelectElement>('lafy-police')
  if (police) police.value = String(now.police)
  const crowd = el<HTMLSelectElement>('lafy-crowd')
  if (crowd) crowd.value = String(now.crowd)
  lafyState = { ...lafyState, speakerBox: now.speakerBox, police: now.police, crowd: now.crowd }
}

/** Sherex AMD 1.17: the page's fields changed: keep them and save them (at once, or after typing stops). */
function lafyEdited(now: boolean): void {
  if (!el('lafy-links')) return
  const form = lafyFromForm()
  if (!form) return
  lafyState = form
  lafyDirty = true
  lafyEdits += 1
  if (lafySaveTimer !== undefined) window.clearTimeout(lafySaveTimer)
  lafySaveTimer = window.setTimeout(() => void saveLafy(), now ? 0 : 800)
}

/** Sherex AMD 1.17: writes what the page holds to the Lafy's files, if it changed (also before Play). */
function saveLafy(): Promise<void> {
  if (lafySaveTimer !== undefined) {
    window.clearTimeout(lafySaveTimer)
    lafySaveTimer = undefined
  }
  if (!lafyDirty || !lafyState) return lafySaving
  lafyDirty = false
  const chosen = lafyState
  const edits = lafyEdits
  lafySaving = lafySaving.then(async () => {
    try {
      // The game's remote writes the sound too: what you didn't change here stays as it says now.
      const now = await invoke<LafySettings>('lafy_load', { larpExe: config.paths.larpExe })
      const wanted = { ...chosen }
      for (const { key } of LAFY_SLIDERS) if (lafyBase && chosen[key] === lafyBase[key]) wanted[key] = now[key]
      if (lafyBase && chosen.speakerBox === lafyBase.speakerBox) wanted.speakerBox = now.speakerBox
      if (lafyBase && chosen.police === lafyBase.police) wanted.police = now.police
      if (lafyBase && chosen.crowd === lafyBase.crowd) wanted.crowd = now.crowd
      const saved = await invoke<LafySettings>('lafy_save', { larpExe: config.paths.larpExe, settings: wanted })
      lafyBase = saved
      if (edits === lafyEdits) {
        lafyState = saved
        for (const { key } of LAFY_SLIDERS) setLafySlider(key, saved[key])
        // The launcher cleans playlist links as it saves (`lafy.rs` `clean_link`): show the clean one.
        const box = el<HTMLTextAreaElement>('lafy-links')
        if (box && document.activeElement !== box && box.value.trim() !== saved.links.trim()) box.value = saved.links
      }
      lafyNote = 'Salvo. O som e os links do YouTube valem na hora, até com o jogo aberto; o resto vale na próxima abertura.'
    } catch (error) {
      lafyNote = 'Não salvou: ' + String(error)
    }
    const note = el('lafy-note')
    if (note) note.textContent = lafyNote
  })
  return lafySaving
}

/** Sherex AMD 1.17: the "Começar tocando" choices (the named YouTube links among them). */
function lafyStartOptions(s: LafySettings): string {
  const starts: [string, string][] = [
    ['', 'A última que tocou'],
    ['Local Music', 'Músicas da pasta'],
    ['Spotify', 'Spotify'],
    ...lafyNamedLinks(s.links).map(n => [n, 'YouTube: ' + n] as [string, string]),
  ]
  if (s.start && !starts.some(([v]) => v === s.start)) starts.push([s.start, s.start])
  return starts.map(([v, label]) => `<option value="${esc(v)}"${v === s.start ? ' selected' : ''}>${esc(label)}</option>`).join('')
}

/** Sherex AMD 1.17: the YouTube links that have a name (`Name=link`), for the start source list. */
function lafyNamedLinks(links: string): string[] {
  return links
    .split(/\r?\n/)
    .map(l => l.trim())
    .filter(l => l && !l.startsWith('#') && l.includes('=') && !/^https?:/i.test(l))
    .map(l => l.slice(0, l.indexOf('=')).trim())
    .filter(Boolean)
}

function renderLafySwitch(id: string, label: string, desc: string, on: boolean): string {
  return `
    <div class="setting-row">
      <div class="setting-info">
        <div class="setting-label-row"><label class="setting-label" for="${id}">${esc(label)}</label></div>
        <p class="setting-desc">${esc(desc)}</p>
      </div>
      <div class="setting-control-cell">
        <label class="switch"><input type="checkbox" id="${id}"${on ? ' checked' : ''}><span class="switch-track"></span></label>
      </div>
    </div>`
}

/** Sherex AMD 1.17: the Lafy Music page: the option, the songs' folder, the YouTube links, the source the
 *  radio starts on and the Spotify / YouTube switches. */
function renderLafyTab(): string {
  if (!lafyState && !lafyLoading && !lafyError) void refreshLafy()
  const toggle = renderFieldByKey('lafyMusic')
  if (lafyLoading && !lafyState) return `<div class="flat-rows">${toggle}</div><p class="setting-desc">Lendo as configurações do Lafy Music…</p>`
  if (lafyError) {
    return `<div class="flat-rows">${toggle}</div>
      <p class="setting-desc">Não deu para ler as configurações do Lafy Music: ${esc(lafyError)}</p>
      <button type="button" class="btn sm" data-action="lafy-reload">${icons.refresh}<span>Tentar de novo</span></button>`
  }
  const s = lafyState
  if (!s) return `<div class="flat-rows">${toggle}</div>`
  if (!s.available && !s.installed) {
    return `<div class="flat-rows">${toggle}</div>
      <p class="setting-desc">Esta versão não traz o Lafy Music (falta a pasta <code>lafy</code> ao lado do vodka.exe).</p>`
  }
  return `
    <div class="flat-rows">${toggle}</div>
    ${renderLafySound(s)}
    <div class="adv-section">
      <h3 class="adv-section-title">O que a rádio toca</h3>
      <div class="flat-rows">
        <div class="setting-row is-path-row">
          <div class="setting-path-head">
            <div class="setting-info">
              <div class="setting-label-row"><label class="setting-label" for="lafy-music-dir">Pasta das músicas</label></div>
              <p class="setting-desc">Qualquer pasta do PC, com as subpastas: MP3, FLAC, WAV, OGG, M4A, AAC, WMA. Vazia = a pasta music do Lafy (${esc(s.defaultMusicDir)}). Músicas novas entram com o jogo aberto.</p>
            </div>
          </div>
          <div class="path-input-group">
            <input class="input" id="lafy-music-dir" spellcheck="false" value="${esc(s.musicDir)}" placeholder="${esc(s.defaultMusicDir)}">
            <button type="button" class="btn sm" data-action="lafy-browse">${icons.folder}<span>Escolher</span></button>
          </div>
        </div>
        <div class="setting-row is-path-row">
          <div class="setting-path-head">
            <div class="setting-info">
              <div class="setting-label-row"><label class="setting-label" for="lafy-links">Links do YouTube</label></div>
              <p class="setting-desc">Um por linha: playlist, álbum ou vídeo (YouTube Music também). Para dar um nome: Nome=link. Cada link vira uma fonte da rádio (troque na rádio com X no controle ou com a tecla de próxima fonte). Vale até com o jogo aberto.</p>
            </div>
          </div>
          <textarea class="input" id="lafy-links" rows="5" spellcheck="false" style="width:100%;resize:vertical;font-family:inherit" placeholder="Rock=https://music.youtube.com/playlist?list=...">${esc(s.links)}</textarea>
        </div>
        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><label class="setting-label" for="lafy-start">Começar tocando</label></div>
            <p class="setting-desc">A fonte com que a rádio Lafy Music começa. Links sem nome não aparecem aqui (dê um nome com Nome=link).</p>
          </div>
          <div class="setting-control-cell">
            <div class="select-wrap">
              <select class="select-native" id="lafy-start">
                ${lafyStartOptions(s)}
              </select>
              <span class="select-chevron">${icons.chevron}</span>
            </div>
          </div>
        </div>
        ${renderLafySwitch('lafy-spotify', 'Fonte Spotify', 'Desligado: a rádio não usa o Spotify (só a pasta e os links), e nunca precisa dele aberto.', s.spotify)}
        ${renderLafySwitch('lafy-spotify-launch', 'Abrir o Spotify sozinho', 'Abre o app do Spotify quando você escolhe a fonte Spotify e ele está fechado.', s.spotifyLaunch)}
        ${renderLafySwitch('lafy-yt-download', 'YouTube: baixar as ferramentas sozinho', 'No primeiro uso do YouTube, o Lafy baixa o yt-dlp, o deno e o ffmpeg (~150 MB) das páginas oficiais deles no GitHub, na versão mais nova. Desligado: coloque você mesmo yt-dlp.exe, deno.exe e ffmpeg.exe na pasta tools do Lafy.', s.youtubeAutoDownload)}
      </div>
      <p class="setting-desc" style="margin-top:12px" id="lafy-note">${esc(lafyNote || 'Salva sozinho a cada mudança (e antes do Play).')}</p>
      <p class="setting-desc" style="margin-top:10px">Lafy Music (github.com/dukezaummm/Lafy-Music), baseado no GTA 6 Custom Radio Station de kunaiss e no GTA6-FM de mastersword64; roda no VISE de letilav0. As configurações ficam em ${esc(s.dataDir)}.</p>
    </div>`
}

async function refreshBindings(notify = false): Promise<void> {
  bindingsLoading = true
  bindingsError = undefined
  try {
    const payload = await invoke<BindingsPayload>('load_bindings', {
      bindingsPath: config.paths.bindings,
      gameDir: config.paths.gameDir,
    })
    bindingsState = payload.bindings
    bindingsPath = payload.path
    bindingsExists = payload.exists
    if (notify) setNotice('Reloaded bindings.ini from disk.')
  } catch (error) {
    bindingsError = error instanceof Error ? error.message : String(error)
    if (notify) setNotice(error, true)
  } finally {
    bindingsLoading = false
    if (tab === 'Settings' && settingsTab === 'keybinds') drawSettingsTabContent()
  }
}

async function persistBindings(label = 'Saved'): Promise<void> {
  if (!bindingsState) return
  savingCount++
  updateSyncPill()
  try {
    const payload = await invoke<BindingsPayload>('save_bindings', {
      bindingsPath: config.paths.bindings,
      gameDir: config.paths.gameDir,
      bindings: bindingsState,
    })
    bindingsState = payload.bindings
    bindingsPath = payload.path
    bindingsExists = payload.exists
    bindingsError = undefined
    if (!config.paths.bindings && payload.path) {
      config.paths.bindings = payload.path
      await invoke<void>('save_config', { config })
    }
    flashSaved(label)
  } catch (error) {
    setNotice(error, true)
  } finally {
    savingCount = Math.max(0, savingCount - 1)
    updateSyncPill()
  }
}

function scheduleBindingsSave(label = 'Saved', delay = 180): void {
  window.clearTimeout(bindingsSaveTimer)
  bindingsSaveTimer = window.setTimeout(() => {
    void persistBindings(label)
  }, delay)
}

function commitCapturedKey(token: string): void {
  if (!capturingBind || !bindingsState) return
  const { action, index } = capturingBind
  capturingBind = null
  const current = [...(bindingsState.keys[action] ?? [])]
  const existingIdx = current.findIndex(k => k.toLowerCase() === token.toLowerCase())
  if (index === null) {
    if (existingIdx === -1) current.push(token)
  } else {
    if (existingIdx !== -1 && existingIdx !== index) {
      current.splice(existingIdx, 1)
    }
    const targetIdx = Math.min(index, current.length)
    if (targetIdx < current.length) current[targetIdx] = token
    else current.push(token)
  }
  bindingsState.keys[action] = current
  drawSettingsTabContent()
  void persistBindings('Keybind saved')
}

/** Sherex AMD 2.1.28: the names TrueKeys gives its sections, for the editor's picker. */
const TK_SECTION_NAMES: Record<string, string> = {
  common: 'Sempre', foot: 'A pé', aim: 'Mirando', wheel: 'Roda de armas', pool_ball: 'Sinuca (bola)', pool_cue: 'Sinuca (taco)',
  vehicle: 'Veículos (todos)', car: 'Carro', motorbike: 'Moto', bicycle: 'Bicicleta', boat: 'Barco', heli: 'Helicóptero',
  plane: 'Avião', passenger: 'Passageiro', radio: 'Rádio', radio_episodes: 'Rádio (episódios)', radio_tabs: 'Rádio (abas)',
  talk: 'Conversa', menu: 'Menus e pausa', map: 'Mapa', minigame: 'Minigames',
}

/** Sherex AMD 2.1.28: TrueKeys' name for a key pressed (its `crates/controls/src/config.rs` names). */
function tkKeyName(event: KeyboardEvent): string | null {
  const c = event.code
  if (/^Key[A-Z]$/.test(c)) return c.slice(3)
  if (/^Digit[0-9]$/.test(c)) return c.slice(5)
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(c)) return c
  if (/^Numpad[0-9]$/.test(c)) return 'Num' + c.slice(6)
  const names: Record<string, string> = {
    Space: 'Space', Enter: 'Enter', NumpadEnter: 'Enter', Tab: 'Tab', Backspace: 'Backspace', CapsLock: 'CapsLock',
    Pause: 'Pause', ShiftLeft: 'LShift', ShiftRight: 'RShift', ControlLeft: 'LCtrl', ControlRight: 'RCtrl',
    AltLeft: 'LAlt', AltRight: 'RAlt', ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down',
    Insert: 'Insert', Delete: 'Delete', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown',
    NumpadMultiply: 'NumMul', NumpadAdd: 'NumAdd', NumpadSubtract: 'NumSub', NumpadDecimal: 'NumDecimal',
    NumpadDivide: 'NumDiv', Semicolon: 'Semicolon', Equal: 'Equals', Comma: 'Comma', Minus: 'Minus', Period: 'Period',
    Slash: 'Slash', IntlRo: 'Slash', Backquote: 'Grave', BracketLeft: 'LBracket', Backslash: 'Backslash',
    IntlBackslash: 'Backslash', BracketRight: 'RBracket', Quote: 'Quote',
  }
  return names[c] ?? null
}

/** Sherex AMD 2.1.28: TrueKeys' name for a mouse button. */
function tkMouseName(button: number): string | null {
  return ['Mouse1', 'Mouse3', 'Mouse2', 'Mouse4', 'Mouse5'][button] ?? null
}

async function loadTrueKeys(): Promise<void> {
  tkLoading = true
  try {
    tkLines = await invoke<TrueKeyLine[]>('truekeys_keys', { gameDir: config.paths.gameDir })
    tkError = undefined
  } catch (error) {
    tkLines = null
    tkError = error instanceof Error ? error.message : String(error)
  } finally {
    tkLoading = false
  }
  if (settingsTab === 'keybinds') drawSettingsTabContent()
}

async function commitTrueKey(name: string): Promise<void> {
  const at = tkCapturing
  tkCapturing = null
  if (!at) return
  if (name.toLowerCase() === at.key.toLowerCase()) {
    drawSettingsTabContent()
    return
  }
  try {
    tkLines = await invoke<TrueKeyLine[]>('truekeys_set_key', { gameDir: config.paths.gameDir, line: at.line, old: at.key, new: name })
    flashSaved(`${at.key} → ${name}`)
  } catch (error) {
    setNotice(error, true)
  }
  drawSettingsTabContent()
}

function renderTrueKeysEditor(): string {
  const head = `<div class="callout">
      <div class="callout-body"><div class="setting-info">
        <div class="setting-label-row"><span class="setting-label">Teclas do TrueKeys</span></div>
        <p class="setting-desc">Clique numa tecla e aperte a nova. Esc cancela. Vale na hora, mesmo com o jogo aberto. Escolha abaixo o momento: a pé, mirando, em cada veículo, nos menus ou no mapa.</p>
      </div></div>
      <div class="callout-actions">
        <button type="button" class="btn sm ghost" data-tk-action="reload">${icons.refresh}<span>Recarregar</span></button>
        <button type="button" class="btn sm ghost" data-tk-action="open">Abrir truekeys.ini</button>
        <button type="button" class="btn sm" data-tk-action="reset">Restaurar padrão</button>
      </div>
    </div>`
  if (tkLoading && !tkLines) return `${head}<div class="empty-state">Lendo truekeys.ini…</div>`
  if (!tkLines) {
    return `${head}<div class="empty-state">${esc(tkError || 'truekeys.ini ainda não existe: jogue uma vez com o TrueKeys ligado.')}</div>`
  }
  const sections = [...new Set(tkLines.map(l => l.section))]
  if (!sections.includes(tkSection)) tkSection = sections[0] ?? 'foot'
  const picker = `${slideStrip(
    sections
      .map(s => `<button type="button" class="chip" data-tk-section="${esc(s)}" aria-pressed="${s === tkSection}">${esc(TK_SECTION_NAMES[s] ?? s)}</button>`)
      .join(''),
    'chips',
    'role="group" aria-label="Seções do TrueKeys"',
  )}`
  const rows = tkLines
    .filter(l => l.section === tkSection)
    .map(l => {
      const capturing = tkCapturing?.line === l.line
      return `<div class="setting-row">
        <div class="setting-info">
          <div class="setting-label-row"><span class="setting-label"><code>${esc(l.actions || '(nada)')}</code></span></div>
          ${l.note ? `<p class="setting-desc">${esc(l.note)}</p>` : ''}
        </div>
        <div class="setting-control-cell">
          <button type="button" class="btn sm${capturing ? ' primary' : ''}" data-tk-capture="${l.line}" title="Trocar a tecla">${capturing ? 'Aperte uma tecla…' : esc(l.key)}</button>
        </div>
      </div>`
    })
    .join('')
  return `${head}${picker}<div class="flat-rows">${rows}</div>`
}

/** Who plays and with what: always first, so that every switch is within reach whatever is on. */
function renderControlsHead(): string {
  return (
    groupHtml({ en: 'What you play with', pt: 'Com o que você joga', fields: controlFields }) +
    groupHtml({ en: 'PlayStation controller', pt: 'Controle de PlayStation', fields: playstationFields })
  )
}

function renderKeybindsTab(): string {
  // Sherex AMD 2.1.28: with TrueKeys on, its keys are the ones that count.
  if (config.launch.trueKeys) {
    if (!tkLines && !tkLoading && !tkError) void loadTrueKeys()
    return renderControlsHead() + renderTrueKeysEditor()
  }
  // The keys only count with "Keyboard and mouse" on.
  if (!config.launch.keyboardMouse) {
    return `${renderControlsHead()}
      <p class="setting-desc" data-no-i18n>${esc(t('Turn on Keyboard and mouse to see and change the keys.', 'Ligue o Teclado e mouse para ver e trocar as teclas.'))}</p>`
  }
  if (bindingsLoading && !bindingsState) {
    return `<div class="empty-state" data-no-i18n>${esc(t('Reading the keys…', 'Lendo as teclas…'))}</div>`
  }
  if (!bindingsState) {
    return `<div class="empty-state">${esc(bindingsError || 'Could not load bindings.ini.')}
      <div style="margin-top:10px"><button type="button" class="btn sm" data-action="reload-bindings">${icons.refresh}<span>Retry</span></button></div>
    </div>`
  }
  const b = bindingsState
  const aimSliderPct = Math.max(0, Math.min(100, ((b.aimSensitivity - 0.0001) / (0.01 - 0.0001)) * 100))
  const stickSliderPct = Math.max(0, Math.min(100, ((b.sensitivity - 0.01) / (0.5 - 0.01)) * 100))

  const groupsHtml = keybindGroups
    .map(group => {
      const rowsHtml = group.actions
        .map(action => {
          const bound = b.keys[action.key] ?? []
          const isCapturingHere = capturingBind?.action === action.key
          const pillsHtml = bound
            .map((token, idx) => {
              if (isCapturingHere && capturingBind?.index === idx) {
                return `<span class="kb-capture-box">
                  <span class="kb-capture-prompt">Press key / mouse…</span>
                  <button type="button" class="btn sm ghost" data-kb-bind-esc="1" title="Bind Escape key">Esc</button>
                  <button type="button" class="btn sm ghost" data-kb-cancel="1">Cancel</button>
                </span>`
              }
              return `<span class="kb-pill">
                <button type="button" class="kb-pill-key" data-kb-capture="${esc(action.key)}" data-kb-index="${idx}" title="Click to rebind (${esc(token)})">${esc(formatKeyLabel(token))}</button>
                <button type="button" class="kb-pill-remove" data-kb-remove="${esc(action.key)}" data-kb-index="${idx}" aria-label="Remove ${esc(token)} from ${esc(action.label)}">${icons.close}</button>
              </span>`
            })
            .join('')

          const addCaptureHtml =
            isCapturingHere && capturingBind?.index === null
              ? `<span class="kb-capture-box">
                  <span class="kb-capture-prompt">Press key / mouse…</span>
                  <button type="button" class="btn sm ghost" data-kb-bind-esc="1" title="Bind Escape key">Esc</button>
                  <button type="button" class="btn sm ghost" data-kb-cancel="1">Cancel</button>
                </span>`
              : `<button type="button" class="kb-add-btn" data-kb-capture="${esc(action.key)}">${bound.length ? '+ Add' : '+ Bind'}</button>`

          return `
            <div class="setting-row">
              <div class="setting-info">
                <div class="setting-label-row">
                  <span class="setting-label">${esc(action.label)}</span>
                  <span class="kb-pad-tag">${esc(action.pad)}</span>
                </div>
                <p class="setting-desc">${esc(action.description)}</p>
              </div>
              <div class="setting-control-cell">
                <div class="kb-pills">${pillsHtml}${addCaptureHtml}</div>
              </div>
            </div>`
        })
        .join('')

      if (group.collapsible) {
        return `
          <details class="card adv-disclosure" id="kb-look-disclosure"${lookKeysOpen ? ' open' : ''}>
            <summary>
              <span class="card-head-left">
                <span class="card-title">${esc(group.title)}</span>
                <span class="card-subtitle">Hold Alt + mouse or use I/J/K/L for 360° minigames (hotwiring, lockpicking, fishing)</span>
              </span>
              <span class="chevron">${icons.chevron}</span>
            </summary>
            <div class="flat-rows inset">${rowsHtml}</div>
          </details>`
      }

      return `
        <div class="adv-section">
          <h3 class="adv-section-title">${esc(group.title)}</h3>
          <div class="flat-rows">${rowsHtml}</div>
        </div>`
    })
    .join('')

  return `${renderControlsHead()}
    <div class="kb-toolbar">
      <div class="kb-toolbar-meta">
        <span class="kb-toolbar-path" title="${esc(bindingsPath)}">${esc(bindingsPath || 'bindings.ini')}${bindingsExists ? '' : ' (will be created on edit)'}</span>
        <span class="kb-toolbar-hint">Click any binding to rebind with keyboard, mouse buttons (LMB–MB5), or scroll wheel. Esc cancels capture.</span>
      </div>
      <button type="button" class="btn sm ghost" data-action="reload-bindings" title="Reload bindings.ini from disk">
        ${icons.refresh}<span>Reload</span>
      </button>
    </div>

    <div class="callout">
      <div class="callout-body">
        <span class="callout-icon">${icons.info}</span>
        <span class="callout-text"><strong>In-game preset: Classic.</strong> Make sure GTA VI's in-game controller scheme (<strong>Pause → Settings → Controls</strong>) is set to <strong>Classic</strong> so <strong>Shift</strong> sprints, <strong>Ctrl</strong> crouches, <strong>Space</strong> jumps, and PC key prompts match your bindings.</span>
      </div>
    </div>

    <div class="adv-section">
      <h3 class="adv-section-title">Mouse, Aim &amp; Sprint</h3>
      <div class="flat-rows">
        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Native 1:1 Mouse Aim</span></div>
            <p class="setting-desc">Hooks the game camera for raw 1:1 mouse input without stick acceleration.</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="nativeAim"${b.nativeAim ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">1:1 Aim Sensitivity</span></div>
            <p class="setting-desc">Radians per mouse count when Native 1:1 Aim is enabled (default 0.0015).</p>
          </div>
          <div class="setting-control-cell">
            <div class="kb-sens-control">
              <input type="range" class="range" data-kb-range="aimSensitivity" min="0.0001" max="0.01" step="0.0001"
                value="${Math.min(0.01, Math.max(0.0001, b.aimSensitivity))}" style="--fill:${aimSliderPct}%">
              <input type="number" class="input num" data-kb-num="aimSensitivity" min="0.00005" max="0.05" step="0.0001"
                value="${b.aimSensitivity}">
            </div>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Stick Look Sensitivity</span></div>
            <p class="setting-desc">Fallback right-stick deflection per pixel when Native Aim is off or in weapon wheel (default 0.135).</p>
          </div>
          <div class="setting-control-cell">
            <div class="kb-sens-control">
              <input type="range" class="range" data-kb-range="sensitivity" min="0.01" max="0.5" step="0.005"
                value="${Math.min(0.5, Math.max(0.01, b.sensitivity))}" style="--fill:${stickSliderPct}%">
              <input type="number" class="input num" data-kb-num="sensitivity" min="0.005" max="5" step="0.005"
                value="${b.sensitivity}">
            </div>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Invert Y-Axis</span></div>
            <p class="setting-desc">Swaps vertical up and down look direction for 1:1 mouse aim.</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="invertY"${b.invertY ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Menu &amp; Map Mouse Cursor</span></div>
            <p class="setting-desc">Enables hover selection, left/right click, wheel scroll, and map dragging with the mouse.</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="menuMouse"${b.menuMouse ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row"${b.prompts === 'auto' ? ' hidden' : ''}>
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">On-Screen Button Prompts</span></div>
            <p class="setting-desc">Shows PC keyboard key caps matching your bindings.ini, PlayStation symbols, or Xbox icons (applies on next launch).</p>
          </div>
          <div class="setting-control-cell">
            <div class="segmented" role="radiogroup" aria-label="Button Prompts">${promptStyleOptions
              .map(
                opt =>
                  `<button type="button" class="seg-btn" data-kb-prompts="${esc(opt.value)}" aria-pressed="${b.prompts === opt.value}">${esc(opt.label)}</button>`,
              )
              .join('')}</div>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Native PC Actions</span></div>
            <p class="setting-desc">Hooks GTA VI's native control system for H headlights, G quick-throw, X shoulder swap, Ctrl dive, RMB drive-by aim, and 0 ms minigame detection.</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="nativeActions"${b.nativeActions ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Scroll-Wheel Weapon Switch</span></div>
            <p class="setting-desc">Scroll wheel cycles weapons on foot and items inside the Weapon Wheel (Map zoom and Menus unaffected).</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="wheelWeaponSwitch"${b.wheelWeaponSwitch ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Per-Seat Keyboard Driving &amp; Aircraft</span></div>
            <p class="setting-desc">W/S gas &amp; brake, Space handbrake (cars) / boat jump (boats) / Auto Drive (Cinematic), Q/E aircraft yaw. F5 toggles off live.</p>
          </div>
          <div class="setting-control-cell">
            <label class="switch">
              <input type="checkbox" data-kb-bool="keyboardDriving"${b.keyboardDriving ? ' checked' : ''}>
              <span class="switch-track"></span>
            </label>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Vehicle Camera Auto-Center</span></div>
            <p class="setting-desc">Auto holds the camera free for 1.5s after mouse motion (GTA V PC feel). F8 cycles live in-game.</p>
          </div>
          <div class="setting-control-cell">
            <div class="segmented" role="radiogroup" aria-label="Vehicle Camera Auto-Center">${autoCenterOptions
              .map(
                opt =>
                  `<button type="button" class="seg-btn" data-kb-autocenter="${esc(opt.value)}" aria-pressed="${b.vehicleAutoCenter === opt.value}">${esc(opt.label)}</button>`,
              )
              .join('')}</div>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-info">
            <div class="setting-label-row"><span class="setting-label">Sprint Mode</span></div>
            <p class="setting-desc">Only used if you bind an extra Auto-Sprint key (Shift already sprints on Classic via A).</p>
          </div>
          <div class="setting-control-cell">
            <div class="segmented" role="radiogroup" aria-label="Sprint Mode">${sprintModeOptions
              .map(
                opt =>
                  `<button type="button" class="seg-btn" data-kb-sprint="${esc(opt.value)}" aria-pressed="${b.sprintMode === opt.value}">${esc(opt.label)}</button>`,
              )
              .join('')}</div>
          </div>
        </div>
      </div>
    </div>

    ${groupsHtml}`
}

/** What does nothing on this PC is not shown. */
function optionFits(key: string): boolean {
  const vram = hardware?.vramBytes ?? 0
  const small = vram > 0 && vram < 10 * 2 ** 30
  if (key === 'driverPriority') return !isNvidiaGpu() && !isIntelGpu()
  if (key === 'waterFix' || key === 'smallHeaps') return !vram || small
  if (key === 'vramSaver') return !small
  return true
}

/** The title's own settings, for whoever likes to test: without the ones nothing reads, nor the repeated. */
function untestedShown(def: Definition): boolean {
  if (!def.advanced) return repeatedSettings.has(def.key) && isTitleModified(def.key)
  if (/no reader of it was found/.test(def.description)) return false
  return !repeatedSettings.has(def.key) || isTitleModified(def.key)
}

type Matches = (...parts: string[]) => boolean

function groupHtml(group: FieldGroup, matches: Matches = () => true): string {
  const rows = group.fields
    .filter(optionFits)
    .map(key => {
      if (key === 'shaderReplace') return matches(group.pt, group.en, 'shaders trocados', key) ? renderPathSettingRow('shaderReplace') : ''
      const field = definitions.get(key) ?? launchFields.find(f => f.key === key)
      if (!field) return ''
      const text = optionText(key, field.label, field.description)
      return matches(group.pt, group.en, key, field.label, text.label, text.about) ? renderFieldByKey(key) : ''
    })
    .join('')
  if (!rows) return ''
  const about = group.aboutPt ? t(group.aboutEn ?? '', group.aboutPt) : ''
  return `
    <section class="adv-section">
      <h3 class="adv-section-title" data-no-i18n>${esc(t(group.en, group.pt))}</h3>
      ${about ? `<p class="setting-desc" data-no-i18n>${esc(about)}</p>` : ''}
      <div class="flat-rows">${rows}</div>
    </section>`
}

function drawSettingsTabContent(): void {
  const host = el('settings-content')
  if (!host) return

  // Update underline tabs active state
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-settings-tab]')) {
    const active = btn.dataset.settingsTab === settingsTab
    btn.setAttribute('aria-selected', String(active))
  }
  followPicked()

  // Update Reset Tab button label/visibility
  const resetBtn = el<HTMLButtonElement>('reset-tab-btn')
  if (resetBtn) {
    resetBtn.hidden = settingsTab === 'game' || settingsTab === 'look'
  }

  if (settingsTab === 'graphics') {
    host.innerHTML = settingsGroups.graphics.map(group => groupHtml(group)).join('')
    return
  }

  if (settingsTab === 'upscaling') {
    host.innerHTML = `
      ${renderUpscalingCallout()}
      ${renderDlssRuntimeCallouts()}
      ${settingsGroups.upscaling.map(group => groupHtml(group)).join('')}`
    return
  }

  if (settingsTab === 'keybinds') {
    if (!bindingsState && !bindingsLoading && !bindingsError) {
      void refreshBindings()
    }
    host.innerHTML = renderKeybindsTab()
    return
  }

  if (settingsTab === 'look') {
    host.innerHTML = renderAppearance(config.theme, renderUiScaleControl())
    updateChrome()
    return
  }

  if (settingsTab === 'game') {
    host.innerHTML = `
      ${settingsGroups.game.map(group => groupHtml(group)).join('')}
      <details class="help-fold" data-no-i18n>
        <summary>${esc(t('Show it on Steam too', 'Aparecer na Steam também'))}</summary>
        <ol>
          <li>${esc(t('In Steam, open Games and choose Add a Non-Steam Game.', 'Na Steam, abra Jogos e escolha Adicionar um jogo não Steam.'))}</li>
          <li>${esc(t('Click Browse and pick sherex-launcher.exe, in the SHEREXXX folder.', 'Clique em Procurar e escolha o sherex-launcher.exe, na pasta do SHEREXXX.'))}</li>
          <li>${esc(t('In its Properties, change the name to Grand Theft Auto VI.', 'Nas Propriedades dele, troque o nome para Grand Theft Auto VI.'))}</li>
        </ol>
        <p>${esc(t('Open the launcher from Steam and your friends see the name there. Steam shows no logo for games added this way.', 'Abra o launcher pela Steam e os seus amigos veem o nome lá. A Steam não mostra a logo de jogos adicionados assim.'))}</p>
      </details>
      <div class="adv-section" data-no-i18n>
        <h3 class="adv-section-title">${esc(t('Folders', 'Pastas'))}</h3>
        <div class="flat-rows">
          ${gameTabPathKeys.map(renderPathSettingRow).join('')}
        </div>
      </div>
      ${
        isNvidiaGpu()
          ? `<div class="adv-section" data-no-i18n>
        <h3 class="adv-section-title">${esc(t('NVIDIA cards', 'Placas NVIDIA'))}</h3>
        <div class="flat-rows">
          <div class="setting-row">
            <div class="setting-info">
              <div class="setting-label-row"><span class="setting-label">${esc(t('Driver profile', 'Perfil do driver'))}</span></div>
              <p class="setting-desc">${esc(t('Prepares the NVIDIA driver for the game. Windows may ask for permission.', 'Prepara o driver da NVIDIA para o jogo. O Windows pode pedir permissão.'))}</p>
            </div>
            <div class="setting-control-cell">
              <button type="button" class="btn sm" data-process="profile">${icons.spark}<span>${esc(t('Apply', 'Aplicar'))}</span></button>
            </div>
          </div>
        </div>
      </div>`
          : ''
      }`
    updateChrome()
    return
  }

  // Advanced tab: search bar + Engine Tuning + Overrides + Untested 65 engine fields
  const words = search.toLowerCase().trim().split(/\s+/).filter(Boolean)
  const matches = (...parts: string[]): boolean => {
    if (!words.length) return true
    const hay = parts.join(' ').toLowerCase()
    return words.every(w => hay.includes(w))
  }

  // The search looks through every tab; without it, this one's groups.
  const groups = words.length ? [settingsGroups.graphics, settingsGroups.upscaling, settingsGroups.game, settingsGroups.advanced].flat() : settingsGroups.advanced
  let sections = groups.map(group => groupHtml(group, matches)).join('')

  const advancedDefs = [...definitions.values()].filter(untestedShown)
  let untestedCount = 0
  const untestedGroupsHtml = advancedGroups
    .map(group => {
      const defs = advancedDefs.filter(
        def =>
          advancedGroup(def) === group &&
          matches('untested engine graphics', group, def.key, def.label, def.description, ...def.choices),
      )
      if (!defs.length) return ''
      untestedCount += defs.length
      return `<div class="adv-group-title">${esc(group)} · ${defs.length}</div>
        <div class="flat-rows inset">${defs.map(renderTitleSettingRow).join('')}</div>`
    })
    .join('')

  if (untestedGroupsHtml) {
    const isOpen = words.length > 0 || untestedOpen
    sections += `
      <details class="card adv-disclosure" id="advanced-disclosure"${isOpen ? ' open' : ''}>
        <summary>
          <span class="card-head-left">
            <span class="card-title">${esc(t('For those who like to test', 'Para quem gosta de testar'))}</span>
            <span class="card-subtitle">${esc(t(`${untestedCount} settings of the game nobody has checked. They may make it ugly or close it.`, `${untestedCount} ajustes do jogo que ninguém conferiu. Podem deixar feio ou fechar o jogo.`))}</span>
          </span>
          <span class="chevron">${icons.chevron}</span>
        </summary>
        ${untestedGroupsHtml}
      </details>`
  }

  host.innerHTML = `
    <div class="adv-search-row">
      <div class="search-wrap">
        <span class="search-icon">${icons.search}</span>
        <input type="text" class="input" id="setting-search" value="${esc(search)}"
          placeholder="${esc(t('Search an option…', 'Procurar uma opção…'))}" autocomplete="off" spellcheck="false" aria-label="${esc(t('Search an option', 'Procurar uma opção'))}">
        <button type="button" class="search-clear" id="search-clear" data-action="clear-search" aria-label="Clear search"${search ? '' : ' hidden'}>${icons.close}</button>
      </div>
      <button type="button" class="btn sm ghost" data-action="reload-settings" title="${esc(t('Read the settings file again', 'Ler o arquivo de configurações de novo'))}">
        ${icons.refresh}<span>${esc(t('Read again', 'Ler de novo'))}</span>
      </button>
    </div>
    ${sections || `<div class="empty-state" data-no-i18n>${esc(t(`No option with “${search.trim()}”.`, `Nenhuma opção com “${search.trim()}”.`))}</div>`}`
}

function renderSettings(): string {
  return `
    <div class="settings-shell">
      <div class="tabs-row">
        ${slideStrip(
          settingsTabs
            .map(
              t => `<button type="button" class="underline-tab" role="tab" data-settings-tab="${t.id}" aria-selected="${settingsTab === t.id}">${esc(t.label)}</button>`,
            )
            .join(''),
          'underline-tabs',
          'role="tablist" aria-label="Settings categories"',
        )}
        <div class="settings-header-right">
          <span class="sync-pill" id="settings-sync-pill"><span class="dot ok"></span><span>Auto-saved</span></span>
          <button type="button" class="link-btn quiet" id="reset-tab-btn" data-action="reset-tab">
            ${icons.revert}<span>Reset tab</span>
          </button>
        </div>
      </div>
      <div class="settings-content" id="settings-content"></div>
    </div>`
}

function syncSliderInPlace(key: string): void {
  const current = settingValue(key)
  const slider = document.querySelector<HTMLInputElement>(`input[data-slider="${CSS.escape(key)}"]`)
  if (!slider) return
  const sl = formatSliderReadout(key, current)
  slider.value = String(sl.index)
  slider.style.setProperty('--fill', `${sl.pct}%`)
  slider.classList.toggle('is-default', sl.isDefault)
  const readout = el('slider-readout-' + key)
  if (readout) {
    readout.textContent = sl.text
    readout.classList.toggle('is-default', sl.isDefault)
  }
  const row = slider.closest<HTMLElement>('.setting-row')
  if (row) row.classList.toggle('is-modified', isTitleModified(key))
}

function refreshSettingsViewPreservingFocus(): void {
  if (tab === 'Play') {
    updateQuickGraphics()
    return
  }
  if (tab !== 'Settings') return
  const activeEl = document.activeElement
  const activeKey =
    activeEl instanceof HTMLElement
      ? activeEl.id || activeEl.dataset.segKey || activeEl.dataset.option || activeEl.dataset.setting
      : undefined
  const activeSegVal = activeEl instanceof HTMLElement ? activeEl.dataset.segValue : undefined
  drawSettingsTabContent()
  if (activeKey) {
    const nextFocus = activeSegVal
      ? document.querySelector<HTMLElement>(
          `button[data-seg-key="${CSS.escape(activeKey)}"][data-seg-value="${CSS.escape(activeSegVal)}"]`,
        )
      : el(activeKey)
    nextFocus?.focus({ preventScroll: true })
  }
}

/* ============================================================================
 * RUNTIMES VIEW
 * ============================================================================ */

type RuntimeNeed = 'must' | 'extra' | 'other'

/** Whether this PC needs a file: always, only for an option, or not at all (made for another card). */
function runtimeNeed(pkg: Package): RuntimeNeed {
  const nvidia = Boolean(hardware?.gpu) && isNvidiaGpu()
  if (pkg.id === 'agility' || pkg.id === 'sdl') return 'must'
  if (pkg.id === 'dlss' || pkg.id === 'dlss-rr' || pkg.id === 'dlss-int8' || pkg.id === 'streamline') {
    return !nvidia ? 'other' : pkg.id === 'dlss' ? 'must' : 'extra'
  }
  if (pkg.id === 'fsr') return nvidia ? 'extra' : 'must'
  return 'extra'
}

/** What each file is for, in plain words. */
const RUNTIME_TEXT: Record<string, [string, string, string, string]> = {
  agility: ['Direct3D 12', 'What draws the game.', 'Direct3D 12', 'É o que desenha o jogo.'],
  sdl: ['Window and controller', 'Opens the window and reads the controller.', 'Janela e controle', 'Abre a janela e lê o controle.'],
  fsr: ['AMD FSR', 'Draws smaller and enlarges the picture, for more FPS.', 'FSR da AMD', 'Desenha menor e aumenta a imagem, para ter mais FPS.'],
  xess: ['Intel XeSS', 'Makes extra frames (2× to 6×) and enlarges the image. Works on AMD cards too.', 'XeSS da Intel', 'Cria quadros a mais (2× a 6×) e aumenta a imagem. Funciona em placa AMD também.'],
  mfg: ['Frame generation unlocker', 'Only for 3× to 6×. The launcher downloads it when you pick one of them.', 'Desbloqueio da geração de quadros', 'Só para 3× a 6×. O launcher baixa sozinho quando você escolhe um deles.'],
  dlss: ['NVIDIA DLSS', 'The upscaler of the RTX cards.', 'DLSS da NVIDIA', 'O upscaler das placas RTX.'],
  'dlss-rr': ['DLSS Ray Reconstruction', 'Cleaner ray tracing on RTX cards.', 'DLSS Ray Reconstruction', 'Ray tracing mais limpo nas placas RTX.'],
  'dlss-int8': ['DLSS for RTX 20 and 30', 'A lighter DLSS for the older RTX cards.', 'DLSS para RTX 20 e 30', 'Um DLSS mais leve para as RTX mais antigas.'],
  streamline: ['DLSS frame generation', 'Frame generation and lower delay on RTX cards.', 'Geração de quadros DLSS', 'Geração de quadros e menos atraso nas placas RTX.'],
}

function runtimeRow(pkg: Package): string {
  const downloading = runtimeBusy && runtimeProgress?.id === pkg.id
  const need = runtimeNeed(pkg)
  const [en, whatEn, pt, whatPt] = RUNTIME_TEXT[pkg.id] ?? [pkg.title, pkg.detail, pkg.title, pkg.detail]
  const [cls, state] = downloading
    ? ['live', t('Downloading', 'Baixando')]
    : pkg.status === 'Verified'
      ? ['ok', t('Ready', 'Pronto')]
      : pkg.status === 'Installed'
        ? ['warn', t('Changed file', 'Arquivo diferente')]
        : need === 'must'
          ? ['danger', t('Missing', 'Falta')]
          : ['hollow', t('Not downloaded', 'Não baixado')]
  const unavailable = !config.paths.larpExe
  const button =
    pkg.status === 'Verified' || downloading
      ? ''
      : `<button type="button" class="btn sm ${need === 'other' ? '' : 'primary'}" data-runtime="${esc(pkg.id)}" data-unavailable="${unavailable}">${icons.download}<span>${
          pkg.status === 'Installed' ? t('Fix', 'Consertar') : t('Download', 'Baixar')
        }</span></button>`
  const files = [...pkg.missing.map(f => t(`missing ${f}`, `falta ${f}`)), ...pkg.mismatched.map(f => t(`${f} is not the original`, `${f} não é o original`))].join(', ')
  return `
    <article class="file-row">
      <div class="file-info">
        <h3>${esc(t(en, pt))}</h3>
        <p>${esc(t(whatEn, whatPt))}</p>
        ${pkg.status === 'Installed' && files ? `<p class="file-note">${esc(files)}</p>` : ''}
      </div>
      <div class="file-actions">
        <span class="file-state" id="badge-${esc(pkg.id)}"><span class="dot ${cls}" id="rt-dot-${esc(pkg.id)}"></span><span>${esc(state)}</span></span>
        ${button}
      </div>
      <div class="runtime-progress-slot" id="progress-${esc(pkg.id)}" hidden>
        <div class="runtime-progress-meta"><span id="progress-label-${esc(pkg.id)}"></span><span id="progress-pct-${esc(pkg.id)}"></span></div>
        <div class="progress-track indeterminate" id="progress-track-${esc(pkg.id)}"><div class="progress-fill" id="progress-fill-${esc(pkg.id)}"></div></div>
      </div>
    </article>`
}

function renderRuntimes(): string {
  const root = larpRootDir()
  if (!root || !packages.length) {
    return `<div class="empty-state" data-no-i18n>${esc(
      !root
        ? t('Show where vodka.exe is, on the Play page, and the files are checked here.', 'Mostre onde está o vodka.exe, na aba Jogar, e os arquivos são conferidos aqui.')
        : t('Checking the files…', 'Conferindo os arquivos…'),
    )}</div>`
  }
  const of = (need: RuntimeNeed): Package[] => packages.filter(p => runtimeNeed(p) === need)
  const [must, extra, other] = [of('must'), of('extra'), of('other')]
  const missing = must.filter(p => p.status !== 'Verified')
  const card = compactGpuName(hardware?.gpu)
  const group = (title: string, about: string, list: Package[]): string =>
    list.length
      ? `<section class="adv-section"><h3 class="adv-section-title">${esc(title)}</h3><p class="setting-desc">${esc(about)}</p><div class="flat-rows">${list.map(runtimeRow).join('')}</div></section>`
      : ''
  return `
    <div class="files-page" data-no-i18n>
      <section class="files-head${missing.length ? ' is-missing' : ''}">
        <span class="files-mark">${missing.length ? icons.download : icons.check}</span>
        <div class="files-text">
          <h2>${esc(
            missing.length
              ? t(`${missing.length} file(s) missing`, missing.length === 1 ? 'Falta 1 arquivo' : `Faltam ${missing.length} arquivos`)
              : t('You do not need to download anything', 'Você não precisa baixar nada'),
          )}</h2>
          <p>${esc(
            missing.length
              ? t('The game does not open well without them. One click downloads them from the official pages.', 'O jogo não abre direito sem eles. Um clique baixa das páginas oficiais.')
              : t('Everything the game needs is here and is the original.', 'Tudo o que o jogo precisa está aqui e é o original.'),
          )}</p>
        </div>
        <div class="files-actions">
          ${missing.length ? `<button type="button" class="btn primary" data-runtime="needed" data-unavailable="${!config.paths.larpExe}"${runtimeBusy ? ' disabled' : ''}>${icons.download}<span>${esc(t('Download what is missing', 'Baixar o que falta'))}</span></button>` : ''}
          <button type="button" class="btn sm" data-action="refresh-runtimes"${runtimeLoading ? ' disabled' : ''}>${icons.refresh}<span>${esc(runtimeLoading ? t('Checking…', 'Conferindo…') : t('Check again', 'Conferir de novo'))}</span></button>
          <button type="button" class="btn sm icon-only" data-open-runtime-folder="" title="${esc(t('Open the folder', 'Abrir a pasta'))}" aria-label="${esc(t('Open the folder', 'Abrir a pasta'))}">${icons.folder}</button>
        </div>
      </section>
      ${group(t('The game needs these', 'O jogo precisa destes'), t('They come in the package.', 'Já vêm no pacote.'), must)}
      ${group(t('Only for some options', 'Só para algumas opções'), t('You can play without them. When an option needs one, the launcher tells you.', 'Dá para jogar sem eles. Quando uma opção precisar de um, o launcher avisa.'), extra)}
      ${
        other.length
          ? `<details class="card adv-disclosure"><summary><span class="card-head-left"><span class="card-title">${esc(t('For other cards', 'De outra placa'))}</span><span class="card-subtitle">${esc(
              t(`Your ${card} does not use these. No need to download.`, `A sua ${card} não usa estes. Não precisa baixar.`),
            )}</span></span><span class="chevron">${icons.chevron}</span></summary><div class="flat-rows inset">${other.map(runtimeRow).join('')}</div></details>`
          : ''
      }
    </div>`
}

function drawRuntimeProgress(): void {
  for (const pkg of packages) {
    const slot = el('progress-' + pkg.id)
    const badge = el('badge-' + pkg.id)
    const dot = el('rt-dot-' + pkg.id)
    if (!slot || !badge) continue

    const update = runtimeProgress
    if (runtimeBusy && update?.id === pkg.id) {
      slot.hidden = false
      if (dot) dot.className = 'dot live'

      const labelEl = el('progress-label-' + pkg.id)
      const pctEl = el('progress-pct-' + pkg.id)
      const track = el('progress-track-' + pkg.id)
      const fill = el('progress-fill-' + pkg.id)

      const sizeText = update.total
        ? `${formatBytes(update.bytes)} / ${formatBytes(update.total)}`
        : update.bytes > 0
          ? formatBytes(update.bytes)
          : ''
      if (labelEl) labelEl.textContent = sizeText ? `${update.message} · ${sizeText}` : update.message

      const hasTotal = update.total != null && update.total > 0
      const pct = hasTotal ? Math.min(100, Math.round((Math.min(update.bytes, update.total!) / update.total!) * 100)) : null
      if (pctEl) pctEl.textContent = pct != null ? `${pct}%` : '…'
      if (track && fill) {
        track.classList.toggle('indeterminate', !hasTotal)
        fill.style.width = pct != null ? `${pct}%` : '34%'
      }
    } else {
      slot.hidden = true
    }
  }
}

/* ============================================================================
 * CONSOLE VIEW
 * ============================================================================ */

function filteredLogs(): StoredLogLine[] {
  if (logFilter === 'all') return logLines
  return logLines.filter(line => line.category === logFilter)
}

function logFilterCounts(): { all: number; game: number; shaders: number } {
  let game = 0
  let shaders = 0
  for (const line of logLines) {
    if (line.category === 'shaders') shaders++
    else game++
  }
  return { all: logLines.length, game, shaders }
}

function formatPlainLog(line: StoredLogLine): string {
  return `[${line.timestamp}] [${line.source}] ${line.text}\n`
}

/** Sherex AMD 1.17: the level of a game line. The engine writes every log line (INFO, WARN, ERROR)
 *  to stderr, so the stream said "ERR" for all of them and players took the frame-time notes
 *  ("hitch: frame interval exceeded threshold") for errors. A stderr line without a level (a
 *  panic, a crash report) is still an error. */
function logLevel(line: StoredLogLine): 'error' | 'warn' | 'info' | '' {
  if (line.source !== 'stderr') return ''
  const level = /\b(ERROR|WARN|INFO|DEBUG|TRACE)\b/.exec(line.text.slice(0, 60))?.[1]
  if (level === 'WARN') return 'warn'
  if (level === 'INFO' || level === 'DEBUG' || level === 'TRACE') return 'info'
  return 'error'
}

function createLogRowElement(line: StoredLogLine): HTMLDivElement {
  const row = document.createElement('div')
  row.className = 'log-row'
  row.dataset.source = line.source
  const level = logLevel(line)
  if (level) row.dataset.level = level

  const time = document.createElement('span')
  time.className = 'log-time'
  time.textContent = line.timestamp

  const src = document.createElement('span')
  src.className = 'log-src'
  src.textContent =
    line.source === 'stdout' ? 'OUT' : level === 'warn' ? t('WARN', 'AVISO') : level === 'info' ? 'INFO' : line.source === 'stderr' ? t('ERR', 'ERRO') : 'SYS'

  const msg = document.createElement('span')
  msg.className = 'log-msg'
  msg.textContent = line.text

  row.append(time, src, msg)
  return row
}

function updateConsoleFilterCounts(): void {
  const counts = logFilterCounts()
  const cAll = el('log-count-all')
  const cGame = el('log-count-game')
  const cShaders = el('log-count-shaders')
  if (cAll) cAll.textContent = String(counts.all)
  if (cGame) cGame.textContent = String(counts.game)
  if (cShaders) cShaders.textContent = String(counts.shaders)
  if (tab === 'Console') {
    const meta = el('topbar-meta')
    if (meta) meta.textContent = getTopbarSubtitle()
  }
}

function renderConsole(): string {
  const counts = logFilterCounts()
  return `
    <div class="console-shell">
      <div class="console-toolbar">
        <div class="pill-bar" role="group" aria-label="Console output filter">
          <button type="button" class="filter-pill" data-log-filter="all" aria-pressed="${logFilter === 'all'}">
            <span>All</span><span class="filter-pill-count" id="log-count-all">${counts.all}</span>
          </button>
          <button type="button" class="filter-pill" data-log-filter="game" aria-pressed="${logFilter === 'game'}">
            <span>Game</span><span class="filter-pill-count" id="log-count-game">${counts.game}</span>
          </button>
          <button type="button" class="filter-pill" data-log-filter="shaders" aria-pressed="${logFilter === 'shaders'}">
            <span>Shaders</span><span class="filter-pill-count" id="log-count-shaders">${counts.shaders}</span>
          </button>
        </div>
        <div class="console-actions">
          <button type="button" class="filter-pill" id="toggle-autoscroll" data-action="toggle-autoscroll" aria-pressed="${autoScroll}">
            <span>Auto-scroll</span>
          </button>
          <button type="button" class="btn sm" id="copy-logs-btn" data-action="copy-logs">${icons.copy}<span>Copy</span></button>
          <button type="button" class="btn sm" data-action="clear-logs">Clear</button>
          <button type="button" class="btn sm" data-action="open-logs">${icons.folder}<span>Open Logs Folder</span></button>
          <button type="button" class="btn sm" data-action="open-crash-report">${icons.info}<span>Crash Report</span></button>
        </div>
      </div>
      <div class="console-surface">
        <div class="console-output" id="log-console" role="log" aria-label="Process output" tabindex="0"></div>
        <button type="button" class="btn sm primary jump-latest" id="jump-latest" data-action="jump-latest" hidden>Jump to latest</button>
      </div>
    </div>`
}

function appendConsoleLines(lines: StoredLogLine[], reset = false): void {
  const output = el('log-console')
  if (!output) return

  const matching = logFilter === 'all' ? lines : lines.filter(l => l.category === logFilter)

  if (reset) {
    output.replaceChildren()
    if (!matching.length) {
      output.innerHTML = `<div class="console-empty" data-no-i18n>${esc(t('Nothing here yet. What the game writes shows up here once it opens.', 'Nada aqui ainda. O que o jogo escreve aparece aqui quando ele abrir.'))}</div>`
      return
    }
  } else {
    if (!matching.length) return
    const empty = output.querySelector('.console-empty')
    if (empty) empty.remove()
  }

  const fragment = document.createDocumentFragment()
  for (const line of matching) fragment.append(createLogRowElement(line))
  output.append(fragment)

  while (output.childElementCount > MAX_LOG_LINES) {
    output.firstElementChild?.remove()
  }

  if (autoScroll) {
    output.scrollTop = output.scrollHeight
    const jump = el('jump-latest')
    if (jump) jump.hidden = true
  }
}

/** Sherex AMD: the last session ended in a crash, and the launcher was closed (or its page
 *  reloaded) since: its crash report goes back in the console. */
async function showLastCrash(): Promise<void> {
  const last = await invoke<LastCrash | null>('last_crash').catch(() => null)
  if (!last?.fresh || logLines.length > 0) return
  const timestamp = last.when.split(' ')[1] ?? formatTimestamp()
  const heading = t(`The last session (${last.when}) ended in a crash:`, `A última sessão (${last.when}) terminou em crash:`)
  const stamped = [heading, ...last.lines].map(
    (text): StoredLogLine => ({ source: 'launcher', text, category: 'game', timestamp }),
  )
  logLines.push(...stamped)
  updateConsoleFilterCounts()
  if (tab === 'Console') appendConsoleLines(stamped)
}

/* ============================================================================
 * PALETTE STUDIO (Slide-over Drawer)
 * ============================================================================ */

function setPaletteOpen(next: boolean): void {
  paletteOpen = next
  const drawer = el('palette-drawer')
  const backdrop = el('drawer-backdrop')
  const trigger = el('palette-trigger')
  if (drawer) {
    drawer.classList.toggle('open', next)
    drawer.setAttribute('aria-hidden', String(!next))
  }
  if (backdrop) backdrop.classList.toggle('open', next)
  if (trigger) trigger.setAttribute('aria-expanded', String(next))

  if (next) {
    drawPaletteDrawer()
    window.setTimeout(() => {
      drawer?.querySelector<HTMLElement>('button, input')?.focus()
    }, 50)
  } else {
    trigger?.focus()
  }
}

function drawPaletteDrawer(): void {
  const body = el('palette-drawer-body')
  const resetBtn = el<HTMLButtonElement>('palette-reset-btn')
  if (!body) return

  const activePreset = detectActivePreset(config.theme)
  const custom = hasCustomTokenOverrides(config.theme)
  const resolved = resolveEffectiveTokens(config.theme)

  const coreHtml = CORE_TOKEN_KEYS.map(key => {
    const meta = THEME_TOKENS.find(t => t.key === key)!
    const val = resolved[key]
    return `
      <div class="swatch-field">
        <span class="swatch-field-label">${esc(colourName(meta.key, meta.label))}</span>
        <div class="swatch-input-row">
          <input type="color" class="swatch-picker" data-swatch-picker="${key}" value="${val}" aria-label="${esc(colourName(meta.key, meta.label))}">
          <input type="text" class="swatch-hex" data-swatch-hex="${key}" value="${val}" maxlength="7" spellcheck="false" aria-label="${esc(colourName(meta.key, meta.label))} (${t('code', 'código')})">
        </div>
      </div>`
  }).join('')

  const allTokensHtml = THEME_TOKENS.map(meta => {
    const val = resolved[meta.key]
    return `
      <div class="token-row">
        <span class="token-row-label" title="--${meta.key}">${esc(colourName(meta.key, meta.label))}</span>
        <input type="color" class="swatch-picker" data-swatch-picker="${meta.key}" value="${val}" aria-label="${esc(colourName(meta.key, meta.label))}">
        <input type="text" class="swatch-hex" data-swatch-hex="${meta.key}" value="${val}" maxlength="7" spellcheck="false" aria-label="${esc(colourName(meta.key, meta.label))} (${t('code', 'código')})">
      </div>`
  }).join('')

  body.innerHTML = `
    <div>
      <div class="drawer-section-label">${esc(t('Main colours', 'Cores principais'))}</div>
      <div class="swatch-grid">${coreHtml}</div>
    </div>
    <details class="tokens-disclosure" id="palette-tokens-disclosure"${tokensOpen ? ' open' : ''}>
      <summary>
        <span>${esc(t('All the colours', 'Todas as cores'))}</span>
        <span class="chevron">${icons.chevron}</span>
      </summary>
      <div class="token-list">${allTokensHtml}</div>
    </details>`

  if (resetBtn) {
    resetBtn.textContent = custom ? t("Put the theme's colours back", 'Voltar às cores do tema') : t('Put the Sherex colours back', 'Voltar às cores do Sherex')
    resetBtn.disabled = !custom && activePreset === 'ember'
  }
}

function applyTokenColorChange(tokenKey: string, hexValue: string, fromCoreAccent = false): void {
  const normalized = normalizeHex(hexValue)
  if (!isValidHex(normalized)) return

  if (detectActivePreset(config.theme) === 'ink') {
    const inkTokens = getPreset('ink').tokens
    config.theme.colors = { ...inkTokens, ...config.theme.colors }
  }

  config.theme.colors[tokenKey] = normalized

  if (fromCoreAccent && tokenKey === 'accent') {
    const autoInk = contrastInkForHex(normalized)
    config.theme.colors['accent-fg'] = autoInk
    for (const input of document.querySelectorAll<HTMLInputElement>(
      `[data-swatch-picker="accent-fg"], [data-swatch-hex="accent-fg"]`,
    )) {
      input.value = autoInk
      input.removeAttribute('aria-invalid')
    }
  }

  for (const input of document.querySelectorAll<HTMLInputElement>(
    `[data-swatch-picker="${CSS.escape(tokenKey)}"], [data-swatch-hex="${CSS.escape(tokenKey)}"]`,
  )) {
    if (document.activeElement !== input) input.value = normalized
    input.removeAttribute('aria-invalid')
  }

  applyThemeToDocument(config.theme)

  const activePreset = detectActivePreset(config.theme)
  const custom = hasCustomTokenOverrides(config.theme)
  const resetBtn = el<HTMLButtonElement>('palette-reset-btn')
  if (resetBtn) {
    resetBtn.textContent = custom ? t("Put the theme's colours back", 'Voltar às cores do tema') : t('Put the Sherex colours back', 'Voltar às cores do Sherex')
    resetBtn.disabled = !custom && activePreset === 'ember'
  }

  scheduleColorSave()
}

/* ============================================================================
 * Main View Renderer
 * ============================================================================ */

function renderPane(): void {
  const canvas = el('canvas')
  const pane = el('pane')
  if (!canvas || !pane) return

  canvas.classList.toggle('is-console', tab === 'Console')
  pane.setAttribute('aria-labelledby', 'tab-' + tab)

  switch (tab) {
    case 'Play':
      pane.innerHTML = renderPlay()
      break
    case 'Setup':
      pane.innerHTML = renderSetup()
      break
    case 'Mods':
      pane.innerHTML = renderMods()
      break
    case 'Saves':
      pane.innerHTML = renderSavesPage(renderSaves)
      break
    case 'Settings':
      pane.innerHTML = renderSettings()
      drawSettingsTabContent()
      break
    case 'Runtimes':
      pane.innerHTML = renderRuntimes()
      drawRuntimeProgress()
      break
    case 'Console':
      pane.innerHTML = renderConsole()
      appendConsoleLines(logLines, true)
      wireConsoleScroll()
      break
    case 'Shaders':
      pane.innerHTML = renderPrepPane()
      break
  }

  updateChrome()
}

function wireConsoleScroll(): void {
  const output = el('log-console')
  if (!output) return
  output.addEventListener('scroll', () => {
    const atBottom = output.scrollHeight - output.scrollTop - output.clientHeight < 36
    const jump = el('jump-latest')
    if (!atBottom && autoScroll) {
      autoScroll = false
      const btn = el('toggle-autoscroll')
      if (btn) btn.setAttribute('aria-pressed', 'false')
      if (jump) jump.hidden = false
    } else if (atBottom && !autoScroll) {
      if (jump) jump.hidden = true
    }
  })
}

/* ============================================================================
 * Backend Data Sync & IPC Actions
 * ============================================================================ */

async function refreshReady(): Promise<void> {
  const allKeys: (keyof Paths)[] = ['gameDir', 'larpExe', 'dataDir', 'cacheDir', 'bindings', 'shaderReplace']
  const requiredKeys: (keyof Paths)[] = ['gameDir', 'larpExe', 'dataDir', 'cacheDir']
  const snapshot = allKeys.map(k => config.paths[k])

  const results = await Promise.allSettled(
    allKeys.map((key, i) => invoke<void>('check_path', { key, path: snapshot[i] })),
  )

  if (allKeys.some((k, i) => config.paths[k] !== snapshot[i])) return

  const wasReady = ready
  allKeys.forEach((key, i) => {
    const field = pathFields.find(f => f.key === key)!
    const raw = snapshot[i]
    const res = results[i]
    if (res.status === 'fulfilled') {
      if (field.optional && !raw) {
        pathStates[key] = { state: 'optional', detail: key === 'shaderReplace' ? 'Auto' : 'Optional' }
      } else {
        pathStates[key] = { state: 'ok', detail: t('OK', 'Certo') }
      }
    } else {
      const reason = String(res.reason ?? 'Invalid path')
      pathStates[key] = {
        state: raw ? 'error' : 'missing',
        detail: raw ? reason : 'Not set',
      }
    }
  })

  ready = requiredKeys.every(k => pathStates[k].state === 'ok')
  if (tab === 'Play' && (wasReady !== ready || !ready)) {
    renderPane()
  } else if (tab === 'Play') {
    updateFactsBar()
    updateChrome()
  } else if (tab === 'Settings' && (settingsTab === 'game' || settingsTab === 'advanced')) {
    drawSettingsTabContent()
    updateChrome()
  } else {
    updateChrome()
  }
}

async function refreshSettings(report = false): Promise<void> {
  if (savingCount > 0 || Object.keys(pendingSettingWrites).length > 0 || !config.paths.dataDir) return
  const request = ++settingsRequest
  try {
    const snapshot = await invoke<Values>('load_settings', { dataDir: config.paths.dataDir })
    if (request !== settingsRequest) return
    const changed = JSON.stringify(snapshot) !== JSON.stringify(values)
    values = snapshot
    if (changed) {
      if (tab === 'Play') updateQuickGraphics()
      else if (tab === 'Settings') refreshSettingsViewPreservingFocus()
    }
    if (report) setNotice('Reloaded settings.ini from disk.')
  } catch (error) {
    if (report && request === settingsRequest) setNotice(error, true)
  }
}

async function changePath(key: keyof Paths | 'mfgUnlocker', value: string): Promise<void> {
  const previous = key === 'mfgUnlocker' ? config.launch.mfgUnlocker : config.paths[key]
  if (value === previous) return
  const input = el<HTMLInputElement>('path-' + key)
  try {
    await invoke<void>('check_path', { key, path: value })
    if (key === 'dataDir') await flushSettingWrites()
    if (key === 'mfgUnlocker') config.launch.mfgUnlocker = value
    else config.paths[key] = value
    if (input) input.value = input.title = value
    setNotice()
    await saveConfig(key === 'mfgUnlocker' ? 'Custom MFG DLL' : pathFields.find(f => f.key === key)?.label)

    if (key === 'dataDir') {
      settingsRequest++
      values = {}
      await refreshSettings()
      if (previous) {
        setNotice(`Data folder changed. Existing saves in "${previous}" were not moved — use PC Setup → Import Saves if you want to copy them here.`)
      }
    }
    if (key === 'bindings' || key === 'gameDir') {
      bindingsState = undefined
      await refreshBindings()
    }
    if (key === 'larpExe') {
      packages = []
      runtimesChecked = false
      runtimeRequest++
      void refreshRuntimes(tab === 'Runtimes')
    }
    if (tab === 'Settings') drawSettingsTabContent()
    await refreshReady()
  } catch (error) {
    if (input && (key === 'mfgUnlocker' ? config.launch.mfgUnlocker : config.paths[key]) === previous) {
      input.value = previous
    }
    setNotice(error, true)
  }
}

async function pickPath(key: keyof Paths | 'mfgUnlocker'): Promise<void> {
  const field = pathFields.find(f => f.key === key)
  const ext = key === 'mfgUnlocker' ? 'dll' : field?.ext
  const current = key === 'mfgUnlocker' ? config.launch.mfgUnlocker : config.paths[key]
  const chosen = await open({
    title: t('Choose: ', 'Escolher: ') + (field?.label ?? 'MFG-Unlocker'),
    directory: !ext,
    multiple: false,
    defaultPath: current || undefined,
    filters: ext ? [{ name: ext.toUpperCase() + ' files', extensions: [ext] }] : undefined,
  })
  if (typeof chosen === 'string') await changePath(key, chosen)
}

/* ============================================================================
 * Sherex AMD: the "Preparing shaders" tab. Play prepares the game's shaders first while
 * they were not prepared to the end for this install, game and driver (`shaders_prepared`),
 * then starts the game; "Cancel and play" starts it at once (the game makes what is missing).
 * It is a tab of the rail while the preparation runs, not a window over the launcher: the
 * other tabs stay usable (vodka.exe leaves a processor free), and its rail item shows the
 * percentage. Its bar fills while the game files are read (`SCAN`, bytes) and then while
 * the shaders are translated (`PROGRESS`, shaders), each with the time left.
 * ============================================================================ */

interface PrepState {
  open: boolean
  thenPlay: boolean
  cancelAsked: boolean
  phase: 'scan' | 'translate' | 'pipelines' | null
  samples: { t: number; d: number }[]
  error?: string
}

let prep: PrepState = { open: false, thenPlay: false, cancelAsked: false, phase: null, samples: [] }

function openPrep(thenPlay: boolean): void {
  prep = { open: true, thenPlay, cancelAsked: false, phase: null, samples: [] }
  updatePrepNav()
  if (tab === 'Shaders') renderPane()
  else selectTab('Shaders')
}

function closePrep(): void {
  prep.open = false
  updatePrepNav()
  if (tab === 'Shaders') selectTab('Play')
}

/** "under a minute" / "about 4 min" from the last 30 s of progress in this phase. */
function prepTimeLeft(phase: 'scan' | 'translate' | 'pipelines', done: number, total: number): string {
  if (prep.phase !== phase) {
    prep.phase = phase
    prep.samples = []
  }
  const now = performance.now()
  const s = prep.samples
  if (!s.length || s[s.length - 1].d !== done) s.push({ t: now, d: done })
  while (s.length > 2 && now - s[0].t > 30_000) s.shift()
  const first = s[0]
  const last = s[s.length - 1]
  const seconds = (last.t - first.t) / 1000
  if (seconds < 3 || last.d <= first.d) return t('working out the time…', 'calculando o tempo…')
  const left = (total - done) / ((last.d - first.d) / seconds)
  if (left < 60) return t('under a minute left', 'menos de um minuto')
  const minutes = Math.ceil(left / 60)
  if (minutes < 60) return t(`about ${minutes} min left`, `cerca de ${minutes} min`)
  return t(`about ${Math.floor(minutes / 60)} h ${minutes % 60} min left`, `cerca de ${Math.floor(minutes / 60)} h ${minutes % 60} min`)
}

/** Where the preparation is: its stage, its bar (0–100, null while nothing is counted) and the line under it. */
function prepProgress(): { stage: string; pct: number | null; counts: string } {
  const p = process?.kind === 'shaders' ? process : undefined
  // Sherex AMD: after the shaders, the game's pipelines (a shader with its draw state; the game
  // makes ~96,000 of them from ~26,000 shaders), the ones its earlier runs listed.
  const scan = p && scan076(p.message)
  if (scan) return {
    stage: t('Scanning and processing · partial', 'Busca e processamento · parcial'),
    pct: scan.pct,
    counts: t(num(scan.processed) + ' of ' + num(scan.unique) + ' found', num(scan.processed) + ' de ' + num(scan.unique) + ' encontrados') + ' · ' + num(scan.files) + t(' files', ' arquivos'),
  }
  if (p?.pipelinesTotal) {
    const done = Math.min(p.pipelines ?? 0, p.pipelinesTotal)
    return {
      stage: t("Building the game's pipelines (shaders with their draw states)", 'Montando os pipelines do jogo (shaders com seus estados de desenho)'),
      pct: (done / p.pipelinesTotal) * 100,
      counts: t(`${num(done)} of ${num(p.pipelinesTotal)}`, `${num(done)} de ${num(p.pipelinesTotal)}`) + ' · ' + prepTimeLeft('pipelines', done, p.pipelinesTotal),
    }
  }
  if (p?.total) {
    const done = Math.min(p.done ?? 0, p.total)
    return {
      stage: t("Translating the game's shaders", 'Traduzindo os shaders do jogo'),
      pct: (done / p.total) * 100,
      counts: t(`${num(done)} of ${num(p.total)}`, `${num(done)} de ${num(p.total)}`) + ' · ' + prepTimeLeft('translate', done, p.total),
    }
  }
  const stage = t("Looking for the game's shaders", 'Procurando os shaders do jogo')
  if (p?.scanTotal) {
    const done = Math.min(p.scanned ?? 0, p.scanTotal)
    const gb = (bytes: number) => num(bytes / 1e9, 1)
    return {
      stage,
      pct: (done / p.scanTotal) * 100,
      counts:
        t(`reading the game files · ${gb(done)} of ${gb(p.scanTotal)} GB`, `lendo os arquivos do jogo · ${gb(done)} de ${gb(p.scanTotal)} GB`) +
        ' · ' +
        prepTimeLeft('scan', done, p.scanTotal),
    }
  }
  return { stage, pct: null, counts: t('reading the game files…', 'lendo os arquivos do jogo…') }
}

/** The rail item: shown while a preparation is open, with its percentage. */
function updatePrepNav(): void {
  const item = el('tab-Shaders')
  if (item) item.hidden = !prep.open
  const pill = el('nav-badge-shaders')
  if (!pill) return
  const { pct } = prepProgress()
  pill.hidden = !prep.open || !!prep.error || pct === null
  pill.textContent = pct === null ? '' : `${Math.floor(pct)}%`
}

function renderPrepPane(): string {
  if (!prep.open) {
    return `<div class="prep-card"><p class="prep-sub">${esc(t('No preparation is running.', 'Nenhuma preparação em andamento.'))}</p></div>`
  }
  if (prep.error) {
    return `
      <div class="prep-card" id="prep-card">
        <div class="prep-stage">${esc(t('The preparation stopped', 'A preparação parou'))}</div>
        <p class="prep-sub">${esc(prep.error)}</p>
        <p class="prep-hint">${esc(
          t('What is done is kept: the next preparation goes on from where it stopped.', 'O que já ficou pronto está guardado: a próxima preparação continua de onde parou.'),
        )}${
          prep.thenPlay
            ? ' ' + esc(t('You can play anyway: the game makes what is missing, with some stutter.', 'Dá para jogar assim mesmo: o jogo faz o que faltar, com algumas travadas.'))
            : ''
        }</p>
        <div class="prep-actions">
          <button type="button" class="btn ghost" data-prep="close">${esc(t('Close', 'Fechar'))}</button>
          ${prep.thenPlay ? `<button type="button" class="btn primary" data-prep="play">${esc(t('Play anyway', 'Jogar assim mesmo'))}</button>` : ''}
        </div>
      </div>`
  }
  return `<div class="prep-card" id="prep-card">${renderPrepInner()}</div>`
}

function renderPrepInner(): string {
  const { stage, pct, counts } = prepProgress()
  const cancelLabel = prep.cancelAsked
    ? prep.thenPlay
      ? t('Starting the game…', 'Abrindo o jogo…')
      : t('Cancelling…', 'Cancelando…')
    : prep.thenPlay
      ? t('Cancel and play', 'Cancelar e jogar')
      : t('Cancel', 'Cancelar')
  return `
    <p class="prep-sub">${esc(
      t('With the game closed, at full speed, leaving a processor free: the launcher and the PC stay usable.', 'Com o jogo fechado, na velocidade máxima, deixando um núcleo livre: o launcher e o PC continuam usáveis.'),
    )}${prep.thenPlay ? ' ' + esc(t('The game starts when this is done.', 'O jogo abre quando terminar.')) : ''}</p>
    <div class="prep-stage-row">
      <div class="prep-stage">${esc(stage)}</div>
      <span class="prep-percent" data-no-i18n>${pct === null ? '…' : Math.floor(pct) + '%'}</span>
    </div>
    <div class="prep-bar${pct === null ? ' is-waiting' : ''}" role="progressbar" aria-label="${esc(stage)}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${Math.round(pct ?? 0)}">
      <span style="width:${(pct ?? 100).toFixed(2)}%"></span>
    </div>
    <div class="prep-counts" data-no-i18n>${esc(counts)}</div>
    <p class="prep-hint">${
      prep.thenPlay
        ? esc(t('Cancel starts the game now: it makes what is missing itself, with some stutter.', 'Cancelar abre o jogo agora: ele faz o que faltar sozinho, com algumas travadas.')) +
          '<br>' +
          esc(t('The next Play goes on where this stopped.', 'O próximo Play continua de onde parou.'))
        : esc(t('Cancel stops it now; what is done is kept and the next preparation goes on from here.', 'Cancelar para agora; o que já ficou pronto está guardado e a próxima preparação continua daqui.'))
    }</p>
    <div class="prep-actions" data-cancel-asked="${prep.cancelAsked ? '1' : '0'}">
      <button type="button" class="btn" data-prep="cancel"${prep.cancelAsked ? ' disabled' : ''}>${esc(cancelLabel)}</button>
    </div>`
}

/** Updates the open card in place (stage, percentage, bar, counts), so the bar's width eases
 *  instead of restarting at every log line; false when the card has to be drawn again. */
function updatePrepInPlace(card: HTMLElement): boolean {
  const bar = card.querySelector<HTMLElement>('.prep-bar')
  const fill = bar?.querySelector<HTMLElement>('span')
  const stageEl = card.querySelector<HTMLElement>('.prep-stage')
  const percent = card.querySelector<HTMLElement>('.prep-percent')
  const countsEl = card.querySelector<HTMLElement>('.prep-counts')
  const actions = card.querySelector<HTMLElement>('.prep-actions')
  if (!bar || !fill || !stageEl || !percent || !countsEl || !actions) return false
  if (actions.dataset.cancelAsked !== (prep.cancelAsked ? '1' : '0')) return false
  const { stage, pct, counts } = prepProgress()
  stageEl.textContent = stage
  percent.textContent = pct === null ? '…' : `${Math.floor(pct)}%`
  bar.classList.toggle('is-waiting', pct === null)
  bar.setAttribute('aria-label', stage)
  bar.setAttribute('aria-valuenow', String(Math.round(pct ?? 0)))
  fill.style.width = `${(pct ?? 100).toFixed(2)}%`
  countsEl.textContent = counts
  return true
}

/** Brings the tab and its rail item up to date (the tab's card in place, not the whole pane). */
function renderPrep(): void {
  updatePrepNav()
  if (tab !== 'Shaders') return
  const card = el('prep-card')
  if (card && prep.open && !prep.error) {
    if (!updatePrepInPlace(card)) card.innerHTML = renderPrepInner()
  } else renderPane()
}

async function prepAction(action: string): Promise<void> {
  if (action === 'cancel' && !prep.cancelAsked) {
    prep.cancelAsked = true
    renderPrep()
    try {
      await invoke<void>('stop_process')
    } catch (error) {
      prep.cancelAsked = false
      setNotice(error, true)
      renderPrep()
    }
  } else if (action === 'close') {
    prep.error = undefined
    closePrep()
  } else if (action === 'play') {
    prep.error = undefined
    closePrep()
    await launchProcess('play')
  }
}

/** The window's part of a `process-status` event. */
function prepStatus(status: ProcessStatus, wasActive: boolean): void {
  if (!prep.open || status.kind !== 'shaders') return
  if (status.active) {
    renderPrep()
    return
  }
  if (!wasActive) return
  const thenPlay = prep.thenPlay
  if (prep.cancelAsked || !status.failed) {
    closePrep()
    if (thenPlay) void launchProcess('play')
  } else {
    prep.error = status.message || 'A preparação dos shaders falhou.'
    renderPrep()
  }
}

/** Play: prepare the shaders first where they are not prepared for this install. */
async function playWithShaders(): Promise<void> {
  if (isBusyProcess() || runtimeBusy || !ready) return
  let prepared = true
  try {
    await flushSettingWrites()
    await Promise.all([configQueue, settingsQueue])
    prepared = await invoke<boolean>('shaders_prepared', { config })
  } catch {
    prepared = true
  }
  if (prepared) {
    await launchProcess('play')
    return
  }
  openPrep(true)
  await launchProcess('shaders')
}

async function launchProcess(kind: ProcessKind): Promise<void> {
  if (isBusyProcess() || runtimeBusy) return
  if (kind === 'play' && !ready) return
  if (kind === 'shaders' && !prep.open) openPrep(false)
  starting = true
  resetLiveMetrics(kind)
  updateChrome()
  setNotice()

  try {
    await flushSettingWrites()
    await Promise.all([configQueue, settingsQueue])
    if (kind === 'play') await saveLafy()
    // Sherex AMD: the language the launcher shows is the one the menu over the game (F10) speaks.
    await invoke<void>('start_process', { config, kind, changes: {}, lang })
  } catch (error) {
    telemetry.startedAt = null
    // Sherex AMD: the preparation did not start; its window shows nothing to wait for.
    if (kind === 'shaders') closePrep()
    setNotice(error, true)
  } finally {
    starting = false
    updateChrome()
  }
}

async function stopProcess(): Promise<void> {
  if (stopping || !process?.active) return
  stopping = true
  updateChrome()
  try {
    await invoke<void>('stop_process')
  } catch (error) {
    stopping = false
    setNotice(error, true)
    updateChrome()
  }
}

async function refreshRuntimes(rerender = true): Promise<void> {
  const request = ++runtimeRequest
  runtimeLoading = true
  if (rerender && tab === 'Runtimes') renderPane()
  try {
    const next = await invoke<Package[]>('runtime_status', { larpExe: config.paths.larpExe })
    if (request === runtimeRequest) {
      packages = next
      runtimesChecked = true
    }
  } catch (error) {
    if (request === runtimeRequest && rerender) setNotice(error, true)
  } finally {
    if (request === runtimeRequest) {
      runtimeLoading = false
      if (tab === 'Runtimes') renderPane()
      else if (tab === 'Play') {
        updateQuickGraphics()
        updateFactsBar()
      } else if (tab === 'Settings' && settingsTab === 'upscaling') {
        drawSettingsTabContent()
        updateChrome()
      } else {
        updateChrome()
      }
    }
  }
}

async function installRuntimeIds(ids: string[]): Promise<void> {
  if (runtimeBusy || isBusyProcess() || !config.paths.larpExe || !ids.length) return
  runtimeBusy = true
  runtimeRequest++
  runtimeLoading = false
  setNotice()
  updateChrome()

  try {
    const larpExe = config.paths.larpExe
    for (const id of ids) {
      runtimeProgress = { id, message: `Installing ${id}…`, bytes: 0, total: null }
      updateChrome()
      drawRuntimeProgress()
      packages = await invoke<Package[]>('install_runtimes', { larpExe, id })
    }
    runtimesChecked = true
    toast(t('Downloaded and checked. Ready to use.', 'Baixado e conferido. Pronto para usar.'))
  } catch (error) {
    setNotice(error, true)
    await refreshRuntimes(false)
  } finally {
    runtimeBusy = false
    runtimeProgress = undefined
    if (tab === 'Runtimes') renderPane()
    else if (tab === 'Play') {
      updateQuickGraphics()
      updateFactsBar()
    } else if (tab === 'Settings') {
      drawSettingsTabContent()
      updateChrome()
    } else {
      updateChrome()
    }
  }
}

async function runRuntimeAction(act: string, id?: string): Promise<void> {
  if (act === 'needed') {
    await installRuntimeIds(packages.filter(p => p.status !== 'Verified' && runtimeNeed(p) === 'must').map(p => p.id))
    return
  }
  if (runtimeBusy || isBusyProcess() || !config.paths.larpExe) return
  let files: string[] = []
  if (act === 'import') {
    const selection = await open({
      title: 'Import runtime files',
      multiple: true,
      filters: [{ name: 'Runtime files', extensions: ['dll', 'zip', 'nupkg', 'txt'] }],
    })
    files = Array.isArray(selection) ? selection : selection ? [selection] : []
    if (!files.length || runtimeBusy || isBusyProcess()) return
  }

  runtimeBusy = true
  runtimeRequest++
  runtimeLoading = false
  runtimeProgress = {
    id: id ?? (act === 'all' ? '' : act),
    message: 'Preparing…',
    bytes: 0,
    total: null,
  }
  updateChrome()
  drawRuntimeProgress()
  setNotice()

  try {
    const larpExe = config.paths.larpExe
    packages =
      act === 'import'
        ? await invoke<Package[]>('import_runtime', { larpExe, id, files })
        : await invoke<Package[]>('install_runtimes', { larpExe, id: act === 'all' ? null : act })
    runtimesChecked = true
    toast(t('Downloaded and checked. Ready to use.', 'Baixado e conferido. Pronto para usar.'))
  } catch (error) {
    setNotice(error, true)
    await refreshRuntimes(false)
  } finally {
    runtimeBusy = false
    runtimeProgress = undefined
    if (tab === 'Runtimes') renderPane()
    else if (tab === 'Play') {
      updateQuickGraphics()
      updateFactsBar()
    } else if (tab === 'Settings') {
      drawSettingsTabContent()
      updateChrome()
    } else {
      updateChrome()
    }
  }
}

async function openRuntimeFolderDialog(pkgId: string): Promise<void> {
  const root = larpRootDir()
  if (!root) return
  const pkg = packages.find(p => p.id === pkgId)
  const targetDir = pkg && pkg.status !== 'Missing' && pkg.folder ? `${root}\\${pkg.folder}` : root
  try {
    await open({
      title: pkg ? `${pkg.title} — ${targetDir}` : `Runtime Directory — ${root}`,
      directory: true,
      multiple: false,
      defaultPath: targetDir,
    })
  } catch {
    await open({
      title: `Runtime Directory — ${root}`,
      directory: true,
      multiple: false,
      defaultPath: root,
    })
  }
}

/* ============================================================================
 * Settings Mutation & Presets
 * ============================================================================ */

function setLaunchOptionValue(key: keyof LaunchOptions, value: string | boolean | number | null): void {
  // Sherex AMD: "Luzes Sherex" (rtOff) is the player's choice in either profile: turning it on keeps "Padrão Sherex".
  if (['resolution', 'ultrawide', 'useMfgUnlocker', 'xemfgNvidia'].includes(key)) config.launch.sherexCustom = true
  Object.assign(config.launch, { [key]: value })
  if (key === 'console') dropNativeOnSeriesS()
  const field = launchFields.find(f => f.key === key)
  const label = optionText(key, field?.label ?? key, '').label
  const valStr =
    key === 'xemfgFrames'
      ? `${value}×`
      : typeof value === 'boolean'
        ? value
          ? 'On'
          : 'Off'
        : value == null
          ? 'Default'
          : formatChoiceLabel(String(value))
  void saveConfig(`${label}: ${valStr}`).catch(() => undefined)
  refreshSettingsViewPreservingFocus()
}

function handleLaunchInput(target: HTMLInputElement | HTMLSelectElement, key: keyof LaunchOptions): void {
  if (!target.reportValidity()) return
  const field = launchFields.find(f => f.key === key)
  let value: string | boolean | number | null = target.value
  if (target instanceof HTMLInputElement) {
    if (target.type === 'checkbox') value = target.checked
    else if (target.type === 'number') value = target.value === '' ? null : target.valueAsNumber
  } else if (key === 'subrenderWorkers') {
    value = Number(target.value)
  }
  if (
    typeof value === 'number' &&
    (!Number.isFinite(value) || (field?.control === 'integer' && !Number.isSafeInteger(value)))
  ) {
    setNotice(`Enter a valid number for ${field?.label ?? key}.`, true)
    return
  }
  setLaunchOptionValue(key, value)
}

function applyBestPreset(): void {
  const nvidia = isNvidiaGpu()
  if (nvidia) {
    config.launch.useMfgUnlocker = true
    void saveConfig('MFG-Unlocker: On').catch(() => undefined)
    pendingSettingWrites.upscaler = 'dlss'
    pendingSettingWrites.upscaler_mode = 'quality'
    pendingSettingWrites.frame_generation = '2x'
    pendingSettingWrites.frame_generator = 'dlss'
    pendingSettingWrites.reflex = 'on'
    values.upscaler = 'dlss'
    values.upscaler_mode = 'quality'
    values.frame_generation = '2x'
    values.frame_generator = 'dlss'
    values.reflex = 'on'
    void flushSettingWrites('DLSS Quality + DLSS FG 2× + Reflex')
  } else {
    pendingSettingWrites.upscaler = 'fsr'
    pendingSettingWrites.upscaler_mode = 'quality'
    pendingSettingWrites.frame_generation = '2x'
    pendingSettingWrites.frame_generator = 'xess'
    values.upscaler = 'fsr'
    values.upscaler_mode = 'quality'
    values.frame_generation = '2x'
    values.frame_generator = 'xess'
    config.launch.useMfgUnlocker = false
    config.launch.sherexCustom = true
    void saveConfig().catch(() => undefined)
    void flushSettingWrites('FSR + XeSS 2×')
  }
  refreshSettingsViewPreservingFocus()
}

async function resetActiveSettingsTab(): Promise<void> {
  if (settingsTab === 'keybinds') {
    capturingBind = null
    savingCount++
    updateSyncPill()
    try {
      const payload = await invoke<BindingsPayload>('reset_bindings', {
        bindingsPath: config.paths.bindings,
        gameDir: config.paths.gameDir,
      })
      bindingsState = payload.bindings
      bindingsPath = payload.path
      bindingsExists = payload.exists
      bindingsError = undefined
      if (!config.paths.bindings && payload.path) {
        config.paths.bindings = payload.path
        await invoke<void>('save_config', { config })
      }
      drawSettingsTabContent()
      flashSaved('Keybinds reset')
    } catch (error) {
      setNotice(error, true)
    } finally {
      savingCount = Math.max(0, savingCount - 1)
      updateSyncPill()
    }
    return
  }

  const resetKeys = (keys: string[]) => {
    let launchChanged = false
    for (const key of keys) {
      if (key === 'resolution') {
        config.launch.resolution = boot.defaultLaunch.resolution
        launchChanged = true
        continue
      }
      const def = definitions.get(key)
      if (def && !def.launchOnly) {
        delete values[key]
        pendingSettingWrites[key] = 'default'
      } else if (key in boot.defaultLaunch) {
        Object.assign(config.launch, { [key]: boot.defaultLaunch[key as keyof LaunchOptions] })
        launchChanged = true
      }
    }
    return launchChanged
  }

  let launchChanged = false
  let tabLabel = ''
  if (settingsTab === 'graphics' || settingsTab === 'upscaling' || settingsTab === 'advanced') {
    tabLabel = settingsTab === 'graphics' ? 'Graphics' : settingsTab === 'upscaling' ? 'FPS' : 'Advanced'
    launchChanged = resetKeys([
      ...settingsGroups[settingsTab].flatMap(group => group.fields),
      ...(settingsTab === 'advanced' ? [...definitions.values()].filter(untestedShown).map(d => d.key) : []),
    ])
  }

  drawSettingsTabContent()
  if (launchChanged) await saveConfig(t('Tab put back', 'Aba restaurada'))
  await flushSettingWrites(t('Tab put back', 'Aba restaurada'))
}

/* ============================================================================
 * PC Setup
 * ============================================================================ */

let setupChecks: SetupCheck[] = []
let setupLoading = false
let setupBusy: string | null = null
let setupResults: Record<string, string> = {}
let savesOverview: SaveOverview | null = null
let savesScanning = false
/** The folder being put in place, or `collect`. */
let savesBusy: string | null = null
/** The folder whose "Use" button waits for the confirming click. */
let savesArmed: string | null = null
let savesArmTimer = 0
let savesExtra: string | null = null

/** Mirrors `pcsetup::recommended_preset` (Rust): console and texture detail by VRAM. */
function recommendedPreset(): { console: string; texture: string } | null {
  const gb = (hardware?.vramBytes ?? 0) / 2 ** 30
  if (gb <= 0) return null
  if (gb < 7) return { console: 'series-s', texture: '2 levels down' }
  if (gb < 11) return { console: 'series-s', texture: 'default' }
  return null
}

async function refreshSetup(): Promise<void> {
  if (setupLoading) return
  setupLoading = true
  if (tab === 'Setup') renderPane()
  try {
    setupChecks = await invoke<SetupCheck[]>('pc_checks', {
      config,
      console: config.launch.console,
      texture: settingValue('texture_detail'),
    })
  } catch (error) {
    setNotice(error, true)
  } finally {
    setupLoading = false
    if (tab === 'Setup') renderPane()
    updateSetupBadge()
  }
}

function updateSetupBadge(): void {
  const badge = el('nav-badge-setup')
  if (!badge) return
  const problems = setupChecks.filter(c => c.status === 'bad' || c.status === 'warn').length
  badge.hidden = problems === 0
  badge.textContent = String(problems)
}

async function applySetupFix(id: string): Promise<boolean> {
  setupBusy = id
  if (tab === 'Setup') renderPane()
  try {
    if (id === 'preset') {
      const preset = recommendedPreset()
      if (preset) {
        if (config.launch.console !== preset.console) {
          config.launch.console = preset.console
          await saveConfig('Console: Series S')
        }
        dropNativeOnSeriesS()
        if (preset.texture !== 'default' && settingValue('texture_detail') !== preset.texture) {
          saveTitleSetting('texture_detail', preset.texture, 'Texture Detail')
          await flushSettingWrites('Recommended settings')
        }
      }
      setupResults[id] = 'Recommended settings applied.'
    } else if (id === 'driver') {
      await invoke<void>('open_link', { name: 'nvidia-driver' })
    } else {
      setupResults[id] = await invoke<string>('pc_fix', { config, id })
    }
    return true
  } catch (error) {
    setupResults[id] = String(error)
    return false
  } finally {
    setupBusy = null
  }
}

async function applyAllSetupFixes(): Promise<void> {
  // Links (AMD notice, driver page) are not fixes: leave them to their buttons.
  const fixable = setupChecks.filter(c => c.fix && c.id !== 'gpu' && c.id !== 'driver')
  for (const check of fixable) await applySetupFix(check.id)
  await refreshSetup()
  const reboot = fixable.some(c => c.reboot)
  setNotice(reboot ? t('Done. Restart Windows for it to count.', 'Pronto. Reinicie o Windows para valer.') : t('Done.', 'Pronto.'))
}

function renderSetupRow(check: SetupCheck): string {
  const dot = check.status === 'ok' ? 'ok' : check.status === 'info' ? 'hollow' : 'warn'
  const label = check.status === 'ok' ? 'OK' : check.status === 'bad' ? 'Fix needed' : check.status === 'warn' ? 'Recommended' : 'Info'
  const busy = setupBusy === check.id
  const result = setupResults[check.id]
  const flags = [check.admin ? t('asks for your permission', 'pede a sua permissão') : '', check.reboot ? t('restart after it', 'reinicie depois') : ''].filter(Boolean).join(' · ')
  return `
    <article class="runtime-row setup-row" data-status="${esc(check.status)}">
      <div class="runtime-info">
        <div class="runtime-title-line">
          <span class="dot ${dot}"></span>
          <h2 class="runtime-title">${esc(check.title)}</h2>
          <span class="runtime-tag setup-tag-${esc(check.status)}">${label}</span>
        </div>
        <p class="runtime-detail">${esc(check.detail)}</p>
        ${result ? `<p class="runtime-files-note">${esc(result)}</p>` : ''}
      </div>
      <div class="runtime-actions">
        ${
          check.fix
            ? `<button type="button" class="btn sm ${check.status === 'bad' ? 'primary' : ''}" data-action="setup-fix" data-fix="${esc(check.id)}"${busy || setupBusy ? ' disabled' : ''} title="${esc(flags)}">
                ${busy ? icons.refresh : icons.check}<span>${esc(busy ? 'Applying…' : check.fix)}</span>
              </button>`
            : ''
        }
        ${flags && check.fix ? `<span class="setup-flags">${esc(flags)}</span>` : ''}
      </div>
    </article>`
}

const kindLabel = (kind: SaveSource['kind']): string =>
  ({
    current: t('In use', 'Em uso'),
    library: t('Library', 'Biblioteca'),
    backup: t('Old backup', 'Backup antigo'),
    pc: t('On this PC', 'No PC'),
  })[kind]

function saveWhen(source: SaveSource | null | undefined): string {
  if (!source?.newest) return t('unknown date', 'data desconhecida')
  return new Date(source.newest * 1000).toLocaleString(lang === 'pt' ? 'pt-BR' : 'en-US', { dateStyle: 'short', timeStyle: 'short' })
}

function saveCount(source: SaveSource): string {
  return source.slots === 1
    ? t('1 story save', '1 save de história')
    : t(`${source.slots} story saves`, `${source.slots} saves de história`)
}

function saveUseButton(path: string, primary: boolean): string {
  const armed = savesArmed === path
  const disabled = !!savesBusy || !!process?.active
  const tip = process?.active ? t('Close the game first', 'Feche o jogo antes') : t('Your current save is kept in the library first', 'O save em uso é guardado na biblioteca antes')
  return `<button type="button" class="btn sm${primary || armed ? ' primary' : ''}" data-action="saves-use" data-path="${esc(path)}" title="${esc(tip)}"${disabled ? ' disabled' : ''}>
      ${icons.save}<span>${savesBusy === path ? t('Changing…', 'Trocando…') : armed ? t('Click again to confirm', 'Clique de novo para confirmar') : t('Use this save', 'Usar este save')}</span>
    </button>`
}

function openFolderButton(path: string, label = t('Open folder', 'Abrir pasta')): string {
  return `<button type="button" class="btn sm" data-action="saves-open" data-path="${esc(path)}">${icons.folder}<span>${esc(label)}</span></button>`
}

function renderSaves(): string {
  if (!config.paths.dataDir) {
    return `<div class="empty-state">${esc(t('Set up the game on the Play page first.', 'Configure o jogo na aba Jogar primeiro.'))}</div>`
  }
  const view = savesOverview
  const current = view?.current
  const sources = view?.sources ?? []
  const last = view?.lastFound ? sources.find(s => s.saves === view.lastFound) : undefined
  const scanning = savesScanning
    ? `<span class="readiness-pill"><span class="dot hollow"></span><span>${esc(t('Searching the whole PC…', 'Procurando no PC inteiro…'))}</span></span>`
    : ''
  const rows = sources.length
    ? sources
        .map(
          src => `
            <article class="runtime-row">
              <div class="runtime-info">
                <div class="runtime-title-line">
                  <span class="dot ${src.slots ? 'ok' : 'hollow'}"></span>
                  <h2 class="runtime-title">${esc(src.label)}</h2>
                  <span class="runtime-tag">${esc(kindLabel(src.kind))}</span>
                  <span class="runtime-tag">${esc(saveCount(src))}</span>
                </div>
                <p class="runtime-detail saves-path">${esc(src.saves)}</p>
                <p class="runtime-detail">${esc(saveWhen(src))} · ${esc(num(Math.max(1, Math.round(src.bytes / 1024))))} KB</p>
              </div>
              <div class="runtime-actions">
                ${openFolderButton(src.saves)}
                ${saveUseButton(src.saves, false)}
              </div>
            </article>`,
        )
        .join('')
    : `<div class="empty-state">${esc(
        savesScanning || !view
          ? t('Looking for saves on every drive…', 'Procurando saves em todos os discos…')
          : t('No other saves found. Use "Pick folder" if your old version is somewhere unusual.', 'Nenhum outro save encontrado. Use "Escolher pasta" se a sua versão antiga estiver num lugar diferente.'),
      )}</div>`
  return `
    <div class="runtimes-stack" data-no-i18n>
      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top">
            <span class="card-title">${esc(t('Save in use', 'Save em uso'))}</span>
            <span class="readiness-pill">
              <span class="dot ${current ? 'ok' : 'hollow'}"></span>
              <span>${esc(current ? `${saveCount(current)} · ${saveWhen(current)}` : t('No save yet', 'Nenhum save ainda'))}</span>
            </span>
          </div>
          <div class="runtimes-dir"><span class="runtimes-dir-text saves-path">${esc(view?.currentDir ?? '')}</span></div>
        </div>
        <div class="runtimes-top-actions">${current && view ? openFolderButton(view.currentDir) : ''}</div>
      </section>

      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top">
            <span class="card-title">${esc(t('Last save found', 'Último save encontrado'))}</span>
            ${last ? `<span class="readiness-pill"><span class="dot ok"></span><span>${esc(`${last.label} · ${saveCount(last)} · ${saveWhen(last)}`)}</span></span>` : scanning}
          </div>
          <div class="runtimes-dir"><span class="runtimes-dir-text saves-path">${esc(
            last ? last.saves : savesScanning || !view ? t('Searching…', 'Procurando…') : t('No save from another version on this PC.', 'Nenhum save de outra versão neste PC.'),
          )}</span></div>
        </div>
        <div class="runtimes-top-actions">${last ? openFolderButton(last.saves) + saveUseButton(last.saves, true) : ''}</div>
      </section>

      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top"><span class="card-title">${esc(t('Save library', 'Biblioteca de saves'))}</span></div>
          <div class="runtimes-dir"><span class="runtimes-dir-text">${esc(
            t(
              'One local folder with a copy of every save found on the PC. Before a save is replaced, the one in use is kept here too, so nothing is ever lost.',
              'Uma pasta local com uma cópia de todos os saves achados no PC. Antes de trocar, o save em uso também é guardado aqui, então nada se perde.',
            ),
          )}</span></div>
          <div class="runtimes-dir"><span class="runtimes-dir-text saves-path">${esc(view?.library ?? '')}</span></div>
        </div>
        <div class="runtimes-top-actions">
          ${view ? openFolderButton(view.library, t('Open library', 'Abrir biblioteca')) : ''}
          <button type="button" class="btn sm primary" data-action="saves-collect"${savesBusy || savesScanning ? ' disabled' : ''}>
            ${icons.download}<span>${esc(savesBusy === 'collect' ? t('Copying…', 'Copiando…') : t('Gather all saves here', 'Juntar todos os saves aqui'))}</span>
          </button>
        </div>
      </section>

      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top">
            <span class="card-title">${esc(t(`Saves found (${sources.length})`, `Saves encontrados (${sources.length})`))}</span>
            ${scanning}
          </div>
          <div class="runtimes-dir"><span class="runtimes-dir-text">${esc(
            t(
              'Saves from any version are rewritten in the layout this port reads, so old saves load too.',
              'Saves de qualquer versão são regravados no formato que este port lê, então saves antigos também entram.',
            ),
          )}</span></div>
        </div>
        <div class="runtimes-top-actions">
          <button type="button" class="btn sm" data-action="saves-rescan"${savesScanning ? ' disabled' : ''}>${icons.refresh}<span>${esc(t('Search again', 'Procurar de novo'))}</span></button>
          <button type="button" class="btn sm" data-action="saves-browse">${icons.folder}<span>${esc(t('Pick folder', 'Escolher pasta'))}</span></button>
        </div>
      </section>
      <section class="card" aria-label="${esc(t('Saves found', 'Saves encontrados'))}">${rows}</section>
    </div>`
}

/** The folder of the newest save from another version: the newest with story saves, else the newest. */
function pickLastFound(sources: SaveSource[]): string | null {
  const elsewhere = sources.filter(s => s.kind === 'pc')
  return (elsewhere.find(s => s.slots > 0) ?? elsewhere[0])?.saves ?? null
}

/** Puts `next` in view, keeping the PC's saves the last whole-PC search found that `next` (a quick look) did not. */
function showSaves(next: SaveOverview, keepPc: boolean): void {
  if (keepPc && savesOverview) {
    const kept = savesOverview.sources.filter(s => s.kind === 'pc' && !next.sources.some(n => n.saves === s.saves))
    next.sources = [...next.sources, ...kept]
  }
  next.sources.sort((a, b) => b.newest - a.newest)
  next.lastFound = pickLastFound(next.sources)
  savesOverview = next
  if (tab === 'Saves') renderPane()
}

let savesRenderQueued = false

/** A save the search just found (`saves-found`): listed at once, usable while the search goes on. */
function savesFound(source: SaveSource): void {
  const view = savesOverview
  if (!view || source.kind === 'current') return
  const at = view.sources.findIndex(s => s.saves === source.saves)
  if (at >= 0) view.sources[at] = source
  else view.sources.push(source)
  view.sources.sort((a, b) => b.newest - a.newest)
  view.lastFound = pickLastFound(view.sources)
  if (tab === 'Saves' && !savesRenderQueued) {
    savesRenderQueued = true
    window.requestAnimationFrame(() => {
      savesRenderQueued = false
      if (tab === 'Saves') renderPane()
    })
  }
}

/**
 * Sherex AMD: the save in use, the library and the picked folder first (a moment), then, with
 * `wholePc`, every drive; each save found there shows up as it is found (`savesFound`), so one can
 * be chosen while the search goes on.
 */
async function refreshSaves(wholePc = true): Promise<void> {
  if (!config.paths.dataDir) return
  try {
    showSaves(await invoke<SaveOverview>('saves_scan', { dataDir: config.paths.dataDir, extra: savesExtra, wholePc: false }), true)
  } catch (error) {
    setNotice(error, true)
  }
  if (!wholePc || savesScanning) return
  savesScanning = true
  if (tab === 'Saves') renderPane()
  try {
    showSaves(await invoke<SaveOverview>('saves_scan', { dataDir: config.paths.dataDir, extra: savesExtra, wholePc: true }), false)
  } catch (error) {
    setNotice(error, true)
  } finally {
    savesScanning = false
    if (tab === 'Saves') renderPane()
  }
}

function renderSetup(): string {
  const problems = setupChecks.filter(c => c.status === 'bad' || c.status === 'warn')
  const fixable = setupChecks.filter(c => c.fix && c.id !== 'gpu' && c.id !== 'driver')
  const needsAdmin = fixable.some(c => c.admin)
  const list = setupChecks.length
    ? setupChecks.map(renderSetupRow).join('')
    : `<div class="empty-state">${setupLoading ? 'Checking your PC…' : 'Press Recheck to check your PC.'}</div>`
  return `
    <div class="runtimes-stack">
      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top">
            <span class="card-title">${t('Your PC', 'O seu PC')}</span>
            <span class="readiness-pill">
              <span class="dot ${problems.length ? 'warn' : setupChecks.length ? 'ok' : 'hollow'}"></span>
              <span>${setupLoading ? 'Checking…' : problems.length ? t(`${problems.length} to look at`, problems.length === 1 ? '1 para ver' : `${problems.length} para ver`) : setupChecks.length ? 'All good' : 'Not checked'}</span>
            </span>
          </div>
          <div class="runtimes-dir"><span class="runtimes-dir-text">${esc(t('Nothing changes until you press a button.', 'Nada muda até você apertar um botão.'))}${needsAdmin ? ' ' + esc(t('Windows may ask for your OK.', 'O Windows pode pedir a sua permissão.')) : ''}</span></div>
        </div>
        <div class="runtimes-top-actions">
          <button type="button" class="btn sm" data-action="setup-recheck"${setupLoading ? ' disabled' : ''}>${icons.refresh}<span>Recheck</span></button>
          <button type="button" class="btn primary" data-action="setup-apply-all"${!fixable.length || setupBusy || setupLoading ? ' disabled' : ''}>
            ${icons.check}<span>${fixable.length ? t(`Fix everything (${fixable.length})`, `Arrumar tudo (${fixable.length})`) : t('Nothing to fix', 'Nada para arrumar')}</span>
          </button>
        </div>
      </section>
      <section class="card" aria-label="PC checks">${list}</section>
    </div>`
}

function selectTab(next: Tab, focus = false): void {
  if (tab !== next) {
    tab = next
    if (notice && !notice.error) setNotice()
    renderPane()
    pageEnters()
    const canvas = el('canvas')
    if (canvas) canvas.scrollTop = 0
    if (tab === 'Settings' || tab === 'Play') void refreshSettings()
    if (tab === 'Runtimes' && !runtimeBusy) void refreshRuntimes()
    if (tab === 'Setup') void refreshSetup()
    if (tab === 'Saves' && !savesOverview) void refreshSaves(true)
  }
  if (focus) el('tab-' + next)?.focus()
}

/* ============================================================================
 * Named Actions
 * ============================================================================ */

async function runAction(name: string, triggerBtn?: HTMLButtonElement): Promise<void> {
  if (await storeAction(name, triggerBtn)) return
  switch (name) {
    case 'dismiss-notice':
      setNotice()
      break
    case 'kb-mnk-on':
      setLaunchOptionValue('keyboardMouse', true)
      drawSettingsTabContent()
      break
    case 'repair-package':
      setNotice()
      await installUpdate(boot?.appVersion, true, false)
      break
    case 'update-confirm': {
      setNotice()
      const pending = pendingUpdate
      pendingUpdate = null
      await installUpdate(pending?.tag, true)
      break
    }
    case 'update-later':
      pendingUpdate = null
      setNotice()
      break
    case 'cache-clean':
      setNotice()
      await cleanCacheAndPrepare()
      break
    case 'pagefile-fix': {
      setNotice()
      const ok = await applySetupFix('pagefile')
      setNotice(setupResults['pagefile'] ?? '', !ok)
      break
    }
    case 'pagefile-later':
      if (pagefileNoticeKey) localStorage.setItem(PAGEFILE_LATER_KEY, pagefileNoticeKey)
      setNotice()
      break
    case 'notice-open-setup':
      selectTab('Setup')
      break
    case 'notice-open-graphics':
      settingsTab = 'graphics'
      selectTab('Settings')
      break
    case 'hero-play':
    case 'topbar-launch':
      if (process?.active) await stopProcess()
      else await playWithShaders()
      break
    case 'stop-process':
      await stopProcess()
      break
    case 'rail-status':
      if (process?.active || process?.failed) selectTab('Console')
      else selectTab('Play')
      break
    case 'open-palette':
      setPaletteOpen(!paletteOpen)
      break
    case 'close-palette':
      setPaletteOpen(false)
      break
    case 'win-min':
      await getCurrentWindow().minimize()
      break
    case 'win-max':
      await getCurrentWindow().toggleMaximize()
      await syncWindowMaxState()
      break
    case 'win-close':
      await getCurrentWindow().close()
      break
    case 'look-reset': {
      const yes = await ask({
        title: t('Back to the Sherex look?', 'Voltar ao visual do Sherex?'),
        text: t('Black and orange, with every look option as it came.', 'Preto e laranja, com todas as opções de visual como vieram.'),
        yes: t('Go back', 'Voltar'),
      })
      if (!yes) break
      setLook(DEFAULT_LOOK)
      await useTheme(buildThemeForPreset('ember'))
      break
    }
    case 'palette-reset': {
      const activePreset = detectActivePreset(config.theme)
      const custom = hasCustomTokenOverrides(config.theme)
      config.theme = custom ? buildThemeForPreset(activePreset) : buildThemeForPreset('ember')
      applyThemeToDocument(config.theme)
      drawPaletteDrawer()
      await saveConfig()
      break
    }
    case 'clear-search': {
      search = ''
      const inp = el<HTMLInputElement>('setting-search')
      if (inp) {
        inp.value = ''
        inp.focus()
      }
      drawSettingsTabContent()
      break
    }
    case 'apply-best-preset':
      applyBestPreset()
      break
    case 'install-dlss-fg': {
      const stack = dlssFgStackState()
      const toInstall = stack.missingIds.length ? stack.missingIds : ['streamline', 'mfg']
      await installRuntimeIds(toInstall)
      if (isNvidiaGpu()) {
        applyBestPreset()
      }
      break
    }
    case 'reload-settings':
      await refreshSettings(true)
      break
    case 'reload-bindings':
      capturingBind = null
      await refreshBindings(true)
      break
    case 'lafy-reload':
      await refreshLafy()
      break
    case 'lafy-preset': {
      const preset = LAFY_PRESETS[Number(triggerBtn?.dataset.preset)]
      if (!preset) return
      setLafySlider('eqBass', preset.eq[0])
      setLafySlider('eqMid', preset.eq[1])
      setLafySlider('eqTreble', preset.eq[2])
      lafyEdited(true)
      return
    }
    case 'lafy-key':
      lafyCapturing = lafyCapturing === triggerBtn?.dataset.key ? undefined : triggerBtn?.dataset.key
      drawLafyKeys()
      return
    case 'lafy-keys-default':
      if (!lafyState) return
      lafyCapturing = undefined
      lafyState = { ...lafyState, keys: { ...lafyState.keys, ...Object.fromEntries(LAFY_KEYS.map(d => [d.key, d.was])) } }
      lafyEdited(true)
      drawLafyKeys()
      return
    case 'lafy-browse': {
      const current = el<HTMLInputElement>('lafy-music-dir')?.value.trim() || lafyState?.defaultMusicDir || ''
      const chosen = await open({ title: 'Pasta das músicas do Lafy Music', directory: true, multiple: false, defaultPath: current || undefined })
      if (typeof chosen === 'string' && chosen) {
        const input = el<HTMLInputElement>('lafy-music-dir')
        if (input) input.value = chosen
        lafyEdited(true)
      }
      break
    }
    case 'reset-tab':
      await resetActiveSettingsTab()
      break
    case 'refresh-runtimes':
      await refreshRuntimes()
      break
    case 'copy-runtime-dir': {
      const dir = larpRootDir()
      if (!dir) break
      await navigator.clipboard.writeText(dir)
      setNotice('Copied runtime directory path.')
      break
    }
    case 'toggle-autoscroll': {
      autoScroll = !autoScroll
      if (triggerBtn) triggerBtn.setAttribute('aria-pressed', String(autoScroll))
      if (autoScroll) {
        const output = el('log-console')
        if (output) output.scrollTop = output.scrollHeight
        const jump = el('jump-latest')
        if (jump) jump.hidden = true
      }
      break
    }
    case 'jump-latest': {
      autoScroll = true
      const toggleBtn = el('toggle-autoscroll')
      if (toggleBtn) toggleBtn.setAttribute('aria-pressed', 'true')
      const output = el('log-console')
      if (output) output.scrollTop = output.scrollHeight
      const jump = el('jump-latest')
      if (jump) jump.hidden = true
      break
    }
    case 'copy-logs': {
      const visible = filteredLogs()
      if (!visible.length) break
      await navigator.clipboard.writeText(visible.map(formatPlainLog).join(''))
      if (triggerBtn) {
        const prev = triggerBtn.innerHTML
        triggerBtn.innerHTML = `${icons.check}<span>Copied</span>`
        window.setTimeout(() => {
          triggerBtn.innerHTML = prev
        }, 1400)
      }
      break
    }
    case 'clear-logs':
      logLines = []
      updateConsoleFilterCounts()
      appendConsoleLines([], true)
      setNotice()
      break
    case 'open-logs':
      await invoke<void>('open_logs')
      break
    case 'open-crash-report':
      await invoke<void>('open_crash_report')
      break
    case 'open-link':
      await invoke<void>('open_link', { name: triggerBtn?.dataset.link ?? '' })
      break
    case 'setup-recheck':
      setupResults = {}
      await refreshSetup()
      break
    case 'setup-fix': {
      const id = triggerBtn?.dataset.fix ?? ''
      if (id) {
        await applySetupFix(id)
        await refreshSetup()
      }
      break
    }
    case 'setup-apply-all':
      await applyAllSetupFixes()
      break
    case 'saves-rescan':
      await refreshSaves(true)
      break
    case 'saves-browse': {
      const chosen = await open({ title: t('Select the folder of your old version', 'Escolha a pasta da sua versão antiga'), directory: true, multiple: false })
      if (typeof chosen === 'string') {
        savesExtra = chosen
        const before = savesOverview?.sources.length ?? 0
        await refreshSaves(false)
        if ((savesOverview?.sources.length ?? 0) <= before) {
          setNotice(t('No new saves in that folder (looked for data\\7952987A\\saves inside it).', 'Nenhum save novo nessa pasta (procurei data\\7952987A\\saves dentro dela).'), true)
        }
      }
      break
    }
    case 'saves-open': {
      const path = triggerBtn?.dataset.path ?? ''
      if (path) await invoke<void>('open_folder', { path })
      break
    }
    case 'saves-collect': {
      if (!config.paths.dataDir) break
      savesBusy = 'collect'
      renderPane()
      try {
        const got = await invoke<{ added: number; known: number }>('saves_collect', { dataDir: config.paths.dataDir, extra: savesExtra })
        setNotice(
          got.added
            ? t(`${got.added} save(s) copied to the library.`, `${got.added} save(s) copiado(s) para a biblioteca.`)
            : t('The library already had every save found.', 'A biblioteca já tinha todos os saves encontrados.'),
        )
      } catch (error) {
        setNotice(error, true)
      } finally {
        savesBusy = null
      }
      await refreshSaves(false)
      break
    }
    case 'saves-use': {
      const path = triggerBtn?.dataset.path ?? ''
      if (!path || !config.paths.dataDir || savesBusy) break
      window.clearTimeout(savesArmTimer)
      if (savesArmed !== path) {
        savesArmed = path
        savesArmTimer = window.setTimeout(() => {
          savesArmed = null
          if (tab === 'Saves') renderPane()
        }, 5000)
        renderPane()
        break
      }
      savesArmed = null
      savesBusy = path
      renderPane()
      try {
        const used = await invoke<{ containers: number; slots: number; backup: string | null }>('saves_use', { source: path, dataDir: config.paths.dataDir })
        setNotice(
          t(
            `Save replaced (${used.slots} story save(s)). ${used.backup ? 'The previous one was kept in the library.' : 'The previous one was already in the library.'}`,
            `Save trocado (${used.slots} save(s) de história). ${used.backup ? 'O anterior foi guardado na biblioteca.' : 'O anterior já estava na biblioteca.'}`,
          ),
        )
      } catch (error) {
        const text = String(error)
        setNotice(text === 'game-running' ? t('Close the game before changing the save.', 'Feche o jogo antes de trocar o save.') : text, true)
      } finally {
        savesBusy = null
      }
      await refreshSaves(false)
      break
    }
    case 'check-update':
      await checkForUpdates(true)
      break
    case 'open-versions':
      await toggleVersions(true)
      break
    case 'close-versions':
      await toggleVersions(false)
      break
    case 'sherex-standard':
    case 'sherex-custom': {
      const previous = config.launch.sherexCustom
      const custom = triggerBtn?.dataset.action === 'sherex-custom'
      if (previous === custom) break
      config.launch.sherexCustom = custom
      try {
        await saveConfig(custom ? t('Custom', 'Personalizado') : t('Sherex default', 'Padrão Sherex'))
      } catch (error) {
        config.launch.sherexCustom = previous
        throw error
      } finally {
        updateQuickGraphics()
      }
      break
    }
    case 'apply-preset': {
      const tier = triggerBtn?.dataset.tier
      if (tier === 'maximo' || tier === 'ultra' || tier === 'alto' || tier === 'medio' || tier === 'baixo' || tier === 'minimo' || tier === 'cidade' || tier === 'cidade30') applyPreset(tier)
      break
    }
    case 'open-clean':
      toggleClean(true)
      break
    case 'close-clean':
      toggleClean(false)
      break
    case 'close-thanks':
      toggleThanks(false)
      break
    case 'clean-run':
      await runClean()
      break
    case 'clean-reload':
      window.location.reload()
      break
    case 'versions-retry':
      versionsList = null
      await toggleVersions(true)
      break
    case 'versions-filter': {
      const f = triggerBtn?.dataset.filter
      if (f === 'all' || f === 'stable' || f === 'test' || f === 'rdna') versionsFilter = f
      drawVersions()
      break
    }
    case 'toggle-ver-pop':
      toggleVerPop()
      break
    case 'version-install': {
      const release = versionsList?.find(r => r.tag === triggerBtn?.dataset.tag)
      if (release) await changeVersion(release.tag, `${editionName(release.edition)} ${release.version}`, release.assetSize)
      break
    }
    case 'update-now':
      if (updateInfo?.updateAvailable) await changeVersion(undefined, `${editionName(updateInfo.edition)} ${updateInfo.latestVersion}`, updateInfo.assetSize)
      else await checkForUpdates(true)
      break
    case 'install-update':
      if (updateInfo) await changeVersion(undefined, `${editionName(updateInfo.edition)} ${updateInfo.latestVersion}`, updateInfo.assetSize)
      break
    case 'dismiss-update':
      updateDismissed = true
      drawUpdateUi()
      break
  }
}

/* ============================================================================
 * Auto-Updater (GitHub Releases, git.gtahub.st mirror)
 * ============================================================================ */

/** Sherex AMD: an update found while the game (or a preparation) ran, installed once it ends. */
let autoUpdatePending = false

/** Sherex AMD: with automatic updates on, installs a found update now or once nothing runs. */
function maybeAutoUpdate(): void {
  // A release older than the installed one, named for this PC, goes in only when asked.
  if (!config?.launch.autoUpdate || !updateInfo?.updateAvailable || updateInfo.downgrade || updateInstalling) return
  // Sherex AMD: the other edition (Sherex RDNA / Sherex AMD) goes in only when picked by hand.
  if (updateInfo.edition && updateInfo.edition !== updateInfo.currentEdition) return
  if (isBusyProcess() || runtimeBusy || prep.open) {
    autoUpdatePending = true
    return
  }
  autoUpdatePending = false
  setNotice(t(`Updating by itself to ${BRAND} v${updateInfo.latestVersion}…`, `Atualizando sozinho para o ${BRAND} v${updateInfo.latestVersion}…`))
  void installUpdate()
}

function drawUpdateUi(): void {
  const version = boot?.appVersion || '0.2.0'
  drawVerChip()
  drawVersionsProgress()
  const railBtn = el<HTMLButtonElement>('rail-update-btn')
  if (railBtn) {
    railBtn.disabled = updateChecking || updateInstalling
    railBtn.classList.toggle('has-update', Boolean(updateInfo?.updateAvailable))
    railBtn.classList.toggle('primary', Boolean(updateInfo?.updateAvailable))
    if (updateInstalling) {
      const p = updateProgress
      const pct = p?.total ? ` ${Math.round((p.bytes / p.total) * 100)}%` : ''
      railBtn.textContent = `Atualizando…${pct}`
    } else if (updateChecking) {
      railBtn.textContent = 'Procurando…'
    } else if (updateInfo?.updateAvailable) {
      railBtn.textContent = updateInfo.downgrade
        ? t(`Switch to v${updateInfo.latestVersion}`, `Trocar para v${updateInfo.latestVersion}`)
        : t(`Update to v${updateInfo.latestVersion}`, `Atualizar para v${updateInfo.latestVersion}`)
      railBtn.title = t(
        `${BRAND} v${updateInfo.latestVersion}${updateInfo.recommended ? ', the best one for your PC,' : ''} on GitHub: downloads, checks and reopens`,
        `${BRAND} v${updateInfo.latestVersion}${updateInfo.recommended ? ', a melhor para o seu PC,' : ''} no GitHub: baixa, confere e reabre`,
      )
    } else {
      railBtn.textContent = t('Check for updates', 'Procurar atualização')
      railBtn.title = t(`${BRAND} v${version}: looks for a new version on GitHub`, `${BRAND} v${version}: procura versão nova no GitHub`)
    }
  }
  const auto = el<HTMLInputElement>('rail-auto-update')
  if (auto && config) {
    auto.checked = config.launch.autoUpdate !== false
    auto.disabled = updateInstalling
  }
  const share = el<HTMLInputElement>('rail-share-logs')
  if (share && config) share.checked = config.launch.shareLogs !== false
  // Sherex AMD: the release for this PC (sherex-compat.json) and why.
  const best = el('rail-best')
  if (best && updateInfo?.suggestRdna && !updateInfo.recommended) {
    // Sherex AMD: an older AMD card: Sherex RDNA is the version for it (picked in Versions).
    best.hidden = false
    best.textContent = t('Best for your card: Sherex RDNA (see Versions)', 'Ideal para sua placa: Sherex RDNA (veja Versões)')
    best.title = t(
      'Your card has no mesh shaders or hardware ray tracing; Sherex RDNA is made for it. Installed only when you pick it.',
      'Sua placa não tem mesh shaders nem ray tracing em hardware; o Sherex RDNA é feito para ela. Só é instalado quando você escolhe.',
    )
  } else if (best) {
    const why = updateInfo?.recommended ? t(updateInfo.whyEn, updateInfo.whyPt) : ''
    best.hidden = !updateInfo?.recommended
    if (updateInfo?.recommended) {
      best.textContent =
        updateInfo.latestVersion === updateInfo.currentVersion
          ? t('You are on the best version for your PC', 'Você está na melhor versão para o seu PC')
          : t(`Best for your PC: v${updateInfo.latestVersion}`, `Melhor para o seu PC: v${updateInfo.latestVersion}`)
      best.title = why
    }
  }

  const banner = el('update-banner')
  if (!banner) return
  const show = updateInstalling || (Boolean(updateInfo?.updateAvailable) && !updateDismissed)
  banner.hidden = !show
  if (!show) return

  if (updateInstalling) {
    const p = updateProgress
    const msg = p?.message || 'Preparing update…'
    const hasTotal = p?.total != null && p.total > 0
    const pct = hasTotal ? Math.min(100, Math.round((p!.bytes / p!.total!) * 100)) : null
    const detail =
      p?.stage === 'downloading' && hasTotal
        ? `${formatBytes(p.bytes)} / ${formatBytes(p.total!)} (${pct}%)`
        : p?.stage === 'downloading' && p.bytes > 0
          ? formatBytes(p.bytes)
          : ''
    banner.innerHTML = `
      <div class="update-banner-head">
        <div class="update-banner-copy">
          <strong>${esc(msg)}</strong>
          ${detail ? `<small>${esc(detail)}</small>` : ''}
        </div>
      </div>
      <div class="update-banner-track${pct == null ? ' indeterminate' : ''}">
        <div class="update-banner-fill" style="width:${pct ?? 35}%"></div>
      </div>`
    return
  }

  if (updateInfo?.updateAvailable) {
    const sizeText = updateInfo.assetSize ? ` · ${formatBytes(updateInfo.assetSize)}` : ''
    const busy = isBusyProcess() || runtimeBusy
    const why = updateInfo.recommended ? t(updateInfo.whyEn, updateInfo.whyPt) : ''
    const head = updateInfo.recommended
      ? t(
          `${BRAND} v${updateInfo.latestVersion} is the best version for your PC`,
          `${BRAND} v${updateInfo.latestVersion} é a melhor versão para o seu PC`,
        )
      : updateInfo.prerelease
        ? t(
            `${editionName(updateInfo.edition)} v${updateInfo.latestVersion} (test version) available`,
            `${editionName(updateInfo.edition)} v${updateInfo.latestVersion} (versão de teste) disponível`,
          )
        : t(`${editionName(updateInfo.edition)} v${updateInfo.latestVersion} available`, `${editionName(updateInfo.edition)} v${updateInfo.latestVersion} disponível`)
    banner.innerHTML = `
      <div class="update-banner-head" data-no-i18n>
        <div class="update-banner-copy">
          <strong>${esc(head)}</strong>
          ${why ? `<small>${esc(why)}</small>` : ''}
          <small>${esc(
            t(
              `Installed v${updateInfo.currentVersion}${sizeText} · your saves and settings stay`,
              `Instalada v${updateInfo.currentVersion}${sizeText} · os seus saves e configurações ficam`,
            ),
          )}</small>
        </div>
        <div class="update-banner-actions">
          <button type="button" class="btn sm ghost" data-action="dismiss-update">${esc(t('Later', 'Depois'))}</button>
          <button type="button" class="btn sm primary" data-action="install-update"${busy ? ' disabled' : ''}>
            <span>${esc(updateInfo.downgrade ? t('Switch and reopen', 'Trocar e reabrir') : t('Update and reopen', 'Atualizar e reabrir'))}</span>
          </button>
        </div>
      </div>`
  }
}

/** Sherex AMD: the test channel is on (test releases offered by the updater). */
function testChannel(): boolean {
  return config?.launch.updateChannel === 'test'
}

const editionName = (edition: string): string => (edition === 'rdna' ? 'Sherex RDNA' : BRAND)

/** Sherex AMD: the version catalog (older, test and both editions): a pop-up over the window. */
let versionsOpen = false
let versionsList: ReleaseEntry[] | null = null
let versionsError = ''
let versionsArmed: string | null = null
let versionsArmTimer = 0
/** Which versions the catalog shows. */
let versionsFilter: 'all' | 'stable' | 'test' | 'rdna' = 'all'
/** The version being installed from the catalog. */
let versionsInstalling: string | null = null
/** Sherex AMD: the "Limpeza total" window. */
let cleanOpen = false
let cleanKeepSaves = true
let cleanArmed = false
let cleanBusy = false
let cleanResult: { removed: string[]; failed: string[]; freed: number } | null = null
let cleanError = ''

async function toggleVersions(open = !versionsOpen): Promise<void> {
  versionsOpen = open
  closeVerPop()
  drawVersions()
  if (!versionsOpen) return
  versionsError = ''
  if (versionsList === null) drawVersions()
  try {
    versionsList = await invoke<ReleaseEntry[]>('list_releases')
  } catch (error) {
    versionsError = String(error)
  }
  drawVersions()
}

/** A release's notes as plain lines (markdown marks taken out). */
function noteLines(notes: string): string[] {
  return notes
    .split(/\r?\n/)
    .map(line =>
      line
        .replace(/^\s{0,3}#{1,6}\s*/, '')
        .replace(/^\s*[-*+]\s+/, '• ')
        .replace(/\*\*([^*]+)\*\*/g, '$1')
        .replace(/`([^`]+)`/g, '$1')
        .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
        .trim(),
    )
    .filter(line => line && !/^[-=_]{3,}$/.test(line))
}

function versionDate(iso: string): string {
  if (!iso) return ''
  const date = new Date(iso)
  return Number.isNaN(date.getTime())
    ? ''
    : date.toLocaleDateString(lang === 'pt' ? 'pt-BR' : 'en-US', { day: '2-digit', month: 'short', year: 'numeric' })
}

/** The install progress shown in the catalog, updated in place (no redraw of the cards). */
function drawVersionsProgress(): void {
  const box = el('ver-modal-progress')
  if (!box) return
  if (!updateInstalling) {
    box.hidden = true
    return
  }
  const p = updateProgress
  const hasTotal = p?.total != null && p.total > 0
  const pct = hasTotal ? Math.min(100, Math.round((p!.bytes / p!.total!) * 100)) : null
  box.hidden = false
  const label = box.querySelector('.ver-progress-label')
  const detail = box.querySelector('.ver-progress-detail')
  const fill = box.querySelector<HTMLElement>('.ver-progress-fill')
  if (label) label.textContent = p?.message ? tr(p.message) : t('Preparing the download…', 'Preparando o download…')
  if (detail)
    detail.textContent = hasTotal ? `${formatBytes(p!.bytes)} / ${formatBytes(p!.total!)} · ${pct}%` : p?.bytes ? formatBytes(p.bytes) : ''
  if (fill) {
    fill.style.width = `${pct ?? 35}%`
    fill.parentElement?.classList.toggle('indeterminate', pct === null)
  }
}

function drawVersions(): void {
  const panel = el('versions-panel')
  if (!panel) return
  panel.hidden = !versionsOpen
  document.documentElement.classList.toggle('ver-modal-open', versionsOpen || cleanOpen || thanksOpen)
  if (!versionsOpen) return
  const edition = boot?.appEdition || 'amd'
  const busy = isBusyProcess() || runtimeBusy || updateInstalling
  const suggestion =
    edition === 'rdna'
      ? t(
          'You are on Sherex RDNA, the version for older AMD cards (RX 5000, RX 580 and older). It updates only to Sherex RDNA releases.',
          'Você está no Sherex RDNA, a versão para placas AMD mais antigas (RX 5000, RX 580 e anteriores). Ele só atualiza para versões Sherex RDNA.',
        )
      : updateInfo?.suggestRdna
        ? t(
            'Your card is an older AMD one: Sherex RDNA is the version made for it (in test). It is never installed by itself.',
            'Sua placa é uma AMD mais antiga: o Sherex RDNA é a versão feita para ela (em teste). Ela nunca é instalada sozinha.',
          )
        : ''
  const all = versionsList ?? []
  const shown = all.filter(r =>
    versionsFilter === 'stable'
      ? !r.prerelease && r.edition === 'amd'
      : versionsFilter === 'test'
        ? r.prerelease
        : versionsFilter === 'rdna'
          ? r.edition === 'rdna'
          : true,
  )
  const newest = all.find(r => r.edition === edition && !r.prerelease)?.tag
  const count = (f: typeof versionsFilter) =>
    all.filter(r => (f === 'stable' ? !r.prerelease && r.edition === 'amd' : f === 'test' ? r.prerelease : f === 'rdna' ? r.edition === 'rdna' : true)).length
  const chips = (
    [
      ['all', t('All', 'Todas')],
      ['stable', t('Stable', 'Estáveis')],
      ['test', t('Test', 'Teste')],
      ['rdna', 'Sherex RDNA'],
    ] as const
  )
    .filter(([f]) => f === 'all' || !versionsList || count(f) > 0)
    .map(
      ([f, label]) =>
        `<button type="button" class="ver-filter${versionsFilter === f ? ' active' : ''}" data-action="versions-filter" data-filter="${f}">${esc(label)}${
          versionsList ? ` <span>${count(f)}</span>` : ''
        }</button>`,
    )
    .join('')
  let body: string
  if (versionsList === null) {
    body = versionsError
      ? `<div class="ver-empty"><strong>${esc(t('Could not read the versions', 'Não deu para ler as versões'))}</strong><small>${esc(tr(versionsError.replace(/^Error: /, '')))}</small>
          <button type="button" class="btn sm" data-action="versions-retry">${esc(t('Try again', 'Tentar de novo'))}</button></div>`
      : `<div class="ver-grid">${Array.from({ length: 4 }, () => '<div class="ver-card skeleton"></div>').join('')}</div>`
  } else if (shown.length === 0) {
    body = `<div class="ver-empty"><strong>${esc(t('No version here yet', 'Nenhuma versão aqui ainda'))}</strong></div>`
  } else {
    body = `<div class="ver-grid">${shown
      .map(r => {
        const armed = versionsArmed === r.tag
        const installingThis = updateInstalling && versionsInstalling === r.tag
        const other = r.edition !== edition
        const badges = [
          r.installed ? `<span class="ver-badge current">${esc(t('Installed', 'Instalada'))}</span>` : '',
          r.tag === newest && !r.installed ? `<span class="ver-badge new">${esc(t('Newest', 'Mais nova'))}</span>` : '',
          r.prerelease ? `<span class="ver-badge test">${esc(t('Test', 'Teste'))}</span>` : '',
          r.edition === 'rdna' ? `<span class="ver-badge rdna">RDNA</span>` : '',
        ].join('')
        const lines = noteLines(r.notes).filter(line => !/^Sherex (AMD|RDNA) [\d.]+/.test(line))
        // The list items first (a heading such as "Consertos" is not one of them).
        const bullets = lines.filter(line => line.startsWith('• '))
        const preview = (bullets.length ? bullets : lines).slice(0, 3)
        const label = r.installed
          ? t('Installed', 'Instalada')
          : installingThis
            ? t('Installing…', 'Instalando…')
            : armed
              ? t('Click again to confirm', 'Clique de novo para confirmar')
              : other
                ? t(`Switch to ${editionName(r.edition)}`, `Trocar para ${editionName(r.edition)}`)
                : t('Download and install', 'Baixar e instalar')
        return `<article class="ver-card${r.installed ? ' current' : ''}${r.prerelease ? ' test' : ''}${other ? ' other' : ''}">
          <header class="ver-card-head">
            <span class="ver-card-name">${esc(editionName(r.edition))}</span>
            <strong class="ver-card-num">${esc(r.version)}</strong>
          </header>
          <div class="ver-badges">${badges}</div>
          <p class="ver-card-meta">${esc([versionDate(r.published), r.assetSize ? formatBytes(r.assetSize) : ''].filter(Boolean).join(' · '))}</p>
          ${
            preview.length
              ? `<ul class="ver-card-notes">${preview.map(line => `<li>${esc(line.replace(/^• /, ''))}</li>`).join('')}</ul>`
              : `<p class="ver-card-notes empty">${esc(t('No notes for this version.', 'Sem notas para esta versão.'))}</p>`
          }
          ${
            lines.length > preview.length
              ? `<details class="ver-card-more"><summary>${esc(t("See what's new", 'Ver todas as novidades'))}</summary><div>${lines
                  .map(line => `<p>${esc(line)}</p>`)
                  .join('')}</div></details>`
              : ''
          }
          <button type="button" class="btn sm ver-card-btn${armed ? ' primary armed' : r.installed ? ' installed' : ''}" data-action="version-install" data-tag="${esc(r.tag)}"${
            r.installed || busy ? ' disabled' : ''
          }>${esc(label)}</button>
        </article>`
      })
      .join('')}</div>`
  }
  panel.innerHTML = `
    <div class="ver-modal-backdrop" data-action="close-versions"></div>
    <section class="ver-modal-card" role="dialog" aria-modal="true" aria-labelledby="ver-modal-title">
      <header class="ver-modal-head">
        <div>
          <h2 id="ver-modal-title">${esc(t('Version catalog', 'Catálogo de versões'))}</h2>
          <p>${esc(
            t(
              'Pick a version. The launcher downloads it and opens again by itself. Your saves and settings stay.',
              'Escolha uma versão. O launcher baixa e abre de novo sozinho. Os seus saves e configurações ficam.',
            ),
          )}</p>
        </div>
        <button type="button" class="ver-modal-close" data-action="close-versions" aria-label="${esc(t('Close', 'Fechar'))}">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
        </button>
      </header>
      ${suggestion ? `<p class="ver-suggest">${esc(suggestion)}</p>` : ''}
      <p class="ver-clean-hint">${esc(t('Bugs that do not go away? Do a full clean first.', 'Bug que não some? Faça antes uma limpeza total.'))}
        <button type="button" class="btn sm" data-action="open-clean">${esc(t('Full clean', 'Limpeza total'))}</button></p>
      <div class="ver-filters">${chips}</div>
      <div class="ver-progress" id="ver-modal-progress" hidden>
        <div class="ver-progress-row"><strong class="ver-progress-label"></strong><small class="ver-progress-detail"></small></div>
        <div class="ver-progress-track"><div class="ver-progress-fill"></div></div>
      </div>
      <div class="ver-modal-body">${body}</div>
    </section>`
  drawVersionsProgress()
}

/** Sherex AMD 2.0.28: the special thanks, shown each time the launcher opens (a click, Esc or the
 *  button closes it). */
const THANKS_NAMES = [
  'Sn0w',
  'Augusto',
  'itsmoonzz',
  'omega77',
  'correa',
  'gabrielposser',
  'bilurosachoque',
  'khimero',
  'lopes',
  'lussindo',
  'iagofrança',
  'hardzerahgames',
]
let thanksOpen = false

function toggleThanks(open = !thanksOpen): void {
  thanksOpen = open
  if (open) closeVerPop()
  drawThanks()
}

function drawThanks(): void {
  const panel = el('thanks-panel')
  if (!panel) return
  panel.hidden = !thanksOpen
  document.documentElement.classList.toggle('ver-modal-open', cleanOpen || versionsOpen || thanksOpen)
  if (!thanksOpen) return
  panel.innerHTML = `
    <div class="ver-modal-backdrop" data-action="close-thanks"></div>
    <section class="ver-modal-card thanks-card" role="dialog" aria-modal="true" aria-labelledby="thanks-title">
      <header class="ver-modal-head">
        <div>
          <h2 id="thanks-title">Agradecimentos especiais</h2>
        </div>
        <button type="button" class="ver-modal-close" data-action="close-thanks" aria-label="Fechar">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
        </button>
      </header>
      <div class="ver-modal-body">
        <p class="thanks-lead">O SHEREXXX ${esc(boot?.appVersion ? `v${boot.appVersion}` : '')} só chegou aqui com a ajuda de:</p>
        <ul class="thanks-names">${THANKS_NAMES.map(name => `<li>${esc(name)}</li>`).join('')}</ul>
        <p class="thanks-all">E a todos os viewers que acompanharam as lives, testaram e mandaram logs: muito obrigado!</p>
        <div class="clean-actions">
          <button type="button" class="btn primary" data-action="close-thanks">Bora jogar</button>
        </div>
      </div>
    </section>`
}

/** Sherex AMD: "Limpeza total": every Sherex folder removed in one go, for a clean download. */
function toggleClean(open = !cleanOpen): void {
  cleanOpen = open
  cleanArmed = false
  if (open) {
    cleanResult = null
    cleanError = ''
    closeVerPop()
    if (versionsOpen) void toggleVersions(false)
  }
  drawClean()
}

async function runClean(): Promise<void> {
  if (!cleanArmed) {
    cleanArmed = true
    drawClean()
    return
  }
  cleanBusy = true
  cleanError = ''
  drawClean()
  try {
    cleanResult = await invoke<{ removed: string[]; failed: string[]; freed: number }>('clean_all', { config, keepSaves: cleanKeepSaves })
  } catch (error) {
    cleanError = String(error).replace(/^Error: /, '')
  }
  cleanBusy = false
  cleanArmed = false
  drawClean()
}

function drawClean(): void {
  const panel = el('clean-panel')
  if (!panel) return
  panel.hidden = !cleanOpen
  document.documentElement.classList.toggle('ver-modal-open', cleanOpen || versionsOpen || thanksOpen)
  if (!cleanOpen) return
  const busy = isBusyProcess() || runtimeBusy || updateInstalling
  const items = [
    t('Shader and pipeline caches (rebuilt on the next start)', 'Cache de shaders e pipelines (é refeito na próxima abertura)'),
    t('Logs of the launcher and of the game', 'Logs do launcher e do jogo'),
    t('Launcher settings (the game folder is kept)', 'Configurações do launcher (a pasta do jogo é mantida)'),
    t("The game's settings.ini (F10 settings) and temporary files", 'O settings.ini do jogo (configurações do F10) e arquivos temporários'),
    t('Leftovers of old versions (logs, cache, jogo.txt, .bak files)', 'Restos de versões antigas (logs, cache, jogo.txt, arquivos .bak)'),
  ]
  if (!cleanKeepSaves) items.push(t('YOUR SAVES and the save library', 'OS SEUS SAVES e a biblioteca de saves'))
  let body: string
  if (cleanResult) {
    const mb = Math.round(cleanResult.freed / (1024 * 1024))
    body = `
      <div class="clean-done">
        <div class="clean-done-icon">✓</div>
        <strong>${esc(t('Clean done', 'Limpeza concluída'))}</strong>
        <small>${esc(t(`${cleanResult.removed.length} item(s) removed, ${mb} MB freed.`, `${cleanResult.removed.length} item(ns) apagado(s), ${mb} MB liberados.`))}</small>
        ${
          cleanResult.failed.length
            ? `<details class="clean-failed"><summary>${esc(t(`${cleanResult.failed.length} could not be removed`, `${cleanResult.failed.length} não puderam ser apagados`))}</summary><ul>${cleanResult.failed
                .map(f => `<li>${esc(f)}</li>`)
                .join('')}</ul></details>`
            : ''
        }
        <p>${esc(t('Restart the launcher now. Then, for a clean download, open the version catalog and install the version you want.', 'Reinicie o launcher agora. Depois, para um download limpo, abra o catálogo de versões e instale a versão que quiser.'))}</p>
        <div class="clean-actions">
          <button type="button" class="btn primary" data-action="clean-reload">${esc(t('Restart the launcher', 'Reiniciar o launcher'))}</button>
        </div>
      </div>`
  } else {
    body = `
      <p class="clean-lead">${esc(
        t(
          'For whoever has bugs: removes every Sherex folder at once, so you do not have to delete them one by one. The program and the game files are not touched.',
          'Para quem está com bugs: apaga todas as pastas do Sherex de uma vez, sem precisar apagar pasta por pasta. O programa e os arquivos do jogo não são mexidos.',
        ),
      )}</p>
      <ul class="clean-list">${items.map((i, n) => `<li class="${!cleanKeepSaves && n === items.length - 1 ? 'danger' : ''}">${esc(i)}</li>`).join('')}</ul>
      <label class="clean-keep">
        <input type="checkbox" id="clean-keep-saves"${cleanKeepSaves ? ' checked' : ''}${cleanBusy ? ' disabled' : ''} />
        <span><strong>${esc(t('Keep my saves', 'Manter meus saves'))}</strong><small>${esc(
          t('Recommended. Untick only if the save itself is the problem.', 'Recomendado. Desmarque só se o problema for o próprio save.'),
        )}</small></span>
      </label>
      ${cleanError ? `<p class="clean-error">${esc(tr(cleanError))}</p>` : ''}
      ${busy ? `<p class="clean-error">${esc(t('Close the game and wait for downloads to finish first.', 'Feche o jogo e espere os downloads terminarem antes.'))}</p>` : ''}
      <div class="clean-actions">
        <button type="button" class="btn" data-action="close-clean">${esc(t('Cancel', 'Cancelar'))}</button>
        <button type="button" class="btn danger${cleanArmed ? ' armed' : ''}" data-action="clean-run"${busy || cleanBusy ? ' disabled' : ''}>${esc(
          cleanBusy
            ? t('Removing…', 'Apagando…')
            : cleanArmed
              ? t('Click again to confirm', 'Clique de novo para confirmar')
              : t('Remove everything', 'Apagar tudo'),
        )}</button>
      </div>`
  }
  panel.innerHTML = `
    <div class="ver-modal-backdrop" data-action="close-clean"></div>
    <section class="ver-modal-card clean-card" role="dialog" aria-modal="true" aria-labelledby="clean-title">
      <header class="ver-modal-head">
        <div>
          <h2 id="clean-title">${esc(t('Full clean', 'Limpeza total'))}</h2>
        </div>
        <button type="button" class="ver-modal-close" data-action="close-clean" aria-label="${esc(t('Close', 'Fechar'))}">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
        </button>
      </header>
      <div class="ver-modal-body">${body}</div>
    </section>`
}

/** Sherex AMD: the rail's version card (opened by hover, focus or a click on the chip). */
function closeVerPop(): void {
  el('rail-update')?.classList.remove('open')
  el('ver-chip')?.setAttribute('aria-expanded', 'false')
}

function toggleVerPop(): void {
  const wrap = el('rail-update')
  if (!wrap) return
  const open = !wrap.classList.contains('open')
  wrap.classList.toggle('open', open)
  el('ver-chip')?.setAttribute('aria-expanded', String(open))
}

/** The chip and the card's version, edition and update state. */
function drawVerChip(): void {
  const version = boot?.appVersion || ''
  const rdna = boot?.appEdition === 'rdna'
  const chipVer = el('ver-chip-ver')
  if (chipVer) chipVer.textContent = `${rdna ? 'RDNA' : t('Version', 'Versão')} ${version}`
  const kicker = document.querySelector('.ver-pop-kicker')
  if (kicker) kicker.textContent = rdna ? 'Sherex RDNA' : BRAND
  const popVer = document.querySelector('.ver-pop-ver')
  if (popVer) popVer.textContent = `v${version}`
  const wrap = el('rail-update')
  const sub = el('ver-chip-sub')
  const status = el('ver-pop-status')
  const available = Boolean(updateInfo?.updateAvailable)
  wrap?.classList.toggle('has-update', available)
  wrap?.classList.toggle('busy', updateChecking || updateInstalling)
  let subText: string
  let statusText: string
  if (updateInstalling) {
    const p = updateProgress
    const pct = p?.total ? ` ${Math.round((p.bytes / p.total) * 100)}%` : ''
    subText = t(`Updating…${pct}`, `Atualizando…${pct}`)
    statusText = p?.message ? tr(p.message) : subText
  } else if (updateChecking) {
    subText = t('Checking…', 'Procurando…')
    statusText = t('Looking for a new version on GitHub…', 'Procurando versão nova no GitHub…')
  } else if (available && updateInfo) {
    subText = updateInfo.downgrade ? t(`For your PC: v${updateInfo.latestVersion}`, `Para seu PC: v${updateInfo.latestVersion}`) : t(`New: v${updateInfo.latestVersion}`, `Nova: v${updateInfo.latestVersion}`)
    statusText = updateInfo.prerelease
      ? t(`Test version v${updateInfo.latestVersion} is ready to install.`, `A versão de teste v${updateInfo.latestVersion} está pronta para instalar.`)
      : t(`Version v${updateInfo.latestVersion} is ready to install.`, `A versão v${updateInfo.latestVersion} está pronta para instalar.`)
  } else if (updateInfo) {
    subText = t('Up to date', 'Atualizado')
    statusText = t('You have the newest version of your channel.', 'Você está na versão mais nova do seu canal.')
  } else {
    subText = t('See versions', 'Ver versões')
    statusText = t('Updates are checked on GitHub every 10 minutes.', 'As atualizações são procuradas no GitHub a cada 10 minutos.')
  }
  if (sub) sub.textContent = subText
  if (status) status.textContent = statusText
}

async function checkForUpdates(manual: boolean): Promise<void> {
  if (updateChecking || updateInstalling) return
  if (manual && updateInfo?.updateAvailable && updateDismissed) {
    updateDismissed = false
    drawUpdateUi()
    return
  }
  updateChecking = true
  drawUpdateUi()
  try {
    const info = await invoke<UpdateInfo>('check_update', { test: testChannel() })
    updateInfo = info
    if (info.updateAvailable) {
      updateDismissed = false
      if (!manual) window.setTimeout(maybeAutoUpdate, 0)
    } else if (manual) {
      setNotice(
        info.recommended
          ? t(
              `${BRAND} v${info.currentVersion}: the best version for your PC.`,
              `${BRAND} v${info.currentVersion}: já é a melhor versão para o seu PC.`,
            )
          : t(
              `${BRAND} v${info.currentVersion}: already the newest version.`,
              `${BRAND} v${info.currentVersion}: já é a versão mais nova.`,
            ),
      )
    }
  } catch (error) {
    if (manual) setNotice(error, true)
  } finally {
    updateChecking = false
    drawUpdateUi()
  }
}

/** SHEREXXX 3.0.28: one question, then the catalogue closes by itself and the Play page shows the download. */
async function changeVersion(tag: string | undefined, name: string, size?: number | null): Promise<void> {
  if (updateInstalling) return
  if (isBusyProcess()) {
    toast(t('Close the game before changing the version.', 'Feche o jogo antes de trocar de versão.'), true)
    return
  }
  const mb = size ? ` (${formatBytes(size)})` : ''
  const yes = await ask({
    title: t(`Change to ${name}?`, `Trocar para o ${name}?`),
    text: t(
      `The launcher downloads it${mb}, checks it and opens again by itself. Your saves and settings stay. The shaders are prepared again after that, which takes a few minutes.`,
      `O launcher baixa${mb}, confere e abre de novo sozinho. Seus saves e configurações ficam. Depois os shaders são preparados de novo, o que leva alguns minutos.`,
    ),
    yes: t('Download and change', 'Baixar e trocar'),
  })
  if (!yes) return
  closeVerPop()
  if (versionsOpen) await toggleVersions(false)
  selectTab('Play')
  const canvas = el('canvas')
  if (canvas) canvas.scrollTop = 0
  await installUpdate(tag, true)
}

/** Sherex AMD 2.0: an update waiting for the player's yes (`update-confirm`). */
let pendingUpdate: { tag?: string } | null = null

/** Sherex AMD 2.0: `confirmed` false asks first: a new version needs the cache cleaned and the shaders
 *  prepared again, which the next start does (`mark_clean_after_update`, `checkCacheEpoch`); `clean`
 *  false for a reinstall of this same version (the package's missing files). */
async function installUpdate(tag?: string, confirmed = false, clean = true): Promise<void> {
  if (updateInstalling) return
  if (isBusyProcess()) {
    setNotice('Feche o jogo antes de atualizar.', true)
    return
  }
  if (runtimeBusy) {
    setNotice(t('Wait for runtime installation to finish before updating.', 'Espere a instalação dos runtimes terminar antes de atualizar.'), true)
    return
  }
  if (!confirmed) {
    pendingUpdate = { tag }
    setNotice(
      'Para a versão nova funcionar direito, o launcher precisa APAGAR O CACHE de shaders e pipelines e PREPARAR OS SHADERS DE NOVO depois de instalar (a primeira preparação demora alguns minutos). Os seus saves, as configurações e o F10 ficam. Atualizar agora?',
      false,
      [
        { label: 'Atualizar e limpar o cache', action: 'update-confirm', primary: true },
        { label: 'Agora não', action: 'update-later' },
      ],
    )
    return
  }
  if (clean) {
    try {
      await invoke<void>('mark_clean_after_update')
    } catch {
      // the next start asks again (the config's cache generation)
    }
  }
  updateInstalling = true
  updateDismissed = false
  updateProgress = { stage: 'checking', message: t('Starting update…', 'Começando a atualização…'), bytes: 0, total: null }
  updateChrome()
  try {
    await invoke<UpdateInfo>('install_update', { larpExe: config.paths.larpExe, tag: tag ?? null, test: testChannel() })
  } catch (error) {
    updateInstalling = false
    updateProgress = undefined
    setNotice(error, true)
    updateChrome()
  }
}

/* ============================================================================
 * Event Delegation & Keyboard Navigation
 * ============================================================================ */

function wireEvents(): void {
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return
    if (versionsOpen) void toggleVersions(false)
    if (cleanOpen && !cleanBusy) toggleClean(false)
    if (thanksOpen) toggleThanks(false)
    closeVerPop()
  })
  app.addEventListener('click', async event => {
    const target = event.target as HTMLElement

    if (target.id === 'drawer-backdrop') {
      setPaletteOpen(false)
      return
    }
    // Sherex AMD: a click outside the version catalog's card or the rail's version card closes it.
    if (target.classList.contains('ver-modal-backdrop')) {
      if (target.closest('#clean-panel')) {
        if (!cleanBusy) toggleClean(false)
      } else if (target.closest('#thanks-panel')) toggleThanks(false)
      else await toggleVersions(false)
      return
    }
    if (!target.closest('#rail-update')) closeVerPop()

    const button = target.closest<HTMLButtonElement>('button')
    if (!button) return

    try {
      if (button.dataset.prep) {
        await prepAction(button.dataset.prep)
        return
      }
      if (storeClick(button)) return
      if (button.dataset.accent) {
        // A colour picked by hand is what the player wants to see: the moving ones stop.
        setLook({ move: 'off' })
        await useTheme(withAccent(config.theme, button.dataset.accent === 'own' ? null : button.dataset.accent))
        return
      }
      if (button.dataset.move) {
        setLook({ move: button.dataset.move as MoveId })
        const host = el('look-moves')
        if (host) host.innerHTML = renderColours(look, resolveEffectiveTokens(config.theme).accent)
        host?.querySelector<HTMLElement>(`[data-move="${button.dataset.move}"]`)?.focus()
        return
      }
      if (button.dataset.look) {
        setLook({ [button.dataset.look]: button.dataset.lookValue } as Partial<Look>)
        for (const b of document.querySelectorAll<HTMLButtonElement>(`[data-look="${button.dataset.look}"]`)) {
          b.setAttribute('aria-pressed', String(b === button))
        }
        return
      }
      if (button.dataset.uiScale) {
        writeUiScale(button.dataset.uiScale)
        for (const b of document.querySelectorAll<HTMLButtonElement>('[data-ui-scale]')) {
          b.setAttribute('aria-pressed', String(b.dataset.uiScale === button.dataset.uiScale))
        }
        await applyUiScale()
        return
      } else if (button.dataset.tkCapture) {
        const line = Number.parseInt(button.dataset.tkCapture, 10)
        tkCapturing = tkLines?.find(l => l.line === line) ?? null
        drawSettingsTabContent()
        return
      } else if (button.dataset.tkSection) {
        tkSection = button.dataset.tkSection
        tkCapturing = null
        drawSettingsTabContent()
        return
      } else if (button.dataset.tkAction) {
        const what = button.dataset.tkAction
        tkCapturing = null
        if (what === 'reload') {
          tkLines = null
          tkError = undefined
          await loadTrueKeys()
        } else if (what === 'open') {
          await invoke<void>('truekeys_open', { gameDir: config.paths.gameDir })
        } else if (what === 'reset') {
          const yes = await ask({
            title: t('Put every TrueKeys key back?', 'Voltar todas as teclas ao padrão?'),
            text: t('The keys go back to how TrueKeys came. A copy of your file is kept beside it.', 'As teclas voltam a ser como o TrueKeys veio. Uma cópia do seu arquivo fica guardada ao lado dele.'),
            yes: t('Put back', 'Voltar ao padrão'),
          })
          if (yes) {
            tkLines = await invoke<TrueKeyLine[]>('truekeys_reset', { gameDir: config.paths.gameDir, larpExe: config.paths.larpExe })
            flashSaved('Teclas do TrueKeys no padrão')
            drawSettingsTabContent()
          }
        }
        return
      } else if (button.dataset.kbCancel) {
        capturingBind = null
        drawSettingsTabContent()
        return
      } else if (button.dataset.kbBindEsc) {
        commitCapturedKey('Esc')
        return
      } else if (button.dataset.kbCapture) {
        const action = button.dataset.kbCapture
        const index = button.dataset.kbIndex !== undefined ? Number.parseInt(button.dataset.kbIndex, 10) : null
        capturingBind = { action, index: Number.isNaN(index as number) ? null : index }
        drawSettingsTabContent()
        return
      } else if (button.dataset.kbRemove && button.dataset.kbIndex !== undefined && bindingsState) {
        const action = button.dataset.kbRemove
        const idx = Number.parseInt(button.dataset.kbIndex, 10)
        const list = [...(bindingsState.keys[action] ?? [])]
        if (idx >= 0 && idx < list.length) {
          list.splice(idx, 1)
          bindingsState.keys[action] = list
          drawSettingsTabContent()
          void persistBindings('Keybind removed')
        }
        return
      } else if (button.dataset.kbSprint && bindingsState) {
        bindingsState.sprintMode = button.dataset.kbSprint as SprintMode
        drawSettingsTabContent()
        void persistBindings('Sprint mode saved')
        return
      } else if (button.dataset.kbPrompts && bindingsState) {
        bindingsState.prompts = button.dataset.kbPrompts as PromptStyle
        drawSettingsTabContent()
        void persistBindings('Button prompts saved')
        return
      } else if (button.dataset.kbAutocenter && bindingsState) {
        bindingsState.vehicleAutoCenter = button.dataset.kbAutocenter as AutoCenterMode
        drawSettingsTabContent()
        void persistBindings('Vehicle auto-center saved')
        return
      } else if (button.dataset.jumpSettings) {
        capturingBind = null
        settingsTab = button.dataset.jumpSettings as SettingsTab
        selectTab('Settings')
      } else if (button.dataset.tab) {
        capturingBind = null
        selectTab(button.dataset.tab as Tab)
      } else if (button.dataset.settingsTab) {
        capturingBind = null
        settingsTab = button.dataset.settingsTab as SettingsTab
        drawSettingsTabContent()
        pageEnters()
        const canvas = el('canvas')
        if (canvas) canvas.scrollTop = 0
      } else if (button.dataset.action) {
        await runAction(button.dataset.action, button)
      } else if (button.dataset.pick) {
        await pickPath(button.dataset.pick as keyof Paths | 'mfgUnlocker')
      } else if (button.dataset.clearPath) {
        await changePath(button.dataset.clearPath as keyof Paths | 'mfgUnlocker', '')
      } else if (button.dataset.process) {
        await launchProcess(button.dataset.process as ProcessKind)
      } else if (button.dataset.runtime) {
        await runRuntimeAction(button.dataset.runtime, button.dataset.package)
      } else if (button.dataset.openRuntimeFolder !== undefined) {
        await openRuntimeFolderDialog(button.dataset.openRuntimeFolder)
      } else if (button.dataset.segKind && button.dataset.segKey && button.dataset.segValue !== undefined) {
        const kind = button.dataset.segKind
        const key = button.dataset.segKey
        const val = button.dataset.segValue
        if (kind === 'setting') {
          if (key === 'frame_generation') saveFrameGeneration(val)
          else {
            saveTitleSetting(key, val)
            if (key === 'frame_generator') saveFrameGeneration(frameGenerationValue())
          }
          refreshSettingsViewPreservingFocus()
        } else {
          // Sherex AMD: segmented buttons for boolean, numeric (e.g. fsrVersion), or string launch options.
          const cur = config.launch[key as keyof LaunchOptions]
          const typed = typeof cur === 'boolean' ? val === 'true' : typeof cur === 'number' ? Number(val) : val
          setLaunchOptionValue(key as keyof LaunchOptions, typed)
        }
      } else if (button.dataset.revertKind && button.dataset.revertKey) {
        const kind = button.dataset.revertKind
        const key = button.dataset.revertKey
        if (kind === 'setting') {
          saveTitleSetting(key, 'default')
          refreshSettingsViewPreservingFocus()
        } else if (key === 'mfgUnlocker') {
          await changePath('mfgUnlocker', '')
        } else {
          const defVal = boot.defaultLaunch[key as keyof LaunchOptions]
          setLaunchOptionValue(key as keyof LaunchOptions, defVal)
        }
      } else if (button.dataset.logFilter) {
        logFilter = button.dataset.logFilter as LogFilter
        for (const b of document.querySelectorAll<HTMLButtonElement>('[data-log-filter]')) {
          b.setAttribute('aria-pressed', String(b.dataset.logFilter === logFilter))
        }
        appendConsoleLines(logLines, true)
      } else if (button.dataset.preset) {
        await useTheme(buildThemeForPreset(button.dataset.preset as PresetId))
      }
    } catch (error) {
      setNotice(error, true)
    }
  })

  app.addEventListener('change', event => {
    const target = event.target as HTMLInputElement | HTMLSelectElement
    if (storeInput(target, true)) return
    if (target.id === 'accent-custom' || target.id === 'accent-hex') {
      const colour = typedColour(target.value)
      if (colour) {
        setLook({ move: 'off' })
        void useTheme(withAccent(config.theme, colour))
      }
      return
    }
    if (target.dataset.moveCode || target.dataset.moveColour) {
      setMoveColour(Number(target.dataset.moveCode ?? target.dataset.moveColour), target.value)
      return
    }
    if (target.dataset.lookToggle) {
      setLook({ [target.dataset.lookToggle]: (target as HTMLInputElement).checked } as Partial<Look>)
      return
    }
    if (target.id.startsWith('lafy-')) {
      lafyEdited(true)
      if (target.id === 'lafy-links' && lafyState) {
        const select = el<HTMLSelectElement>('lafy-start')
        if (select) select.innerHTML = lafyStartOptions(lafyState)
      }
      return
    }
    if (target.id === 'clean-keep-saves') {
      cleanKeepSaves = (target as HTMLInputElement).checked
      cleanArmed = false
      drawClean()
      return
    }
    if (target.dataset.path) {
      void changePath(target.dataset.path as keyof Paths | 'mfgUnlocker', target.value.trim())
    } else if (target.dataset.setting) {
      saveTitleSetting(target.dataset.setting, target.value)
      refreshSettingsViewPreservingFocus()
    } else if (target.dataset.option) {
      handleLaunchInput(target, target.dataset.option as keyof LaunchOptions)
    } else if (target.dataset.kbBool && bindingsState) {
      const key = target.dataset.kbBool as
        | 'nativeAim'
        | 'invertY'
        | 'menuMouse'
        | 'keyboardDriving'
        | 'nativeActions'
        | 'wheelWeaponSwitch'
      bindingsState[key] = (target as HTMLInputElement).checked
      void persistBindings('Saved')
    } else if (target.dataset.kbNum && bindingsState) {
      const key = target.dataset.kbNum as 'aimSensitivity' | 'sensitivity'
      const parsed = Number.parseFloat(target.value)
      if (Number.isFinite(parsed) && parsed > 0) {
        bindingsState[key] =
          key === 'aimSensitivity'
            ? Math.min(0.05, Math.max(0.00005, parsed))
            : Math.min(5, Math.max(0.005, parsed))
        drawSettingsTabContent()
        void persistBindings('Sensitivity saved')
      } else {
        target.value = String(bindingsState[key])
      }
    } else if (target.dataset.swatchHex) {
      const token = target.dataset.swatchHex
      if (!isValidHex(target.value)) {
        const resolved = resolveEffectiveTokens(config.theme)
        target.value = resolved[token]
        target.removeAttribute('aria-invalid')
      }
    }
  })

  app.addEventListener('input', event => {
    const target = event.target as HTMLInputElement

    if (storeInput(target, false)) return
    if (target.id === 'accent-custom') {
      // While a colour is being picked the page follows it; it is saved when the picker closes (`change`).
      setLook({ move: 'off' })
      applyThemeToDocument(withAccent(config.theme, target.value))
      target.closest<HTMLElement>('.accent-dot')?.style.setProperty('--dot', target.value)
      const code = el<HTMLInputElement>('accent-hex')
      if (code) code.value = target.value
      return
    }
    if (target.dataset.moveColour) {
      setMoveColour(Number(target.dataset.moveColour), target.value)
      return
    }
    if (target.id === 'move-speed') {
      const speed = Number(target.value)
      setLook({ speed })
      target.style.setProperty('--fill', `${((speed - 1) / (SPEEDS - 1)) * 100}%`)
      const text = el('move-speed-text')
      if (text) text.textContent = String(speed)
      return
    }
    const slider = target.id.startsWith('lafy-') ? LAFY_SLIDERS.find(s => 'lafy-' + s.key === target.id) : undefined
    if (slider) {
      setLafySlider(slider.key, Number(target.value))
      lafyEdited(false)
      return
    }
    if (target.id === 'lafy-links' || target.id === 'lafy-music-dir') {
      lafyEdited(false)
      return
    }
    if (target.id === 'setting-search') {
      if (!search.trim()) untestedOpen = !!el<HTMLDetailsElement>('advanced-disclosure')?.open
      search = target.value
      const caret = target.selectionStart
      drawSettingsTabContent()
      const nextInp = el<HTMLInputElement>('setting-search')
      if (nextInp) {
        nextInp.focus()
        if (caret != null) nextInp.setSelectionRange(caret, caret)
      }
    } else if (target.dataset.slider) {
      const key = target.dataset.slider
      const idx = Number.parseInt(target.value, 10)
      if (key === 'upscaler_sharpening') {
        const steps = ['off', '0.1', '0.2', '0.3', '0.4', '0.5', '0.6', '0.7', '0.8', '0.9', '1']
        saveTitleSetting(key, steps[idx] ?? 'default', undefined, 180)
        syncSliderInPlace(key)
      } else if (key === 'gamma') {
        saveTitleSetting(key, String(idx), undefined, 180)
        syncSliderInPlace(key)
      }
    } else if (target.dataset.kbRange && bindingsState) {
      const key = target.dataset.kbRange as 'aimSensitivity' | 'sensitivity'
      const parsed = Number.parseFloat(target.value)
      if (Number.isFinite(parsed) && parsed > 0) {
        bindingsState[key] = parsed
        const min = Number.parseFloat(target.min)
        const max = Number.parseFloat(target.max)
        const pct = Math.max(0, Math.min(100, ((parsed - min) / (max - min)) * 100))
        target.style.setProperty('--fill', `${pct}%`)
        const numInput = document.querySelector<HTMLInputElement>(`input[data-kb-num="${key}"]`)
        if (numInput) numInput.value = String(parsed)
        scheduleBindingsSave('Sensitivity saved')
      }
    } else if (target.dataset.swatchPicker) {
      const key = target.dataset.swatchPicker
      const isCore = CORE_TOKEN_KEYS.includes(key as (typeof CORE_TOKEN_KEYS)[number])
      applyTokenColorChange(key, target.value, isCore)
    } else if (target.dataset.kbBool && bindingsState) {
      const key = target.dataset.kbBool as
        | 'nativeAim'
        | 'invertY'
        | 'menuMouse'
        | 'keyboardDriving'
        | 'nativeActions'
        | 'wheelWeaponSwitch'
      bindingsState[key] = (target as HTMLInputElement).checked
      void persistBindings('Saved')
    } else if (target.dataset.kbNum && bindingsState) {
      const key = target.dataset.kbNum as 'aimSensitivity' | 'sensitivity'
      const parsed = Number.parseFloat(target.value)
      if (Number.isFinite(parsed) && parsed > 0) {
        bindingsState[key] =
          key === 'aimSensitivity'
            ? Math.min(0.05, Math.max(0.00005, parsed))
            : Math.min(5, Math.max(0.005, parsed))
        drawSettingsTabContent()
        void persistBindings('Sensitivity saved')
      } else {
        target.value = String(bindingsState[key])
      }
    } else if (target.dataset.swatchHex) {
      const key = target.dataset.swatchHex
      if (isValidHex(target.value)) {
        const isCore = CORE_TOKEN_KEYS.includes(key as (typeof CORE_TOKEN_KEYS)[number])
        applyTokenColorChange(key, target.value, isCore)
      } else {
        target.setAttribute('aria-invalid', 'true')
      }
    }
  })

  app.addEventListener(
    'toggle',
    event => {
      const target = event.target as HTMLElement
      if (target.id === 'palette-tokens-disclosure') {
        tokensOpen = (target as HTMLDetailsElement).open
      } else if (target.id === 'advanced-disclosure') {
        untestedOpen = (target as HTMLDetailsElement).open
      } else if (target.id === 'kb-look-disclosure') {
        lookKeysOpen = (target as HTMLDetailsElement).open
      }
    },
    true,
  )

  document.addEventListener(
    'keydown',
    event => {
      if (lafyCapturing && el('lafy-keys')) {
        event.preventDefault()
        event.stopPropagation()
        if (!event.repeat) lafyKeyPressed(event)
        return
      }
      if (tkCapturing) {
        event.preventDefault()
        event.stopPropagation()
        if (event.key === 'Escape') {
          tkCapturing = null
          drawSettingsTabContent()
          return
        }
        const name = tkKeyName(event)
        if (name) void commitTrueKey(name)
        return
      }
      if (capturingBind) {
        event.preventDefault()
        event.stopPropagation()
        if (event.key === 'Escape') {
          capturingBind = null
          drawSettingsTabContent()
          return
        }
        const token = domKeyToToken(event)
        if (token) commitCapturedKey(token)
        return
      }
      if (event.key === 'Escape' && paletteOpen) {
        event.preventDefault()
        setPaletteOpen(false)
        return
      }

    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault()
      settingsTab = 'advanced'
      if (tab !== 'Settings') selectTab('Settings')
      else drawSettingsTabContent()
      el<HTMLInputElement>('setting-search')?.focus()
      return
    }

    if (!(event.target instanceof HTMLElement) || !event.target.closest('.rail-nav[role="tablist"]')) return
    const tabIds = TABS.map(t => t.id)
    const index = tabIds.indexOf(tab)
    switch (event.key) {
      case 'ArrowUp':
      case 'ArrowLeft':
        selectTab(tabIds[(index + tabIds.length - 1) % tabIds.length], true)
        break
      case 'ArrowDown':
      case 'ArrowRight':
        selectTab(tabIds[(index + 1) % tabIds.length], true)
        break
      case 'Home':
        selectTab(tabIds[0], true)
        break
      case 'End':
        selectTab(tabIds[tabIds.length - 1], true)
        break
      default:
        return
    }
    event.preventDefault()
  }, true)

  document.addEventListener(
    'mousedown',
    event => {
      if (tkCapturing) {
        const target = event.target as HTMLElement | null
        if (target?.closest('[data-tk-capture]')?.getAttribute('data-tk-capture') === String(tkCapturing.line) && event.button === 0) return
        event.preventDefault()
        event.stopPropagation()
        const name = tkMouseName(event.button)
        if (name) void commitTrueKey(name)
        return
      }
      if (!capturingBind) return
      const target = event.target as HTMLElement | null
      if (target?.closest('[data-kb-cancel], [data-kb-bind-esc]')) return
      event.preventDefault()
      event.stopPropagation()
      const token = mouseButtonToToken(event.button)
      if (token) commitCapturedKey(token)
    },
    true,
  )

  document.addEventListener(
    'contextmenu',
    event => {
      if (capturingBind || tkCapturing) {
        event.preventDefault()
      }
    },
    true,
  )

  document.addEventListener(
    'wheel',
    event => {
      if (tkCapturing && event.deltaY !== 0) {
        event.preventDefault()
        event.stopPropagation()
        void commitTrueKey(event.deltaY < 0 ? 'WheelUp' : 'WheelDown')
        return
      }
      if (!capturingBind || event.deltaY === 0) return
      event.preventDefault()
      event.stopPropagation()
      commitCapturedKey(event.deltaY < 0 ? 'WheelUp' : 'WheelDown')
    },
    { capture: true, passive: false },
  )

  window.addEventListener('focus', () => {
    syncQuiet()
    void refreshSettings()
    void syncLafySound()
  })
  window.addEventListener('blur', () => syncQuiet())
  syncQuiet()

  window.setInterval(() => {
    if (!document.hidden && !quietForGame() && (tab === 'Settings' || tab === 'Play')) {
      void refreshSettings()
    }
  }, 2500)

  window.setInterval(() => {
    if (!process?.active || !telemetry.startedAt || quietForGame()) return
    updateTopbarLiveChip()
    updateHeroLiveReadout()
    updateShaderDrawer()
    const statusText = el('rail-status-text')
    if (statusText && process.kind === 'play') {
      statusText.textContent = `Running · ${formatDuration(Date.now() - telemetry.startedAt)}`
    }
  }, 1000)
}

/* ============================================================================
 * Shell Bootstrap
 * ============================================================================ */

/* ============================================================================
 * UI Scale: the whole page zooms with the window (like a console launcher), so a
 * maximized window on a big screen gets bigger type and controls instead of empty
 * space. Design size 1040x700 = 100 %. A fixed scale can be picked in Appearance.
 * ============================================================================ */

const UI_SCALE_KEY = 'vodka.uiScale'
const UI_SCALE_CHOICES: [string, string][] = [
  ['auto', 'Auto'],
  ['0.9', '90%'],
  ['1', '100%'],
  ['1.15', '115%'],
  ['1.3', '130%'],
]
let appliedZoom = 0

function readUiScale(): string {
  try {
    const value = localStorage.getItem(UI_SCALE_KEY)
    return value && UI_SCALE_CHOICES.some(([v]) => v === value) ? value : 'auto'
  } catch {
    return 'auto'
  }
}

function writeUiScale(value: string): void {
  try {
    localStorage.setItem(UI_SCALE_KEY, value)
  } catch {
    // storage unavailable: the choice lasts for this session only
  }
}

async function autoUiZoom(): Promise<number> {
  try {
    const win = getCurrentWindow()
    const [size, factor] = await Promise.all([win.innerSize(), win.scaleFactor()])
    const fit = Math.min(size.width / factor / 1040, size.height / factor / 700)
    return Math.min(1.5, Math.max(0.85, Math.round(fit * 20) / 20))
  } catch {
    return 1
  }
}

async function applyUiScale(): Promise<void> {
  const pref = readUiScale()
  const zoom = pref === 'auto' ? await autoUiZoom() : Number(pref)
  if (!Number.isFinite(zoom) || Math.abs(zoom - appliedZoom) < 0.001) return
  appliedZoom = zoom
  try {
    await getCurrentWebview().setZoom(zoom)
  } catch {
    // outside Tauri (vite dev in a browser): CSS zoom is close enough
    document.documentElement.style.zoom = String(zoom)
  }
}

function renderUiScaleControl(): string {
  const current = readUiScale()
  return `<div class="segmented" role="radiogroup" aria-label="Interface size">${UI_SCALE_CHOICES.map(
    ([value, label]) =>
      `<button type="button" class="seg-btn" data-ui-scale="${value}" aria-pressed="${value === current}">${label}</button>`,
  ).join('')}</div>`
}

async function syncWindowMaxState(): Promise<void> {
  try {
    const maximized = await getCurrentWindow().isMaximized()
    const frame = el('app-frame')
    if (frame) frame.classList.toggle('is-maximized', maximized)
    const btn = el<HTMLButtonElement>('win-max-btn')
    if (btn) {
      btn.innerHTML = maximized ? icons.winRestore : icons.winMax
      btn.setAttribute('aria-label', maximized ? 'Restore window' : 'Maximize window')
      btn.title = maximized ? 'Restore' : 'Maximize'
    }
  } catch {
    // Ignore when running outside Tauri window context
  }
}

function mountShell(): void {
  app.innerHTML = `
    <div class="app-frame" id="app-frame">
      <div class="titlebar" data-tauri-drag-region>
        <div class="win-controls" aria-label="Window controls">
          <button type="button" class="win-btn" data-action="win-min" title="Minimize" aria-label="Minimize window">${icons.winMin}</button>
          <button type="button" class="win-btn" id="win-max-btn" data-action="win-max" title="Maximize" aria-label="Maximize window">${icons.winMax}</button>
          <button type="button" class="win-btn close" data-action="win-close" title="Close" aria-label="Close window">${icons.winClose}</button>
        </div>
      </div>

      <div class="shell">
        <aside class="rail" aria-label="Launcher navigation">
          <div class="wordmark" data-tauri-drag-region data-no-i18n aria-label="${BRAND}">
            <span class="logo" data-tauri-drag-region><i class="logo-line"></i><i class="logo-letters"></i><i class="logo-xx"></i><span class="wordmark-by" data-tauri-drag-region>${t('Sherex Engine', 'Motor Sherex')}</span></span>
            <span class="logo-s" aria-hidden="true"></span>
          </div>
          <nav class="rail-nav" role="tablist" aria-orientation="vertical" aria-label="Primary views">
            ${TABS.map(
              item => `
              <button type="button" class="nav-item" id="tab-${item.id}" role="tab"
                data-tab="${item.id}" aria-controls="pane" aria-selected="${item.id === tab}"${item.id === 'Shaders' && !prep.open ? ' hidden' : ''}>
                ${item.icon}
                <span class="nav-label">${item.label}</span>
                <span class="nav-meta">
                  ${item.id === 'Runtimes' ? '<span class="nav-pill" id="nav-badge-runtimes" hidden>0</span>' : ''}
                  ${item.id === 'Mods' ? '<span class="nav-pill" id="nav-badge-mods" data-no-i18n hidden></span>' : ''}
                  ${item.id === 'Setup' ? '<span class="nav-pill" id="nav-badge-setup" hidden>0</span>' : ''}
                  ${item.id === 'Shaders' ? '<span class="nav-pill" id="nav-badge-shaders" data-no-i18n hidden></span>' : ''}
                  ${item.id === 'Console' ? '<span class="dot live" id="nav-dot-console" hidden></span>' : ''}
                </span>
              </button>`,
            ).join('')}
          </nav>
          <div class="rail-footer">
            <div class="ver-wrap" id="rail-update" data-no-i18n>
              <button type="button" class="ver-chip" id="ver-chip" data-action="toggle-ver-pop" aria-haspopup="dialog" aria-expanded="false">
                <span class="ver-chip-dot" id="ver-chip-dot"></span>
                <span class="ver-chip-text">
                  <strong id="ver-chip-ver">${boot?.appEdition === 'rdna' ? 'RDNA' : t('Version', 'Versão')} ${esc(boot?.appVersion || '')}</strong>
                  <small id="ver-chip-sub">${esc(t('Up to date', 'Atualizado'))}</small>
                </span>
                <svg class="ver-chip-caret" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 4l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>
              </button>
              <div class="ver-pop" id="ver-pop" role="dialog" aria-label="${esc(t('Version and updates', 'Versão e atualizações'))}">
                <div class="ver-pop-head">
                  <span class="ver-pop-kicker">${esc(boot?.appEdition === 'rdna' ? 'Sherex RDNA' : BRAND)}</span>
                  <strong class="ver-pop-ver">v${esc(boot?.appVersion || '')}</strong>
                  <span class="ver-pop-base">${esc(t(`Sherex Engine, built from VODKA ${VODKA_BASE}`, `Motor Sherex, feito a partir da VODKA ${VODKA_BASE}`))}</span>
                </div>
                <p class="ver-pop-status" id="ver-pop-status"></p>
                <button type="button" class="btn sm rail-update-now" id="rail-update-btn" data-action="update-now">${esc(t('Check for updates', 'Procurar atualização'))}</button>
                <button type="button" class="btn sm ver-pop-catalog" data-action="open-versions">
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 3.5h11M2.5 8h11M2.5 12.5h7" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>
                  <span>${esc(t('Version catalog', 'Catálogo de versões'))}</span>
                </button>
                <button type="button" class="btn sm ver-pop-clean" data-action="open-clean">
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.6 8.5h5.8l.6-8.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>
                  <span>${esc(t('Full clean (for bugs)', 'Limpeza total (para bugs)'))}</span>
                </button>
                <span class="rail-best" id="rail-best" hidden></span>
                <div class="ver-pop-opts">
                  <label class="rail-auto" title="${esc(
                    t(
                      'Downloads and installs new Sherex versions by itself (your settings, saves and cache stay). Off: it only tells you.',
                      'Baixa e instala sozinho as versões novas do Sherex (suas configurações, saves e cache ficam). Desligado: só avisa.',
                    ),
                  )}">
                    <input type="checkbox" id="rail-auto-update" />
                    <span>${esc(t('Automatic updates', 'Atualização automática'))}</span>
                  </label>
                  <label class="rail-auto rail-channel" title="${esc(
                    t(
                      'Test: test versions (the newest changes, still being tried) are offered too. Stable: only the main versions.',
                      'Teste: as versões de teste (as novidades ainda em prova) também são oferecidas. Estável: só as versões principais.',
                    ),
                  )}">
                    <span>${esc(t('Update channel', 'Canal de atualização'))}</span>
                    <select id="rail-channel">
                      <option value="stable">${esc(t('Stable', 'Estável'))}</option>
                      <option value="test">${esc(t('Test', 'Teste'))}</option>
                    </select>
                  </label>
                  <label class="rail-auto" title="${esc(
                    t(
                      'A shortcut to this launcher on the desktop (made the first time it opens). Untick to take it away: it is not made again.',
                      'Um atalho deste launcher na área de trabalho (criado na primeira vez que ele abre). Desmarque para tirar: ele não volta sozinho.',
                    ),
                  )}">
                    <input type="checkbox" id="rail-desktop-shortcut" />
                    <span>${esc(t('Desktop shortcut', 'Atalho na área de trabalho'))}</span>
                  </label>
                  <label class="rail-auto" title="${esc(
                    t(
                      "After each session, sends its log and a summary of the PC (card, memory, Windows) to the Sherex developer, to fix crashes and tune each card. Your Windows user and PC names are taken out. After a game, also the game's pipelines it used for the first time (a list of what to compile, nothing about you): merged into the next list, so everyone's shader preparation makes more before the game.",
                      'Depois de cada sessão, envia o log e um resumo do PC (placa, memória, Windows) ao desenvolvedor do Sherex, para corrigir crashes e ajustar cada placa. O seu nome de usuário e o nome do PC são removidos. Depois de uma partida, vão também os pipelines do jogo que apareceram pela primeira vez (uma lista do que compilar, nada sobre você): eles entram na próxima lista, e a preparação dos shaders de todo mundo passa a deixar mais coisa pronta antes do jogo.',
                    ),
                  )}">
                    <input type="checkbox" id="rail-share-logs" />
                    <span>${esc(t('Send logs to the developer', 'Enviar logs ao desenvolvedor'))}</span>
                  </label>
                </div>
              </div>
            </div>
            <div class="rail-tools">
              <button type="button" class="rail-link" data-action="open-link" data-link="fluxer" data-no-i18n title="${esc(t('Open the community on Fluxer', 'Abrir a comunidade no Fluxer'))}">
                <span class="rail-link-icon">${icons.chat}</span>
                <span class="rail-link-text">Fluxer</span>
              </button>
              <label class="rail-lang" data-no-i18n>
                <span>${lang === 'pt' ? 'Idioma' : 'Language'}</span>
                <select id="rail-lang" aria-label="${lang === 'pt' ? 'Idioma do launcher' : 'Launcher language'}">
                  <option value="auto"${langPref() === 'auto' ? ' selected' : ''}>${lang === 'pt' ? 'Automático' : 'Automatic'}</option>
                  <option value="pt"${langPref() === 'pt' ? ' selected' : ''}>Português</option>
                  <option value="en"${langPref() === 'en' ? ' selected' : ''}>English</option>
                </select>
              </label>
            </div>
          </div>
        </aside>

        <div class="workspace">
          <main class="canvas" id="canvas">
            <div class="canvas-inner">
              <header class="page-head">
                <h1 class="page-title" id="topbar-title">Play</h1>
                <p class="page-meta" id="topbar-meta"></p>
              </header>
              <div class="update-banner" id="update-banner" role="region" aria-label="Update" hidden></div>
              <div class="notice" id="notice" role="status" hidden></div>
              <div id="pane" role="tabpanel"></div>
            </div>
          </main>
        </div>
      </div>

      <div class="ver-modal" id="versions-panel" data-no-i18n hidden></div>
      <div class="ver-modal" id="clean-panel" data-no-i18n hidden></div>
      <div class="ver-modal" id="thanks-panel" data-no-i18n hidden></div>

      <footer class="actionbar">
        <button type="button" class="foot-status" data-action="rail-status" title="Show details">
          <span class="dot" id="rail-status-dot"></span>
          <span class="rail-status-text" id="rail-status-text" aria-live="polite">Initializing…</span>
          <span class="live-chip" id="topbar-live-chip" hidden>
            <span class="dot live"></span>
            <span class="live-chip-label" id="topbar-live-label"></span>
          </span>
        </button>
        <button type="button" class="btn text" data-process="shaders" title="Translate and cache the game's shaders ahead of play">
          ${icons.shaders}<span>Prepare Shaders</span>
        </button>
        <button type="button" class="btn primary btn-launch" id="topbar-launch" data-action="topbar-launch">
          ${icons.play}<span>Play</span>
        </button>
      </footer>
    </div>

    <div class="drawer-backdrop" id="drawer-backdrop"></div>
    <aside class="palette-drawer" id="palette-drawer" role="dialog" aria-label="${esc(t('Colours', 'Cores'))}" aria-hidden="true" data-no-i18n>
      <div class="drawer-head">
        <span class="drawer-head-title">${icons.palette}<span>${esc(t('Adjust each colour', 'Ajustar cada cor'))}</span></span>
        <button type="button" class="btn sm icon-only ghost" data-action="close-palette" aria-label="${esc(t('Close', 'Fechar'))}">${icons.close}</button>
      </div>
      <div class="drawer-body" id="palette-drawer-body"></div>
      <div class="drawer-foot">
        <button type="button" class="btn sm" id="palette-reset-btn" data-action="palette-reset">Reset</button>
      </div>
    </aside>`
}

async function main(): Promise<void> {
  mountShell()
  startTranslating()
  el<HTMLSelectElement>('rail-lang')?.addEventListener('change', event => {
    setLangPref((event.target as HTMLSelectElement).value as LangPref)
  })
  boot = await invoke<Bootstrap>('bootstrap')
  config = boot.config
  definitions = new Map(boot.definitions.map(def => [def.key, def]))

  await Promise.all([
    listen<SaveSource>('saves-found', ({ payload }) => savesFound(payload)),
    listen<ProcessStatus>('process-status', ({ payload }) => {
      const wasActive = !!process?.active
      process = payload
      prepStatus(payload, wasActive)
      if (process.active && !wasActive) resetLiveMetrics(process.kind)
      if (!process.active) {
        stopping = false
        telemetry.startedAt = null
        if (process.failed && process.message) {
          const refined = refineFailureNotice(process.message)
          // Sherex AMD: a game or preparation that failed left a crash report (with its log).
          const actions =
            process.kind === 'profile'
              ? refined.actions
              : refined.actions.map(a =>
                  a.action === 'open-logs' ? { label: 'Open Crash Report', action: 'open-crash-report' } : a,
                )
          setNotice(refined.text, true, actions)
        } else {
          setNotice(process.message, process.failed)
        }
        if (process.kind === 'play') void refreshSettings()
        // Sherex AMD: an automatic update found while something ran goes in now (unless Play
        // follows a preparation: that one starts first, and the update waits for the game).
        if (autoUpdatePending) window.setTimeout(maybeAutoUpdate, 1500)
      }
      syncQuiet()
      updateChrome()
    }),
    listen<LogLine[]>('process-log', ({ payload }) => {
      const ts = formatTimestamp()
      const currentKind = process?.kind
      const stamped: StoredLogLine[] = payload.map(line => {
        ingestLogMetrics(line)
        const looksShader =
          currentKind === 'shaders' ||
          /^(?:PROGRESS |PIPELINES |SCAN |programs\s+\d+|containers\s+\d+|DXIL\s+|replaced\s+\d+)/i.test(line.text.trim())
        return {
          ...line,
          category: looksShader ? 'shaders' : 'game',
          timestamp: ts,
        }
      })
      logLines.push(...stamped)
      if (logLines.length > MAX_LOG_LINES) {
        logLines.splice(0, logLines.length - MAX_LOG_LINES)
      }
      if (quietForGame()) {
        logBehind = true
        return
      }
      updateConsoleFilterCounts()
      if (tab === 'Console') appendConsoleLines(stamped)
    }),
    listen<RuntimeProgress>('runtime-progress', ({ payload }) => {
      runtimeProgress = payload
      updateTopbarLiveChip()
      if (tab === 'Runtimes') drawRuntimeProgress()
    }),
    listen<UpdateProgress>('update-progress', ({ payload }) => {
      updateProgress = payload
      drawUpdateUi()
    }),
  ])

  applyThemeToDocument(config.theme)
  applyLook()
  startColours(() => !(process?.active && process.kind === 'play'), () => applyThemeToDocument(config.theme))
  wireEvents()
  startSlides(app)
  void startStore({
    config: () => config,
    saveConfig: label => saveConfig(label),
    running: () => isBusyProcess(),
    field: renderFieldByKey,
    lafy: renderLafyTab,
    redraw: which => {
      if (tab === which) renderPane()
    },
    savesChanged: () => refreshSaves(false),
  })
  renderPane()
  void showLastCrash()
  void syncWindowMaxState()
  void applyUiScale()
  window.addEventListener('resize', () => {
    void syncWindowMaxState()
    void applyUiScale()
  })

  if (boot.notice) {
    setNotice(boot.notice + '\n' + boot.configPath, true)
  }

  void refreshReady()
  if (config.paths.larpExe) window.setTimeout(() => void checkModUpdates(false), 3000)
  void refreshSettings()
  void refreshBindings()
  // Sherex AMD 2.0.28: the special thanks, each time the launcher opens.
  toggleThanks(true)
  void checkPackageMissing()
    .then(() => checkCacheEpoch())
    .then(() => checkPagefile())
  if (config.paths.larpExe) {
    void refreshRuntimes(false)
  }
  // Sherex AMD: the automatic update switch in the rail, saved with the launcher's settings.
  // Sherex AMD: the desktop shortcut (`shortcut` in the launcher): read once it may have been made.
  const shortcutBox = el<HTMLInputElement>('rail-desktop-shortcut')
  window.setTimeout(() => {
    void invoke<boolean>('desktop_shortcut').then(on => {
      if (shortcutBox) shortcutBox.checked = on
    })
  }, 4000)
  shortcutBox?.addEventListener('change', () => {
    const on = shortcutBox.checked
    void invoke<boolean>('set_desktop_shortcut', { on })
      .then(now => {
        shortcutBox.checked = now
        flashSaved(now ? t('Shortcut on the desktop', 'Atalho na área de trabalho criado') : t('Shortcut removed', 'Atalho removido da área de trabalho'))
      })
      .catch(error => {
        shortcutBox.checked = !on
        setNotice(tr(String(error)), true)
      })
  })
  el<HTMLInputElement>('rail-auto-update')?.addEventListener('change', event => {
    config.launch.autoUpdate = (event.target as HTMLInputElement).checked
    void saveConfig(config.launch.autoUpdate ? 'Atualização automática ligada' : 'Atualização automática desligada')
    drawUpdateUi()
    if (config.launch.autoUpdate) maybeAutoUpdate()
  })
  // Sherex AMD: the update channel (stable / test), saved with the settings; checked again at once.
  const channel = el<HTMLSelectElement>('rail-channel')
  if (channel) {
    channel.value = testChannel() ? 'test' : 'stable'
    channel.addEventListener('change', () => {
      config.launch.updateChannel = channel.value === 'test' ? 'test' : 'stable'
      void saveConfig(
        testChannel()
          ? t('Test channel: test versions are offered too', 'Canal de teste: versões de teste também são oferecidas')
          : t('Stable channel: main versions only', 'Canal estável: só as versões principais'),
      )
      void checkForUpdates(true)
    })
  }
  // Sherex AMD: sending the session logs to the developer (logshare.rs), saved with the settings.
  el<HTMLInputElement>('rail-share-logs')?.addEventListener('change', event => {
    config.launch.shareLogs = (event.target as HTMLInputElement).checked
    void saveConfig(
      config.launch.shareLogs
        ? t('Logs will be sent to the developer', 'Logs serão enviados ao desenvolvedor')
        : t('Logs stay on this PC only', 'Logs ficam só neste PC'),
    )
  })
  drawUpdateUi()
  window.setTimeout(() => {
    void checkForUpdates(false)
  }, 1200)
  // Sherex AMD: a launcher left open finds a release posted meanwhile (every 10 minutes: 6 of the
  // 60 API calls an hour GitHub allows a PC, and the release page answers when those run out).
  window.setInterval(() => {
    if (!isBusyProcess()) void checkForUpdates(false)
  }, 10 * 60 * 1000)

  // First start: open PC Setup once so new users see the recommended fixes.
  let setupSeen = true
  try {
    setupSeen = localStorage.getItem('vodka.setupSeen') === '1'
    localStorage.setItem('vodka.setupSeen', '1')
  } catch {
    // No storage: skip the first-run jump.
  }
  if (!setupSeen) selectTab('Setup')
  else void refreshSetup()

  void invoke<NonNullable<typeof graphicsPresets>>('graphics_presets')
    .then(result => {
      graphicsPresets = result
      if (tab === 'Play') updateQuickGraphics()
    })
    .catch(() => undefined)
  void invoke<Hardware>('hardware_info')
    .then(result => {
      hardware = result
      if (tab === 'Play') {
        updateFactsBar()
        updateQuickGraphics()
      } else if (tab === 'Settings' && settingsTab === 'upscaling') {
        drawSettingsTabContent()
      }
      const meta = el('topbar-meta')
      if (meta && tab === 'Play') meta.textContent = getTopbarSubtitle()
    })
    .catch(error => setNotice(error, true))
}

void main().catch(error => setNotice(error, true))
