import http from 'node:http'
import {randomBytes, createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import * as oidc from 'openid-client'

const stages = {
  production: 'https://login.kionov.com/realms/kionov',
  beta: 'https://login-beta.kionov.com/realms/kionov-beta',
  development: 'https://login-dev.kionov.com/realms/kionov-dev'
}
const random = () => randomBytes(32).toString('base64url')
const now = () => Math.floor(Date.now()/1000)
const check = ok => {if (!ok) throw Error('Anmeldung prüfen')}
export const person = (issuer,sub) => createHash('sha256').update(issuer+'\0'+sub).digest('hex')
const cookie = (n,v,age) => '__Host-cde-'+n+'='+v+'; Max-Age='+age+'; Secure; HttpOnly; SameSite=Lax; Path=/'
function getCookie(req,name) {
  const values=(req.headers.cookie||'').split(/;\s*/).filter(x=>x.startsWith('__Host-cde-'+name+'='))
  return values.length===1 ? values[0].split('=')[1] : ''
}
export function configuration(stage,domain,clientId,secret) {
  check(Object.hasOwn(stages,stage)&&/^(?:[a-z0-9-]+\.)+[a-z]{2,}$/.test(domain))
  check(/^kionov-cde-web(?:-[a-z0-9-]+)?$/.test(clientId)&&secret.length>=32)
  const issuer=stages[stage], base=issuer+'/protocol/openid-connect/'
  const cfg=new oidc.Configuration({
    issuer,authorization_endpoint:base+'auth',token_endpoint:base+'token',
    jwks_uri:base+'certs',introspection_endpoint:base+'token/introspect',
    revocation_endpoint:base+'revoke',response_types_supported:['code'],
    subject_types_supported:['public'],id_token_signing_alg_values_supported:['RS256'],
    code_challenge_methods_supported:['S256'],authorization_response_iss_parameter_supported:true
  },clientId,{id_token_signed_response_alg:'RS256'},oidc.ClientSecretBasic(secret))
  oidc.enableNonRepudiationChecks(cfg)
  cfg.timeout=12
  return {cfg,issuer,clientId,origin:'https://'+domain}
}
export function gateway({cfg,issuer,clientId,origin},secret,view=process.env.CDE_VIEW_ORIGIN||'') {
  check(!view||(/^https:\/\/(?:[a-z0-9-]+\.)+[a-z]{2,}$/.test(view)&&view!==origin))
  check(/^[0-9a-f]{64}$/.test(secret))
  const backend='http://127.0.0.1:8971'
  const flows=new Map(),sessions=new Map(),sync=new Map()
  function remove(s) {
    if (!s) return
    sessions.delete(s.id)
    for (const [k,v] of sync) if(v.id===s.id) sync.delete(k)
  }
  setInterval(()=>{
    for(const [k,d] of sync)if(d.until<=now())sync.delete(k)
    for(const [id,f] of flows) if(f.until<=now()) flows.delete(id)
    for(const s of sessions.values()) if(s.until<=now()) remove(s)
  },30000).unref()

  function live(s) {check(s&&sessions.get(s.id)===s&&s.until>now())}
  async function active(s) {
    live(s)
    if(!s.pending) s.pending=(async()=>{
      if(s.exp<=now()+30) {
        const grant=await oidc.refreshTokenGrant(cfg,s.refresh)
        s.token=grant.access_token
        if(grant.refresh_token) s.refresh=grant.refresh_token
      }
      const result=await oidc.tokenIntrospection(cfg,s.token)
      check(result.active===true&&result.sub===s.sub&&result.iss===issuer&&
            result.client_id===clientId&&Number.isSafeInteger(result.exp)&&result.exp>now())
      s.exp=result.exp
    })().catch(e=>{remove(s);throw e}).finally(()=>{s.pending=null})
    await s.pending
    live(s)
  }
  async function call(s,q) {
    live(s)
    const result=await fetch(backend+'/api',{method:'POST',redirect:'error',
      headers:{'Authorization':'Bearer '+secret,'X-CDE-Identity':s.person,'Content-Type':'application/json'},
      body:JSON.stringify({...q,_generation:s.grants.get(q.id)||''}),signal:AbortSignal.timeout(120000)})
    const data=await result.json()
    live(s)
    return {ok:result.ok,data}
  }
  async function memberships(s,initial=false) {
    const {ok,data}=await call(s,{op:'liste'})
    check(ok)
    if(initial) {
      s.admin=data.admin===true
      for(const [id,,g] of data.projekte) if(g) s.grants.set(id,g)
    }
    check(s.admin===data.admin)
    const projects=data.projekte.filter(([id,,g,owner])=>owner===true||(g&&g===s.grants.get(id)))
    return {admin:s.admin,buero:data.buero,kontext:Object.fromEntries(projects.map(([id])=>[id,data.kontext[id]])),projekte:projects.map(([id,t])=>[id,t])}
  }
  async function handle(req,res) {
    const fail=()=>{throw Error()}
    const send=(code,v)=>{res.writeHead(code,{'Content-Type':'application/json'});res.end(JSON.stringify(v))}
    const go=url=>{res.writeHead(303,{Location:url});res.end()}
    const u=new URL(req.url,origin),path=u.pathname
    check(u.origin===origin&&req.headers.host===new URL(origin).host)
    if(req.method==='GET'&&['/','/health','/sync.ps1','/inter.ttf','/semi.ttf','/marke.png'].includes(path)){
      const r=await fetch(backend+path,{redirect:'error'})
      check(r.ok)
      res.setHeader('Content-Type',r.headers.get('content-type'))
      if(path!=='/')return res.end(Buffer.from(await r.arrayBuffer()))
      const nonce=random()
      const html=(await r.text()).replace('<html lang="de">','<html lang="de" data-kionov="1">')
        .replace('<script>','<script nonce="'+nonce+'">')
        .replace('<form id="enter">','<form id="enter" hidden>')
      check(html.includes('data-kionov="1"')&&html.includes('nonce="'+nonce+'"'))
      res.setHeader('Content-Security-Policy',"default-src 'self'; style-src 'unsafe-inline'; script-src 'nonce-"+nonce+"'; frame-src blob:; img-src blob: data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'")
      return res.end(html)
    }
    const sid=getCookie(req,'session')
    if(req.method==='GET'&&path==='/login'){
      check(flows.size<512&&sessions.size<512)
      const verifier=oidc.randomPKCECodeVerifier(),state=oidc.randomState(),nonce=oidc.randomNonce()
      const id=random()
      const url=oidc.buildAuthorizationUrl(cfg,{scope:'openid',response_type:'code',redirect_uri:origin+'/callback',
        state,nonce,code_challenge:await oidc.calculatePKCECodeChallenge(verifier),code_challenge_method:'S256'})
      flows.set(id,{state,verifier,nonce,until:now()+300})
      res.setHeader('Set-Cookie',cookie('flow',id,300))
      return go(url.href)
    }
    if(req.method==='GET'&&path==='/callback'){
      const id=getCookie(req,'flow'),f=flows.get(id)
      flows.delete(id)
      res.setHeader('Set-Cookie',cookie('flow','',0))
      check(f&&f.until>now()&&u.searchParams.get('iss')===issuer&&u.searchParams.get('state')===f.state)
      const t=await oidc.authorizationCodeGrant(cfg,u,{pkceCodeVerifier:f.verifier,
        expectedNonce:f.nonce,expectedState:f.state,idTokenExpected:true})
      const c=t.claims()
      check(c.iss===issuer&&typeof c.sub==='string'&&c.sub.trim()&&(!c.azp||c.azp===clientId)&&t.refresh_token)
      const s={id:random(),person:person(issuer,c.sub),sub:c.sub,token:t.access_token,
        refresh:t.refresh_token,exp:c.exp,until:now()+28800,grants:new Map()}
      sessions.set(s.id,s)
      try {await active(s);await memberships(s,true)} catch {remove(s);fail()}
      remove(sessions.get(sid))
      res.setHeader('Set-Cookie',[cookie('flow','',0),cookie('session',s.id,28800)])
      return go('/')
    }
    const fromView=!!view&&req.headers.origin===view&&path==='/api'
    if(fromView){
      res.setHeader('Access-Control-Allow-Origin',view)
      res.setHeader('Vary','Origin')
      res.setHeader('Access-Control-Allow-Headers','Content-Type, Authorization')
      res.setHeader('Access-Control-Allow-Methods','POST')
      if(req.method==='OPTIONS'){res.writeHead(204);return res.end()}
    }
    if(req.method!=='POST'||!['/api','/session','/logout','/sync','/view'].includes(path))return send(404,{})
    const authorization=req.headers.authorization
    const device=authorization?.startsWith('Bearer ')?sync.get(authorization.slice(7)):undefined
    if(authorization!==undefined)check(device&&path==='/api'&&!sid&&device.until>now()&&(device.kind==='/view'?fromView:!req.headers.origin))
    else check(req.headers.origin===origin)
    const s=sessions.get(device?.id||sid)
    if(path==='/logout'){
      remove(s)
      res.setHeader('Set-Cookie',cookie('session','',0))
      if(s) await oidc.tokenRevocation(cfg,s.refresh).catch(()=>{})
      return send(200,{})
    }
    check(req.headers['content-type']?.split(';')[0]==='application/json')
    const length=Number(req.headers['content-length'])
    check(Number.isSafeInteger(length)&&length>0&&length<210*1024*1024)
    live(s)
    const chunks=[]
    for await(const part of req)chunks.push(part)
    const q=JSON.parse(Buffer.concat(chunks).toString('utf8'))
    await active(s)
    if(path==='/session')return send(200,{person:s.person,until:s.until,view})
    if(device?.kind==='/view'){
      const valid=()=>check(sync.get(authorization.slice(7))===device&&device.until>now())
      valid()
      if(q.op==='liste'){
        const data=await memberships(s)
        valid()
        const projekte=data.projekte.filter(([id])=>id===device.project)
        check(projekte.length===1)
        return send(200,{projekte})
      }
      check(device.project===q.id&&device.z===q.z&&['sicht','datei'].includes(q.op))
      const r=await call(s,{id:q.id,z:q.z,j:q.j,op:q.op==='sicht'?'viewSicht':'viewDatei'})
      valid()
      return send(r.ok?200:403,r.data)
    }
    if(device)check(sync.get(authorization.slice(7))===device&&device.project===q.id&&
      ['profil','syncStatus','syncGet','syncPut','syncMove','datei'].includes(q.op)&&
      (q.op!=='datei'||q.z===0))
    if(path==='/sync'||path==='/view'){
      check(Number.isSafeInteger(q.id)&&q.id>0)
      for(const [k,v] of sync)if(v.id===s.id&&v.project===q.id&&v.kind===path)sync.delete(k)
      if(q.revoke===true)return send(200,{})
      check(q.issue===true&&(await call(s,{op:'profil',id:q.id,z:0})).ok)
      const reading=path==='/view'
      check(!reading||(view&&[0,1].includes(q.z)))
      const token=(reading?'cdeview_':'cdesync_')+random()
      const until=reading?Math.min(s.until,now()+900):s.until
      sync.set(token,{id:s.id,project:q.id,kind:path,z:q.z,until})
      return send(200,{token,until})
    }
    if(q.op==='liste')return send(200,await memberships(s))
    if(!s.admin&&!['bueroAnlegen','postfach','annehmen','ablehnen'].includes(q.op))check(s.grants.has(q.id))
    const result=await call(s,q)
    if(device)check(sync.get(authorization.slice(7))===device)
    if(result.ok&&q.op==='bueroAnlegen')s.admin=true
    if(result.ok&&q.op==='verlassen')s.grants.delete(q.id)
    if(result.data.error==='Projektzugriff entzogen'){
      remove(s)
      return send(401,{error:'Projektzugriff entzogen'})
    }
    return send(result.ok?200:409,result.data)
  }
  return (req,res)=>{
    res.setHeader('Cache-Control','no-store')
    res.setHeader('Referrer-Policy','no-referrer')
    res.setHeader('X-Content-Type-Options','nosniff')
    handle(req,res).catch(()=>{
      if(!res.headersSent)res.writeHead(401,{'Content-Type':'application/json'})
      res.end(JSON.stringify({error:'KIONOV-Anmeldung erforderlich. Bitte neu anmelden.',denied:true}))
    })
  }
}
if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  const read=name=>readFileSync('/run/secrets/'+name,'utf8').trim()
  const cfg=configuration(process.env.CDE_STAGE,process.env.CDE_DOMAIN,process.env.CDE_CLIENT_ID,read('oidc'))
  const server=http.createServer(gateway(cfg,read('gate')))
  server.maxConnections=64
  server.listen(8972,'127.0.0.1')
}
