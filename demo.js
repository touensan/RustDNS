(()=>{
const MENUS=[{"name":"System1","path":"/system","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"系统管理","icon":"#","noCache":false},"children":[{"name":"User100","path":"user","hidden":false,"component":"system/user/index","meta":{"title":"用户管理","icon":"#","noCache":false}},{"name":"Role101","path":"role","hidden":false,"component":"system/role/index","meta":{"title":"角色管理","icon":"#","noCache":false}},{"name":"Menu102","path":"menu","hidden":false,"component":"system/menu/index","meta":{"title":"菜单管理","icon":"#","noCache":false}},{"name":"Dept103","path":"dept","hidden":false,"component":"system/dept/index","meta":{"title":"部门管理","icon":"#","noCache":false}},{"name":"Post104","path":"post","hidden":false,"component":"system/post/index","meta":{"title":"岗位管理","icon":"#","noCache":false}},{"name":"Dict105","path":"dict","hidden":false,"component":"system/dict/index","meta":{"title":"字典管理","icon":"#","noCache":false}},{"name":"Config106","path":"config","hidden":false,"component":"system/config/index","meta":{"title":"参数设置","icon":"#","noCache":false}}]},{"name":"Monitor2","path":"/monitor","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"系统监控","icon":"#","noCache":false},"children":[{"name":"Online109","path":"online","hidden":false,"component":"monitor/online/index","meta":{"title":"在线用户","icon":"#","noCache":false}},{"name":"Server110","path":"server","hidden":false,"component":"monitor/server/index","meta":{"title":"服务监控","icon":"#","noCache":false}},{"name":"Job3302","path":"job","hidden":false,"component":"monitor/job/index","meta":{"title":"定时任务","icon":"#","noCache":false}}]},{"name":"Logs3090","path":"/logs","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"日志管理","icon":"#","noCache":false},"children":[{"name":"Operlog3092","path":"operlog","hidden":false,"component":"monitor/operlog/index","meta":{"title":"操作日志","icon":"#","noCache":false}},{"name":"Logininfor3093","path":"logininfor","hidden":false,"component":"monitor/logininfor/index","meta":{"title":"登录日志","icon":"#","noCache":false}}]},{"name":"Dns-config3060","path":"/dns-config","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"域名管理","icon":"#","noCache":false},"children":[{"name":"Domain-list3061","path":"domain-list","hidden":false,"component":"dnsr1/domain/index","meta":{"title":"域名列表","icon":"#","noCache":false}},{"name":"Record-type3063","path":"record-type","hidden":false,"component":"dnsr1/domain/recordType","meta":{"title":"记录类型","icon":"#","noCache":false}},{"name":"Domain-plan3064","path":"domain-plan","hidden":false,"component":"dnsr1/domain/plan","meta":{"title":"解析套餐","icon":"#","noCache":false}},{"name":"Domain-tag2410","path":"domain-tag","hidden":false,"component":"dnsr1/domain/tag","meta":{"title":"域名标签","icon":"#","noCache":false}}]},{"name":"Record-admin3070","path":"/record-admin","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"解析管理","icon":"#","noCache":false},"children":[{"name":"Record-list3071","path":"record-list","hidden":false,"component":"dnsr1/domain/record","query":"{\"tab\":\"active\"}","meta":{"title":"解析记录","icon":"#","noCache":false}},{"name":"Deleted-records3072","path":"deleted-records","hidden":false,"component":"dnsr1/domain/record","query":"{\"tab\":\"deleted\"}","meta":{"title":"已删除记录","icon":"#","noCache":false}}]},{"name":"Users3040","path":"/users","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"用户管理","icon":"#","noCache":false},"children":[{"name":"List3041","path":"list","hidden":false,"component":"dnsr1/profile/index","meta":{"title":"用户列表","icon":"#","noCache":false}},{"name":"Member-group3081","path":"member-group","hidden":false,"component":"dnsr1/member/group","meta":{"title":"会员组","icon":"#","noCache":false}}]},{"name":"Messages3110","path":"/messages","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"消息公告","icon":"#","noCache":false},"children":[{"name":"Notice3112","path":"notice","hidden":false,"component":"system/notice/index","meta":{"title":"通知公告","icon":"#","noCache":false}}]},{"name":"Account2300","path":"/account","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"个人中心","icon":"#","noCache":false},"children":[{"name":"Console2301","path":"console","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"dashboard\"}","meta":{"title":"控制台","icon":"#","noCache":false}},{"name":"Records2302","path":"records","hidden":false,"component":"ParentView","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"解析管理","icon":"#","noCache":false},"children":[{"name":"Domains2309","path":"domains","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"domains\"}","meta":{"title":"可用域名","icon":"#","noCache":false}},{"name":"List2310","path":"list","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"records\"}","meta":{"title":"我的解析","icon":"#","noCache":false}}]},{"name":"Notifications2305","path":"notifications","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"message\"}","meta":{"title":"消息通知","icon":"#","noCache":false}},{"name":"Profile2307","path":"profile","hidden":false,"component":"system/user/profile/index","meta":{"title":"个人资料","icon":"#","noCache":false}},{"name":"Points2311","path":"points","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"recharge\"}","meta":{"title":"购买积分","icon":"#","noCache":false}},{"name":"Ledger2312","path":"ledger","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"ledger\"}","meta":{"title":"使用记录","icon":"#","noCache":false}},{"name":"Rewards2313","path":"rewards","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"rewards\"}","meta":{"title":"兑换中心","icon":"#","noCache":false}},{"name":"Realname2314","path":"realname","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"realname\"}","meta":{"title":"实名认证","icon":"#","noCache":false}}]},{"name":"Finance3200","path":"/finance","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"资金管理","icon":"#","noCache":false},"children":[{"name":"Ledger3201","path":"ledger","hidden":false,"component":"dnsr1/points/ledger","meta":{"title":"积分流水","icon":"#","noCache":false}},{"name":"Packages3202","path":"packages","hidden":false,"component":"dnsr1/payment/package","meta":{"title":"积分套餐","icon":"#","noCache":false}},{"name":"Orders3203","path":"orders","hidden":false,"component":"dnsr1/payment/order","meta":{"title":"支付订单","icon":"#","noCache":false}},{"name":"Codes3204","path":"codes","hidden":false,"component":"dnsr1/exchange/index","meta":{"title":"兑换码","icon":"#","noCache":false}},{"name":"Identity3205","path":"identity","hidden":false,"component":"dnsr1/realname/config","meta":{"title":"实名认证配置","icon":"#","noCache":false}},{"name":"Settings3206","path":"settings","hidden":false,"component":"dnsr1/config/site","query":"{\"tab\":\"epay\"}","meta":{"title":"站点配置","icon":"#","noCache":false}}]},{"name":"Operations3300","path":"/operations","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"站点运营","icon":"#","noCache":false},"children":[]}],USER_MENUS=[{"name":"Account2300","path":"/account","hidden":false,"component":"Layout","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"个人中心","icon":"#","noCache":false},"children":[{"name":"Console2301","path":"console","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"dashboard\"}","meta":{"title":"控制台","icon":"#","noCache":false}},{"name":"Records2302","path":"records","hidden":false,"component":"ParentView","alwaysShow":true,"redirect":"noRedirect","meta":{"title":"解析管理","icon":"#","noCache":false},"children":[{"name":"Domains2309","path":"domains","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"domains\"}","meta":{"title":"可用域名","icon":"#","noCache":false}},{"name":"List2310","path":"list","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"records\"}","meta":{"title":"我的解析","icon":"#","noCache":false}}]},{"name":"Notifications2305","path":"notifications","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"message\"}","meta":{"title":"消息通知","icon":"#","noCache":false}},{"name":"Profile2307","path":"profile","hidden":false,"component":"system/user/profile/index","meta":{"title":"个人资料","icon":"#","noCache":false}},{"name":"Points2311","path":"points","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"recharge\"}","meta":{"title":"购买积分","icon":"#","noCache":false}},{"name":"Ledger2312","path":"ledger","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"ledger\"}","meta":{"title":"使用记录","icon":"#","noCache":false}},{"name":"Rewards2313","path":"rewards","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"rewards\"}","meta":{"title":"兑换中心","icon":"#","noCache":false}},{"name":"Realname2314","path":"realname","hidden":false,"component":"dnsr1/center/index","query":"{\"tab\":\"realname\"}","meta":{"title":"实名认证","icon":"#","noCache":false}}]}],USER_PERMS=[],SPARE=["/system/user","/system/menu","/system/dept","/system/post","/system/dict","/system/config","/monitor/server","/monitor/job"],DICTS=[{"dictCode":1,"dictType":"sys_user_sex","dictSort":0,"dictValue":"0","dictLabel":"男","status":"0","listClass":"default"},{"dictCode":2,"dictType":"sys_user_sex","dictSort":1,"dictValue":"1","dictLabel":"女","status":"0","listClass":"default"},{"dictCode":3,"dictType":"sys_user_sex","dictSort":2,"dictValue":"2","dictLabel":"未知","status":"0","listClass":"default"},{"dictCode":4,"dictType":"sys_show_hide","dictSort":0,"dictValue":"0","dictLabel":"显示","status":"0","listClass":"default"},{"dictCode":5,"dictType":"sys_show_hide","dictSort":1,"dictValue":"1","dictLabel":"隐藏","status":"0","listClass":"default"},{"dictCode":6,"dictType":"sys_normal_disable","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":7,"dictType":"sys_normal_disable","dictSort":1,"dictValue":"1","dictLabel":"停用","status":"0","listClass":"default"},{"dictCode":8,"dictType":"sys_job_status","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":9,"dictType":"sys_job_status","dictSort":1,"dictValue":"1","dictLabel":"暂停","status":"0","listClass":"default"},{"dictCode":10,"dictType":"sys_notice_status","dictSort":0,"dictValue":"0","dictLabel":"正常","status":"0","listClass":"default"},{"dictCode":11,"dictType":"sys_notice_status","dictSort":1,"dictValue":"1","dictLabel":"关闭","status":"0","listClass":"default"},{"dictCode":12,"dictType":"sys_common_status","dictSort":0,"dictValue":"0","dictLabel":"成功","status":"0","listClass":"default"},{"dictCode":13,"dictType":"sys_common_status","dictSort":1,"dictValue":"1","dictLabel":"失败","status":"0","listClass":"default"},{"dictCode":14,"dictType":"sys_yes_no","dictSort":0,"dictValue":"Y","dictLabel":"是","status":"0","listClass":"default"},{"dictCode":15,"dictType":"sys_yes_no","dictSort":1,"dictValue":"N","dictLabel":"否","status":"0","listClass":"default"},{"dictCode":16,"dictType":"sys_notice_type","dictSort":0,"dictValue":"1","dictLabel":"通知","status":"0","listClass":"default"},{"dictCode":17,"dictType":"sys_notice_type","dictSort":1,"dictValue":"2","dictLabel":"公告","status":"0","listClass":"default"},{"dictCode":18,"dictType":"sys_oper_type","dictSort":0,"dictValue":"0","dictLabel":"其它","status":"0","listClass":"default"},{"dictCode":19,"dictType":"sys_oper_type","dictSort":1,"dictValue":"1","dictLabel":"新增","status":"0","listClass":"default"},{"dictCode":20,"dictType":"sys_oper_type","dictSort":2,"dictValue":"2","dictLabel":"修改","status":"0","listClass":"default"},{"dictCode":21,"dictType":"sys_oper_type","dictSort":3,"dictValue":"3","dictLabel":"删除","status":"0","listClass":"default"},{"dictCode":22,"dictType":"sys_oper_type","dictSort":4,"dictValue":"4","dictLabel":"授权","status":"0","listClass":"default"},{"dictCode":23,"dictType":"sys_oper_type","dictSort":5,"dictValue":"5","dictLabel":"导出","status":"0","listClass":"default"},{"dictCode":24,"dictType":"sys_oper_type","dictSort":6,"dictValue":"6","dictLabel":"导入","status":"0","listClass":"default"},{"dictCode":25,"dictType":"sys_oper_type","dictSort":7,"dictValue":"7","dictLabel":"强退","status":"0","listClass":"default"},{"dictCode":26,"dictType":"sys_oper_type","dictSort":8,"dictValue":"8","dictLabel":"其他操作","status":"0","listClass":"default"},{"dictCode":27,"dictType":"sys_oper_type","dictSort":9,"dictValue":"9","dictLabel":"清空","status":"0","listClass":"default"},{"dictCode":28,"dictType":"sys_job_group","dictSort":0,"dictValue":"DEFAULT","dictLabel":"默认","status":"0","listClass":"default"},{"dictCode":29,"dictType":"sys_job_group","dictSort":1,"dictValue":"SYSTEM","dictLabel":"系统","status":"0","listClass":"default"}],VERSION="0.1.25",ROOT="/RustDNS/",BUILD="e7f9f2a081",CATALOG={"dns":{"aliyun":{"name":"阿里云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}}]},"dnspod":{"name":"腾讯云","fields":[{"key":"SecretId","name":"SecretId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"SecretKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"huawei":{"name":"华为云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"baidu":{"name":"百度云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"west":{"name":"西部数码","fields":[{"key":"username","name":"用户名","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"api_password","name":"API密码","type":"input","required":true,"hint":"","value":"","options":{}}]},"huoshan":{"name":"火山引擎","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"jdcloud":{"name":"京东云","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}}]},"dnsla":{"name":"DNSLA","fields":[{"key":"apiid","name":"APIID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apisecret","name":"API密钥","type":"input","required":true,"hint":"","value":"","options":{}}]},"qingcloud":{"name":"青云","fields":[{"key":"access_key_id","name":"Access Key ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"secret_access_key","name":"Secret Access Key","type":"input","required":true,"hint":"","value":"","options":{}}]},"bt":{"name":"宝塔域名","fields":[{"key":"AccessKey","name":"Access Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"Secret Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccountID","name":"Account ID","type":"input","required":true,"hint":"","value":"","options":{}}]},"cloudflare":{"name":"Cloudflare","fields":[{"key":"email","name":"邮箱地址","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API密钥/令牌","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"auth","name":"认证方式","type":"radio","required":false,"hint":"","value":"0","options":{"0":"API密钥","1":"API令牌"}}]},"aws":{"name":"AWS Route 53","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretAccessKey","name":"SecretAccessKey","type":"input","required":true,"hint":"","value":"","options":{}}]},"namesilo":{"name":"NameSilo","fields":[{"key":"username","name":"账户名","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"","value":"","options":{}}]},"henet":{"name":"HE DNS","fields":[{"key":"username","name":"用户名/邮箱","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"password","name":"密码","type":"input","required":true,"hint":"","value":"","options":{}}]},"spaceship":{"name":"Spaceship","fields":[{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apisecret","name":"API Secret","type":"input","required":true,"hint":"","value":"","options":{}}]},"powerdns":{"name":"PowerDNS","fields":[{"key":"ip","name":"IP地址","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"port","name":"端口","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"apikey","name":"API KEY","type":"input","required":true,"hint":"","value":"","options":{}}]},"technitium":{"name":"Technitium","fields":[{"key":"url","name":"Server URL","type":"input","required":true,"hint":"http://127.0.0.1:5380","value":"","options":{}},{"key":"token","name":"API Token","type":"input","required":true,"hint":"","value":"","options":{}}]},"aliyunesa":{"name":"阿里云ESA","fields":[{"key":"AccessKeyId","name":"AccessKeyId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"AccessKeySecret","name":"AccessKeySecret","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"region","name":"API接入点","type":"select","required":true,"hint":"","value":"cn-hangzhou","options":{"0":{"value":"cn-hangzhou","label":"中国内地"},"1":{"value":"ap-southeast-1","label":"非中国内地"}}}]},"tencenteo":{"name":"腾讯云EO","fields":[{"key":"SecretId","name":"SecretId","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"SecretKey","name":"SecretKey","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"site_type","name":"API接入点","type":"select","required":true,"hint":"","value":"cn","options":{"0":{"value":"cn","label":"中国内地"},"1":{"value":"intl","label":"非中国内地"}}}]},"dnsmgr":{"name":"同系统对接","fields":[{"key":"base_url","name":"站点地址","type":"input","required":true,"hint":"例如：https://dns.example.com","value":"","options":{}},{"key":"uid","name":"用户 ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"key","name":"API 密钥","type":"input","required":true,"hint":"","value":"","options":{}}]},"goedge":{"name":"GoEdge智能DNS","fields":[{"key":"base_url","name":"API节点地址","type":"input","required":true,"hint":"例如：https://api.example.com:8004","value":"","options":{}},{"key":"accessKeyId","name":"AccessKey ID","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"accessKey","name":"AccessKey","type":"input","required":true,"hint":"","value":"","options":{}},{"key":"type","name":"AccessKey类型","type":"radio","required":false,"hint":"","value":"admin","options":{"admin":"管理员","user":"用户"}},{"key":"nsClusterId","name":"DNS集群ID","type":"input","required":true,"hint":"例如：1","value":"","options":{}},{"key":"userId","name":"GoEdge用户ID（可选）","type":"input","required":false,"hint":"留空表示不指定用户","value":"","options":{}}]},"dynv6":{"name":"dynv6","fields":[{"key":"token","name":"API Token","type":"input","required":true,"hint":"","value":"","options":{}}]},"dynadot":{"name":"Dynadot","fields":[{"key":"username","name":"账户名","type":"input","required":true,"hint":"自定义标识，用于区分多个账户","value":"","options":{}},{"key":"apikey","name":"API Key","type":"input","required":true,"hint":"Dynadot API 生产密钥","value":"","options":{}}]}},"cert":{"huoshan":{"name":"火山引擎","fields":[]},"letsencrypt":{"name":"Let's Encrypt","fields":[]},"zerossl":{"name":"ZeroSSL","fields":[]},"google":{"name":"Google SSL","fields":[]},"litessl":{"name":"LiteSSL","fields":[]},"tencent":{"name":"腾讯云免费SSL","fields":[]},"aliyun":{"name":"阿里云免费SSL","fields":[]},"ucloud":{"name":"UCloud免费SSL","fields":[]},"customacme":{"name":"自定义ACME","fields":[]}}}
// 演示站的虚构数据。IP 用文档保留段，域名与邮箱用 example，不要放真实客户资料。
// 1 号是管理员 admin，2 号是普通用户 demo，登录页会自动填好这两个账号。
const DAY = 86400000
const HOUR = 3600000
const NOW = Date.now()
// 与正式接口一致，时间文本都是北京时间
const stamp = ms => new Date(ms + 8 * HOUR).toISOString().slice(0, 19).replace('T', ' ')
const ago = hours => stamp(NOW - hours * HOUR)
const ahead = days => stamp(NOW + days * DAY)

function seed() {
  const names = [['admin', '演示管理员'], ['demo', '演示用户'], ['linzhou', '林舟'], ['island', '小屿工作室'], ['mochen', '陈墨'], ['north', '北辰网络'], ['zhoun', '周宁'], ['axia', '阿夏'], ['qinghe', '青禾科技'], ['mubai', '木白'], ['river', '江河'], ['cedar', '蓝杉'], ['nanfeng', '南风游戏'],
    ['yuan', '小圆'], ['stone', '石头笔记'], ['maple', '枫叶设计'], ['luming', '鹿鸣'], ['harbor', '海港摄影'], ['tang', '唐唐'], ['bamboo', '竹影书屋'], ['sunny', '晴天社区'], ['xingye', '星野'], ['orange', '橘子软件'], ['lake', '湖畔民宿']]
  const groups = [['普通会员', 0, 1, 20], ['高级会员', 100, .9, 100], ['合作伙伴', 500, .8, 500]].map(([groupName, lowestPoints, discountRate, maxRecords], i) => ({
    id: i + 1, groupName, lowestPoints, soldPoints: lowestPoints, discountRate, maxRecords, requireRealName: 0, defaultFlag: i ? 0 : 1, status: '0', sortOrder: i, remark: '',
  }))
  const users = names.map(([userName, nickName], i) => {
    const g = groups[i === 1 ? 0 : i % 5 === 4 ? 2 : i % 3 === 1 ? 1 : 0], verified = i === 1 || i % 4 === 3 ? 0 : 1
    return {
      id: i + 1, userId: i + 1, userName, nickName, email: userName + '@example.com', phonenumber: '', sex: '2', avatar: '', status: '0', accountStatus: i === 9 ? '1' : '0', realnameStatus: verified,
      realNameMasked: verified ? nickName[0] + '*' : '', idcardMasked: verified ? '110***********0000' : '', memberGroupId: g.id, memberGroupName: g.groupName, pointBalance: 0, userCategory: '注册用户',
      phoneAuthStatus: 0, remark: '', createTime: ago((180 - i * 6) * 24), loginDate: ago(i * 5 + 1), loginIp: '192.0.2.' + (30 + i), deptId: 100, dept: { deptId: 100, deptName: '总部' }, roles: [], admin: !i, newUserGuideDismissed: 1,
    }
  })
  const tags = [['备案', 'filed', '访问'], ['短域名', 'short', '特点'], ['国际', 'global', '特点'], ['推荐', 'hot', '推荐']].map(([tagName, tagCode, tagType], i) => ({ id: i + 1, tagName, tagCode, tagType, status: '0', sortOrder: i, remark: '' }))
  const domains = [
    ['example.com', 0, 12, 0, '推荐首选，适合网站与接口'], ['example.net', 0, 10, 1, '备案域名，国内访问友好'], ['example.org', 1, 6, 0, '适合个人项目和测试'],
    ['demo.example', 1, 5, 0, '短后缀，便于记忆'], ['lab.example', 1, 3, 0, '开发测试专用'], ['cloud.example', 2, 15, 1, '企业备案域名'], ['blog.example', 1, 4, 0, '适合博客和作品集'], ['home.example', 1, 4, 0, '家用设备远程访问'], ['old.example', 1, 2, 0, '已停止新建'],
  ].map(([domainName, filingType, monthlyPoints, realname, remark], i, all) => ({
    id: i + 1, domainName, providerType: 0, providerCode: ['cloudflare', 'aliyun', 'dnspod'][i % 3], aggregateDomainId: String(4700 + i), groupId: 0, groupName: '全部会员组', filingType, filingNumber: filingType === 1 ? '' : '示例备案 ' + (20270001 + i) + ' 号',
    filingSubject: filingType === 1 ? '' : '示例主体', filingCloudProvider: filingType === 1 ? '' : '示例云', filingApprovalDate: '', requireRealName: realname, riskDetectionEnabled: 0, reviewEnabled: 0, hiddenStatus: i === all.length - 1 ? 1 : 0, shared: 1,
    wxStatus: i === 4 ? 2 : 0, wxWeight: String(9 - i), qqStatus: 0, status: 0, sortOrder: i, priceMode: 'CUSTOM', discountTemplateId: 0, basePoints: monthlyPoints, monthlyPoints, quarterlyPoints: Math.round(monthlyPoints * 2.8),
    semiannualPoints: Math.round(monthlyPoints * 5.4), yearlyPoints: monthlyPoints * 10, tags: tags.filter((_, t) => (i + t) % 3 === 0), tagList: [], remark, createTime: ago((150 - i * 9) * 24),
  }))
  const plans = domains.flatMap((d, i) => [['月付', 30, d.monthlyPoints], ['季付', 90, d.quarterlyPoints], ['半年付', 180, d.semiannualPoints], ['年付', 365, d.yearlyPoints]].map(([planName, days, p], j) => ({
    id: i * 4 + j + 1, domainId: d.id, domainName: d.domainName, planName, days, soldPoints: p, renewalPoints: p, lowestPoints: 0, merchantPoints: 0, reviewStatus: 0, status: '0', sortOrder: j, remark: '',
  })))
  const record = ([hostRecord, d, recordType, recordValue, u, left, extra], i) => {
    const plan = plans.find(p => p.domainId === d && p.days >= left), dom = domains[d - 1], user = users[u - 1]
    return {
      id: 1001 + i, userId: u, userName: user.userName, nickName: user.nickName, email: user.email, accountStatus: user.accountStatus, memberGroupName: user.memberGroupName, domainId: d, domainName: dom.domainName, hostRecord, fqdn: hostRecord + '.' + dom.domainName,
      recordType, recordValue, ttl: 600, planId: plan.id, planName: plan.planName, paymentType: 'POINTS', validityCycle: plan.planName, expireTime: ahead(left), status: left < 0 ? 2 : 0, syncStatus: 'SUCCESS', syncError: '', pauseReason: '', sslEnabled: 0, sslStatus: '', forceHttps: 0,
      reviewEnabled: 0, riskDetectionEnabled: 0, remark: '', createTime: ago(700 - i * 13), updateTime: ago(i * 7 + 2), ...extra,
    }
  }
  const others = ['shop', 'studio', 'note', 'cdn', 'play', 'map', 'docs', 'wiki', 'photo', 'music', 'forum', 'nas', 'code', 'food', 'travel', 'book', 'menu', 'chat', 'class', 'art', 'pet', 'bike', 'radio', 'tea', 'film', 'garden', 'room', 'mail']
    .map((host, i) => [host, 1 + i * 3 % 8, i % 4 === 3 ? 'CNAME' : 'A', i % 4 === 3 ? 'site' + i + '.example.net' : '203.0.113.' + (10 + i), 3 + i * 5 % 22, [60, 120, 14, 300, 90, 27, 200, 45][i % 8]])
  const records = [
    ['www', 1, 'A', '192.0.2.10', 2, 82], ['blog', 7, 'CNAME', 'pages.example.net', 2, 21], ['api', 3, 'A', '198.51.100.8', 2, 6], ['nas', 8, 'AAAA', '2001:db8::10', 2, 45], ['img', 1, 'CNAME', 'cdn.example.net', 2, 240],
    ['old', 3, 'A', '198.51.100.9', 2, -3], ['test', 5, 'A', '198.51.100.12', 2, 12, { status: 1, pauseReason: '用户暂停' }], ['verify', 1, 'TXT', 'site-verification=demo', 2, 82],
    ['www', 2, 'A', '192.0.2.20', 1, 300], ['status', 3, 'A', '192.0.2.21', 1, 26], ['git', 1, 'A', '192.0.2.22', 1, 75],
    ['home', 3, 'A', '198.51.100.78', 10, 12, { status: 1, pauseReason: '账号已停用' }], ['mail', 6, 'A', '192.0.2.60', 11, 75, { syncStatus: 'FAILED', syncError: '上游接口暂时无响应，请稍后重试同步' }],
    ...others,
  ].map(record)
  const deleted = [['legacy', 3, 'A', '198.51.100.90', 7, 5], ['tmp', 5, 'CNAME', 'site.example.com', 5, 9], ['party', 4, 'A', '198.51.100.91', 14, 3], ['beta', 1, 'A', '198.51.100.92', 2, 17], ['demo2', 7, 'CNAME', 'pages.example.com', 19, 8]]
    .map((r, i) => ({ ...record(r, 50 + i), createTime: ago(600 - i * 20), deletedTime: ago(30 + i * 40), delFlag: '2', reason: i % 2 ? '到期未续费' : '用户删除' }))

  const packages = [[10, 10], [30, 32], [70, 80], [200, 240], [500, 640]].map(([amount, points], i) => ({ id: i + 1, packageName: amount + ' 元档', packageType: 'NORMAL', amount, points, bonusPoints: points - amount, visibleToUser: 1, status: '0', sortOrder: i, remark: '', createTime: ago(3000) }))
  const orders = Array.from({ length: 56 }, (_, i) => {
    const own = i % 5 === 0, p = packages[own ? [1, 2, 0][i / 5 % 3] : (i * 3) % 5], u = users[own ? 1 : 2 + i * 7 % 22], status = i % 7 === 3 ? 0 : i % 11 === 9 ? 3 : 1, at = i * 9 + 1
    return { id: 900 - i, orderNo: 'P20270101' + String(8800 - i), userId: u.userId, userName: u.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: i % 3 ? 'alipay' : 'wxpay', gatewayCode: 'epay', gatewayTradeNo: status === 1 ? 'DEMO' + (551200 + i) : '', status, notifyCount: status === 1 ? 1 : 0, createTime: ago(at), paidTime: status === 1 ? ago(at - .02) : '' }
  })

  // 流水由注册、订单和解析推算，余额因此总能对上
  const ledger = []
  for (const u of users) {
    const own = records.concat(deleted).filter(r => r.userId === u.userId), event = (time, bizType, points, description, relatedOrderNo = '') => ({ time, bizType, points, description, relatedOrderNo })
    const events = [
      event(u.createTime, 'REGISTER_BONUS', 10, '注册赠送'),
      ...orders.filter(o => o.userId === u.userId && o.status === 1).map(o => event(o.paidTime, 'RECHARGE', o.points, '积分充值', o.orderNo)),
      ...own.map(r => event(r.createTime, 'DNS_CREATE', -plans.find(p => p.id === r.planId).soldPoints, '创建解析 ' + r.fqdn)),
      ...own.filter(r => r.id % 4 === 1 && !r.delFlag).map(r => event(ago(40 + r.id % 9 * 11), 'DNS_RENEW', -plans.find(p => p.id === r.planId).renewalPoints, '解析续费 ' + r.fqdn)),
    ]
    if (u.userId < 3) events.push(event(ago(118), 'EXCHANGE_CODE', 20, '兑换码到账'))
    events.sort((a, b) => a.time < b.time ? -1 : 1)
    let low = 0, sum = 0
    for (const e of events) low = Math.min(low, sum += e.points)
    const gift = Math.ceil((60 - low) / 50) * 50
    events.splice(1, 0, event(stamp(Date.parse(u.createTime.replace(' ', 'T') + '+08:00') + HOUR), 'ADMIN_ADJUST', gift, '活动赠送'))
    for (const e of events) {
      const before = u.pointBalance
      u.pointBalance += e.points
      ledger.push({ userId: u.userId, userName: u.userName, bizType: e.bizType, direction: e.points > 0 ? 1 : 2, changePoints: Math.abs(e.points), balanceBefore: before, balanceAfter: u.pointBalance, relatedOrderNo: e.relatedOrderNo, description: e.description, createTime: e.time })
    }
  }
  ledger.sort((a, b) => a.createTime < b.createTime ? 1 : -1).forEach((l, i) => Object.assign(l, { id: 900 - i, ledgerNo: 'L2027' + (90900 - i) }))

  const rules = '<p>注册前请先了解：</p><ol><li>二级域名仅用于合法网站，禁止诈骗、赌博、侵权等内容。</li><li>解析到期后会停止访问，请留意到期提醒。</li><li>积分用于开通和续费，不支持提现。</li></ol>'
  const notices = [
    ['解析同步线路升级完成', '2', '<p>国内与国际线路已完成升级，新建解析通常在一分钟内生效。</p><p>如果超过 10 分钟仍未生效，请检查本机的 DNS 缓存。</p>', { topFlag: 1 }],
    ['元旦假期服务安排', '1', '<p>假期内解析服务照常运行，人工客服的回复时间可能略有延长。</p><p>紧急问题请通过网站底部的联系方式告知。</p>', { popupFlag: 1, popupDailyFlag: 1 }],
    ['example.net 备案信息已更新', '1', '<p>已有解析不受影响，无需操作。新建解析前需要先完成实名认证。</p>'], ['新增年付优惠', '2', '<p>年付套餐按十个月计费，续费同享。</p>'],
    ['新增家用设备专用域名 home.example', '2', '<p>适合 NAS、软路由远程访问，每月 4 积分，支持 IPv6。</p>'], ['可以用程序管理解析了', '2', '<p>在“个人中心 → API 密钥”新建一把密钥，就能用脚本修改解析。</p>'],
    ['注册须知', '1', rules, { registerPopupFlag: 1 }],
  ].map(([noticeTitle, noticeType, noticeContent, extra], i) => ({ noticeId: 20 - i, noticeTitle, noticeType, noticeContent, status: '0', topFlag: 0, popupFlag: 0, popupDailyFlag: 0, registerPopupFlag: 0, isRead: i > 1, createBy: 'admin', createTime: ago(i * 60 + 8), publishTime: ago(i * 60 + 8), updateTime: ago(i * 60 + 8), ...extra }))
  const messages = [
    [2, '解析即将到期', '到期提醒', 'api.example.org 将在 6 天后到期，请及时续费。', 0], [2, '解析已过期', '到期提醒', 'old.example.org 已过期，续费后可以恢复访问。', 0], [1, '有解析同步失败', '系统消息', 'mail.cloud.example 同步到上游失败，请到解析管理重试。', 0], [2, '充值成功', '订单通知', '32 积分已到账。', 1],
    [2, '解析已暂停', '系统消息', 'test.lab.example 已按你的操作暂停。', 1], [1, '新用户注册', '系统消息', '今天新增 3 位用户。', 1], [2, '欢迎使用', '系统消息', '可在“可用域名”选择后缀并创建第一条解析。', 1],
  ].map(([userId, msgTitle, msgType, msgContent, readStatus], i) => ({ id: 30 - i, msgTitle, msgType, msgContent, readStatus, userId, userName: users[userId - 1].userName, createTime: ago(i * 30 + 3) }))
  const key = (id, userId, name, scopes, domainIds, expires, used, revoked) => ({ id, userId, name, keyPrefix: 'dnsr1_' + (0xa3f19c + id * 7919).toString(16).slice(0, 6), scopes, domainIds, recordIds: null, expiresAt: expires && stamp(NOW + expires * DAY), revokedAt: revoked ? stamp(NOW - revoked * HOUR) : null, lastUsedAt: used && stamp(NOW - used * HOUR) })
  const keys = [
    key(4, 2, '家里的动态解析脚本', ['dnsRead', 'resolve'], [8], null, .2), key(3, 2, '网站发布工具', ['dnsRead', 'create', 'resolve', 'renew'], null, 120, 30),
    key(2, 2, '旧服务器', ['dnsRead', 'resolve', 'delete'], null, null, 700, 400), key(1, 1, '运营统计', ['dnsRead'], null, null, 5),
  ]

  const roles = [['超级管理员', 'admin', 1], ['普通用户', 'common', 2], ['客服', 'support', 3]].map(([roleName, roleKey, roleSort], i) => ({ roleId: i + 1, roleName, roleKey, roleSort, status: '0', dataScope: '1', admin: !i, menuCheckStrictly: true, deptCheckStrictly: true, remark: '', createTime: ago(4000) }))
  const browsers = ['Chrome 142', 'Edge 142', 'Safari 19', 'Firefox 145'], systems = ['Windows 11', 'macOS', 'iOS', 'Android'], places = ['广东 深圳', '上海', '浙江 杭州', '香港', '四川 成都']
  const online = users.slice(0, 8).map((u, i) => ({ tokenId: 'demo-session-' + (i + 1), userName: u.userName, deptName: '总部', ipaddr: u.loginIp, loginLocation: places[i % 5], browser: browsers[i % 4], os: systems[i % 4], loginTime: NOW - (i * 3 + 1) * HOUR }))
  const logins = Array.from({ length: 64 }, (_, i) => ({ infoId: 500 - i, userName: users[i * 5 % 24].userName, ipaddr: '192.0.2.' + (30 + i * 5 % 24), loginLocation: places[i % 5], browser: browsers[i % 4], os: systems[i % 4], status: i % 9 === 5 ? '1' : '0', msg: i % 9 === 5 ? '密码错误' : '登录成功', loginTime: ago(i * 4 + 1) }))
  const opers = [['解析记录', 2, '/dnsr1/domain/admin/records'], ['域名管理', 1, '/dnsr1/domain/admin/domains'], ['站点配置', 2, '/dnsr1/system-config/admin/config'], ['通知公告', 1, '/system/notice'], ['支付订单', 2, '/dnsr1/payment/admin/orders'], ['用户管理', 3, '/dnsr1/user-tenant/admin/profiles']]
  const operlog = Array.from({ length: 58 }, (_, i) => ({ operId: 800 - i, title: opers[i % 6][0], businessType: opers[i % 6][1], operUrl: opers[i % 6][2], requestMethod: ['PUT', 'POST', 'PUT', 'POST', 'POST', 'DELETE'][i % 6], method: '', operatorType: 1, operName: 'admin', deptName: '总部', operIp: '192.0.2.30', operLocation: '广东 深圳', operParam: '{"id":' + (1000 + i) + '}', jsonResult: '{"code":200}', status: i % 13 === 8 ? 1 : 0, errorMsg: i % 13 === 8 ? '记录值格式不正确' : '', costTime: 12 + i * 7 % 90, operTime: ago(i * 3 + 1) }))
  const page = '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0;min-height:100vh;display:grid;place-content:center;padding:24px;background:#fff8dc;color:#22242a;font:18px/1.8 system-ui,sans-serif;text-align:center}h1{margin:0 0 8px;font-size:40px;line-height:1.3}p{margin:0;max-width:30em}</style><h1>这是自己写的首页</h1><p>在“站点配置 → 前台模板”选择“自定义 HTML”，粘贴整页代码，保存后就会显示在这里。</p>'

  return {
    users, groups, tags, domains, plans, records, deleted, packages, orders, ledger, notices, messages, keys, roles, online, logins, operlog, next: 5000,
    recordTypes: [['A', 'IPv4 地址'], ['CNAME', '域名别名'], ['AAAA', 'IPv6 地址'], ['TXT', '文本记录'], ['MX', '邮件服务器'], ['NS', '域名服务器']].map(([typeCode, typeName], i) => ({ id: i + 1, typeCode, typeName, status: i > 3 ? '1' : '0', sortOrder: i, remark: '' })),
    templates: [['常规折扣', '长期有效', 1, .95, .9, .85], ['节日活动', '元旦限时', .9, .85, .8, .7]].map(([templateName, activityName, monthlyRate, quarterlyRate, semiannualRate, yearlyRate], i) => ({ id: i + 1, templateName, activityName, monthlyRate, quarterlyRate, semiannualRate, yearlyRate, status: '0', sortOrder: i, remark: '' })),
    realname: ['TENCENT_ID2', 'TENCENT_FACEID', 'MANUAL'].map((providerCode, i) => ({ id: i + 1, providerCode, enabled: 1, requireForDns: 0, configRef: i < 2 ? 'demo' : '', status: '0', tenantId: 0 })),
    config: {
      'site.name': '白云 RustDNS', 'site.title': '二级域名分发与解析管理', 'site.description': '演示站，数据均为虚构。', 'site.portalEnabled': '1', 'site.portalTemplate': 'default', 'site.portalSlogan': '让二级域名开通和解析更简单', 'site.portalIntro': '注册、充值、解析和续费都在一个后台完成。',
      'site.portalHeroImage': '', 'site.portalCustomHtml': page, 'site.contactImageUrl': ROOT + 'demo-contact.svg', 'site.icp': '示例备 20270001 号', 'site.newUserGuideEnabled': '1', 'site.maintenanceEnabled': '0', 'points.registerBonus': '10', 'points.editRecordCost': '0', 'epay.enabled': '1', 'epay.mode': 'V1', 'epay.apiUrl': 'https://pay.example.com', 'epay.pid': '1000',
      'epay.enabledMethods': 'alipay,wxpay', 'payment.customPointsEnabled': '1', 'mail.enabled': '0', 'mail.smtpHost': 'smtp.example.com', 'mail.smtpPort': '465', 'mail.username': 'noreply@example.com', 'security.registerEnabled': '1', 'security.captchaEnabled': '1',
    },
    accounts: { ['php:cloudflare-' + '1'.repeat(32)]: '主站域名', ['php:aliyun-' + '2'.repeat(32)]: '客户域名', ['php:dnspod-' + '3'.repeat(32)]: '备案域名' },
    certs: { letsencrypt: { configured: true, ready: true, pending: false, domains: ['*.example.com', 'example.com'], records: {} }, zerossl: { configured: true, ready: false, pending: true, domains: ['www.example.net'], records: { 'example.net': [{ name: '_acme-challenge.www', type: 'TXT', value: 'demo-verification-value' }] } } },
    codes: [['WELCOME-2027', 20], ['NEWYEAR-50', 50]].map(([codeValue, points], i) => ({ id: i + 1, codeValue, points, usedBy: [] })), checks: {},
  }
}
// 假接口。键是「方法 路径」，* 匹配一段。新接口在这里加一条即可，check.mjs 会列出漏掉的。
// MENUS、DICTS、CATALOG 由 build.mjs 从数据库迁移文件和供应商目录生成，菜单和字典会自动跟着变。
const db = seed()
// 当前登录的人，每次请求按登录凭证重新取
let me = null
const ok = data => ({ code: 200, msg: '操作成功', data })
const fail = msg => { throw Object.assign(Error(msg), { demo: true }) }
const real = what => () => fail('演示站不' + what + '，安装后可正常使用')
const list = (rows, q = {}) => {
  const size = Number(q.pageSize) || 10, page = Number(q.pageNum) || 1
  return { code: 200, msg: '查询成功', total: rows.length, rows: rows.slice((page - 1) * size, page * size) }
}
// 按同名字段筛选，文字模糊、数字和状态精确
function filter(rows, q = {}) {
  const skip = ['pageNum', 'pageSize', 'orderByColumn', 'isAsc'], day = row => { const t = row.operTime || row.loginTime || row.createTime || ''; return (t > 0 ? stamp(t) : t).slice(0, 10) }
  const from = (q['params[beginTime]'] || '').slice(0, 10), to = (q['params[endTime]'] || '9999').slice(0, 10)
  return rows.filter(row => day(row) >= from && day(row) <= to && Object.entries(q).every(([k, v]) => {
    if (v === '' || v == null || skip.includes(k) || !(k in row)) return true
    return typeof row[k] === 'string' && !/status$/i.test(k) ? row[k].toLowerCase().includes(String(v).toLowerCase()) : String(row[k]) === String(v)
  }))
}
const byId = (rows, id, key = 'id') => rows.find(r => String(r[key]) === String(id)) || fail('记录不存在')
const routes = {}
// 标准增删改查
function crud(base, name, key = 'id', { rows = '/list', defaults = {} } = {}) {
  routes['GET ' + base + rows] = q => list(filter(db[name], q), q)
  routes['POST ' + base] = v => { const row = { ...defaults, createTime: stamp(Date.now()), ...v, [key]: ++db.next }; db[name].unshift(row); return ok(row) }
  routes['PUT ' + base] = v => ok(Object.assign(byId(db[name], v[key], key), v))
  routes['DELETE ' + base + '/*'] = (v, ids) => { const gone = ids.split(','); db[name] = db[name].filter(r => !gone.includes(String(r[key]))); return ok() }
  routes['GET ' + base + '/*'] ||= (v, id) => ok(byId(db[name], id, key))
}
// 记一笔积分。change 为正是收入，为负是支出
function book(u, change, bizType, description, relatedOrderNo = '') {
  if (change < 0 && u.pointBalance + change < 0) fail('积分不足，请先充值')
  const before = u.pointBalance
  u.pointBalance += change
  db.ledger.unshift({ id: ++db.next, ledgerNo: 'L2027' + db.next, userId: u.userId, userName: u.userName, bizType, direction: change < 0 ? 2 : 1, changePoints: Math.abs(change), balanceBefore: before, balanceAfter: u.pointBalance, relatedOrderNo, description, createTime: stamp(Date.now()) })
}
const own = rows => rows.filter(r => r.userId === me.userId)
const notify = (userId, msgTitle, msgType, msgContent) => db.messages.unshift({ id: ++db.next, msgTitle, msgType, msgContent, readStatus: 0, userId, userName: byId(db.users, userId, 'userId').userName, createTime: stamp(Date.now()) })
const verified = d => { if (d.requireRealName && me.realnameStatus !== 1) fail('请先完成实名认证') }
const touch = (id, v) => { const r = byId(db.records, id); Object.assign(r, v, { updateTime: stamp(Date.now()) }); const d = db.domains.find(x => x.id === Number(r.domainId)); if (d) { r.domainName = d.domainName; r.fqdn = r.hostRecord + '.' + d.domainName } return r }
function addRecord(v, userId) {
  const d = byId(db.domains, v.domainId), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === d.id), u = byId(db.users, userId, 'userId')
  if (db.records.some(r => r.domainId === d.id && r.hostRecord === v.hostRecord && r.recordType === v.recordType)) fail('该主机记录已被使用')
  const row = { ...db.records[0], ...v, id: ++db.next, userId: u.userId, userName: u.userName, domainId: d.id, domainName: d.domainName, fqdn: v.hostRecord + '.' + d.domainName, planId: p.id, planName: p.planName, status: 0, syncStatus: 'SUCCESS', syncError: '', pauseReason: '', expireTime: v.expireTime || ahead(p.days), createTime: stamp(Date.now()), updateTime: stamp(Date.now()) }
  db.records.unshift(row)
  return [row, p]
}
const removeRecords = ids => { const gone = ids.split(','); for (const r of db.records.filter(x => gone.includes(String(x.id)))) db.deleted.unshift({ ...r, deletedTime: stamp(Date.now()), updateTime: stamp(Date.now()) }); db.records = db.records.filter(r => !gone.includes(String(r.id))); return ok() }

function overview(q) {
  const days = Number(q.days) || 1, n = Math.max(days, 7)
  const labels = Array.from({ length: n }, (_, i) => stamp(Date.now() - (n - 1 - i) * DAY).slice(5, 10)), wave = (a, b) => labels.map((_, i) => Math.round(a + b * Math.sin(i * 1.1) + i * b / 9))
  const count = s => db.records.filter(r => r.status === s).length, paid = db.orders.filter(o => o.status === 1), money = rows => rows.reduce((s, o) => s + o.amount, 0)
  const today = paid.slice(0, 2), amount = wave(190, 80), orders = wave(6, 3)
  return ok({
    rangeDays: days, rangeStart: q.startDate, rangeEnd: q.endDate, range: { registeredUsers: 2 * days, paidOrders: today.length * days, rechargeAmount: money(today) * days },
    total: { registeredUsers: db.users.length, dnsRecords: db.records.length, activeDnsRecords: count(0), pausedDnsRecords: count(1), ...(db.fresh && { dnsRecords: 0, activeDnsRecords: 0, pausedDnsRecords: 0 }) }, risk: {}, traffic: { visitors: 318 * days, pageViews: 1246 * days, sessions: 402 * days, activeVisitors: 187 * days },
    trafficTrend: { labels, pageViews: wave(1180, 260), visitors: wave(320, 70), sessions: wave(400, 90) }, businessTrend: { labels, registrations: wave(3, 1), rechargeAmount: amount, dnsRecords: wave(5, 2) },
    sources: [['直接访问', 146], ['搜索引擎', 98], ['github.com', 41], ['example.org', 33]].map(([source, visitors]) => ({ source, visitors })), devices: [['桌面端', 'Chrome', 171], ['手机', 'Safari', 82], ['桌面端', 'Edge', 65]].map(([device, browser, visitors]) => ({ device, browser, visitors })),
    locations: [['广东', '深圳', 88], ['上海', '', 61], ['浙江', '杭州', 47], ['四川', '成都', 29]].map(([province, city, visitors]) => ({ country: '中国', province, city, visitors })),
    pages: [['/', '首页', 512, 260], ['/login', '登录', 301, 190], ['/account/console', '控制台', 246, 120], ['/account/records/domains', '可用域名', 187, 96]].map(([path, pageTitle, pageViews, visitors]) => ({ path, visitPath: path, pageTitle, pageViews, visitors })), trafficSites: [], siteDomains: [],
    finance: {
      range: {}, snapshots: { todayAmount: money(today), todayOrders: today.length, yesterdayAmount: money(paid.slice(2, 5)), yesterdayOrders: 3, weekAmount: money(paid.slice(0, 14)), weekOrders: 14, totalAmount: money(paid), totalOrders: paid.length }, trend: { labels, amount, orders, users: orders },
      channels: ['alipay', 'wxpay'].map(paymentType => { const rows = paid.filter(o => o.paymentType === paymentType); return { paymentType, gatewayCode: 'epay', orders: rows.length, amount: money(rows) } }),
      packages: db.packages.map(p => { const rows = paid.filter(o => o.packageName === p.packageName); return { packageName: p.packageName, orders: rows.length, amount: money(rows), users: rows.length } }),
    },
    recent: { visits: [], records: db.records.slice(0, 6), orders: db.orders.slice(0, 6), risks: [] },
  })
}
const server = () => ok({
  history: Array.from({ length: 1440 }, (_, i) => ({ time: Math.floor(Date.now() / 1000) - (1439 - i) * 60, cpu: 24 + 11 * Math.sin(i / 47) + 5 * Math.sin(i / 7), memory: [(6.1 + Math.sin(i / 90) * .7) * 1073741824, 16 * 1073741824], disk: [(61 + i / 900) * 1073741824, 200 * 1073741824] })),
  sys: { osName: 'linux', osArch: 'x86_64' }, runtime: { name: 'RustDNS', version: VERSION }, cpu: { cpuNum: 8 },
})
const portal = () => {
  const c = k => db.config['site.' + k] || '', code = new URLSearchParams(location.search).get('template') || c('portalTemplate')
  // 直接打开维护页时展示维护中的样子，平时不影响访问
  const sample = location.pathname.endsWith('/maintenance') && c('maintenanceEnabled') !== '1'
  return ok({
    site: Object.fromEntries(['name', 'title', 'keywords', 'description', 'logo', 'icp', 'portalEnabled', 'portalTemplate', 'portalHeroImage', 'portalIntro', 'portalSlogan', 'portalCustomHtml', 'contactImageUrl'].map(k => [k, c(k)])), stats: { domainCount: db.domains.filter(d => !d.hiddenStatus).length, recordCount: db.records.length },
    actions: { loginUrl: '/login', registerUrl: '/register', dashboardUrl: '/account/console' }, features: [], notices: db.notices.filter(n => n.status === '0' && !n.registerPopupFlag).slice(0, 4), template: { code },
    maintenance: sample ? { enabled: true, title: '系统升级中', message: '正在升级解析服务，已生效的解析不受影响，预计半小时内恢复。', startTime: ago(.4), endTime: stamp(Date.now() + HOUR / 2), progress: 45 }
      : { enabled: c('maintenanceEnabled') === '1', title: c('maintenanceTitle'), message: c('maintenanceMessage'), startTime: c('maintenanceStartTime'), endTime: c('maintenanceEndTime'), progress: c('maintenanceProgress') },
  })
}
function plugins(v) {
  const { family, provider, action } = v
  if (family === 'dns') {
    if (action === 'save') { const key = v.account ? 'php:' + v.account : 'php:' + provider + '-' + String(++db.next).padStart(32, '0'); db.accounts[key] = v.label; return ok({ configured: true }) }
    if (action === 'ttl') return ok(600)
    if (action === 'records') return ok({ total: 3, list: [['@', 'A', '192.0.2.10'], ['www', 'CNAME', 'example.com'], ['@', 'TXT', 'v=spf1 -all']].map(([Name, Type, Value], i) => ({ RecordId: i + 1, Name, Type, Value, Line: '默认', TTL: 600, Status: '1' })) })
    return ok([])
  }
  if (action === 'save') { db.certs[provider] = { configured: true, ready: false, pending: false, domains: [], records: {} }; return ok({ configured: true }) }
  if (action === 'state') return ok(db.certs[provider] || { configured: false })
  fail('演示站不签发证书，安装后可正常使用')
}
const roleMenus = () => { const tree = (rows, p = 0) => rows.map((m, i) => ({ id: p * 100 + i + 1, label: m.meta.title, children: m.children && tree(m.children, p * 100 + i + 1) })); return tree(MENUS) }
// 登录与注册。密码不核对，也不保存
const login = v => {
  const name = String(v.username || '').trim().toLowerCase(), u = db.users.find(x => x.userName.toLowerCase() === name || x.email.toLowerCase() === name) || db.users[1]
  if (u.accountStatus === '1') fail('账号已停用，请联系管理员')
  u.loginDate = stamp(Date.now())
  db.logins.unshift({ ...db.logins[0], infoId: ++db.next, userName: u.userName, ipaddr: u.loginIp, status: '0', msg: '登录成功', loginTime: u.loginDate })
  db.newcomer = ''
  return { code: 200, msg: '操作成功', token: 'demo-' + u.userId }
}
const register = v => {
  if (db.users.some(u => u.userName === v.username)) fail('账号已被使用，请换一个')
  const id = ++db.next, g = db.groups.find(x => x.defaultFlag) || db.groups[0]
  const u = { ...db.users[1], id, userId: id, userName: v.username, nickName: v.username, email: v.email, pointBalance: 0, realnameStatus: 0, realname: null, memberGroupId: g.id, memberGroupName: g.groupName, newUserGuideDismissed: 0, createTime: stamp(Date.now()), loginDate: '' }
  db.users.push(u)
  const bonus = Number(db.config['points.registerBonus']) || 0
  if (bonus) book(u, bonus, 'REGISTER_BONUS', '注册赠送')
  notify(id, '欢迎使用', '系统消息', '可在“可用域名”选择后缀并创建第一条解析。')
  db.newcomer = u.userName
  return ok()
}
const captcha = () => {
  const code = Array.from({ length: 4 }, () => '2345678ABCDEFGHJKMNPQRSTUVWXY'[Math.random() * 29 | 0]).join(''), c = document.createElement('canvas'), x = c.getContext('2d')
  c.width = 120; c.height = 40; x.fillStyle = '#f4f4f1'; x.fillRect(0, 0, 120, 40); x.font = 'bold 26px sans-serif'
  for (const [i, ch] of [...code].entries()) { x.save(); x.translate(20 + i * 25, 29); x.rotate((i % 2 ? 1 : -1) * .16); x.fillStyle = ['#22242a', '#8a6400', '#4a4f58'][i % 3]; x.fillText(ch, -8, 0); x.restore() }
  db.captcha = code
  return { code: 200, captchaEnabled: db.config['security.captchaEnabled'] === '1', registerEnabled: db.config['security.registerEnabled'] === '1', registerEmailCodeEnabled: false, mailEmailSuffixTip: '', maintenance: portal().data.maintenance, uuid: 'demo', img: c.toDataURL('image/png').split(',')[1] }
}
// 实名认证：核对类立刻通过，人脸类过几秒通过，人工审核一直等待
const realname = {
  state: () => me.realname?.passAt < Date.now() && me.realnameStatus !== 1 ? realname.pass() : ok(me.realname ? { ...me.realname, status: me.realnameStatus === 1 ? 1 : 0, realNameMasked: me.realNameMasked, idcardMasked: me.idcardMasked } : { status: me.realnameStatus, realNameMasked: me.realNameMasked, idcardMasked: me.idcardMasked }),
  pass() { me.realnameStatus = 1; Object.assign(me.realname, { autoQuery: false, authUrl: '', message: '实名认证已通过' }); return realname.state() },
  start(v) {
    const providerCode = v.providerCode || 'MANUAL', face = providerCode === 'TENCENT_FACEID'
    Object.assign(me, { realnameStatus: 0, realNameMasked: String(v.realName || '示')[0] + '*', idcardMasked: '110***********0000', realname: { providerCode, verifyId: 'V' + ++db.next, autoQuery: face, passAt: face ? Date.now() + 8000 : undefined, authUrl: face ? location.origin + ROOT + 'realname/return' : '', message: face ? '请用微信扫码完成核验。演示站会在几秒后自动通过' : '已提交，等待管理员审核' } })
    return providerCode.endsWith('_ID2') ? realname.pass() : realname.state()
  },
  query() {
    if (me.realnameStatus === 1) return realname.state()
    if (!me.realname) fail('还没有提交过认证')
    return realname.state()
  },
}
const keyView = k => { const active = !k.revokedAt && (!k.expiresAt || k.expiresAt > stamp(Date.now())), { userId, ...rest } = k; return { ...rest, active, allDomains: !k.domainIds, allRecords: !k.recordIds } }
const keyFields = v => {
  if (!v.name?.trim() || !v.scopes?.length) fail('参数无效')
  return { name: v.name.trim(), scopes: v.scopes, domainIds: v.domainIds || null, recordIds: v.recordIds || null, expiresAt: /Z$/.test(v.expiresAt) ? stamp(Date.parse(v.expiresAt)) : v.expiresAt || null }
}
const createKey = v => {
  if (own(db.keys).filter(k => keyView(k).active).length >= 20) fail('有效密钥数量已达上限')
  const token = 'dnsr1_' + Array.from(crypto.getRandomValues(new Uint8Array(32)), b => b.toString(16).padStart(2, '0')).join('')
  const k = { id: ++db.next, userId: me.userId, keyPrefix: token.slice(0, 12), ...keyFields(v), revokedAt: null, lastUsedAt: null }
  db.keys.unshift(k)
  return ok({ key: keyView(k), token })
}
const orderFor = v => {
  const p = v.packageId ? byId(db.packages, v.packageId) : { packageName: '自定义充值', amount: Number(v.points || v.amount), points: Number(v.points || v.amount) }
  db.orders.unshift({ ...db.orders[0], id: ++db.next, orderNo: 'P2027' + db.next, userId: me.userId, userName: me.userName, subject: p.packageName, packageName: p.packageName, amount: p.amount, points: p.points, paymentType: v.paymentType, status: 0, paidTime: '', gatewayTradeNo: '', createTime: stamp(Date.now()) })
  const { orderNo } = db.orders[0]
  return ok({ orderNo, payUrl: location.origin + ROOT + 'demo-pay.html?no=' + orderNo })
}
function settle(o) {
  if (o.status === 1) fail('订单已支付')
  Object.assign(o, { status: 1, paidTime: stamp(Date.now()), gatewayTradeNo: 'DEMO' + db.next })
  const u = db.users.find(x => x.userId === o.userId)
  if (u) { book(u, o.points, 'RECHARGE', '积分充值', o.orderNo); notify(u.userId, '充值成功', '订单通知', o.points + ' 积分已到账。') }
}

crud('/dnsr1/domain/admin/record-types', 'recordTypes')
crud('/dnsr1/domain/admin/domains', 'domains', 'id', { defaults: { groupName: '全部会员组', tags: [], status: 0, hiddenStatus: 0, wxStatus: 0, qqStatus: 0 } })
crud('/dnsr1/domain/admin/discount-templates', 'templates')
crud('/dnsr1/domain/admin/plans', 'plans')
crud('/dnsr1/domain/admin/domain-tags', 'tags')
crud('/dnsr1/payment/admin/packages', 'packages')
crud('/dnsr1/user-tenant/admin/member-groups', 'groups')
crud('/system/notice', 'notices', 'noticeId', { defaults: { createBy: 'admin', topFlag: 0, popupFlag: 0, registerPopupFlag: 0, popupDailyFlag: 0 } })
crud('/system/role', 'roles', 'roleId')
for (const [base, name, key] of [['/monitor/online', 'online', 'tokenId'], ['/monitor/logininfor', 'logins', 'infoId'], ['/monitor/operlog', 'operlog', 'operId']]) {
  crud(base, name, key)
  routes['DELETE ' + base + '/clean'] = () => { db[name] = []; return ok() }
}
Object.assign(routes, {
  'POST /login': login, 'POST /logout': () => ok(), 'POST /register': register, 'GET /captchaImage': captcha, 'POST /unlockscreen': () => ok(),
  'POST /register/emailCode': () => ok(db.mailCode = '246810'), 'POST /forgot-password/emailCode': () => ok(db.mailCode = '246810'), 'POST /forgot-password/reset': () => ok(),
  'GET /getInfo': () => ({ code: 200, roles: [me.admin ? 'admin' : 'common'], permissions: me.admin ? ['*:*:*'] : USER_PERMS, features: {}, user: me }), 'GET /getRouters': () => ok(me.admin ? MENUS : USER_MENUS),
  // 演示收银台用，正式程序没有这两个接口
  'GET /demo/order/*': (v, no) => ok(byId(db.orders, no, 'orderNo')), 'POST /demo/pay': v => ok(settle(byId(db.orders, v.no, 'orderNo'))),
  'GET /dnsr1/public/portal': portal, 'POST /dnsr1/public/visit': () => ok(), 'GET /dnsr1/public/domains': q => ok(list(db.domains.filter(d => !d.hiddenStatus), q)),
  'GET /dnsr1/dashboard/admin/overview': overview, 'GET /monitor/server': server, 'GET /monitor/logininfor/unlock/*': () => ok(), 'GET /dnsr1/version/overview': () => ok({ version: VERSION, currentVersion: VERSION }),
  'GET /system/dict/data/type/*': (v, type) => ok(DICTS.filter(d => d.dictType === type)),

  // 域名与解析
  'PUT /dnsr1/domain/admin/domains/batch': v => { const { ids = [], fields = [] } = v; for (const d of db.domains) if (!ids.length || ids.includes(d.id)) for (const f of fields) d[f] = v[f]; return ok(ids.length || db.domains.length) },
  'POST /dnsr1/domain/admin/domains/aggregate/list': v => ok(['shop.example', 'team.example', 'example.com'].map((name, i) => ({ id: (v.provider || 'php:cloudflare-' + '1'.repeat(32)) + ':' + i, name, providerCode: 'cloudflare', recordCount: 12 * (i + 1) }))),
  'POST /dnsr1/domain/admin/domains/aggregate/sync': v => { const picked = v.domains || v.items || v.rows || []; for (const x of picked) if (x.name && !db.domains.some(d => d.domainName === x.name)) db.domains.unshift({ ...db.domains[0], id: ++db.next, domainName: x.name, aggregateDomainId: x.id }); return ok(picked.length || 1) },
  'POST /dnsr1/domain/admin/domains/aggregate/certificates': () => ok([{ id: 1, type: 'universal', hosts: ['example.com', '*.example.com'], issuer: '示例签发机构', status: 'active', expires: ahead(70), expires_on: ahead(70) }]),
  'GET /dnsr1/domain/available': q => list(db.domains.filter(d => !d.hiddenStatus && (!q.keyword || d.domainName.includes(q.keyword.toLowerCase()))), q), 'GET /dnsr1/domain/plans/active/*': (v, id) => ok(db.plans.filter(p => String(p.domainId) === id)), 'GET /dnsr1/domain/record-types': () => ok(db.recordTypes.filter(t => t.status === '0')),
  'GET /dnsr1/domain/records/list': q => list(filter(own(db.records), q), q), 'GET /dnsr1/domain/records/*': (v, id) => ok(byId(own(db.records), id)),
  'POST /dnsr1/domain/records': v => { const d = byId(db.domains, v.domainId), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === d.id); verified(d); if (me.pointBalance < p.soldPoints) fail('积分不足，请先充值'); const [row] = addRecord(v, me.userId); book(me, -p.soldPoints, 'DNS_CREATE', '创建解析 ' + row.fqdn); return ok(row) },
  'PUT /dnsr1/domain/records/*': (v, id) => ok(touch(id, v)), 'DELETE /dnsr1/domain/records/*': (v, ids) => removeRecords(ids), 'POST /dnsr1/domain/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: '用户暂停' })), 'POST /dnsr1/domain/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })),
  'POST /dnsr1/domain/records/*/renew': (v, id) => { const r = byId(db.records, id), p = db.plans.find(x => x.id === Number(v.planId)) || db.plans.find(x => x.domainId === r.domainId); book(me, -p.renewalPoints, 'DNS_RENEW', '解析续费 ' + r.fqdn); return ok(touch(id, { status: 0, expireTime: stamp(Math.max(Date.now(), Date.parse(r.expireTime.replace(' ', 'T') + '+08:00')) + p.days * DAY) })) },
  'GET /dnsr1/domain/admin/records/list': q => list(filter(db.records, q), q), 'GET /dnsr1/domain/admin/records/deleted/list': q => list(filter(db.deleted, q), q), 'POST /dnsr1/domain/admin/records': v => ok(addRecord(v, v.userId || 1)[0]), 'PUT /dnsr1/domain/admin/records': v => ok(touch(v.id, v)),
  'POST /dnsr1/domain/admin/records/*/pause': (v, id) => ok(touch(id, { status: 1, pauseReason: v?.reason || v?.pauseReason || '管理员暂停' })), 'POST /dnsr1/domain/admin/records/*/resume': (v, id) => ok(touch(id, { status: 0, pauseReason: '' })), 'POST /dnsr1/domain/admin/records/*/sync-state': (v, id) => ok(touch(id, { syncStatus: 'SUCCESS', syncError: '' })),
  'POST /dnsr1/domain/admin/records/*/deleted-sync': () => ok(), 'DELETE /dnsr1/domain/admin/records/*': (v, ids) => { db.deleted = db.deleted.filter(r => !ids.split(',').includes(String(r.id))); return removeRecords(ids) }, 'POST /dnsr1/domain/admin/records/*/soft-delete': (v, id) => removeRecords(id),
  'GET /dnsr1/domain/admin/records/*/manual-policy': () => ok({}), 'POST /dnsr1/domain/admin/records/*/manual-policy': () => ok(), 'PUT /dnsr1/domain/admin/records/*/risk-detection': () => ok(), 'PUT /dnsr1/domain/admin/records/*/review-enabled': () => ok(), 'GET /dnsr1/domain/admin/records/*/ssl': () => ok({}), 'PUT /dnsr1/domain/admin/records/*/ssl': () => ok(),

  // 用户、消息与实名
  'GET /dnsr1/user-tenant/context': () => ok({ user: me, profile: { ...me, exchangeSpotlightDismissed: 1, realNamePlain: '' }, memberGroup: db.groups.find(g => g.id === me.memberGroupId), realnameConfigs: db.realname.filter(r => Number(r.enabled)), realnameConfig: db.realname.find(r => Number(r.enabled)) }),
  'POST /dnsr1/user-tenant/guide/dismiss': () => ok(me.newUserGuideDismissed = 1), 'POST /dnsr1/user-tenant/rewards/spotlight/dismiss': () => ok(), 'GET /dnsr1/user-tenant/messages/list': q => list(own(db.messages), q), 'POST /dnsr1/user-tenant/messages/*/read': (v, id) => ok(byId(db.messages, id).readStatus = 1),
  'GET /dnsr1/user-tenant/realname/latest': realname.state, 'POST /dnsr1/user-tenant/realname/start': realname.start, 'POST /dnsr1/user-tenant/realname/query': realname.query, 'GET /dnsr1/user-tenant/substation/capabilities': () => ok({}), 'GET /dnsr1/user-tenant/substation/capabilities/*/check': () => ok({}),
  'GET /dnsr1/user-tenant/admin/tenants/list': q => list([], q), 'POST /dnsr1/user-tenant/admin/tenants': () => ok(), 'PUT /dnsr1/user-tenant/admin/tenants': () => ok(), 'DELETE /dnsr1/user-tenant/admin/tenants/*': () => ok(),
  'GET /dnsr1/user-tenant/admin/profiles/list': q => list(filter(db.users, q), q), 'GET /dnsr1/user-tenant/admin/users/select': q => list(db.users.filter(u => !q.keyword || u.userName.includes(q.keyword)), { pageSize: 50 }), 'GET /dnsr1/user-tenant/admin/user-members/list': q => list(db.users, q),
  'POST /dnsr1/user-tenant/admin/profiles/quick-create': v => { const { password, ...rest } = v, id = ++db.next; db.users.push({ ...db.users[1], ...rest, id, userId: id, pointBalance: 0, realnameStatus: 0, realname: null, accountStatus: v.status || '0', createTime: stamp(Date.now()) }); return ok() }, 'PUT /dnsr1/user-tenant/admin/profiles': v => ok(Object.assign(byId(db.users, v.userId, 'userId'), v)),
  'PUT /dnsr1/user-tenant/admin/profiles/reset-password': () => ok(), 'DELETE /dnsr1/user-tenant/admin/profiles/*': (v, ids) => { db.users = db.users.filter(u => u.userId === 1 || !ids.split(',').includes(String(u.userId))); return ok() },
  'POST /dnsr1/user-tenant/admin/user-members/assign': v => { const g = byId(db.groups, v.groupId || v.memberGroupId); for (const u of db.users) if ((v.userIds || [v.userId]).map(Number).includes(u.userId)) Object.assign(u, { memberGroupId: g.id, memberGroupName: g.groupName }); return ok() },
  'GET /dnsr1/user-tenant/admin/realname-config/list': q => list(filter(db.realname, q), q), 'POST /dnsr1/user-tenant/admin/realname-config': v => { const old = db.realname.find(r => r.id === v.id); if (old) Object.assign(old, v, { configRef: '' }); else db.realname.push({ ...v, id: ++db.next, configRef: '' }); return ok() },
  'GET /dnsr1/user-tenant/admin/messages/list': q => list(db.messages, q), 'POST /dnsr1/user-tenant/admin/messages': v => { db.messages.unshift({ ...v, id: ++db.next, readStatus: 0, createTime: stamp(Date.now()) }); return ok() },

  // 积分、支付与兑换
  'GET /dnsr1/points/balance': () => ok({ userId: me.userId, balance: me.pointBalance }), 'GET /dnsr1/points/ledger/list': q => list(own(db.ledger), q), 'GET /dnsr1/points/admin/ledger/list': q => list(filter(db.ledger, q), q),
  'POST /dnsr1/points/admin/adjust': v => { const n = Number(v.points ?? v.changePoints); book(byId(db.users, v.userId, 'userId'), Number(v.direction) === 2 ? -n : n, 'ADMIN_ADJUST', v.reason || v.description || '管理员调整'); return ok() },
  'GET /dnsr1/payment/packages': () => ok(db.packages.filter(p => p.visibleToUser && p.status === '0')), 'POST /dnsr1/payment/orders': orderFor, 'GET /dnsr1/payment/orders/*': (v, no) => ok(byId(db.orders, no, 'orderNo')), 'GET /dnsr1/payment/admin/orders/list': q => list(filter(db.orders, q), q),
  'POST /dnsr1/payment/admin/orders/*/supplement': (v, no) => { settle(byId(db.orders, no, 'orderNo')); return ok() },
  'GET /dnsr1/exchange/my-codes': () => ok([]), 'GET /dnsr1/exchange/tasks': () => ok([]), 'GET /dnsr1/exchange/tasks/admin/list': q => list([], q), 'POST /dnsr1/exchange/tasks/admin/save': () => ok(), 'GET /dnsr1/exchange/admin/codes/list': q => list(db.codes, q), 'GET /dnsr1/exchange/admin/settings': () => ok({}), 'PUT /dnsr1/exchange/admin/settings': () => ok(),
  'POST /dnsr1/exchange/admin/codes/generate': v => { const made = Array.from({ length: Number(v.count) || 1 }, () => ({ id: ++db.next, codeValue: 'DEMO-' + db.next + '-' + Math.random().toString(36).slice(2, 8).toUpperCase(), points: Number(v.points), usedBy: [] })); db.codes.unshift(...made); return ok(made) },
  'GET /dnsr1/exchange/admin/rainyun/subusers/list': q => list([], q), 'POST /dnsr1/exchange/admin/rainyun/subusers/sync': real('连接雨云'), 'POST /dnsr1/exchange/admin/rainyun/test': real('连接雨云'),
  'POST /dnsr1/exchange/redeem': v => { const code = String(v.code || v.codeValue || '').trim(), c = db.codes.find(x => x.codeValue === code); if (!c) fail('兑换码无效。用管理员账号可以在“资金管理 → 兑换码”生成'); if (c.usedBy.includes(me.userId)) fail('这个兑换码你已经用过了'); c.usedBy.push(me.userId); book(me, c.points, 'EXCHANGE_CODE', '兑换码到账'); return ok({ points: c.points }) },

  // 站点与账户设置
  'GET /dnsr1/system-config/admin/config': () => ok(db.config), 'GET /dnsr1/system-config/user/config': () => ok(db.config), 'PUT /dnsr1/system-config/admin/config': v => ok(Object.assign(db.config, v)), 'POST /dnsr1/system-config/admin/config/test/*': () => ok({ success: false, message: '演示站不连接外部服务，安装后可测试' }), 'POST /dnsr1/system-config/admin/compat-import/huanying': real('导入旧库'),
  'GET /dnsr1/system-config/admin/plugins': () => ok({ php: '8.3', plugins: CATALOG, accounts: db.accounts, configured: [...Object.keys(db.certs).map(c => 'plugins.cert.' + c)] }), 'POST /dnsr1/system-config/admin/plugins': plugins,
  'GET /dnsr1/api-keys': () => ok(own(db.keys).map(keyView)), 'POST /dnsr1/api-keys': createKey, 'PUT /dnsr1/api-keys/*': (v, id) => ok(keyView(Object.assign(byId(own(db.keys), id), keyFields(v)))), 'DELETE /dnsr1/api-keys/*': (v, id) => ok(!!(byId(own(db.keys), id).revokedAt = stamp(Date.now()))),
  'GET /dnsr1/api-key': () => ok({ enabled: false }), 'POST /dnsr1/api-key': real('签发旧版密钥'), 'POST /dnsr1/api-key/reset': real('签发旧版密钥'), 'DELETE /dnsr1/api-key': real('修改旧版密钥'),
  'GET /system/notice/user/list': q => list(db.notices.filter(n => n.status === '0'), q), 'GET /system/notice/user/popup': () => ok(db.notices.find(n => n.status === '0' && Number(n.popupFlag) === 1) || null), 'GET /system/notice/public/register-popup': () => ok(db.notices.find(n => n.status === '0' && Number(n.registerPopupFlag) === 1) || null), 'GET /system/notice/user/*': (v, id) => ok(byId(db.notices, id, 'noticeId')),
  'GET /system/notice/listTop': () => ({ ...ok(db.notices.slice(0, 5)), unreadCount: db.notices.filter(n => !n.isRead).length }), 'POST /system/notice/markRead': (v, q) => { for (const n of db.notices) if (String(n.noticeId) === String(q?.noticeId)) n.isRead = true; return ok() }, 'POST /system/notice/markReadAll': () => { for (const n of db.notices) n.isRead = true; return ok() },
  'GET /system/user/profile': () => ({ ...ok(me), roleGroup: me.admin ? '超级管理员' : '普通用户', postGroup: '', mailEnabled: false, emailCodeEnabled: false }), 'PUT /system/user/profile': v => ok(Object.assign(me, { nickName: v.nickName ?? me.nickName, email: v.email ?? me.email, sex: v.sex ?? me.sex })), 'POST /system/user/profile/emailCode': real('发送邮件'), 'PUT /system/user/profile/updatePwd': () => ok(),
  'POST /system/user/profile/avatar': real('保存上传文件'), 'POST /common/upload': real('保存上传文件'), 'POST /system/user/impersonate/*': (v, id) => { const u = byId(db.users, id, 'userId'); if (u.accountStatus === '1') fail('账号已停用，不能进入'); return { code: 200, msg: '操作成功', token: 'demo-' + u.userId, userId: u.userId, userName: u.userName, nickName: u.nickName } },

  // 角色与其它系统页
  'PUT /system/role/changeStatus': v => ok(byId(db.roles, v.roleId, 'roleId').status = v.status), 'PUT /system/role/dataScope': v => ok(Object.assign(byId(db.roles, v.roleId, 'roleId'), v)), 'GET /system/role/deptTree/*': () => ({ code: 200, checkedKeys: [], depts: [{ id: 100, label: '总部' }] }),
  'GET /system/role/authUser/allocatedList': q => list(Number(q.roleId) === 1 ? [db.users[0]] : Number(q.roleId) === 2 ? db.users.slice(1) : [], q), 'GET /system/role/authUser/unallocatedList': q => list(db.users, q), 'PUT /system/role/authUser/cancel': () => ok(), 'PUT /system/role/authUser/cancelAll': () => ok(), 'PUT /system/role/authUser/selectAll': () => ok(),
  'GET /system/menu/treeselect': () => ok(roleMenus()), 'GET /system/menu/roleMenuTreeselect/*': () => ({ code: 200, checkedKeys: [], menus: roleMenus() }), 'GET /system/user/deptTree': () => ok([{ id: 100, label: '总部' }]), 'GET /system/user/list': q => list(filter(db.users, q), q), 'GET /system/config/configKey/*': () => ({ code: 200, msg: '' }),
})

