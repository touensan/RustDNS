// Saved only when someone picks a view. The older key was written on every visit, so it is ignored.
const TABLE_VIEW_KEY = 'rustdns.tableView'

let observer
let scheduled = false

export function getTableViewMode() {
  if (typeof window === 'undefined') return 'list'
  let saved
  try { saved = window.localStorage.getItem(TABLE_VIEW_KEY) } catch (_) { /* Private browsing */ }
  return saved || (window.innerWidth <= 768 ? 'card' : 'list')
}

export function setTableViewMode(mode, save = true) {
  const nextMode = mode === 'card' ? 'card' : 'list'
  if (typeof document !== 'undefined') {
    document.documentElement.setAttribute('data-table-view', nextMode)
  }
  if (typeof window !== 'undefined') {
    if (save) try { window.localStorage.setItem(TABLE_VIEW_KEY, nextMode) } catch (_) { /* Private browsing */ }
    window.dispatchEvent(new CustomEvent('dnsr1-table-view-change', { detail: { mode: nextMode }}))
  }
  scheduleTableCardLabels()
}

export function tableOnPage() {
  if (typeof document === 'undefined') return null
  const tables = Array.from(document.querySelectorAll('.app-container .el-table, .dnsr1-center .el-table, .app-main .el-table'))
  return tables.find(table => {
    if (table.classList.contains('no-card-table')) return false
    if (table.closest('.no-card-table')) return false
    return table.offsetParent !== null
  })
}

export function startTableViewObserver() {
  if (typeof document === 'undefined' || observer) return
  setTableViewMode(getTableViewMode(), false)
  observer = new MutationObserver(() => scheduleTableCardLabels())
  observer.observe(document.body, { childList: true, subtree: true })
  window.addEventListener('resize', scheduleTableCardLabels)
}

export function scheduleTableCardLabels() {
  if (scheduled || typeof window === 'undefined') return
  scheduled = true
  window.requestAnimationFrame(() => {
    scheduled = false
    applyTableCardLabels()
  })
}

function normalizeLabel(text) {
  return (text || '').replace(/\s+/g, ' ').trim()
}

function headerLabels(table) {
  const headers = Array.from(table.querySelectorAll('.el-table__header-wrapper th'))
  return headers.map(th => {
    const label = normalizeLabel(th.innerText)
    if (label) return label
    if (th.className.indexOf('el-table-column--selection') !== -1) return '选择'
    return ''
  })
}

// Pages made of cards drop their own panel, so white cards never sit on a white panel.
function markCardPages() {
  document.querySelectorAll('.app-container').forEach(page => {
    const nested = page.parentElement && page.parentElement.closest('.app-container')
    const cards = !nested && Array.from(page.querySelectorAll('.dnsr1-card-table, .dnsr1-mobile-records'))
      .some(list => list.offsetParent !== null && !list.closest('.el-card'))
    page.classList.toggle('has-card-list', Boolean(cards))
  })
}

function applyTableCardLabels() {
  const tables = Array.from(document.querySelectorAll('.el-table'))
  tables.forEach(table => {
    if (table.classList.contains('no-card-table') || table.closest('.no-card-table')) {
      table.classList.remove('dnsr1-card-table')
      return
    }
    table.classList.add('dnsr1-card-table')
    const labels = headerLabels(table)
    const rows = Array.from(table.querySelectorAll('.el-table__body-wrapper tbody tr.el-table__row'))
    rows.forEach(row => {
      Array.from(row.children).forEach((cell, index) => {
        const fallback = cell.className.indexOf('el-table-column--selection') !== -1 ? '选择' : ''
        const label = labels[index] || fallback
        cell.setAttribute('data-label', label)
        cell.classList.toggle('is-card-actions', label === '操作' || cell.className.indexOf('fixed-width') !== -1)
        cell.classList.toggle('is-card-selection', label === '选择')
      })
    })
  })
  markCardPages()
}
