// Run only against the disposable G5 fixture. Output contains paths, never query values or credentials.
'use strict'
const { chromium } = require(process.env.PLAYWRIGHT_PATH || 'playwright')
const { G3_PORT, G3_PASSWORD, CHROMIUM_PATH } = process.env
if (!/^\d+$/.test(G3_PORT || '') || !G3_PASSWORD) throw Error('Missing fixture settings')
const base = 'http://127.0.0.1:' + G3_PORT
const excluded = /\/(?:commercial-?license|license|redis|cache(?:list)?|pages|whiteyun-?pages|hosting-admin|registration(?:-admin)?|domain-?registration|domain-register|ai(?:-detection|-?assistant)?|risk[^/]*|account-?risk[^/]*|manual-?traffic-?policy|rainyun[^/]*|talent|gen(?:-edit)?|integration-?test|stage|druid|swagger|legacy-?updater|version\/update|cdnfly)(?:\/|$)/i
const labels = /商业授权|授权管理|软件授权|Redis|缓存监控|缓存列表|静态托管|Pages托管|一级域名注册|域名注册管理|注册商设置|AI(?:人工介入|检查|模型|大模型|助手|自动检测|检测|违规)|违规检测|账号风控|流量风控|风险自检|手动流量策略|雨云|达人计划|达人榜|代码生成|阶段演练|集成测试|对接测试中心|人工策略|检查更新|在线更新|CDNFly|CDN检测|幻影导入/ig
const required = ['commercialLicense','redisCache','pagesHosting','domainRegistration','localAiDetection',
  'aiAssistant','rainyunRewards','codeGenerator','integrationTest','legacyUpdater','proRiskSaas','proCdnSaas']