const compiled = Object.entries(routes).map(([key, handler]) => {
  const [method, path] = key.split(' ')
  return { method, handler, stars: path.split('*').length, test: RegExp('^' + path.replaceAll('*', '([^/]+)') + '$') }
}).sort((a, b) => a.stars - b.stars)
const findRoute = (method, path) => compiled.find(r => r.method === method && r.test.test(path))
const open = /^\/(login|logout|register|captchaImage|forgot-password|demo|dnsr1\/public|system\/notice\/public)(\/|$)/
function dispatch(method, path, query, body, token) {
  const route = findRoute(method, path)
  me = db.users.find(u => 'demo-' + u.userId === token) || null
  if (!me && !open.test(path)) return { code: 401, msg: '登录状态已过期，请重新登录' }
  if (!route) {
    console.warn('[demo] 缺少假接口 ' + method + ' ' + path)
    return method === 'GET' ? { code: 200, msg: '演示站未开放此功能', data: [], rows: [], total: 0 } : { code: 500, msg: '演示站未开放此功能，安装后可正常使用' }
  }
  try {
    const args = route.test.exec(path).slice(1).map(decodeURIComponent)
    return JSON.parse(JSON.stringify(route.handler(method === 'GET' ? query : body, ...args, query)))
  } catch (e) {
    if (!e.demo) console.error('[demo] ' + method + ' ' + path, e)
    return { code: 500, msg: e.demo ? e.message : '演示站未开放此功能，安装后可正常使用' }
  }
}

