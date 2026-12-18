// Isolierter Test. Signaturen werden nur mit flüchtigen Schlüsseln erzeugt.
import {strict as assert} from 'node:assert'
import {generateKeyPairSync,sign,randomBytes,createHash} from 'node:crypto'
import {once} from 'node:events'
import http from 'node:http'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {mkdtempSync, writeFileSync,rmSync} from 'node:fs'
import {spawn} from 'node:child_process'
import * as oidc from 'openid-client'
import {configuration,gateway,person} from './gate.mjs'

const tmp=mkdtempSync(join(tmpdir(),'cde-anmeldung-'))
const random=()=>randomBytes(32).toString('hex')
const secret=random(),file=join(tmp,'gate')
writeFileSync(file,secret,{mode:0o600})
const {publicKey,privateKey}=generateKeyPairSync('rsa',{modulusLength:2048})
const jwk={...publicKey.export({format:'jwk'}),kid:'lokal',alg:'RS256',use:'sig'}
const opt=configuration('development','cde.invalid','kionov-cde-web',random())
const {issuer,clientId,origin,cfg}=opt
const lead=random(),member=random(),revoked=new Set()
const to64=obj=>Buffer.from(JSON.stringify(obj)).toString('base64url')
let pending
cfg[oidc.customFetch]=async(url,options)=>{
  assert.ok(String(url).startsWith(issuer+'/protocol/openid-connect/'))
  const endpoint=new URL(url).pathname.split('/').pop()
  if(endpoint==='certs')return Response.json({keys:[jwk]})
  const args=new URLSearchParams(options.body)
  const seconds=Math.floor(Date.now()/1000)
  if(endpoint==='introspect'){
    const sub=args.get('token')
    return Response.json({active:!revoked.has(sub),iss:issuer,sub,client_id:clientId,exp:seconds+300})
  }
  if(endpoint==='revoke')return new Response(null,{status:200})
  assert.equal(endpoint,'token')
  assert.equal(createHash('sha256').update(args.get('code_verifier')).digest('base64url'),pending.challenge)
  const sub=args.get('code')
  const h=to64({alg:'RS256',kid:'lokal'})+'.'+to64({iss:issuer,sub,aud:clientId,iat:seconds,exp:seconds+300,nonce:pending.nonce})
  const id_token=h+'.'+sign('sha256',Buffer.from(h),privateKey).toString('base64url')
  return Response.json({access_token:sub,id_token,refresh_token:random(),token_type:'Bearer',expires_in:300})
}
const service=spawn(process.argv[2],['--serve',join(tmp,'test.sqlite')],{windowsHide:true,
 env:{...process.env,CDE_HOSTED:'1',CDE_PORT:'8971',CDE_GATE_FILE:file,CDE_LEAD_ID:person(issuer,lead)}})