// Saved menu entries that now open a group of the site settings page.
const moved = {'/finance/identity':'/site/settings','/finance/settings':'/site/settings'}
const errors = []
const fail = (...items) => { errors.push(items); console.log('FAIL', ...items) }
function flags(role, data) {
  for (const key of required) if (data?.[key] !== false) fail(role,'capability',key)
}
function routes(role, rows, parent='') {
  return rows.flatMap(r => {
    const path = r.path.startsWith('/') ? r.path : parent + '/' + r.path
    if (!/^\/[a-z\d_/-]+$/i.test(path) || path.startsWith('//')) {
      fail(role,'unexpected menu path')
      return []
    }
    if (excluded.test(path) || excluded.test('/'+r.component) || r.meta?.title?.match(labels)) {
      fail(role,'excluded menu',path)
      return []
    }
    if (r.hidden) return []
    if (r.children?.length) return routes(role,r.children,path)
    const query = r.query ? new URLSearchParams(JSON.parse(r.query)).toString() : ''
    return [path + (query ? '?' + query : '')]
  })
}
async function run(browser, role) {
  const ctx = await browser.newContext({ viewport:{width:1440,height:950}, serviceWorkers:'block' })
  try {
    let paths = ['/','/login','/forgot','/register','/portal']
    const api = async (path,options={})=>{
      const response = await ctx.request.fetch(base+'/prod-api/'+path,{maxRedirects:0,...options})
      const body = await response.json()
      if (body.code!==200) throw Error('Unexpected '+path+' response')
      return body
    }
    if(role==='guest') flags(role,(await api('dnsr1/public/portal')).data.features)
    else {
      const password = role==='admin' ? G3_PASSWORD : G3_PASSWORD.slice(0,18)
      const { token } = await api('login',{method:'POST',data:{username:role,password}})
      await ctx.addCookies([{name:'Admin-Token',value:token,url:base}])
      const headers = {Authorization:'Bearer '+token}
      flags(role,(await api('getInfo',{headers})).features)
      paths=routes(role,(await api('getRouters',{headers})).data)
      if(!paths.some(p=>p.startsWith('/account/console'))) fail(role,'missing console')
      if(role==='admin') {
        paths.unshift('/index')
        for (const key of ['/finance/settings','/system/user','/monitor/job'])
          if(!paths.some(p=>p.split('?')[0]===key)) fail(role,'missing menu',key)
      } else if(paths.some(p=>!p.startsWith('/account/'))) fail(role,'privileged menu')
    }
    const p = await ctx.newPage()
    p.setDefaultTimeout(9000)
    const calls = [], pending = []
    let current=''
    await ctx.route('**/*',r=>{
      const url=new URL(r.request().url())
      if(url.origin!==base || excluded.test(url.pathname)){
        fail(role,current,'blocked',url.origin===base?url.pathname:'external')
        return r.abort()
      }
      return r.continue()
    })
    p.on('pageerror',e=>fail(role,current,'uncaught',e.name))
    p.on('console',m=>{ if(m.type()==='error') fail(role,current,'console error') })
    p.on('requestfailed',r=>fail(role,current,'network failure',new URL(r.url()).pathname))
    p.on('response',r=>{
      const path=new URL(r.url()).pathname
      const at=current
      if(r.status()>=400) fail(role,at,path,r.status())
      if(!path.startsWith('/prod-api/')) return
      calls.push(path)
      if(r.headers()['content-type']?.includes('application/json')) pending.push(r.json().then(body=>{
        if(body?.code!==undefined && body.code!==200) fail(role,at,path,'API',body.code)
      }).catch(()=>fail(role,at,path,'invalid JSON')))
    })
    async function check(key){
      const txt=await p.locator('body').innerText()
      if(txt.trim().length<5) fail(role,current,key,'empty')
      const leaks=txt.replace(/\s+/g,'').match(labels)
      if(leaks) fail(role,current,key,'visible',...new Set(leaks))
      const links=await p.locator('a[href]:visible').evaluateAll(nodes=>nodes.map(a=>a.pathname))
      for(const path of links) if (excluded.test(path)) fail(role,current,key,'link',path)
    }
    for(const entry of paths){
      current=entry.split('?')[0]
      const count=calls.length
      try {
        await p.goto(base+entry,{waitUntil:'networkidle',timeout:16000})
        if(new URL(p.url()).pathname.replace(/\/$/,'')!==(moved[current] || current).replace(/\/$/,'')) fail(role,current,'redirect',new URL(p.url()).pathname)
        await check('page')
        if(current==='/finance/settings'){
          const tabs=p.locator('.settings-nav > button:visible')
          const n=await tabs.count()
          if(n<4)fail(role,current,'missing tabs')
          for(let i=0;i<n;i++){
            const item=tabs.nth(i)
            await item.click()
            await p.waitForTimeout(140)
            await check('tab-'+i)
          }
        }
        await Promise.all(pending.splice(0))
        console.log('VISIT',role,current,calls.length-count,...new Set(calls.slice(count)))
      } catch(e) {fail(role,current,'visit error',e.name)}
    }
    if(role!=='guest'){
      // An old bookmark must land on an allowed page without fetching the hidden module.
      for(const tab of ['registration','pages','risk','selfCheck']){
        current='blocked-tab-'+tab
        await p.goto(base+'/account/console?tab='+tab,{waitUntil:'networkidle',timeout:16000})
        if(new URL(p.url()).pathname!=='/account/console' || new URL(p.url()).searchParams.get('tab')===tab) fail(role,current,'unguarded')
        await check('redirect')
      }
    }
    await Promise.all(pending)
    console.log('SUMMARY',role,paths.length,calls.length)
  } finally { await ctx.close() }
}
async function main(){
  const browser=await chromium.launch({executablePath:CHROMIUM_PATH,args:['--no-sandbox','--disable-dev-shm-usage']})
  try {
    const chosen=process.argv.slice(2)
    const roles=['guest','visitor4','tenant4','admin'].filter(r=>!chosen.length||chosen.includes(r))
    if(!roles.length)throw Error('Missing fixture role')
    for(let i=0;i<roles.length;i+=2)
      await Promise.all(roles.slice(i,i+2).map(r=>run(browser,r).catch(e=>fail(r,'fixture',e.name))))
    if(errors.length)process.exitCode=1
  } finally {await browser.close()}
}
main().catch(e=>{console.error('Fixture stopped',e.name);process.exitCode=1})
