// Offline projection of a run-physical prefix. All ticks and wide
// identifiers remain exact, including when the drawing spans a very long run.
const {verifyDuties,crewAt}=require("./sheet_crew.js")
const byteLimit=8*1024*1024
const idPattern=/^[0-9a-f]{16}$/,anchor=/^[0-9a-f]{32}$/,digest=/^[0-9a-f]{64}$/
const max64=(1n<<64n)-1n,maxTick=max64>>1n
const moves=["enter","head_exit","rear_clear"]
const phases={proposed:1,granted:4,work_started:5,overrun:8,work_completed:1,released:2,
  enter:3,head_exit:3,rear_clear:2,switch:5,meter:8,refuel:4,supply:1,crew:6}
function check(ok,message){
  if(!ok)throw Error(message)
}
function shape(v,fields){
  const names=fields.split(" ")
  check(v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===names.length&&
    names.every(k=>Object.hasOwn(v,k)),"Expected fields "+fields)
}
function list(v,limit=4096,min=0){
  check(Array.isArray(v)&&v.length>=min&&v.length<=limit,"Invalid or oversized list")
  return v
}
function count(n,min=0,max=4294967295){
  check(Number.isSafeInteger(n)&&n>=min&&n<=max,"Invalid integer count")
  return n
}
function matches(re,v){
  return typeof v==="string"&&re.test(v)
}
function wide(s,min=0n,max=max64){
  check(matches(/^(0|-?[1-9]\d{0,19})$/,s),"Expected a decimal integer string")
  const n=BigInt(s)
  check(n>=min&&n<=max,"Integer out of range")
  return n
}
const tick=s=>wide(s,-maxTick-1n,maxTick)
function key(k){
  shape(k,"t round phase target origin oseq")
  check(k.round===0&&matches(idPattern,k.target)&&k.origin===k.target,"Unexpected root key")
  return [tick(k.t),k.round,count(k.phase,0,8),k.target,k.origin,wide(k.oseq)]
}
function compare(a,b){
  for(let i=0;i<a.length;i++)if(a[i]!==b[i])return a[i]<b[i]?-1:1
  return 0
}
function unique(values){
  check(new Set(values).size===values.length,"Duplicate identifier")
}
function clock(t){
  const ms=t<0n?-t:t
  const digits=(n,d=2)=>String(n).padStart(d,"0")
  return (t<0n?"−":"")+digits(ms/3600000n)+":"+digits(ms/60000n%60n)+":"+
    digits(ms/1000n%60n)+"."+digits(ms%1000n,3)
}
function layout(s){
  const executed=s?.schema==="frr.train-sheet/v2"
  shape(s,"schema card seed topology_digest input_digest trace checkpoint_digest status pending events frontier operation fuel_enabled trains units commits"+
    (executed?" crew_card_digest crew_pay":""))
  check((s.schema==="frr.train-sheet/v1"||executed)&&["gen:shortline-mini/v1","gen:shortline/v1"].includes(s.card),
    "Choose a Shortline frr.train-sheet/v1 or v2 export")
  for(const k of ["topology_digest","input_digest","trace","checkpoint_digest"])check(matches(digest,s[k]),"Invalid "+k)
  wide(s.seed)
  check(["owner","trackage","haulage"].includes(s.operation)&&typeof s.fuel_enabled==="boolean","Invalid operating scenario")
  check(list(s.commits,20000).length===count(s.events)&&s.status===(count(s.pending)?"paused":"completed"),"Wrong event count or status")
  const units=new Map(),trains=new Map()
  for(const u of list(s.units,4096,1)){
    shape(u,"unit from to length_mm")
    check(!units.has(count(u.unit,1))&&matches(anchor,u.from)&&matches(anchor,u.to)&&u.from!==u.to,"Invalid physical section")
    wide(u.length_mm,1n)
    units.set(u.unit,u)
  }
  for(const [i,r] of list(s.trains,2,2).entries()){
    shape(r,"train carrier origin route cars length_mm gross_kg speed_mm_per_s crew power")
    check(r.train==="020000000000000"+(i+1)&&matches(anchor,r.origin),"Wrong Shortline train")
    check(r.carrier===(s.operation==="trackage"?2:1),"Operating carrier mismatch")
    count(r.cars,1)
    for(const k of ["gross_kg","length_mm","speed_mm_per_s"])wide(r[k],1n)
    const endpoints=[r.origin]
    let at=r.origin
    for(const n of list(r.route,4096,1)){
      const u=units.get(n)
      check(u&&(u.from===at||u.to===at),"Disconnected train route")
      at=u.from===at?u.to:u.from
      endpoints.push(at)
    }
    if(r.crew!==null){
      shape(r.crew,executed?"engineer conductor assignment assignment_version":"engineer conductor")
      wide(r.crew.engineer)
      wide(r.crew.conductor)
      unique([r.crew.engineer,r.crew.conductor])
    }
    if(r.power!==null){
      for(const m of list(r.power,4096,1)){
        shape(m,"locomotive powered")
        wide(m.locomotive)
        check(typeof m.powered==="boolean","Invalid locomotive assignment")
      }
      unique(r.power.map(m=>m.locomotive))
    }else check(!s.fuel_enabled,"Fuel needs named locomotives")
    trains.set(r.train,{...r,dir:i?"West":"East",endpoints,spans:[]})
  }
  return {units,trains,executed}
}

