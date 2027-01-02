// 前端构建完成后运行：给 dist-demo 注入演示脚本，并把写死的根路径改到子目录下。
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { script } from './seeds.mjs'

const base = process.env.DEMO_BASE || '/RustDNS/', dist = new URL('../dist-demo/', import.meta.url).pathname
const assets = /(["'`(=])\/(static|brand|styles|seo-themes|docs\/frontend|dnsr1\/frontend)\//g
// 整页跳转不经过路由，要自己补前缀
const jumps = /((?:location\.href=|location\.(?:replace|assign)\(|window\.open\()\s*["'`])\/(?=[a-z])/g
// 正式安装包也把这两张图换成本地图，见 packaging/package_zip.py
const photos = /https:\/\/images\.unsplash\.com\/photo-[\w-]+\?[\w=&]+/g
// 文档里的接口地址取自当前域名，演示站没有接口，换成示例域名
const docs = /window\.location\.origin\s*\+\s*(["'])\/open-api\/v1\1/g
let documented = 0
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const file = join(dir, entry.name)
    if (entry.isDirectory()) { walk(file); continue }
    if (entry.name.endsWith('.gz')) { rmSync(file); continue }
    if (!/\.(html|js|css)$/.test(entry.name)) continue
    const text = readFileSync(file, 'utf8')
    const next = text.replace(docs, () => { documented++; return '"https://dns.example.com/open-api/v1"' }).replace(photos, '/static/rustdns-network.svg')
      .replace(assets, (all, q, name) => q + base + name + '/').replace(jumps, (all, head) => head + base).replace(/(["'`])\/favicon\.svg/g, (all, q) => q + base + 'favicon.svg')
    if (next !== text) writeFileSync(file, next)
  }
}
walk(dist)
copyFileSync(new URL('../../packaging/network.svg', import.meta.url), join(dist, 'static/rustdns-network.svg'))
if (documented !== 1) throw Error('API 文档里的接口地址替换了 ' + documented + ' 处，应为 1 处，请检查 demo/build.mjs')
writeFileSync(join(dist, 'demo.js'), script(base))
const head = `<head><script src="${base}demo.js"></script><meta name="robots" content="noindex">`
const html = readFileSync(join(dist, 'index.html'), 'utf8').replace(/<head>/, head)
writeFileSync(join(dist, 'index.html'), html)
// GitHub Pages 找不到文件时返回 404.html，借它支持直接打开和刷新子页面
writeFileSync(join(dist, '404.html'), html)
// 入口页给真实文件，返回 200。有些手机浏览器和聊天软件会把 404 换成自己的报错页
for (const page of ['portal', 'login', 'register', 'forgot', 'api-docs', 'maintenance', 'account/console', 'payment/return', 'realname/return']) {
  const file = join(dist, page + '.html')
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, html)
}
writeFileSync(join(dist, 'demo-pay.html'), `<!doctype html><html lang="zh-CN">${head}<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>演示收银台</title><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#f4f4f1;color:#22242a;font:16px/1.7 system-ui,-apple-system,"PingFang SC","Microsoft YaHei",sans-serif}
main{box-sizing:border-box;width:min(420px,calc(100vw - 24px));padding:32px;border-radius:20px;background:#fff}h1{margin:0;font-size:22px}p{margin:8px 0 20px;color:#5e6168}strong{font-size:38px;line-height:1.3}
dl{display:grid;grid-template-columns:72px 1fr;margin:16px 0 24px}dt{color:#5e6168}dd{margin:0;overflow-wrap:anywhere}button{width:100%;padding:11px;border:1px solid #d3d2ca;border-radius:10px;background:#fff;color:inherit;font:inherit;cursor:pointer}.pay{margin-bottom:10px;border-color:#262a31;background:#262a31;color:#fff}button:disabled{opacity:.5}
</style></head><body></body></html>`)
writeFileSync(join(dist, 'demo-contact.svg'), '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><rect width="240" height="240" rx="16" fill="#fff8dc"/><g fill="none" stroke="#22242a" stroke-width="12"><path d="M30 30h54v54H30zM156 30h54v54h-54zM30 156h54v54H30z"/></g><g fill="#22242a"><path d="M49 49h16v16H49zM175 49h16v16h-16zM49 175h16v16H49z"/></g><text x="162" y="172" font-family="system-ui,sans-serif" font-size="26" font-weight="600" text-anchor="middle" fill="#22242a">示例</text><text x="162" y="204" font-family="system-ui,sans-serif" font-size="20" text-anchor="middle" fill="#5e6168">二维码</text></svg>')
writeFileSync(join(dist, '.nojekyll'), '')