// 拦住本站接口请求，由 api.js 在浏览器里回答，任何数据都不会发往服务器。
const API = '/prod-api', STORE = 'rustdns.demo'
const at = () => location.pathname.slice(ROOT.length).replace(/^index\.html$/, '')

// ---- 演示数据存在本机浏览器里，翻页、刷新、跳去收银台再回来都不会丢，点“还原”或过一天后重来 ----
function load(text) {
  try {
    const saved = JSON.parse(text)
    if (saved.build === BUILD && Date.now() - saved.time < DAY) Object.assign(db, saved.db)
  } catch { /* 没有存过，或浏览器不让存 */ }
}
function save() {
  try { localStorage.setItem(STORE, JSON.stringify({ build: BUILD, time: Date.now(), db })) } catch { /* 隐私模式下只在当前页有效 */ }
}
try { load(localStorage.getItem(STORE)) } catch { /* 浏览器不让读 */ }
addEventListener('storage', e => { if (e.key === STORE && e.newValue) load(e.newValue) })

const bearer = value => String(value || '').replace(/^Bearer\s+/i, '')
function answer(method, url, body, token) {
  const reply = dispatch(method, url.pathname.slice(API.length), Object.fromEntries(url.searchParams), body, bearer(token) || cookie())
  if (method !== 'GET') save()
  setTimeout(fill, 30)
  return reply
}
// axios 和上传组件都走 XMLHttpRequest，所以在这一层替换。
const NativeXHR = window.XMLHttpRequest
window.XMLHttpRequest = class extends NativeXHR {
  open(method, url, ...rest) {
    const at = new URL(url, location.href)
    this.demo = at.origin === location.origin && at.pathname.startsWith(API + '/') ? { method: method.toUpperCase(), at } : null
    // 仍打开一个本地空地址，让请求头等原生方法可以正常调用，但不会发送。
    super.open(method, this.demo ? 'data:,' : url, ...rest)
  }
  setRequestHeader(name, value) {
    if (this.demo && /^authorization$/i.test(name)) this.demo.token = value
    super.setRequestHeader(name, value)
  }
  send(body) {
    if (!this.demo) return super.send(body)
    const { method, at, token } = this.demo
    let data = body
    if (typeof body === 'string') { try { data = JSON.parse(body) } catch { data = Object.fromEntries(new URLSearchParams(body)) } }
    setTimeout(() => {
      if (this.demo.aborted) return
      const binary = ['blob', 'arraybuffer'].includes(this.responseType)
      const text = binary ? '演示站不生成真实文件\n' : JSON.stringify(answer(method, at, data, token))
      const value = binary ? new Blob([text], { type: 'text/plain' }) : this.responseType === 'json' ? JSON.parse(text) : text
      const set = (key, v) => Object.defineProperty(this, key, { configurable: true, value: v })
      set('readyState', 4); set('status', 200); set('statusText', 'OK'); set('response', value); set('responseURL', at.href)
      if (!binary) set('responseText', text)
      for (const type of ['readystatechange', 'load', 'loadend']) this.dispatchEvent(new ProgressEvent(type))
    }, 90)
  }
  abort() { if (this.demo) this.demo.aborted = true; else super.abort() }
  getAllResponseHeaders() { return this.demo ? 'content-type: application/json\r\n' : super.getAllResponseHeaders() }
  getResponseHeader(name) { return this.demo ? (/^content-type$/i.test(name) ? 'application/json' : null) : super.getResponseHeader(name) }
}
const nativeFetch = window.fetch.bind(window)
window.fetch = async (input, init = {}) => {
  const url = new URL(input instanceof Request ? input.url : input, location.href)
  if (url.origin !== location.origin || !url.pathname.startsWith(API + '/')) return nativeFetch(input, init)
  return new Response(JSON.stringify(answer((init.method || 'GET').toUpperCase(), url, init.body && JSON.parse(init.body))), { headers: { 'Content-Type': 'application/json' } })
}
// 项目页带子目录，把站内的根路径链接补上前缀。
const fixLink = e => {
  const link = e.target.closest?.('a[href]')
  if (!link || link.origin !== location.origin || link.pathname.startsWith(ROOT)) return
  link.href = ROOT + link.pathname.slice(1) + link.search + link.hash
}
// pointerdown 让中键、右键新标签打开也走对地址
for (const type of ['pointerdown', 'click']) document.addEventListener(type, fixLink, true)

