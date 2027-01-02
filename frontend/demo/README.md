# 演示站

线上地址：https://touensan.github.io/RustDNS/

把真实前端编译成纯静态页面，接口由浏览器里的假数据回答，可以直接放在 GitHub Pages，不需要服务器。正式构建不受影响。

改前端时一起做三件事：

1. 新增或改了接口，在 `api.js` 的 `routes` 里加上对应的一条；需要新数据就写进 `data.js`，只用虚构内容。
2. 运行 `node demo/check.mjs`。有漏掉的接口会逐条列出。`npm run build:demo` 也会先做这项检查，漏了就编不过。
3. 运行 `VUE_APP_BASE_API=/prod-api VUE_APP_TITLE=RustDNS npm run build:demo`，打开改过的页面看一遍，再用 `dist-demo` 的内容替换 `gh-pages` 分支，GitHub Pages 会自动更新。

菜单、字典和版本号从数据库迁移文件与 `Cargo.toml` 读取，会自动跟着变。DNS 与证书供应商有增减时，运行 `php demo/catalog.php ../crates/rustdns-adapters/plugins > demo/catalog.json`。

默认部署在 `/RustDNS/` 子目录，换地址时设置 `DEMO_BASE`，例如 `DEMO_BASE=/`。
