/**
 * SHEREXXX 3.0.28: strips that slide sideways (tabs, categories, filters). The mouse wheel over one slides it, small
 * arrows show at a side with more to see, and the picked item comes into view: nothing stays hidden behind the window's
 * edge.
 */

const CHEVRON = '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5"/></svg>'

/** `inner` in a strip that slides; `attrs` goes on the strip itself (its role and class). */
export function slideStrip(inner: string, className: string, attrs = ''): string {
  return `<div class="slide">
    <button type="button" class="slide-arrow left" data-slide-by="-1" tabindex="-1" aria-hidden="true" hidden>${CHEVRON}</button>
    <div class="slide-strip ${className}" ${attrs}>${inner}</div>
    <button type="button" class="slide-arrow right" data-slide-by="1" tabindex="-1" aria-hidden="true" hidden>${CHEVRON}</button>
  </div>`
}

function syncStrip(strip: HTMLElement): void {
  const more = strip.scrollWidth - strip.clientWidth
  const left = more > 2 && strip.scrollLeft > 2
  const right = more > 2 && strip.scrollLeft < more - 2
  strip.classList.toggle('more-left', left)
  strip.classList.toggle('more-right', right)
  const wrap = strip.parentElement
  if (!wrap?.classList.contains('slide')) return
  const [before, after] = [wrap.querySelector<HTMLElement>('.slide-arrow.left'), wrap.querySelector<HTMLElement>('.slide-arrow.right')]
  if (before && before.hidden === left) before.hidden = !left
  if (after && after.hidden === right) after.hidden = !right
}

const seen = new WeakSet<HTMLElement>()

function syncAll(): void {
  for (const strip of document.querySelectorAll<HTMLElement>('.slide-strip')) {
    if (!seen.has(strip)) {
      seen.add(strip)
      strip.addEventListener('scroll', () => syncStrip(strip), { passive: true })
      showPicked(strip)
    }
    syncStrip(strip)
  }
}

/** Slides `strip` until its picked item is whole in view. */
function showPicked(strip: HTMLElement): void {
  const picked = strip.querySelector<HTMLElement>('[aria-selected="true"], [aria-pressed="true"]')
  if (!picked || strip.scrollWidth <= strip.clientWidth) return
  const room = 40
  const from = picked.offsetLeft - strip.offsetLeft
  if (from < strip.scrollLeft + room) strip.scrollLeft = from - room
  else if (from + picked.offsetWidth > strip.scrollLeft + strip.clientWidth - room) {
    strip.scrollLeft = from + picked.offsetWidth - strip.clientWidth + room
  }
}

/** After the picked item changed without the strip being drawn again. */
export function followPicked(root: ParentNode = document): void {
  for (const strip of root.querySelectorAll<HTMLElement>('.slide-strip')) showPicked(strip)
}

let queued = false
function queueSync(): void {
  if (queued) return
  queued = true
  window.requestAnimationFrame(() => {
    queued = false
    syncAll()
  })
}

export function startSlides(root: HTMLElement): void {
  // The wheel over a strip slides it; at its end the page scrolls as always.
  root.addEventListener(
    'wheel',
    event => {
      if (event.ctrlKey) return
      const strip = (event.target as Element | null)?.closest<HTMLElement>('.slide-strip')
      if (!strip || strip.scrollWidth <= strip.clientWidth + 2) return
      const step = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY
      const before = strip.scrollLeft
      strip.scrollLeft += event.deltaMode === 1 ? step * 32 : step
      if (strip.scrollLeft !== before) event.preventDefault()
    },
    { passive: false },
  )
  root.addEventListener('click', event => {
    const arrow = (event.target as Element | null)?.closest<HTMLElement>('[data-slide-by]')
    const strip = arrow?.parentElement?.querySelector<HTMLElement>('.slide-strip')
    if (!arrow || !strip) return
    event.stopPropagation()
    strip.scrollBy({ left: Number(arrow.dataset.slideBy) * strip.clientWidth * 0.7, behavior: 'smooth' })
  })
  new MutationObserver(queueSync).observe(root, { childList: true, subtree: true })
  window.addEventListener('resize', queueSync)
  queueSync()
}

let entering = 0

/** A page or a tab just opened: its boxes come in once (`.pane-in` in sherexxx.css). What only redraws does not move. */
export function pageEnters(): void {
  const pane = document.getElementById('pane')
  if (!pane) return
  window.clearTimeout(entering)
  pane.classList.remove('pane-in')
  void pane.offsetWidth
  pane.classList.add('pane-in')
  entering = window.setTimeout(() => pane.classList.remove('pane-in'), 900)
}
