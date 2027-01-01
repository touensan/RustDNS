import * as XLSX from 'xlsx'

const DEFAULT_PAGE_SIZE = 5000
const MAX_EXPORT_PAGES = 20

function safeFileName(name) {
  return String(name || 'dnsr1').replace(/[\\/:*?"<>|]+/g, '-')
}

function normalizeCell(value) {
  if (value === null || value === undefined) {
    return ''
  }
  if (Array.isArray(value)) {
    return value.join(' / ')
  }
  if (typeof value === 'object') {
    return JSON.stringify(value)
  }
  return value
}

function guessWidth(text) {
  const normalized = String(text || '')
  let width = 0
  for (const char of normalized) {
    width += char.charCodeAt(0) > 255 ? 2 : 1
  }
  return width
}

export async function loadPagedRows(loader, queryParams, options = {}) {
  const pageSize = Math.max(1, Number(options.pageSize) || DEFAULT_PAGE_SIZE)
  const maxPages = Math.max(1, Number(options.maxPages) || MAX_EXPORT_PAGES)
  const baseQuery = Object.assign({}, queryParams || {})
  const rows = []
  let total = 0
  for (let pageNum = 1; pageNum <= maxPages; pageNum++) {
    const response = await loader(Object.assign({}, baseQuery, { pageNum, pageSize }))
    const currentRows = response.rows || response.data || []
    total = Number(response.total || total || currentRows.length)
    rows.push(...currentRows)
    if (!currentRows.length || currentRows.length < pageSize || rows.length >= total) {
      break
    }
  }
  return rows
}

export function exportRowsToExcel({ fileName, sheetName, columns, rows }) {
  const normalizedColumns = (columns || []).filter(column => column && column.label)
  const header = normalizedColumns.map(column => column.label)
  const body = (rows || []).map(row => normalizedColumns.map(column => normalizeCell(
    typeof column.value === 'function' ? column.value(row, column) : row[column.prop]
  )))
  const sheet = XLSX.utils.aoa_to_sheet([header, ...body])
  sheet['!cols'] = normalizedColumns.map((column, columnIndex) => {
    const lengths = [guessWidth(column.label)]
    body.slice(0, 200).forEach(line => {
      lengths.push(guessWidth(line[columnIndex]))
    })
    return { wch: Math.min(60, Math.max(...lengths, 10) + 2) }
  })
  const workbook = XLSX.utils.book_new()
  XLSX.utils.book_append_sheet(workbook, sheet, safeFileName(sheetName || 'Sheet1').slice(0, 31))
  XLSX.writeFile(workbook, safeFileName(fileName || 'dnsr1-export.xlsx'))
}

export function readExcelRows(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = event => {
      try {
        const workbook = XLSX.read(event.target.result, { type: 'array', cellDates: true })
        const firstSheetName = workbook.SheetNames[0]
        const sheet = workbook.Sheets[firstSheetName]
        const rows = XLSX.utils.sheet_to_json(sheet, { defval: '', raw: false })
        resolve(rows.filter(row => Object.values(row).some(value => String(value || '').trim() !== '')))
      } catch (error) {
        reject(error)
      }
    }
    reader.onerror = () => reject(new Error('读取 Excel 文件失败'))
    reader.readAsArrayBuffer(file)
  })
}