// ---- 身份 ----
const cookie = () => document.cookie.match(/(?:^|;\s*)Admin-Token=([^;]*)/)?.[1] || ''
const who = () => db.users.find(u => 'demo-' + u.userId === cookie())
function enter(as) {
  const u = who()
  if (as === 'guest') document.cookie = 'Admin-Token=; path=/; max-age=0'
  // 已经以新注册的账号登录时，用户端页面继续用它
  else if (as === 'admin' ? !u?.admin : as === 'user' && (!u || u.admin)) document.cookie = 'Admin-Token=demo-' + (as === 'admin' ? 1 : 2) + '; path=/'
  try { sessionStorage.removeItem('dnsr1-admin-impersonation'); localStorage.removeItem('screen-lock') } catch { /* 浏览器不让存 */ }
}
function visit(to, as, prepare) {
  enter(as)
  if (prepare) { prepare(); save() }
  location.href = ROOT + to
}

// ---- 表单自动填好，访客直接点按钮 ----
const ACCOUNTS = { admin: ['admin', '管理员'], demo: ['demo', '普通用户'] }
let chosen
const fresh = 'user' + String(Date.now()).slice(-5)
const first = () => chosen || db.newcomer || (/^\/account/.test(new URLSearchParams(location.search).get('redirect') || '') ? 'demo' : 'admin')
const FIELDS = {
  'input[name=username]': first, 'input[name=password]': () => '123456', 'input[name$=captcha]': () => db.captcha,
  'input[name=register-username]': () => fresh, 'input[name=register-email]': () => fresh + '@example.com', 'input[name=register-password]': () => 'demo2027', 'input[name=register-confirm-password]': () => 'demo2027',
  'input[name=forgot-email]': () => 'demo@example.com', 'input[name=forgot-email-code]': () => db.mailCode, 'input[name=forgot-password]': () => 'demo2027', 'input[name=forgot-confirm-password]': () => 'demo2027',
  'input[name=realname-id-card]': () => '110101190001010000', '.realname-form .el-form-item:not(.realname-methods) input[maxlength="64"]': () => '演示用户',
  'input[placeholder=请输入兑换码]': () => db.codes.find(c => !c.usedBy.includes(who()?.userId))?.codeValue, '.lock-container input[type=password], .lock-screen input[type=password]': () => '123456',
}
const filled = new WeakMap()
function put(input, value) {
  filled.set(input, value)
  input.value = value
  input.dispatchEvent(new Event('input', { bubbles: true }))
}
function fill() {
  for (const [selector, value] of Object.entries(FIELDS)) {
    for (const input of document.querySelectorAll(selector)) {
      const v = value()
      // 访客自己改过的内容不动
      if (v && filled.get(input) !== v && (!input.value || input.value === filled.get(input))) put(input, v)
    }
  }
  const form = document.querySelector('.login .login-form')
  if (form && !form.querySelector('.demo-accounts')) {
    const box = document.createElement('div')
    box.className = 'demo-accounts'
    box.innerHTML = '<p>演示账号已填好，直接点登录。</p>' + Object.entries(ACCOUNTS).map(([id, [name, label]]) => `<button type="button" data-id="${id}">${label} ${name}</button>`).join('')
    const mark = () => box.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', form.querySelector('input[name=username]')?.value === ACCOUNTS[b.dataset.id][0]))
    box.onclick = e => {
      const id = e.target.dataset.id
      if (!id) return
      chosen = ACCOUNTS[id][0]
      put(form.querySelector('input[name=username]'), chosen); put(form.querySelector('input[name=password]'), '123456'); mark()
    }
    form.addEventListener('input', mark)
    form.append(box); mark()
  }
}