function stock(s,trains){
  const totals=[{acquired:0n,refuelled:0n,consumed:0n}],active=new Map(),carry=new Map(),rates=new Map()
  const supplies=new Set()
  function next({action:a,fuel},t){
    const total={...totals.at(-1)}
    totals.push(total)
    list(fuel)
    const side=["meter","supply","refuel"].includes(a.kind)
    if(!s.fuel_enabled){
      check(!side&&!fuel.length,"Fuel attached to an unmetered run")
      return
    }
    if(a.kind==="supply"||a.kind==="refuel"){
      const supply=a.kind==="supply",f=fuel[0]
      check(fuel.length===1,"Missing fuel transfer")
      shape(f,supply?"kind pad supply millilitres":"kind pad refuel locomotive millilitres")
      const id=a.kind+wide(f[a.kind],1n)
      check(!supplies.has(id)&&f.kind===(supply?"acquired":"refuelled"),"Invalid stock action")
      supplies.add(id)
      count(f.pad,1)
      if(!supply)wide(f.locomotive)
      total[f.kind]+=wide(f.millilitres,1n)
      return
    }
    if(a.kind==="enter"){
      for(const m of trains.get(a.train).power)if(m.powered){
        check(!active.has(m.locomotive),"Locomotive already active")
        active.set(m.locomotive,{train:a.train,unit:a.unit,from:t})
      }
    }
    if(a.kind!=="head_exit"&&a.kind!=="meter"){
      check(!fuel.length,"Fuel outside head traversal")
      return
    }
    const due=new Set()
    for(const [id,m] of active)if((a.kind==="meter"||a.train===m.train)&&m.from<t)due.add(id)
    for(const f of fuel){
      shape(f,"kind train locomotive unit millilitres from_ms to_ms notch ml_per_hour")
      const id=f.locomotive,m=active.get(id)
      check(f.kind==="consumed"&&due.delete(id)&&f.train===m.train&&f.unit===m.unit&&
        tick(f.from_ms)===m.from&&tick(f.to_ms)===t,"Inconsistent fuel interval")
      const rate=wide(f.ml_per_hour),notch=count(f.notch,0,8)
      check(!rates.has(notch)||rates.get(notch)===rate,"Conflicting notch rate")
      rates.set(notch,rate)
      const billed=rate*(t-m.from)+(carry.get(id)??0n)
      check(wide(f.millilitres)===billed/3600000n,"Wrong metered quantity")
      carry.set(id,billed%3600000n)
      total.consumed+=billed/3600000n
      m.from=t
    }
    check(!due.size,"Missing fuel debit")
    if(a.kind==="head_exit")for(const [id,m] of active)if(m.train===a.train)active.delete(id)
  }
  return {totals,next}
}

