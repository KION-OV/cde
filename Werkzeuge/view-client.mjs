// In VIEW lokal einbinden. Beide Origins stammen aus der Installation.
export function connectView({cdeOrigin,viewOrigin,onLock}) {
  if(location.origin!==viewOrigin||new URL(cdeOrigin).origin!==cdeOrigin||
     !cdeOrigin.startsWith('https://')||cdeOrigin===viewOrigin||
     !window.opener||location.hash!=='#cde'||typeof onLock!=='function')
    throw Error('VIEW über den persönlichen CDE-Zugang öffnen')
  return new Promise((resolve,reject)=>{
    const source=window.opener
    const timeout=setTimeout(()=>{
      window.removeEventListener('message',receive)
      reject(Error('CDE hat nicht geantwortet'))
    },30000)
    function receive(event){
      if(event.origin!==cdeOrigin||event.source!==source||event.data?.type!=='kionov.cde.read/1')return
      window.removeEventListener('message',receive)
      clearTimeout(timeout)
      const {id,z,until,token}=event.data
      if(!Number.isSafeInteger(id)||id<1||![0,1].includes(z)||!Number.isSafeInteger(until)||
         !/^cdeview_[A-Za-z0-9_-]{43}$/.test(token))return reject(Error('Ungültige Übergabe'))
      let open=true,current=null
      const ctrl=new AbortController()
      function lock(){
        if(!open)return
        open=false
        ctrl.abort()
        clearInterval(poll)
        clearTimeout(end)
        window.removeEventListener('pagehide',lock)
        onLock()
      }
      async function api(op,j){
        try {
          if(!open||Date.now()>=until*1000)throw Error()
          const r=await fetch(cdeOrigin+'/api',{method:'POST',credentials:'omit',
            cache:'no-store',redirect:'error',referrerPolicy:'no-referrer',signal:ctrl.signal,
            headers:{Authorization:'Bearer '+token,'Content-Type':'application/json'},
            body:JSON.stringify({id,z,op,j})})
          if(!r.ok||!open)throw Error()
          const data=await r.json()
          if(!open||Date.now()>=until*1000)throw Error()
          return data
        } catch {lock();throw Error('VIEW-Zugriff nicht bestätigt')}
      }
      async function register(){
        const r=await api('sicht')
        if(r.id!==id||current&&!r.blaetter.some(b=>b.gilt===current.j&&b.rev.some(v=>v.hash===current.hash))){
          lock()
          throw Error('Freigabe geändert')
        }
        return r
      }
      async function original(j,hash){
        const d=await api('datei',j)
        try{
          if(d.hash!==hash||!/^([a-f0-9]{2})+$/.test(d.bytes))throw Error()
          const bytes=new Uint8Array(d.bytes.length/2)
          for(let i=0;i<bytes.length;i++)bytes[i]=parseInt(d.bytes.slice(i*2,i*2+2),16)
          const check=new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))
          if(!open||'sha256:'+Array.from(check,b=>b.toString(16).padStart(2,'0')).join('')!==hash)throw Error()
          current={j,hash}
          return {...d,bytes}
        }catch{lock();throw Error('Original stimmt nicht mit der Freigabe überein')}
      }
      const end=setTimeout(lock,Math.max(0,until*1000-Date.now()))
      const poll=setInterval(()=>register().catch(lock),30000)
      window.addEventListener('pagehide',lock)
      resolve({id,z,until,register,original,lock})
    }
    window.addEventListener('message',receive)
    source.postMessage({type:'kionov.view.ready/1'},cdeOrigin)
  })
}
