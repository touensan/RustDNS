# 演示站

线上地址：https://touensan.github.io/RustDNS/

把真实前端编译成纯静态页面，接口由浏览器里的假数据回答，可以直接放在 GitHub Pages，不需要服务器。正式构建不受影响。

打开后是未登录状态。登录页会填好测试账号，`admin` 是管理员，`demo` 是普通用户，密码随意。注册、找回密码、充值、实名认证和兑换码也都填好了示例内容，直接点就能走完。底部“全部页面”列出每一个页面，点一下会切换到对应身份再打开。

访客的改动存在自己的浏览器里，一天后或点“还原演示数据”后重来。演示数据更新时，旧的存档会自动作废。

改前端时一起做这几件事：

1. 新增或改了接口，在 `api.js` 的 `routes` 里加上对应的一条；需要新数据就写进 `data.js`，只用虚构内容。
2. 新页面如果不在菜单里，加进 `install.js` 的 `directory()`；新表单要自动填好，加进 `FIELDS`。
3. 运行 `node demo/check.mjs`。有漏掉的接口会逐条列出。`npm run build:demo` 也会先做这项检查，漏了就编不过。
4. 运行 `VUE_APP_BASE_API=/prod-api VUE_APP_TITLE=RustDNS npm run build:demo`，打开改过的页面看一遍，再用 `dist-demo` 的内容替换 `gh-pages` 分支，GitHub Pages 会自动更新。

菜单、字典和版本号从数据库迁移文件与 `Cargo.toml` 读取，会自动跟着变。DNS 与证书供应商有增减时，运行 `php demo/catalog.php ../crates/rustdns-adapters/plugins > demo/catalog.json`。

默认部署在 `/RustDNS/` 子目录，换地址时设置 `DEMO_BASE`，例如 `DEMO_BASE=/`。
