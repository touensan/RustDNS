// 改完前端跑一次：node demo/check.mjs
// 找出 src/api 里用到、演示站却没有假接口的地址。有遗漏时退出码为 1。
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { script } from './seeds.mjs'

(0, eval)(script())
// 当前版本整体屏蔽（见 src/utils/featureFlags.js）或没有菜单入口的模块
const closed = /^(ai|cdnfly|commercialLicense|integrationTest|pages|rewards|risk|saas|seo|stage|version|gen|cache|job|jobLog|dept|menu|post|config|type|data|user)\.js$/
const root = new URL('../src/api', import.meta.url).pathname, missing = []
let count = 0
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const file = join(dir, entry.name)
    if (entry.isDirectory()) { walk(file); continue }
    if (!entry.name.endsWith('.js') || closed.test(entry.name)) continue
    for (const m of readFileSync(file, 'utf8').matchAll(/url:\s*((?:'[^']*'|[\w.()]+)(?:\s*\+\s*(?:'[^']*'|[\w.()]+))*)[\s\S]*?method:\s*'(\w+)'/g)) {
      const path = m[1].split('+').map(s => s.trim()).map(s => s.startsWith("'") ? s.slice(1, -1) : 'x').join('').split('?')[0]
      if (!path.startsWith('/')) continue
      count++
      if (!globalThis.demoRoute(m[2].toUpperCase(), path)) missing.push(file.slice(root.length + 1) + '  ' + m[2].toUpperCase() + ' ' + path)
    }
  }
}
walk(root)
if (missing.length) { console.error('演示站缺少假接口：\n' + missing.join('\n')); process.exit(1) }
console.log('演示站接口齐全，核对 ' + count + ' 条')
