<p align="center">
  <img src="frontend/public/brand/wordmark-light-once.svg" width="420" alt="白云 RustDNS">
</p>

<p align="center">用 Rust 和 MySQL 编写的开源二级域名分发与 DNS 管理系统，可以在宝塔面板里安装。</p>

<p align="center">
  <strong><a href="https://touensan.github.io/RustDNS/">在线演示</a></strong> ·
  <strong><a href="#用宝塔安装">宝塔安装图文教程</a></strong> ·
  <strong><a href="https://github.com/touensan/RustDNS/releases/latest/download/rustdns-linux-x86_64.zip">下载安装包</a></strong> ·
  <strong><a href="https://www.rainyun.com/awa_?s=rustdns">雨云服务器优惠</a></strong><br>
  <a href="docs/baota.md#遇到问题">常见问题</a> ·
  <a href="#源码构建">源码构建</a> ·
  <a href="LICENSE">MIT 许可</a>
</p>

站长导入自己的主域名，用户注册后领取二级域名，填上服务器地址就能使用。

**想先看看？** [打开在线演示](https://touensan.github.io/RustDNS/)，登录页已经填好测试账号，点一下就能进[用户中心](https://touensan.github.io/RustDNS/account/console)或[管理后台](https://touensan.github.io/RustDNS/index)。注册、充值、实名和 API 密钥也能走一遍，底部“全部页面”可以打开每一个页面。数据是虚构的，改动只留在你自己的浏览器里，可以随时还原。演示放在 GitHub Pages，国内打开可能偏慢。

![用户看到的首页](docs/images/site-home.png)

## 能做什么

- **分发二级域名**　用户自助添加 A、CNAME、TXT、MX 等解析，支持续费、到期处理和人工暂停。
- **连接 DNS 平台**　接入阿里云、腾讯云、Cloudflare 等 23 个平台，同一平台可以添加多个账号，也能沿用已有的彩虹聚合 DNS。
- **收费与积分**　按月、季、半年、年定价，支持易支付充值、积分套餐、兑换码和会员组。
- **运营管理**　公告、邮件通知、实名认证、收入统计、服务器监控、操作日志和登录日志。
- **证书与接口**　管理员可申请免费 SSL 证书。提供[开放 API](https://touensan.github.io/RustDNS/api-docs)，用户在个人中心创建密钥后，可以用程序管理解析。
- **换成自己的品牌**　默认使用白云 RustDNS 动态 Logo，可在「站点配置」改成自己的站名和图标。界面支持手机和夜间模式。

## 用宝塔安装

**会用宝塔面板安装 WordPress，就能装好 RustDNS。** 全程在浏览器里点，不用编译，也不用手动建站、建库。

### 第一步　准备服务器和域名

**如果还没买服务器，或者手上的服务器不合适，我们极力推荐[雨云](https://www.rainyun.com/awa_?s=rustdns)。** 买云服务器时就能勾选预装宝塔，开机后从雨云控制台点「管理面板」直接进宝塔，不用自己敲命令装面板。

[![在雨云开通服务器，RustDNS 专属邀请码 awa](docs/images/rainyun-offer.png)](https://www.rainyun.com/awa_?s=rustdns)

[前往雨云注册](https://www.rainyun.com/awa_?s=rustdns)（推广链接），邀请码 **`awa`**。注册未满 3 个月并绑定微信的用户可按[活动规则](https://www.rainyun.com/docs/platform/reward/agent)领取首月五折券，适用产品和实际折扣以结算页为准。通过推广链接注册，我们可能获得返佣。

在雨云选 **云服务器 RCS**，按下面选就行：

- **系统**　Debian 12 或 Ubuntu 22.04，x86_64，预装软件勾选 **宝塔面板**。
- **配置**　第一次搭建从 2 核、4 GB 内存、60 GB 硬盘起步。
- **网络**　选[独立公网 IPv4](https://www.rainyun.com/docs/products/rcs/manual/ip)，后面绑定域名和申请证书要用。共享 NAT 用不了 80 和 443 端口。

[雨云开机与面板图解](https://www.rainyun.com/docs/products/rcs/buy/start)

**已有服务器**的，确认是 x86_64，系统为 Debian 12、Ubuntu 22.04 或更新版本，装好宝塔 Linux 面板 13.x。CentOS 7、Debian 11、Ubuntu 20.04 太旧，无法运行。

再准备一个还没建站的域名，例如 `dns.example.com`。到域名解析页添加 A 记录，指向服务器公网 IPv4，并放行 **80、443** 端口。

### 第二步　检查 Nginx 和 MySQL

打开宝塔「软件商店 → 已安装」，确认两项都在运行。MySQL 推荐 8.4，也支持 8.0 和 5.7.43 以上的 5.7。先别点「添加站点」或「添加数据库」，后面会自动创建。

![在软件商店查看 Nginx 和 MySQL 是否在运行](docs/images/bt-env.png)

### 第三步　安装 Rust 站点管理器

下载 **[rustsite.zip](https://github.com/touensan/baiyun-bt-rustsite/releases/latest/download/rustsite.zip)**，不要解压。在「软件商店 → 第三方应用」点 **导入插件** 上传，装好后点 **设置**。0.1.22 需要管理器 3.3.0 或更高版本，旧管理器请先升级。满足管理器条件的站点可从 0.1.21 平滑更新。

![在第三方应用导入 rustsite.zip，再点设置](docs/images/bt-import.png)

### 第四步　安装 RustDNS

**最省事的办法**：在管理器里点 **应用市场**，找到 RustDNS，点 **在线安装**，自动下载并核对安装包，然后直接看第五步。没看到 RustDNS 就点「立即刷新」。

下载慢或连不上 GitHub 时，再用下面的手动导入。两个安装包也可以从夸克网盘下载：[管理器 rustsite.zip](https://pan.quark.cn/s/d9a378e2fe28)、[RustDNS 安装包](https://pan.quark.cn/s/aa8383c2becb)，下载后不用解压。

下载 **[rustdns-linux-x86_64.zip](https://github.com/touensan/RustDNS/releases/latest/download/rustdns-linux-x86_64.zip)**，同样不要解压。在管理器里点 **快捷安装**。

![点击管理器上方的快捷安装](docs/images/manager-home.png)

点 **选择 ZIP 文件**，选中刚下载的 `rustdns-linux-x86_64.zip`。

![选择 RustDNS 安装包](docs/images/manager-zip.png)

### 第五步　填写域名和管理员

按图上的编号填写。数据库保持「自动创建」，密码至少 12 个字符，先存好再点安装。

![按编号填写 RustDNS 安装表单](docs/images/manager-form.png)

看到「RustDNS 安装完成」，点 **打开运营后台**。

![安装完成，点击打开运营后台](docs/images/manager-done.png)

### 第六步　登录后台

后台地址是 `https://你的域名/login`，用刚才填的管理员账号和密码登录。

![RustDNS 登录页](docs/images/site-login.png)

进入后照着「开站步骤」做完 1 到 4，就可以开放给用户了。

![登录后的仪表盘和开站步骤](docs/images/site-admin.png)

站名和 Logo 在「站点配置 → 网站信息」里更换。

![在站点配置修改站名和 Logo](docs/images/site-settings.png)

### 第七步　连接 DNS 平台

连接阿里云、腾讯云、Cloudflare 等平台，需要服务器上有 PHP 命令行 8.1 以上。打开宝塔左侧「终端」执行：

```sh
apt update && apt install -y php-cli php-curl php-mbstring php-intl php-zip php-xml
```

回到 Rust 站点管理器，把 RustDNS **重启** 一次。然后在后台「DNS 管理 → DNS 供应商」点 **添加供应商**，填入平台的接口密钥，再到「域名列表」导入主域名。

![DNS 供应商页面](docs/images/site-dns.png)

**装的时候遇到问题？** [查看常见问题、更新和备份方法](docs/baota.md#遇到问题)

## 运行参数

RustSite 安装包包含 Linux x86_64 服务端、前端静态文件和 [安装清单](packaging/rustsite.json)。使用支持 schema 1 的管理器 3.0.0 或更新版本。首次安装请创建专用的空 MySQL 数据库，并确保应用账号有建表、索引和数据读写权限。已安装的 RustDNS 实例启动时会检查并执行内置迁移。升级前请备份数据库、持久化目录及外置密钥，并保存可恢复的旧版本。旧系统数据需在隔离环境中另行迁移。

| 配置 | 用途 |
| --- | --- |
| `RUSTDNS_DB_HOST`、`RUSTDNS_DB_PORT`、`RUSTDNS_DB_NAME`、`RUSTDNS_DB_USER`、`RUSTDNS_DB_PASSWORD` | MySQL 连接。也可通过 `DATABASE_URL` 提供 |
| `RUSTDNS_ADMIN_USERNAME`、`RUSTDNS_ADMIN_EMAIL`、`RUSTDNS_ADMIN_PASSWORD` | 首次初始化管理员。默认账号为 `admin`，密码长度 8 至 72 字节。安装成功后移除这些一次性值 |
| `RUSTDNS_ORIGIN` | 公开主站的完整来源地址，用于按 Host 分站。部署时务必设置 |
| `HOST`、`PORT` | 监听地址和端口。建议保留回环监听并由反向代理终止 TLS |
| `PUBLIC_DIR`、`DATA_DIR` | 分别指向只读前端目录和持久化可写目录。数据目录包含会话签名密钥，须与公开目录分离 |
| `RUSTDNS_REALNAME_KEYRING` | 可选。实名信息加密密钥的外置文件路径，仅允许文件所有者读取。不设置时自动生成在 `DATA_DIR/secrets/realname.key`，备份时要和数据库一起保存 |
| `RUSTDNS_WORKER_ENABLED` | 默认开启后台任务。在隔离迁移、回放或只读检查期间设置为 `false` |

通过服务管理器注入敏感值。首次启动后检查 `GET /ready`，再访问 `/login` 登录。只信任明确配置的反向代理，代理应覆盖客户端传入的转发头。避免将项目根目录、密钥或业务数据暴露给 Web 服务器。

### DNS 服务商与证书

已有彩虹聚合 DNS 的站点可沿用原接口。使用内嵌兼容插件时，无需另建网站或启动 PHP-FPM。安装包不含 PHP 运行时。安装前请在站点服务账号可访问的位置准备 PHP CLI 8.1 或更高版本、GNU timeout 和 curl、openssl、mbstring、intl、zip、DOM、SimpleXML 扩展。

首次安装和每次重启时，RustDNS 依次查找 `/opt/rustdns-cli/php`、`/usr/bin/php`、宝塔 PHP 8.4 至 8.1 的 `bin/php` 和 `/usr/local/bin/php`，检测第一个存在的文件。宝塔可能隔离站点进程对 /www 的访问。启动日志出现 `PHP CLI plugin preflight passed` 表示检测通过。检测失败时基础服务仍可启动，请检查服务账号的目录权限及 CLI 扩展后重启。

在「DNS 管理 → DNS 供应商」验证并保存账号，再到域名列表勾选导入。同一家 DNS 供应商可重复添加，按账户名称选择导入来源。请使用最小权限凭据，限制数据库和备份的读取权限，插件凭据和证书私钥在数据库内没有额外加密。申请证书后按提示手动添加验证记录，验证通过后下载证书。仅平台管理员可以申请和下载证书。请勿分发主域名的通配符私钥。

## 源码构建

在全新的 Linux x86_64 Git 工作区或解压后的发行源码包目录中使用 Rust 1.98.1、Node 16.20.2、npm 8.19.4、Python 3.10+、GNU coreutils 和 C 链接工具（Git 仅在从仓库检出构建时需要）。旧版 Vue 工具链仅用于隔离编译。服务运行时无需 Node。仓库与源码包包含 frontend 源码、锁文件与第三方声明。

```sh
bash packaging/build.sh
cd release
sha256sum -c SHA256SUMS
```

为兼容更新前已打开的页面，构建脚本会用 curl 下载并核验 0.1.21 正式包，只补齐新版缺少的哈希脚本。离线构建可用 `RUSTDNS_PREVIOUS_ZIP` 指定源码目录外的该版本安装包。

脚本按 Git 索引（或无 `.git` 时的已审核源码文件树）复制已审核文件，分别构建后端和前端，执行 Rust 测试及许可审计，输出安装包、校验和和 audit.json。已有 release 目录时停止。

在 RustSite 中上传校验后的 ZIP，选择网站和专用空库，设置管理员、邮箱和强密码。首次安装后检查 /ready、登录和站点域名。升级时保留旧包，通过更新应用选择更高版本。失败时先停写并回退程序，数据库与持久化文件须按对应快照恢复。旧站导入参见[迁移范围与回退](packaging/migration/README.md)。

### 在线演示

演示站用同一份前端源码编译，接口由浏览器里的示例数据回答，不需要服务器，正式安装包里不带这部分代码。修改前端或接口后请同步更新，做法见 [frontend/demo/README.md](frontend/demo/README.md)。

### 旧站兼容与批量操作

0.1.3 增加组织、角色成员、租户会员、公告、监控日志、文件下载和表格接口。升级前请在隔离副本中验证实际角色权限。在线幻影导入保持关闭，网页不接收旧库凭据。[离线迁移工具](packaging/migration/README.md)只支持文档列出的源表结构，其他结构须先离线转换并对账。

平台管理员可在用户管理下载模板，填写第一张工作表后上传 XLS 或 XLSX。每批最多 200 人，部门编号可留空，登录名称和用户名称必填。新用户分配普通角色；`sys.user.initPassword` 未配置或长度不在 8 至 72 字节范围内时使用随机密码，需逐个重置后登录。覆盖更新保留部门、角色、密码及未提供或留空的可选字段（不会误清空邮箱/手机号或误重新启用停用账号），不允许修改管理员、授权用户或其他租户。任一行失败会回滚整批。导出使用 XLSX 文本单元格，每次最多一万条，不导出密码哈希、实名证件或日志请求正文；系统参数导出默认仅明文导出白名单内的非敏感显示项，其余参数值统一脱敏为 `***`。

## 许可与发布审计

RustDNS 新代码采用 [MIT 许可](LICENSE)。[第三方声明](packaging/THIRD_PARTY_NOTICES.md) 记录上游许可。前端改编自 RuoYi-Vue，第三方组件、字体和图片沿用各自许可。白云 RustDNS 名称与 Logo 由 whiteyun 提供，随本软件使用，站长可在后台更换。仅在具备分发权时随包提供这些资源。

发布前审核 Git 索引与实际交付快照。源码检查读取以 NUL 分隔的相对路径和对应的工作区文件，应先确认工作区与暂存区内容一致。

```sh
git diff --exit-code
git ls-files -z | python3 -B packaging/audit_release.py --source-only --report ../source-audit.json
```

在独立、只含已审核源文件的构建目录中执行发行审计。Cargo 缓存必须对应锁文件和本次构建目标，前端锁文件旁须有还原好的 `node_modules`。将输出文件放到源码目录外。

```sh
python3 -B packaging/audit_release.py --public-dir ../ui/dist \
  --npm-lock ../ui/package-lock.json --report ../audit.json --notices ../NOTICES.md
```

检查报告中的来源哈希、依赖许可表达式、缺失文本和外部主机。脚本扫描常见凭据格式与受限地址，人工复核动态拼接地址、二进制、图片、字体和构建时注入的依赖。解决所有待审项后，将合并声明作为 `package_zip.py` 的 `--notices` 输入。分发前核验安装包清单、校验和、安装及回滚行为。

问题反馈：[wsygxb@qq.com](mailto:wsygxb@qq.com)

<details>
<summary>微信</summary>

<img src="docs/contact/wechat-feedback.jpg" width="240" alt="微信二维码">

</details>
