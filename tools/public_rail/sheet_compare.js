// Two reports can share the physical scenario while differing in protection,
// timing, or pay terms. A comparison reads the two ledgers; it cannot reprice.
const {at}=require("./sheet.js")

function equal(a,b){
  if(a===b)return true
  if(!a||!b||typeof a!=="object"||typeof b!=="object"||Array.isArray(a)!==Array.isArray(b))return false
  const keys=Object.keys(a)
  return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&equal(a[k],b[k]))
}
function sameRecord(a,b){
  if(a.action.kind!=="crew"||b.action.kind!=="crew")return equal(a,b)
  return equal({...a,action:{...a.action,pay:null}},{...b,action:{...b.action,pay:null}})
}

function pairOf(left,right){
  const a=left.source,b=right.source
  for(const key of ["schema","card","seed","operation","topology_digest","crew_card_digest","fuel_enabled"]){
    if(a[key]!==b[key])throw Error("Reference mismatch · "+key)
  }
  if(!equal(a.trains,b.trains))throw Error("Reference needs the same train, power and crew assignments")
  if(left.units.size!==right.units.size||[...left.units].some(([n,u])=>!equal(u,right.units.get(n)))){
    throw Error("Reference has different physical sections")
  }
  const sameRates=a.crew_pay?.digest===b.crew_pay?.digest
  if(sameRates&&!equal(a.crew_pay,b.crew_pay))throw Error("Different terms for one rate digest")
  const sameEvents=a.events===b.events&&a.commits.every((e,i)=>sameRecord(e,b.commits[i]))
  const sameTrace=a.trace===b.trace
  if(sameTrace&&(a.events!==b.events||a.commits.some((e,i)=>!equal(e.key,b.commits[i].key)))){
    throw Error("Different event keys for one trace")
  }
  const complete=!a.pending&&!b.pending
  const leftEnd=at(left,a.events),rightEnd=at(right,b.events)
  return {left,right,leftEnd,rightEnd,sameTrace,sameEvents,sameRates,complete}
}

// Omitted zero charges are allowed only in a validated, posted duty. A
// missing employee rate or missing activity is explicitly unknown.
function posted(person,item){
  if(!item)return person.cost
  if(!person.pay||person.pay.components.duty)return null
  const token=person.pay.components[item]
  return token===undefined?0n:/^\d/.test(token)?BigInt(token):null
}
function row(t,j,item){
  const p=t.people[j]
  const time=!item?t.time:item==="start"?0n:t.closed.find(c=>"activity:"+c.activity===item)?.ms??0n
  return {time,cents:posted(p,item)}
}
function effects(pair,item=""){
  if(!pair.complete||!pair.leftEnd.crew)return null
  if(!["","start","activity:other_mandatory_service","activity:operating","activity:securement",
    "activity:administrative_handover"].includes(item))throw Error("Unknown price component")
  const sides=[pair.leftEnd.crew,pair.rightEnd.crew]
  if(sides.some(s=>s.total.released!==4))return null
  const sum=key=>rows.some(r=>r[key].cents===null)?null:rows.reduce((n,r)=>n+r[key].cents,0n)
  const rows=[]
  for(const [j,before] of sides[0].trains.entries()){
    const after=sides[1].trains[j]
    for(const [i,person] of before.people.entries()){
      const a=row(before,i,item),b=row(after,i,item)
      rows.push({dir:before.dir,id:person.id,role:i?"Conductor":"Engineer",a,b,dt:b.time-a.time,
        delta:a.cents===null||b.cents===null?null:b.cents-a.cents})
    }
  }
  const from=sum("a"),to=sum("b")
  return {rows,from,to,dt:rows.reduce((n,r)=>n+r.dt,0n),delta:from===null||to===null?null:to-from}
}
module.exports={pairOf,effects}