function validate(s){
  const {trains,units,executed}=layout(s),fuel=stock(s,trains)
  const keys=new Set(),busy=new Map(),locks=new Set(),work=new Map(),protectedEnds=new Set()
  let previous=null,movements=0,fuelSequence=0n
  const events=[]
  function movement(e){
    const {action:a,i,t}=e
    shape(a,"kind step train unit")
    const r=trains.get(a.train),j=count(a.step),u=units.get(a.unit)
    check(r&&e.key.target===a.train&&u&&r.route[j]===a.unit&&
      BigInt(e.key.oseq)===BigInt(3*j+moves.indexOf(a.kind)),"Wrong train, step or section")
    const last=r.spans[j-1]
    if(a.kind==="enter"){
      check(j===r.spans.length&&(!j||last.exit),"Entry before prior head exit")
      check(!busy.has(a.unit),"Section is occupied or protected")
      if(j){
        const at=r.endpoints[j]
        check(!protectedEnds.has(at),"Turnout protected")
        if(!last.clear){
          check(!locks.has(at),"Turnout still locked")
          locks.add(at)
          last.lock=at
        }
      }
      const span={unit:a.unit,train:a.train,dir:r.dir,enter:i,step:j}
      r.spans.push(span)
      busy.set(a.unit,span)
    }else{
      const span=r.spans[j]
      check(span&&busy.get(a.unit)===span,"Missing entry or repeated clearance")
      const speed=BigInt(r.speed_mm_per_s)
      const travel=mm=>(BigInt(mm)*1000n+speed-1n)/speed
      if(a.kind==="head_exit"){
        check(!span.exit&&t-events[span.enter-1].t===travel(u.length_mm),"Invalid head traversal")
        span.exit=i
      }else{
        check(span.exit&&(!last||last.clear)&&t-events[span.exit-1].t>=travel(r.length_mm),"Invalid rear clearance")
        if(span.lock)locks.delete(span.lock)
        busy.delete(a.unit)
        span.clear=i
      }
    }
    movements++
  }
  function possession({action:a,i,t,key:k}){
    shape(a,"kind id stage units")
    const n=wide(a.id,1n,(1n<<56n)-1n)
    check(k.target==="04"+n.toString(16).padStart(14,"0"),"Wrong work identity")
    const ends=new Set()
    for(const unit of list(a.units,4096,1)){
      const u=units.get(unit)
      check(u,"Unknown protected section")
      ends.add(u.from)
      ends.add(u.to)
    }
    check(a.units.every((n,j)=>!j||n>a.units[j-1]),"Expected distinct sections in physical unit order")
    const p=work.get(a.id)
    check(BigInt(k.oseq)===(p?.next??0n),"Wrong work event sequence")
    if(a.stage==="proposed"){
      check(!p,"Duplicate work proposal")
      work.set(a.id,{id:a.id,units:a.units,proposed:i,next:1n})
      return
    }
    check(p&&!p.released&&JSON.stringify(a.units)===JSON.stringify(p.units)&&!p[a.stage],"Invalid work sequence or scope")
    if(a.stage==="granted"){
      for(const at of ends){
        check(!protectedEnds.has(at)&&!locks.has(at),"Conflicting turnout grant")
        protectedEnds.add(at)
      }
      for(const n of p.units){
        check(!busy.has(n),"Conflicting work grant")
        busy.set(n,p)
      }
    }else{
      check(p.granted,"Missing work grant")
      if(a.stage==="work_completed")check(p.work_started&&t>events[p.work_started-1].t,"Missing work start")
      if(a.stage==="overrun")check(t>events[p.granted-1].t,"Invalid overrun")
      if(a.stage==="released"){
        check(p.work_completed&&(!p.overrun||t>events[p.overrun-1].t),"Work has not finished")
        for(const n of p.units)busy.delete(n)
        for(const at of ends)protectedEnds.delete(at)
      }
    }
    p[a.stage]=i
    p.next++
  }
  for(const row of s.commits){
    const i=events.length+1
    shape(row,"key action fuel")
    const k=key(row.key),t=k[0],a=row.action
    check(!previous||compare(previous,k)<0,"Events out of order")
    previous=k
    const token=row.key.origin+"/"+row.key.oseq
    check(!keys.has(token),"Repeated event identity")
    keys.add(token)
    const type=a?.kind==="work"?a.stage:a?.kind
    check(typeof type==="string"&&Object.hasOwn(phases,type)&&row.key.phase===phases[type],"Wrong phase or unknown action")
    const e={...row,i,t}
    if(moves.includes(a.kind))movement(e)
    else if(a.kind==="work"){
      check(!moves.includes(type)&&!["meter","refuel","supply","switch","crew"].includes(type),"Invalid work stage")
      possession(e)
    }else if(a.kind==="crew"){
      check(executed,"Crew execution requires a v2 sheet")
    }else if(a.kind==="switch"){
      shape(a,"kind train at pick_up set_out")
      const r=trains.get(a.train)
      check(r&&row.key.target===r.train&&a.at===r.origin&&!r.spans.length,"Unexpected switching location or time")
      const cars=[...list(a.pick_up),...list(a.set_out)]
      check(cars.length,"Empty switch")
      for(const id of cars)wide(id)
      unique(cars)
    }else{
      shape(a,"kind")
      check(["supply","refuel","meter"].includes(a.kind)&&row.key.target==="0100000000000005","Wrong fuel key")
      check(k[5]===fuelSequence++,"Wrong fuel event sequence")
    }
    fuel.next(e,t)
    events.push(e)
  }
  check(previous?compare(previous,key(s.frontier))===0:s.frontier===null,"Wrong frontier")
  const duties=executed?verifyDuties(s,trains,events,{check,shape,list,count,wide,matches,digest}):null
  const missing=s.trains.reduce((n,r)=>n+3*r.route.length,0)-movements
  check(missing+(duties?.pending??0)<=s.pending,"Missing movement or crew events")
  if(!s.pending)check(!busy.size&&[...work.values()].every(p=>p.released),"Open interval on completed sheet")
  return {source:s,units,trains,work:[...work.values()],events,totals:fuel.totals,duties}
}

