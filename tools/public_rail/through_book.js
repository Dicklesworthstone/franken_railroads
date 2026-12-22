// Verify the compact native observations on both sides of the archive.
// A section booking, a committed pickup and an arrival are separate facts.
const work=require("./work_book.js")
const {expect,minute,hour}=work
const spec=require("./through_scenarios.js")
const {horizon,tick,zero,groups,cars,services,engine,taskMs,policy}=spec
const {rates}=require("../../fixtures/shortline/replay-crew-pay.json")
const requests=new Map(spec.demand().map(r=>[r.release.car,r]))
const tables=spec.variants.map(services)
const reasons={boarding:"The runner refused to change a prior boarding result."}
const whole=Number.isSafeInteger
const numbers=row=>Array.isArray(row)&&row.every(x=>whole(x)&&x>=0)
const idList=(x,y)=>numbers(x)&&x.length===y.length&&x.every((id,i)=>id===y[i])
const sorted=ids=>ids.toSorted((a,b)=>a-b)
const trace=v=>typeof v==="string"&&/^[a-f0-9]{64}$/.test(v)
function trainOf(state,id){
  const t=state.trains[id-1]
  expect(t&&t.id===id,"Missing train")
  return t
}
function capacityAt(state,time){
  // An unfilled reservation can remain in the active itinerary after an
  // unsuccessful rebooking. Never infer who rode from the planner alone.
  const owners=new Map(),changes=[]
  for(const c of state.journeys){
    owners.set(c.id,time>=tick(-15)?c.booked:[])
    for(const a of c.attempts)if(a.miss&&a.miss.at<=time)changes.push({id:c.id,a})
  }
  const occupancy=()=>state.trains.map(t=>sorted([...owners].filter(([,path])=>path.includes(t.id)).map(([id])=>id)))
  for(const {id,a} of changes.sort((a,b)=>a.a.miss.order-b.a.miss.order)){
    if(!a.miss.replace)continue
    const path=owners.get(id),index=path.indexOf(a.train)
    expect(index>0,"Rebooking without a reserved leg")
    owners.set(id,[...path.slice(0,index),...a.miss.replace])
  }
  return occupancy()
}
function reservations(state,table){
  const slots=table.map(t=>new Set())
  const revisions=[]
  function reserve(id,from,legs){
    for(const k of legs){
      const service=table[k-1],set=slots[k-1]
      expect(service?.from===from&&!set.has(id)&&set.size<service.slots,"Disconnected or overbooked service")
      set.add(id)
      from=service.to
    }
    expect(from===requests.get(id).release.destination,"Booking does not reach destination")
  }
  for(const c of state.journeys){
    reserve(c.id,requests.get(c.id).release.origin,c.booked)
    for(const a of c.attempts)if(a.miss)revisions.push({id:c.id,a})
  }
  let last=tick(-15)
  for(const [i,{id,a}] of revisions.sort((l,r)=>l.a.miss.order-r.a.miss.order).entries()){
    const {at,order,blocked,replace}=a.miss
    const row=table[a.train-1]
    expect(at>=last&&order===i+1&&slots[a.train-1].has(id),"Missing or out-of-order report")
    last=at
    if(blocked){
      const {train,owners}=blocked
      expect(!replace&&numbers(owners),"Ambiguous replacement decision")
      if(owners.length){
        const live=slots[train-1]
        expect(live&&live.size===table[train-1].slots&&idList(owners,sorted([...live])),
          "Reservation owners disagree with remaining places")
      }else expect(train===a.train&&row.cut<at,"Inconsistent missed boarding")
      continue
    }
    expect(numbers(replace)&&replace.length&&table[replace[0]-1].cut>=at,"Missing or retroactive rebooking")
    // Keep the traversed prefix. The suffix can include another future
    // service with a time earlier than a later wave on a parallel route.
    for(const [j,t] of table.entries()){
      if(t.from===row.from||row.to===3&&t.from===3)slots[j].delete(id)
    }
    reserve(id,row.from,replace)
  }
  expect(idList(state.reserved,slots.map(s=>s.size)),"Reservation count mismatch")
}
function terminal(state,mask,table){
  const {crews,junction}=policy(mask)
  const pool=[[],Array(crews).fill(0),Array(crews).fill(0),Array(junction).fill(0),[0,0],[0]]
  const order=pool.map(()=>0)
  const all=state.journeys.flatMap(c=>c.visits.map(v=>({id:c.id,v,t:trainOf(state,v.train)})))
  all.sort((a,b)=>a.t.tail-b.t.tail||a.t.id-b.t.id||a.id-b.id)
  for(const {id,v,t} of all){
    const yard=table[v.train-1].to,paths=pool[yard]
    // Earliest possible start wins, with the lowest server in a tie,
    // even if a higher-numbered server has been idle for longer.
    const free=paths.map(when=>Math.max(t.tail,when)),start=Math.min(...free)
    expect(v.server===free.indexOf(start)&&v.start===start&&v.done===start+taskMs(yard,id)&&
      v.done<=horizon&&v.sequence===order[yard],"Terminal order, server or duration changed")
    order[yard]+=2
    paths[v.server]=v.done
  }
}
function consist(state,table){
  const phases=new Map()
  for(const t of state.trains){
    const service=table[t.id-1]
    const expected=state.journeys.filter(c=>c.visits.some(v=>v.train===t.id)).map(c=>c.id)
    if(t.id>2)expected.unshift(t.id+30)
    expect(idList(t.consist,expected)&&expected.length<=service.slots+Number(t.id>2),
      "Manifest and actual carriage differ")
    const pos=phases.get(engine(t.id))
    if(pos)expect(pos.at===service.from&&pos.free<=t.go,"Engine reused before turnaround")
    phases.set(engine(t.id),{at:service.to,free:t.tail+10*minute})
  }
}
function round(n,den){
  expect(whole(n)&&n>=0&&whole(den)&&den>0,"Inexact cost input")
  const q=Math.floor(n/den),r=n%den
  return q+Number(2*r>den||2*r===den&&q%2===1)
}
// Apply the same two role terms to the rest of the hypothetical workforce.
// run-freight exposes actual duties here but no payroll or cash posting.
function wages(t){
  const times={other_mandatory_service:t.go-t.report,operating:t.tail-t.go,
    securement:10*minute,administrative_handover:t.release-t.tail-10*minute}
  return rates.slice(0,2).map(rate=>rate.start_cents+rate.activities.reduce((c,a)=>
    c+round(times[a.activity]*a.cents_per_hour,hour),0))
}
function movement(state,table,incoming){
  expect(idList(state.trains.map(t=>t.id),spec.trains),"Incomplete departure roster")
  const carry=new Map()
  let used=0
  for(const t of state.trains){
    const s=table[t.id-1],loc=engine(t.id)
    expect(numbers([t.go,t.report,t.tail,t.release,t.power,t.traffic,t.crew,t.speed])&&
      t.report===s.depart-15*minute&&t.go===s.depart+t.power+t.crew+t.traffic&&
      t.release===t.tail+15*minute&&t.release<=horizon&&
      t.tailSeq===3*t.path.length-1&&t.speed>0&&t.speed<=16000&&
      idList(t.people,[100*t.id+1,100*t.id+2]),"Departure or duty interval changed")
    let end=t.go
    for(const [i,[unit,from,to,ml]] of t.path.entries()){
      const amount=(carry.get(loc)??0)+(to-from)*300001
      expect(numbers([unit,from,to,ml])&&unit>=1&&unit<=12&&from>=end&&
        (i||from===t.go)&&to>from&&ml===Math.floor(amount/hour),"Invalid section movement or meter")
      carry.set(loc,amount%hour)
      end=to
      used+=ml
    }
    expect(end<t.tail&&t.path.length,"Head movement has no rear clearance")
    if(t.id<=2){
      const prior=incoming.trains[t.id-1],spans=incoming.model.trains.get(prior.id).spans
      expect(t.go===prior.entryMs+zero&&t.tail===prior.tailMs+zero&&
        t.release===prior.releaseMs+zero&&wages(t).reduce((a,b)=>a+b)===prior.cost&&
        t.path.length===spans.length&&t.path.every(([unit,from,to],i)=>unit===spans[i].unit&&
          from===work.time(incoming.model,spans[i].enter)+zero&&to===work.time(incoming.model,spans[i].exit)+zero),
        "Freight clock, train path or price does not match the work window")
    }else if(t.id<=4){
      const ready=trainOf(state,t.id-2).tail+10*minute
      expect(t.power===Math.max(0,ready-s.depart),"Unexpected locomotive wait")
    }
  }
  expect(used===state.fuel,"Head fuel total changed")
}
function boarded(ready,cut,afterWork){
  return ready<cut||ready===cut&&!afterWork
}
// A newly authorized replacement can take effect only on the following
// tick. Transfer standards use rear clearance, not front arrival.
function transferReady(done,tail,standard,activation){
  return Math.max(done,tail+standard,activation+1)
}
function journey(c,state,table){
  const request=requests.get(c.id),east=request.release.origin===1
  const expected=east?3:2
  let route=c.booked,revision=0,leg=1,stop=0,activation=tick(-15)
  expect(c.due===request.promised_delivery_ms&&numbers(route)&&route.length===expected&&
    c.visits[0].train===route[0]&&route[0]===(east?1:2)&&c.attempts.length&&
    c.visits[0].done===c.readiness[0]&&numbers(c.readiness)&&c.readiness.length===4&&
    c.readiness[2]!==c.readiness[3],"Wrong promise, clock or origin")
  for(const [i,a] of c.attempts.entries()){
    const v=c.visits[stop],out=table[a.train-1]
    expect(a.revision===revision&&a.leg===leg&&a.train===route[leg]&&
      out.inbound.includes(table[v.train-1].name),"Out-of-order execution")
    const ready=transferReady(v.done,trainOf(state,v.train).tail,out.standard,activation)
    const ok=boarded(ready,out.cut,ready===v.done)
    expect(ok===!a.miss,"Actual boarding disagrees with event order")
    if(a.miss){
      const {ready:reported,at,replace,blocked}=a.miss
      expect(reported===ready&&at===Math.max(out.cut,ready)+8*minute&&at<=horizon,
        "Miss report before observation or wrong lag")
      if(replace){
        activation=at
        revision++
        route=replace
        leg=0
      }else expect(blocked&&i===c.attempts.length-1,"Travel after an unrecovered miss")
    }else{
      expect(c.visits[stop+1]?.train===a.train&&v.pickup&&v.pickup[0]>out.cut&&
        v.pickup[0]<trainOf(state,a.train).go&&v.pickup[0]>=activation&&v.pickup[0]>v.out?.[0],
        "Missing pickup, time travel or invented transfer")
      leg++
      stop++
    }
  }
  expect(c.visits.length===stop+1&&c.visits.length<=expected,"Missing or duplicate stop")
  for(const v of c.visits){
    if(table[v.train-1].to===request.release.destination){
      expect(v.out===null&&v.pickup===null,"Unexpected destination switch")
    }else expect(numbers(v.out)&&v.out.length===2&&v.out[0]>v.done&&v.out[0]<=horizon,
      "Missing committed setout")
  }
  const last=c.visits.at(-1),arrived=c.visits.length===expected
  const status=arrived?(c.arrival<=c.due?"arrived_on_time":"arrived_late"):"overdue_without_arrival"
  expect(c.status===status&&c.arrival===(arrived?trainOf(state,last.train).tail:null)&&
    last.pickup===null&&arrived===!c.attempts.at(-1).miss,"False destination arrival")
}
function validate(state,mask,incoming){
  const table=tables[mask]
  expect(table&&idList(state.journeys.map(c=>c.id),cars),"Wrong car population")
  movement(state,table,incoming)
  terminal(state,mask,table)
  for(const c of state.journeys)journey(c,state,table)
  reservations(state,table)
  consist(state,table)
  return state
}
function identity(seed,start,work,mask){
  return [seed,start,work,mask].join("/")
}
function unpack(site,data,grid){
  expect(data.schema===spec.schema&&data.site===site&&site===grid.site&&
    Object.hasOwn(work.sites,site)&&grid.minuteDigest,"Wrong freight site or missing work observations")
  const rows=new Map(),states=new Set(),seen=new Set(),checked=new Map()
  for(const entry of data.rows){
    const {seed,start,work:job,mask,input}=entry,control=start===null
    const name=identity(seed,start,job,mask)
    expect(work.seeds.includes(seed)&&spec.variants.includes(mask)&&!rows.has(name)&&trace(input)&&!seen.has(input)&&
      (control?job===null:spec.starts.includes(start)&&work.normal.includes(job)),"Unexpected or repeated operating day")
    seen.add(input)
    const row=control?{control:grid.controls.get(seed)}:grid.rows.get(work.key(seed,start,job))
    const incoming=control?row.control:row?.run
    expect(incoming&&entry.sheet===incoming.model.source.input_digest,"Missing or different incoming run")
    if(entry.refusal){
      expect(!control&&Object.hasOwn(reasons,entry.refusal)&&trace(entry.error)&&
        entry.index===undefined&&!entry.output&&!entry.source&&!entry.movement&&!entry.checkpoint,
        "Unexpected native refusal")
      rows.set(name,{entry,row,state:null})
      continue
    }
    const {index}=entry
    expect(whole(index)&&index>=0&&index<data.states.length&&
      [entry.output,entry.source,entry.movement,entry.checkpoint].every(trace),"Missing native evidence")
    const state=data.states[index]
    states.add(index)
    // Identical projections may share a dictionary entry. Always compare
    // their actual incoming times to their own train sheets.
    const key=mask+"/"+index
    if(!checked.has(key)){
      validate(state,mask,incoming)
      checked.set(key,true)
    }else movement(state,tables[mask],incoming)
    rows.set(name,{entry,row,state})
  }
  const expected=(spec.starts.length*work.normal.length+1)*spec.variants.length*work.seeds.length
  expect(rows.size===expected&&states.size===data.states.length,"Missing case or unused observation")
  return {site,rows,grid}
}
function item(book,seed,start,work,mask){
  const v=book.rows.get(identity(seed,start,work,mask))
  expect(v&&v.entry.seed===seed&&v.entry.start===start&&v.entry.work===work&&v.entry.mask===mask,
    "Missing or misplaced freight day")
  return v
}
module.exports={tables,trainOf,capacityAt,round,wages,boarded,transferReady,validate,identity,unpack,item,reasons}