const server=http.createServer(gateway(opt,secret,'https://view.invalid'))
function call(path,cookie,body,bearer){
 const data=body?JSON.stringify(body):null
 return new Promise((resolve,reject)=>{
  const req=http.request({host:'127.0.0.1',port:server.address().port,path,method:data?'POST':'GET',
   headers:{host:'cde.invalid',...(bearer?(bearer.startsWith('cdeview_')?{origin:'https://view.invalid'}:{}):{origin}),...(cookie?{cookie}:{}),...(bearer?{Authorization:'Bearer '+bearer}:{}),
   ...(data?{'content-type':'application/json','content-length':Buffer.byteLength(data)}:{})}},res=>{
    let text=''
    res.on('data',v=>text+=v).on('end',()=>resolve({code:res.statusCode,headers:res.headers,data:text&&path!=='/'?JSON.parse(text):text}))
   })
  req.on('error',reject);req.end(data)
 })
}
async function login(sub){
 const first=await call('/login')
 assert.equal(first.code,303)
 const query=new URL(first.headers.location).searchParams
 pending={nonce:query.get('nonce'),challenge:query.get('code_challenge')}
 const cookie=first.headers['set-cookie'][0].split(';')[0]
 const path='/callback?'+new URLSearchParams({iss:issuer,state:query.get('state'),code:sub})
 const response=await call(path,cookie)
 assert.equal(response.code,303)
 assert.equal((await call(path,cookie)).code,401)
 return response.headers['set-cookie'][1].split(';')[0]
}
try{
 await Promise.race([once(service.stdout,'data'),once(service,'exit').then(()=>{throw Error('Port 8971 muss frei sein')})])
 server.listen(0,'127.0.0.1');await once(server,'listening')
 const page=await call('/')
 assert.ok(page.data.includes('data-kionov="1"'))
 const admin=await login(lead),before=await login(member)
 const post=(cookie,op,params={})=>call('/api',cookie,{id:1,z:0,op,...params})
 const mutate=async(op,options={})=>{
   const version=(await post(admin,'sicht')).data.version
   const response=await post(admin,op,{version,...options})
   assert.equal(response.code,200,response.data.error)
 }
 assert.equal((await post(admin,'neu',{name:'Test'})).code,200)
 await mutate('person',{rolle:1,name:'Fachbüro'})
 const code=(await call('/session',before,{})).data.person
 assert.equal(code,person(issuer,member))
 await mutate('einladen',{f:1,person:code,tage:2})
 const cancel=(await post(before,'postfach')).data.offen[0]
 assert.equal(cancel.firma,'Fachbüro')
 await mutate('zurueckziehen',{f:1,n:cancel.n})
 assert.equal((await post(before,'annehmen',{n:cancel.n})).code,409)
 await mutate('einladen',{f:1,person:code,tage:7})
 const invite=(await post(before,'postfach')).data.offen[0]
 assert.equal((await post(before,'annehmen',{n:invite.n})).code,200)
 assert.equal((await post(before,'annehmen',{n:invite.n})).code,409)
 assert.equal((await post(before,'sicht')).code,401)
 const first=await login(member)
 assert.equal((await post(first,'sicht')).data.rolle,1)
 assert.equal((await post(first,'bueroAnlegen',{name:'Nord'})).code,200)
 assert.equal((await post(first,'neu',{name:'Eigenes Projekt'})).data.id,2)
 assert.equal((await post(first,'sicht')).data.rolle,1)
 assert.equal((await post(first,'sicht',{id:2})).data.rolle,0)
 assert.deepEqual((await post(admin,'liste')).data.projekte,[[1,'Test']])
 assert.equal((await post(first,'bilanz')).data.projekte.length,1)
 assert.equal((await post(first,'bilanz')).data.projekte[0].id,2)
 await mutate('verantwortung',{f:1})
 assert.equal((await post(admin,'sicht')).data.verantwortung,1)
 const device=(await call('/sync',first,{issue:true,id:1})).data.token
 const sync=(token,id=1,op='syncStatus')=>call('/api',null,{op,id,z:1},token)
 assert.equal((await sync(device)).code,200)
 assert.equal((await sync(device,2)).code,401)
 assert.equal((await sync(device,1,'archiv')).code,401)
 const view=(await call('/view',first,{issue:true,id:1,z:1})).data.token
 assert.ok(view.startsWith('cdeview_'))
 assert.deepEqual((await sync(view,0,'liste')).data.projekte,[[1,'Test']])
 assert.deepEqual(Object.keys((await sync(view,1,'sicht')).data).sort(),['blaetter','id','wer'])
 assert.equal((await call('/api',null,{op:'sicht',id:1,z:0},view)).code,401)
 assert.equal((await sync(view)).code,401)
 assert.equal((await sync(view,1,'datei')).code,403)
 const change={stand:0,buero:1,grund:'Austritt',firma:'Test',users:[{id:'42345d22-12ac-496e-baaa-aaaaaaaaaaaa',role:'employee',status:'inactive',wer:code}]}
 const preview=await post(admin,'coreAnwenden',change)
 assert.equal(preview.data.vorschau.entzug.length,1)
 assert.equal((await post(admin,'coreAnwenden',{...change,pruefung:preview.data.pruefung})).code,200)
 assert.equal((await post(admin,'verbinden',{f:1,person:code,version:(await post(admin,'sicht')).data.version})).code,409)
 const undo={stand:1,buero:1,grund:'Korrektur'}
 const back=await post(admin,'coreZurueck',undo)
 assert.equal((await post(admin,'coreZurueck',{...undo,pruefung:back.data.pruefung})).code,200)
 assert.equal((await post(admin,'sicht')).data.verantwortung,0)
 assert.deepEqual((await post(first,'liste')).data.projekte,[[2,'Eigenes Projekt']])
 assert.equal((await sync(view,0,'liste')).code,401)
 await mutate('verbinden',{f:1,person:code})
 assert.equal((await sync(device)).code,401)
 assert.equal((await post(first,'sicht')).code,401)
 const second=await login(member)
 assert.equal((await post(second,'sicht')).code,200)
 const other=(await call('/sync',second,{issue:true,id:1})).data.token
 await call('/logout',second,{})
 assert.equal((await sync(other)).code,401)
 revoked.add(lead)
 assert.equal((await post(admin,'liste')).code,401)
 console.log('OK · Signatur, PKCE, Rückruf, Einladung, VIEW, Bindung, Entzug, Neuvergabe, Sync, Logout und zentrale Sperre')
}finally{
 server.close()
 if(service.exitCode===null){service.kill();await once(service,'exit')}
 rmSync(tmp,{recursive:true,maxRetries:3})
}
