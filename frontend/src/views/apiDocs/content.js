// What the public API accepts and returns. Keep in step with
// crates/rustdns-http/src/routes/open_api.rs and crates/rustdns-domain/src/open_api.rs.
const page = [
  ['pageNum', '页码，从 1 开始，默认 1'],
  ['pageSize', '每页条数，默认 10，最大 200']
]
const record = {
  id: 1024, recordId: 1024, name: 'blog', type: 'A', line: 'default', value: '203.0.113.10',
  domainNameId: 1, domain: 'example.com', mainDomain: 'example.com', fqdn: 'blog.example.com',
  expireDate: '2027-04-02 08:30:00', status: 'enabled', statusCode: 0, wxstatus: 0, qqstatus: 0
}
const once = ['idempotencyKey', '防止重复扣费，自己生成一段不超过 128 字符的文字。网络超时后用同一个值重试，不会扣两次']

export const groups = [
  { title: '账号', items: [
    {
      id: 'balance', title: '查询积分', method: 'GET', path: '/balance', scope: '查询',
      reply: { points: '860.0000' }
    }
  ] },
  { title: '域名', items: [
    {
      id: 'domains', title: '可用的主域名', method: 'GET', path: '/domains', scope: '查询',
      note: '返回的 id 就是其他接口里的 domainId。', params: page,
      reply: [{ id: 1, domain: 'example.com', domainName: 'example.com', filingNumber: null, status: '0' }]
    },
    {
      id: 'plans', title: '域名的套餐和价格', method: 'GET', path: '/domains/{domainId}/plans', scope: '查询',
      note: '新建和续费时用返回的 id 作 planId。points 是新建价格，renewalPoints 是续费价格，有会员折扣时按折后价扣除。',
      sample: '/domains/1/plans',
      reply: [{ id: 3, monthsId: 3, name: '月付', days: 30, points: '12.000000', renewalPoints: '12.000000' }]
    },
    {
      id: 'types', title: '支持的记录类型', method: 'GET', path: '/record-types', scope: '查询',
      reply: ['A', 'CNAME', 'AAAA', 'TXT']
    }
  ] },
  { title: '解析', items: [
    {
      id: 'records', title: '解析列表', method: 'GET', path: '/records', scope: '查询',
      params: [['domainId', '只看某个主域名下的解析']].concat(page), sample: '/records?pageNum=1&pageSize=50',
      reply: [record]
    },
    {
      id: 'record', title: '解析详情', method: 'GET', path: '/records/{id}', scope: '查询', sample: '/records/1024',
      note: 'status 有 enabled（正常）、paused（已暂停）、expired（已过期）三种。', reply: record
    },
    {
      id: 'create', title: '新建解析', method: 'POST', path: '/records', scope: '新建解析',
      params: [
        ['domainId', '主域名 id', true], ['planId', '套餐 id', true],
        ['hostRecord', '前面的名字，例如 blog。可用字母、数字、连字符和点', true],
        ['recordType', '记录类型，例如 A、CNAME', true],
        ['recordValue', '记录值。A 填 IPv4 地址，CNAME 填域名', true],
        ['ttl', '缓存秒数，60 到 86400，默认 600'], ['recordLine', '线路，一般不用填'], once
      ],
      body: { domainId: 1, planId: 3, hostRecord: 'blog', recordType: 'A', recordValue: '203.0.113.10', ttl: 600 },
      reply: { recordId: 1024 }
    },
    {
      id: 'update', title: '修改解析', method: 'PUT', path: '/records/{id}', scope: '修改解析', sample: '/records/1024',
      note: '只传要改的字段，其他保持不变。不能换主域名。已过期的解析要先续费再改。',
      params: [['hostRecord', '名字'], ['recordType', '记录类型'], ['recordValue', '记录值'], ['ttl', '缓存秒数'], ['recordLine', '线路'], once],
      body: { recordValue: '203.0.113.20' }, reply: { recordId: 1024 }
    },
    {
      id: 'renew', title: '续费', method: 'POST', path: '/records/{id}/renew', scope: '续费', sample: '/records/1024/renew',
      note: '同一条解析在 60 秒内重复续费会返回 409。确实要连续续费，每次换一个新的 idempotencyKey。',
      params: [['planId', '套餐 id，不填就沿用原来的套餐'], once],
      body: { planId: 3, idempotencyKey: 'renew-1024-202704' },
      reply: { recordId: 1024, orderId: 1024, expireTime: '2027-05-02 08:30:00' }
    },
    {
      id: 'delete', title: '删除解析', method: 'DELETE', path: '/records/{id}', scope: '删除解析', sample: '/records/1024',
      note: '删除后不能恢复，剩余时长不退积分。DNS 平台删完之前，这个名字不能重新使用，一般只要几秒。', reply: { recordId: 1024, deleted: true }
    }
  ] }
]