// ---- 全部页面清单 ----
const labels = { '/system': '系统', '/monitor': '监控', '/logs': '日志', '/dns-config': '域名', '/record-admin': '解析', '/users': '用户', '/messages': '公告', '/finance': '资金' }
function pages(rows, parent = '') {
  return rows.flatMap(m => {
    const path = (m.path[0] === '/' ? '' : parent + '/') + m.path
    return SPARE.includes(path) ? [] : m.children ? pages(m.children, path) : [[m.meta.title, path.slice(1) + (m.query && !path.startsWith('/account') ? '?' + new URLSearchParams(JSON.parse(m.query)) : '')]]
  })
}
function directory() {
  const order = status => db.orders.find(o => o.status === status && o.userId === 2) || db.orders[0]
  const guide = () => { const u = who(); if (u) u.newUserGuideDismissed = 0; db.config['site.newUserGuideEnabled'] = '1' }
  const user = pages(USER_MENUS), admin = MENUS.filter(m => m.path !== '/account').map(m => [labels[m.path] || m.meta.title, pages(m.children || [], m.path)]).filter(g => g[1].length)
  return [
    ['官网', 'guest', [['首页', ''], ['简洁商务模板', 'portal?template=clean'], ['深色科技模板', 'portal?template=dark'], ['自定义首页', 'portal?template=custom'], ['API 文档', 'api-docs']]],
    ['登录与注册', 'guest', [['登录', 'login'], ['注册', 'register'], ['找回密码', 'forgot']]],
    ['用户中心', 'user', [...user, ['API 密钥', 'account/profile?tab=api'], ['修改密码', 'user/profile'], ['新用户引导', 'account/console', guide], ['支付成功', 'payment/return?out_trade_no=' + order(1).orderNo + '&trade_status=TRADE_SUCCESS&type=alipay'], ['支付待确认', 'payment/return?out_trade_no=' + order(0).orderNo + '&status=fail&type=alipay']]],
    ['后台首页与设置', 'admin', [['仪表盘', 'index', () => { db.fresh = false }], ['首次开站引导', 'index', () => { db.fresh = true; try { localStorage.removeItem('rustdns.setupGuide') } catch { /* 浏览器不让存 */ } }], ...[['网站信息', 'site'], ['前台模板', 'portal'], ['易支付', 'epay'], ['积分规则', 'points'], ['邮箱', 'mail'], ['实名认证', 'identity']].map(([name, tab]) => [name, 'site/settings?tab=' + tab]), ['实名接入教程', 'help/realname']]],
    ['接口账户与证书', 'admin', [['DNS 供应商', 'dns-config/accounts'], ['SSL 证书账户', 'dns-config/cert-accounts'], ['SSL 证书订单', 'dns-config/orders']]],
    ...admin.map(([name, items]) => [name + '管理', 'admin', items]),
    ['特殊页面', 'keep', [['系统维护', 'maintenance'], ['页面不存在', '404'], ['没有权限', '401'], ['锁定屏幕', 'lock', () => { if (!who()) enter('user'); try { localStorage.setItem('screen-lock', 'true') } catch { /* 浏览器不让存 */ } }], ['核验已提交', 'realname/return'], ['浏览器太旧', 'html/ie.html']]],
  ]
}

