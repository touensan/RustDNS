// 前端构建完成后运行：给 dist-demo 注入演示脚本，并把写死的根路径改到子目录下。
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { script } from './seeds.mjs'

const base = process.env.DEMO_BASE || '/RustDNS/', dist = new URL('../dist-demo/', import.meta.url).pathname
const assets = /(["'`(=])\/(static|brand|styles|seo-themes|docs\/frontend|dnsr1\/frontend)\//g
// 整页跳转不经过路由，要自己补前缀
const jumps = /((?:location\.href=|location\.(?:replace|assign)\(|window\.open\()\s*["'`])\/(?=[a-z])/g
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const file = join(dir, entry.name)
    if (entry.isDirectory()) { walk(file); continue }
    if (entry.name.endsWith('.gz')) { rmSync(file); continue }
    if (!/\.(html|js|css)$/.test(entry.name)) continue
    const text = readFileSync(file, 'utf8')
    const next = text.replace(assets, (all, q, name) => q + base + name + '/').replace(jumps, (all, head) => head + base).replace(/(["'`])\/favicon\.svg/g, (all, q) => q + base + 'favicon.svg')
    if (next !== text) writeFileSync(file, next)
  }
}
walk(dist)
writeFileSync(join(dist, 'demo.js'), script(base))
const html = readFileSync(join(dist, 'index.html'), 'utf8').replace(/<head>/, `<head><script src="${base}demo.js"></script><meta name="robots" content="noindex">`)
writeFileSync(join(dist, 'index.html'), html)
// GitHub Pages 找不到文件时返回 404.html，借它支持直接打开和刷新子页面
writeFileSync(join(dist, '404.html'), html)
// 入口页给真实文件，返回 200。有些手机浏览器和聊天软件会把 404 换成自己的报错页
for (const page of ['portal', 'login', 'account/console']) {
  const file = join(dist, page + '.html')
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, html)
}
writeFileSync(join(dist, '.nojekyll'), '')