export const codes = [
  ['200', '成功'],
  ['400', '参数不对，或者解析已过期'],
  ['401', '没带密钥，或密钥无效、已停用、已过期'],
  ['403', '密钥没有这项权限或不能管理这个域名，也可能是账号没实名、解析数量已满'],
  ['404', '没有这条数据'],
  ['409', '和已有数据冲突，例如名字已被使用、重复续费'],
  ['429', '调用太频繁，等 1 分钟再试'],
  ['500、503', '服务暂时有问题，稍后重试']
]

// One finished job per language: point a name at the current address of this machine.
export const samples = {
  curl: base => `# 查看积分
curl -H "X-API-Key: 你的密钥" ${base}/balance

# 新建解析
curl -X POST ${base}/records \\
  -H "X-API-Key: 你的密钥" \\
  -H "Content-Type: application/json" \\
  -d '{"domainId":1,"planId":3,"hostRecord":"blog","recordType":"A","recordValue":"203.0.113.10"}'`,
  Python: base => `import requests

API = "${base}"
HEADERS = {"X-API-Key": "你的密钥"}

def call(method, path, **kwargs):
    reply = requests.request(method, API + path, headers=HEADERS, timeout=15, **kwargs).json()
    if reply["code"] != 200:
        raise RuntimeError(f'{reply["code"]} {reply["msg"]}')
    return reply["data"]

# 把 blog 这条解析改到新的服务器
for item in call("GET", "/records", params={"pageSize": 200}):
    if item["name"] == "blog":
        call("PUT", f'/records/{item["id"]}', json={"recordValue": "203.0.113.20"})`,
  PHP: base => `<?php
function call($method, $path, $body = null) {
    $ch = curl_init('${base}' . $path);
    curl_setopt_array($ch, [
        CURLOPT_CUSTOMREQUEST => $method,
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_TIMEOUT => 15,
        CURLOPT_HTTPHEADER => ['X-API-Key: 你的密钥', 'Content-Type: application/json'],
    ]);
    if ($body !== null) curl_setopt($ch, CURLOPT_POSTFIELDS, json_encode($body));
    $reply = json_decode(curl_exec($ch), true);
    if (($reply['code'] ?? 0) !== 200) throw new Exception($reply['msg'] ?? '请求失败');
    return $reply['data'];
}

// 把 blog 这条解析改到新的服务器
foreach (call('GET', '/records?pageSize=200') as $item) {
    if ($item['name'] === 'blog') call('PUT', '/records/' . $item['id'], ['recordValue' => '203.0.113.20']);
}`,
  'Node.js': base => `// Node.js 18 以上，保存为 .mjs 文件
const call = async (method, path, body) => {
  const res = await fetch('${base}' + path, {
    method,
    headers: { 'X-API-Key': '你的密钥', 'Content-Type': 'application/json' },
    body: body && JSON.stringify(body),
  })
  const reply = await res.json()
  if (reply.code !== 200) throw new Error(reply.code + ' ' + reply.msg)
  return reply.data
}

// 把 blog 这条解析改到新的服务器
for (const item of await call('GET', '/records?pageSize=200')) {
  if (item.name === 'blog') await call('PUT', '/records/' + item.id, { recordValue: '203.0.113.20' })
}`
}