const CSS = `
#demoBar,#demoPages{font:14px/22px system-ui,-apple-system,"PingFang SC","Microsoft YaHei",sans-serif;color:#eceef1}
#demoBar button,#demoPages button{border:0;background:none;color:inherit;font:inherit;cursor:pointer}
#demoBar{position:fixed;left:50%;bottom:12px;transform:translateX(-50%);z-index:3100;display:flex;align-items:center;padding:6px 6px 6px 14px;border-radius:12px;background:#1f242b;white-space:nowrap;box-shadow:0 4px 18px #0003}
#demoBar b{margin-right:8px;font-weight:600}
#demoBar>button,#demoBar>a{padding:5px 11px;border-radius:8px;color:#c3c8cf;text-decoration:none}
#demoBar>button:hover,#demoBar>a:hover{background:#ffffff14;color:#fff}
#demoBar>[aria-current]{color:#fff;font-weight:600}
#demoBar>.all{background:#ffda32;color:#1e2126;font-weight:600}
#demoBar>.all:hover{background:#ffe573;color:#1e2126}
#demoBar>.x{padding:5px 9px;font-size:17px}
#demoPages{position:fixed;left:50%;bottom:64px;transform:translateX(-50%);z-index:3100;box-sizing:border-box;width:min(960px,calc(100vw - 24px));max-height:min(640px,calc(100vh - 88px));padding:20px 24px;overflow-y:auto;border-radius:16px;background:#1f242b;box-shadow:0 12px 48px #0006}
#demoPages[hidden]{display:none}
#demoPages header{display:flex;align-items:center;margin-bottom:6px}
#demoPages header p{flex:1;margin:0;color:#b1b5bd}
#demoPages header button{flex:none;margin-left:16px;padding:6px 14px;border-radius:8px;background:#ffffff1a}
#demoPages header button:hover{background:#ffffff2e}
#demoPages section{display:grid;grid-template-columns:120px 1fr;padding:10px 0;border-top:1px solid #ffffff14}
#demoPages h3{margin:0;padding:5px 0;font-size:14px;line-height:22px;font-weight:600}
#demoPages section button{padding:5px 10px;border-radius:8px;color:#d5d8dd}
#demoPages section button:hover{background:#ffffff1a;color:#fff}
.demo-accounts{margin:4px 0 0;padding:16px 0 20px;border-top:1px solid var(--c-line,#eae9e4);font-size:14px;text-align:left}
.demo-accounts p{margin:0 0 10px;color:var(--c-muted,#5e6168)}
.demo-accounts button{margin-right:8px;padding:7px 14px;border:1px solid var(--c-line-strong,#d3d2ca);border-radius:10px;background:none;color:var(--c-ink,#22242a);font:inherit;cursor:pointer}
.demo-accounts button[aria-pressed=true]{border-color:var(--c-mark,#f2c200);background:var(--c-tint,#ffefb0);font-weight:600}
@media(max-width:760px){#demoBar{left:12px;right:12px;bottom:12px;transform:none;padding-left:12px;overflow-x:auto}#demoBar>*{flex:none}#demoBar>.more{display:none}#demoBar.small{right:auto;left:0;bottom:92px;padding:5px 11px;border-radius:0 10px 10px 0}#demoBar.small>:not(b){display:none}#demoBar.small b{margin:0}#demoPages{padding:16px;max-height:calc(100vh - 88px)}#demoPages section{display:block}}
@media print{#demoBar,#demoPages{display:none}}`

