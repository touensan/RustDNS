# 用宝塔搭建白云 RustDNS

**会用宝塔面板安装 WordPress，就能装好 RustDNS。** 全程在浏览器里点，不用编译，也不用手动建站、建库。

按顺序做六步：[准备服务器](#1-准备服务器和域名) → [检查环境](#2-检查-nginx-和-mysql) → [装管理器](#3-安装-rust-站点管理器) → [导入安装包](#4-导入-rustdns-安装包) → [登录后台](#5-登录后台) → [连接 DNS 平台](#6-连接-dns-平台)

先把两个文件下载到电脑，**都不要解压**：

| 文件 | 在哪里用 |
| --- | --- |
| [rustsite.zip](https://github.com/touensan/baiyun-bt-rustsite/releases/latest/download/rustsite.zip) | Rust 站点管理器，在宝塔「软件商店」导入，只装一次 |
| [rustdns-linux-x86_64.zip](https://github.com/touensan/RustDNS/releases/latest/download/rustdns-linux-x86_64.zip) | RustDNS 安装包，在管理器里导入 |

## 1. 准备服务器和域名

**如果还没买服务器，或者手上的服务器不合适，我们极力推荐[雨云](https://www.rainyun.com/awa_?s=rustdns)。** 买云服务器时就能勾选预装宝塔，开机后从雨云控制台点「管理面板」直接进宝塔，不用自己敲命令装面板。

[![在雨云开通服务器，RustDNS 专属邀请码 awa](images/rainyun-offer.png)](https://www.rainyun.com/awa_?s=rustdns)

[前往雨云注册](https://www.rainyun.com/awa_?s=rustdns)（推广链接），邀请码 **`awa`**。注册未满 3 个月并绑定微信的用户可按[活动规则](https://www.rainyun.com/docs/platform/reward/agent)领取首月五折券，适用产品和实际折扣以结算页为准。通过推广链接注册，我们可能获得返佣。

在雨云选 **云服务器 RCS**，按下面选就行：

- **系统**　Debian 12 或 Ubuntu 22.04，x86_64，预装软件勾选 **宝塔面板**。
- **配置**　第一次搭建从 2 核、4 GB 内存、60 GB 硬盘起步。
- **网络**　选[独立公网 IPv4](https://www.rainyun.com/docs/products/rcs/manual/ip)，后面绑定域名和申请证书要用。共享 NAT 用不了 80 和 443 端口。

[雨云开机与面板图解](https://www.rainyun.com/docs/products/rcs/buy/start)

已有服务器的，对照下面检查。

**服务器**

- Linux x86_64（AMD64），不支持 ARM 和 Windows 服务器。
- 系统用 **Debian 12、Ubuntu 22.04 或更新版本**。程序需要 glibc 2.34 以上，CentOS 7、Debian 11、Ubuntu 20.04 无法运行。
- 第一次搭建可以从 2 核、4 GB 内存、60 GB 硬盘起步。管理器要求网站和数据库所在磁盘有较多空闲，建议各留 21 GB 以上。

**宝塔面板**

用宝塔 Linux 面板 13.x，以主账号登录。新服务器还没装宝塔的，按[宝塔官方教程](https://docs.bt.cn/getting-started/quick-installation-of-bt-panel)安装。

**域名**

准备一个还没建站的域名。例如想用 `dns.example.com`，就到 `example.com` 的解析页添加一条记录：

| 记录类型 | 主机记录 | 记录值 |
| --- | --- | --- |
| A | `dns` | 服务器的公网 IPv4 |

然后在云服务器的安全组和宝塔「安全」里放行 **80、443** 端口。教程里的域名和邮箱都是例子，请换成自己的。

## 2. 检查 Nginx 和 MySQL

打开宝塔「软件商店 → 已安装」，确认 **Nginx** 和 **MySQL** 都在运行。没有就在软件商店搜索安装。MySQL 推荐 8.4，也支持 8.0 和 5.7.43 及之后的 5.7。MariaDB 和远程数据库不适用。

![在软件商店查看 Nginx 和 MySQL 是否在运行](images/bt-env.png)

**先别点「添加站点」或「添加数据库」**，后面由管理器自动创建。

## 3. 安装 Rust 站点管理器

已经装过 3.x 版本的，直接看[下一步](#4-导入-rustdns-安装包)。

1. 打开「软件商店 → 第三方应用」，点 **导入插件**。
2. 选择 `rustsite.zip`，核对名称是「Rust 站点管理」，确认安装。
3. 装好后在「软件商店 → 已安装」找到它，点 **设置**。

![在第三方应用导入 rustsite.zip，再点设置](images/bt-import.png)

## 4. 导入 RustDNS 安装包

**最省事的办法**：在管理器里点 **应用市场**，找到 RustDNS，点 **在线安装**，自动下载并核对安装包，然后直接看下面的安装表单。没看到 RustDNS 就点「立即刷新」。

下载慢或连不上 GitHub 时，再用下面的手动导入。两个安装包也可以从夸克网盘下载：[管理器 rustsite.zip](https://pan.quark.cn/s/d9a378e2fe28)、[RustDNS 安装包](https://pan.quark.cn/s/aa8383c2becb)，下载后不用解压。

在管理器首页点 **快捷安装**。

![点击管理器上方的快捷安装](images/manager-home.png)

点 **选择 ZIP 文件**，选中 `rustdns-linux-x86_64.zip`。这里不要选 `rustsite.zip`，也不要选 GitHub 自动生成的 Source code。

![选择 RustDNS 安装包](images/manager-zip.png)

出现「安装 RustDNS」后，按编号填写：

![按编号填写 RustDNS 安装表单](images/manager-form.png)

| 编号 | 怎么填 |
| --- | --- |
| 1 网站域名 | 只填 `dns.example.com`，不带 `https://` 和斜杠 |
| 2 免费证书 | 勾选。域名已解析、80 和 443 已放行才能申请成功 |
| MySQL | 保持「自动创建数据库和账号（推荐）」 |
| 3 管理员账号 | 例如 `admin`，登录后台用 |
| 4 管理员邮箱 | 填自己能收信的邮箱 |
| 5 登录密码 | 12 个字符以上，先存到密码管理器里 |
| 6 确认框 | 核对安装包来自本项目发布页，再勾选 |
| 7 安装按钮 | 点「安装并开启 HTTPS」，等它完成，不要重复点 |

想核对文件有没有下载完整，点右侧「查看 ZIP 的 SHA-256」，和发布页的 [SHA256SUMS](https://github.com/touensan/RustDNS/releases/latest/download/SHA256SUMS) 对照。

看到「RustDNS 安装完成」就装好了。初始密码会自动从运行参数里移除，不用手动处理。点 **打开运营后台**。

![安装完成，点击打开运营后台](images/manager-done.png)

## 5. 登录后台

后台地址是 `https://你的域名/login`。确认地址栏显示 HTTPS，输入刚才的管理员账号、密码和图形验证码。

![RustDNS 登录页](images/site-login.png)

第一次进入会看到「开站步骤」，照着 1 到 4 做完就能使用。

![登录后的仪表盘和开站步骤](images/site-admin.png)

### 换成自己的站名和 Logo

打开「站点配置 → 网站信息」：

- **站点标题**　填自己的站名。
- **Logo 地址**　填图片网址，例如 `https://img.example.com/logo.png`，支持 SVG 和 PNG。

保存后刷新页面，首页、登录页、后台和浏览器标签的图标会一起更换。两项保持默认时，显示白云 RustDNS 动态 Logo。

![在站点配置修改站名和 Logo](images/site-settings.png)

## 6. 连接 DNS 平台

RustDNS 通过 DNS 平台的接口下发解析，例如阿里云、腾讯云、Cloudflare。调用接口需要服务器上有 **PHP 命令行 8.1 以上**。没有 PHP 时后台照常打开，只是连不上 DNS 平台。

打开宝塔左侧「终端」，在 Debian 12 或 Ubuntu 22.04 以上系统执行：

```sh
apt update && apt install -y php-cli php-curl php-mbstring php-intl php-zip php-xml
```

然后回到 Rust 站点管理器，在 RustDNS 那一行点 **重启**。打开「日志」，出现 `PHP CLI plugin preflight passed` 就可以了。用宝塔软件商店装的 PHP 也会被查找，但站点进程可能读不到 `/www/server/php`，所以优先用上面的命令。

接着在 RustDNS 后台：

1. 「DNS 管理 → DNS 供应商」点 **添加供应商**，选择平台，填入该平台的接口密钥并验证。密钥只给解析权限就够了。
2. 「DNS 管理 → 域名列表」导入主域名，设置价格。
3. 「解析管理 → 解析记录」新增一条解析，等几分钟后访问，确认能打开。

![DNS 供应商页面](images/site-dns.png)

要收费的话，在「站点配置 → 易支付」填商户信息。要实名认证，在「站点配置 → 实名认证」点「接入教程」，可选腾讯云或阿里云，有便宜的身份核对和更可靠的人脸核身两种。要发验证邮件，在「站点配置 → 邮箱」填发信账号。开放给用户前先自己各试一次。

## 更新到新版本

1. 先在宝塔备份 RustDNS 的数据库，再备份数据目录。数据目录是 `/var/lib/<站点标识>`，实际路径看管理器的「运行概况」。里面有登录签名密钥和实名信息加密密钥，要一起备份。
2. 下载新版 `rustdns-linux-x86_64.zip`，不要解压。
3. 在管理器打开 RustDNS 的「运行概况 → 更新应用」，选择新 ZIP。域名、数据库和配置会保留。

回退程序不会撤销数据库变更，所以备份一定要先做。0.1.22 到 0.1.25 都没有新增迁移。请先升级 Rust 站点管理器至 3.3.0 或更高版本。已绑定域名且健康的 HTTP 站点从 0.1.21 升级时可平滑切换，旧连接最多排空 60 秒。更早版本仍需重启。以后迁移应先加后删，新增字段要兼容旧版写入，至少等一个版本并确认回退版本已不再依赖旧字段后，才能删除或改名。

## 遇到问题

| 现象 | 怎么处理 |
| --- | --- |
| 网站已创建，等待 HTTPS | 网站和数据已保留。检查域名解析和 80、443 端口，再点「重试 HTTPS」。关掉窗口后可在列表点「继续 HTTPS」 |
| 提示域名被占用 | 换一个空闲的子域名，不要删除已有网站 |
| 提示没有快捷安装声明 | 选错了文件。请选 `rustdns-linux-x86_64.zip` |
| 启动失败，日志里有 `GLIBC_2.34 not found` | 系统太旧，换 Debian 12 或 Ubuntu 22.04 以上 |
| 连接 MySQL 失败 | 检查 MySQL 是否在运行、版本是否符合、端口是否为 3306。提示已保留新库时，先看数据库列表，别重复安装 |
| 打开是 502 | 在管理器看 RustDNS 是否运行，再看日志第一条错误。访问 `https://你的域名/ready` 显示 `dbOk: true` 表示程序正常 |
| 添加供应商时报错 | 按[第 6 步](#6-连接-dns-平台)检查 PHP，再核对密钥和权限 |

求助时请先遮住日志里的密码、密钥和域名信息。

问题反馈：[wsygxb@qq.com](mailto:wsygxb@qq.com)

<details>
<summary>微信</summary>

<img src="contact/wechat-feedback.jpg" width="240" alt="微信二维码">

</details>

---

图片说明：宝塔面板的两张图是操作示意。管理器截图使用 3.2.1 的真实界面和示例数据。登录页和后台截图来自 0.1.21 安装包在全新空数据库上的实际安装。

[返回项目首页](../README.md)
