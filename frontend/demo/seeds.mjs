// 从数据库迁移文件取菜单和字典，规则与 crates/rustdns-auth/src/router_tree.rs 一致。
import { readFileSync, readdirSync } from 'node:fs'

const root = new URL('../../', import.meta.url)
const read = path => readFileSync(new URL(path, root), 'utf8')
const dir = 'crates/rustdns-db/migrations/'
const sql = readdirSync(new URL(dir, root)).filter(f => f.endsWith('.sql')).sort().map(f => read(dir + f)).join('\n')

const unquote = s => s === 'NULL' ? null : /^'/.test(s) ? s.slice(1, -1).replaceAll("''", "'") : Number(s)
function inserts(table) {
  const rows = []
  for (const m of sql.matchAll(RegExp('INSERT (?:IGNORE )?INTO `' + table + '` \\(([^)]*)\\) VALUES\\s*([\\s\\S]*?);\\s*(?:\\n|$)', 'g'))) {
    const columns = m[1].replaceAll('`', '').split(',')
    for (const t of m[2].matchAll(/\(((?:'(?:[^']|'')*'|[^()'])*)\)/g)) {
      const values = t[1].match(/'(?:[^']|'')*'|[^,\s]+/g).map(unquote)
      if (values.length === columns.length) rows.push(Object.fromEntries(columns.map((c, i) => [c.trim(), values[i]])))
    }
  }
  return rows
}
const blocked = read('crates/rustdns-auth/src/router_tree.rs').match(/\[("proxy\/"[\s\S]*?)\]\s*\.iter/)[1].match(/"[^"]+"/g).map(s => s.slice(1, -1))
const excluded = path => { const p = (path || '').toLowerCase().replace(/[-_]/g, '').split('/').filter(Boolean).join('/') + '/'; return blocked.some(k => p.includes(k)) }

const menus = [...new Map(inserts('sys_menu').map(m => [m.menu_id, m])).values()]
for (const m of sql.matchAll(/UPDATE `sys_menu` SET `menu_name`='([^']+)' WHERE `menu_id`=(\d+)/g)) { const row = menus.find(x => x.menu_id === Number(m[2])); if (row) row.menu_name = m[1] }
function tree(parent, base) {
  return menus.filter(m => m.parent_id === parent && ['M', 'C'].includes(m.menu_type)).sort((a, b) => a.order_num - b.order_num || a.menu_id - b.menu_id).flatMap(m => {
    const full = base + '/' + m.path, folder = m.menu_type === 'M', top = !parent
    if (excluded(full) || excluded(m.component)) return []
    const children = folder ? tree(m.menu_id, full) : undefined
    return [{
      name: m.path[0].toUpperCase() + m.path.slice(1) + m.menu_id, path: top && folder ? '/' + m.path : m.path, hidden: false, component: folder ? (top ? 'Layout' : 'ParentView') : m.component, query: m.query || undefined,
      alwaysShow: folder || undefined, redirect: folder ? 'noRedirect' : undefined, meta: { title: m.menu_name, icon: '#', noCache: false }, children,
    }]
  })
}
export const MENUS = tree(0, '')
export const DICTS = inserts('sys_dict_data').map((d, i) => ({ dictCode: i + 1, dictType: d.dict_type, dictSort: d.dict_sort, dictValue: String(d.dict_value), dictLabel: d.dict_label, status: '0', listClass: 'default' }))
export const VERSION = read('Cargo.toml').match(/^version\s*=\s*"([^"]+)"/m)?.[1] || ''
if (MENUS.length < 5 || !DICTS.length) throw Error('没能从迁移文件读出菜单或字典，请检查 demo/seeds.mjs')
const file = name => readFileSync(new URL(name, import.meta.url), 'utf8')
export const script = base => '(()=>{\n' + ['data.js', 'api.js'].map(file).join('\n').replace('const db = seed()', () => `const MENUS=${JSON.stringify(MENUS)},DICTS=${JSON.stringify(DICTS)},CATALOG=${file('catalog.json')},VERSION=${JSON.stringify(VERSION)}\nconst db = seed()`) + '\n' + (base ? file('install.js').replace('__DEMO_BASE__', base) : 'globalThis.demoRoute = findRoute') + '\n})()\n'