function banner() {
  const bar = document.createElement('aside'), panel = document.createElement('aside')
  bar.id = 'demoBar'; panel.id = 'demoPages'; panel.hidden = true
  const button = (text, run, name = '') => { const b = document.createElement('button'); b.type = 'button'; b.textContent = text; b.className = name; b.onclick = run; return b }
  const title = document.createElement('b'), link = document.createElement('a')
  title.textContent = '演示站'
  link.textContent = 'GitHub'; link.href = 'https://github.com/touensan/RustDNS'; link.className = 'more'
  const tabs = [button('官网', () => visit('', 'guest')), button('登录页', () => visit('login', 'guest'), 'more'), button('用户中心', () => visit('account/console', 'user')), button('管理后台', () => visit('index', 'admin'))]
  const all = button('全部页面', () => { if (panel.hidden) list(); panel.hidden = !panel.hidden }, 'all')
  const close = button('×', () => { bar.remove(); panel.remove() }, 'x')
  close.setAttribute('aria-label', '收起演示工具条')
  bar.append(title, ...tabs, all, link, close)
  // 手机上先收成一小块，免得盖住底部按钮
  if (matchMedia('(max-width:760px)').matches) bar.className = 'small'
  title.onclick = () => { bar.classList.toggle('small'); panel.hidden = true }
  function list() {
    const head = document.createElement('header'), note = document.createElement('p')
    note.textContent = '点名称直接打开，身份会自动切换。数据都是虚构的，只存在你的浏览器里。'
    head.append(note, button('还原演示数据', () => { try { localStorage.removeItem(STORE) } catch { /* 浏览器不让存 */ } enter('guest'); location.href = ROOT }))
    panel.replaceChildren(head, ...directory().map(([name, as, items]) => {
      const section = document.createElement('section'), h = document.createElement('h3'), box = document.createElement('div')
      h.textContent = name
      box.append(...items.map(([text, to, prepare]) => button(text, () => visit(to, as, prepare))))
      section.append(h, box)
      return section
    }))
  }
  document.addEventListener('pointerdown', e => { if (!panel.hidden && !panel.contains(e.target) && !bar.contains(e.target)) panel.hidden = true })
  document.addEventListener('keydown', e => { if (e.key === 'Escape') panel.hidden = true })
  document.body.append(panel, bar)
  const mark = () => {
    const path = at(), on = /^(portal)?$/.test(path) ? 0 : /^(login|register|forgot)$/.test(path) ? 1 : /^(account|user)\//.test(path) ? 2 : who()?.admin && !/^(api-docs|maintenance|404|401|lock)/.test(path) ? 3 : -1
    tabs.forEach((b, i) => i === on ? b.setAttribute('aria-current', 'page') : b.removeAttribute('aria-current'))
  }
  mark()
  for (const name of ['pushState', 'replaceState']) { const old = history[name]; history[name] = function (...args) { const r = old.apply(this, args); mark(); return r } }
  addEventListener('popstate', mark)
}

