# DNSR1 前台模板开发文档

此文件会随前端构建进入 `/docs/frontend/portal-template-development.md`，方便从后台“网站配置 / 前台模板 / 开发文档”直接打开。

## 快速入口

- 模板注册表：`ruoyi-ui/src/views/dnsr1/public/templates/registry.js`
- 默认模板：`ruoyi-ui/src/views/dnsr1/public/templates/default/index.vue`
- 公共数据接口：`GET /prod-api/dnsr1/public/portal`
- 访问统计接口：`POST /prod-api/dnsr1/public/visit`

## 可调用数据

模板统一接收 `site`、`stats`、`actions`、`features`、`notices`、`templateMeta`、`preview`。

`stats` 包含：

- `registeredUsers`：注册用户总数
- `mainDomains`：可展示主域名数量
- `dnsRecords`：有效二级域名解析数量

## 新增模板

1. 新建 `ruoyi-ui/src/views/dnsr1/public/templates/{templateCode}/index.vue`。
2. 在 `registry.js` 中引入组件并添加 `{ code, name, version, component }`。
3. 后台进入“系统配置 / 网站配置 / 前台模板”，选择模板并保存。
4. 访问 `/portal` 预览；开启前台后，访问网站根路径 `/` 生效。

## 安全边界

- 不调用管理员接口。
- 不展示密钥、安全配置引用、订单明细、访问 IP 明细、用户隐私或风险证据。
- 不通过后台上传任意可执行 Vue/JS 代码。
- 模板只消费 `/dnsr1/public/portal` 返回的公共数据。

详细版本保存在项目文档：`docs/frontend/portal-template-development.md`。
