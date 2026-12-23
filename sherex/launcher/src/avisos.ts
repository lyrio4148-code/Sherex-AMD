/** SHEREXXX 3.0.28: short messages over the footer and questions in a window of the launcher's own. */
import { t } from './i18n'

export function esc(value: unknown): string {
  return String(value ?? '').replace(/[&<>"']/g, ch => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch] ?? ch)
}

function host(): HTMLElement {
  let box = document.getElementById('toasts')
  if (!box) {
    box = document.createElement('div')
    box.id = 'toasts'
    box.className = 'toasts'
    box.setAttribute('role', 'status')
    box.setAttribute('aria-live', 'polite')
    box.setAttribute('data-no-i18n', '')
    document.body.append(box)
  }
  return box
}

export function toast(text: string, bad = false): void {
  const box = host()
  const item = document.createElement('div')
  item.className = `toast${bad ? ' bad' : ''}`
  item.textContent = text
  item.title = t('Click to close', 'Clique para fechar')
  item.addEventListener('click', () => item.remove())
  box.append(item)
  while (box.childElementCount > 3) box.firstElementChild?.remove()
  window.setTimeout(() => item.remove(), bad ? 14_000 : 6_000)
}

export interface Question {
  title: string
  text: string
  yes: string
  no?: string
  danger?: boolean
}

/** Asks in a window over the page; false when closed any other way. */
export function ask(question: Question): Promise<boolean> {
  return new Promise(resolve => {
    const from = document.activeElement as HTMLElement | null
    const box = document.createElement('div')
    box.className = 'ver-modal ask-modal'
    box.setAttribute('data-no-i18n', '')
    box.innerHTML = `
      <div class="ver-modal-backdrop" data-answer="no"></div>
      <div class="ver-modal-card ask-card" role="alertdialog" aria-modal="true" aria-label="${esc(question.title)}">
        <h2>${esc(question.title)}</h2>
        <p>${esc(question.text)}</p>
        <div class="ask-actions">
          <button type="button" class="btn sm" data-answer="no">${esc(question.no ?? t('Cancel', 'Cancelar'))}</button>
          <button type="button" class="btn sm ${question.danger ? 'danger' : 'primary'}" data-answer="yes">${esc(question.yes)}</button>
        </div>
      </div>`
    const done = (yes: boolean): void => {
      document.removeEventListener('keydown', onKey, true)
      box.remove()
      from?.focus?.()
      resolve(yes)
    }
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') {
        event.stopPropagation()
        done(false)
      }
    }
    box.addEventListener('click', event => {
      const answer = (event.target as Element | null)?.closest<HTMLElement>('[data-answer]')?.dataset.answer
      if (answer) done(answer === 'yes')
    })
    document.addEventListener('keydown', onKey, true)
    document.body.append(box)
    box.querySelector<HTMLButtonElement>('[data-answer="yes"]')?.focus()
  })
}