// ---- 演示收银台，代替真实的支付页面 ----
function cashier() {
  const no = new URLSearchParams(location.search).get('no'), o = db.orders.find(x => x.orderNo === no), main = document.createElement('main')
  const back = result => { location.href = ROOT + 'payment/return?out_trade_no=' + encodeURIComponent(no) + '&type=' + (o?.paymentType || 'alipay') + '&' + result }
  main.innerHTML = '<h1>演示收银台</h1><p>真实站点会在这里打开支付宝或微信支付。演示站不会收款。</p><strong></strong><dl><dt>商品</dt><dd></dd><dt>订单号</dt><dd></dd></dl><button class="pay">模拟支付成功</button><button>取消支付</button>'
  main.querySelector('strong').textContent = o ? '¥ ' + Number(o.amount).toFixed(2) : '订单不存在'
  const [name, number] = main.querySelectorAll('dd'), [pay, cancel] = main.querySelectorAll('button')
  name.textContent = o?.subject || '-'; number.textContent = no || '-'; pay.disabled = !o
  pay.onclick = async () => { await fetch(API + '/demo/pay', { method: 'POST', body: JSON.stringify({ no }) }); back('trade_status=TRADE_SUCCESS') }
  cancel.onclick = () => back('status=fail')
  document.body.append(main)
}

document.addEventListener('DOMContentLoaded', () => {
  const css = document.createElement('style')
  css.textContent = CSS
  document.head.append(css)
  if (at() === 'demo-pay.html') return cashier()
  banner()
  let waiting = false
  new MutationObserver(() => {
    if (waiting) return
    waiting = true
    requestAnimationFrame(() => { waiting = false; fill() })
  }).observe(document.body, { childList: true, subtree: true })
  fill()
})

})()