function parse(text){
  check(typeof text==="string"&&text.length<=byteLimit&&new TextEncoder().encode(text).length<=byteLimit,"Sheet exceeds 8 MiB")
  const data=JSON.parse(text),model=validate(data)
  // Rate names may contain spaces and escaped quotes. Remove JSON whitespace
  // only outside strings, retaining duplicate fields and rounded numbers.
  const compact=text.replace(/"(?:[^"\\]|\\.)*"|[ \t\n\r]+/g,v=>v[0]==='"'?v:"")
  check(JSON.stringify(data)===compact,"Use the original field names and integer encodings")
  return model
}

// Index zero is the admitted plan before the first commit. At equal ticks the
// event index, never the clock alone, decides whether each interval is open.
function at(sheet,index){
  count(index,0,sheet.events.length)
  const row=sheet.events[index-1],tracks=new Map()
  const held=sheet.work.filter(p=>p.granted<=index&&!(p.released<=index))
    .map(p=>({id:p.id,units:p.units,granted:p.granted,started:p.work_started<=index,
      finished:p.work_completed<=index,overrun:p.overrun<=index}))
  for(const p of held)for(const unit of p.units)tracks.set(unit,{work:p.id})
  const trains=[...sheet.trains.values()].map(r=>{
    const head=[],tail=[]
    let passed=0
    for(const span of r.spans){
      if(span.enter>index)break
      if(span.clear<=index)passed++
      else{
        const rear=span.exit<=index
        tracks.set(span.unit,{dir:r.dir,rear})
        if(rear)tail.push(span.unit)
        else head.push(span.unit)
      }
    }
    return {dir:r.dir,head:head[0]??null,tail,passed,finished:passed===r.route.length}
  })
  return {index,row,t:row?.t??null,trains,tracks,held,stock:sheet.totals[index],
    crew:sheet.duties?crewAt(sheet,index):null}
}

function longestTail(sheet){
  let longest=null
  for(const r of sheet.trains.values())for(const span of r.spans)if(span.clear){
    const dt=sheet.events[span.clear-1].t-sheet.events[span.exit-1].t
    if(!longest||dt>longest.dt)longest={...span,dt}
  }
  return longest
}

// Price changes do not affect the movement trace. For a cut before the
// first event even different movement inputs can have the same empty trace.
function filename({source:s,duties}){
  const parts=["shortline",duties?"v2":"v1",s.seed,s.events,s.status,s.input_digest.slice(0,12),s.trace.slice(0,12)]
  if(duties)parts.push(s.crew_pay?"rates-"+s.crew_pay.digest.slice(0,12):"unpriced")
  return parts.join("-")+".json"
}

module.exports={parse,validate,at,longestTail,clock,byteLimit,filename}
