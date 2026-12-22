// One clock for the route diagram, car ledger, yard and the trackside
// camera. Geometry between committed limits is derived, never a new event.
const {minute,expect}=require("./work_book.js")
const {zero,tick,horizon,title,yardNames,engine}=require("./through_scenarios.js")
const {tables,trainOf,capacityAt,transferReady}=require("./through_book.js")
const {protection,intersects}=require("./work_conflicts.js")
const {equipmentFor}=require("./sheet_stock.js")
const card=require("../../fixtures/shortline/retimed-freight.json")
const width=card.cars[0].length_mm
const lengthOf=t=>card.east.locomotive_length_mm+width*t.consist.length
const travel=(mm,v)=>Math.ceil(1000*mm/v)
const moved=(ms,v)=>Math.floor(ms*v/1000)
const endTime=r=>r.path.at(-1).exit
const section=id=>"section/"+id
const turnout=id=>"turnout/"+id
function route(t,s,model,nodes){
  let at=nodes[s.from],distance=0
  const path=t.path.map(([unit,enter,exit,ml])=>{
    const edge=model.units.get(unit)
    const from=at
    expect(edge&&(edge.from===at||edge.to===at),"Disconnected native path")
    at=edge.from===at?edge.to:edge.from
    const length=Number(edge.length_mm),start=distance
    expect(exit===enter+travel(length,t.speed),"Movement duration disagrees with link length")
    distance+=length
    return {unit,enter,exit,ml,start,end:distance,length,from,to:at}
  })
  expect(!nodes[s.to]||nodes[s.to]===at,"Wrong destination anchor")
  nodes[s.to]=at
  const length=lengthOf(t),r={t,s,path,distance,length,uses:[],proof:[]}
  for(const [i,p] of path.entries()){
    const next=path[i+1]
    p.clear=crossing(r,p.end+length)
    r.uses.push({resource:section(p.unit),what:"section "+p.unit,start:p.enter,end:p.clear})
    if(next)r.uses.push({resource:turnout(p.to),what:"turnout "+p.unit+" → "+next.unit,start:next.enter,end:p.clear})
  }
  expect(path.at(-1).clear===t.tail,"Freight car lengths do not explain rear clearance")
  return r
}
function crossing(r,point){
  expect(Number.isSafeInteger(point)&&point>=0&&point<=r.distance+r.length,"Point outside train passage")
  const segment=r.path.find(p=>point<=p.end)
  return segment?segment.enter+travel(point-segment.start,r.t.speed):endTime(r)+travel(point-r.distance,r.t.speed)
}
function motion(r,at){
  const t=r.t
  let advance=0,ml=0,idle=0,head=null,paused=null
  for(const [i,p] of r.path.entries()){
    if(at<p.enter){
      if(i>0)paused=p
      break
    }
    if(at<p.exit){
      head=p
      advance=p.start+moved(at-p.enter,t.speed)
      break
    }
    ml+=p.ml
    advance=p.end
    if(r.path[i+1])idle+=Math.min(at,r.path[i+1].enter)-p.exit
  }
  if(at>=endTime(r))advance=r.distance+Math.min(r.length,moved(at-endTime(r),t.speed))
  const active=at>=t.go&&at<t.tail,tail=advance-r.length
  return {advance,tail,ml,idle,head,paused,active,clear:at>=t.tail,
    blocks:r.path.filter(p=>p.enter<=at&&p.clear>at)}
}
function claims(routes,model,work){
  // Walk through the previously committed reservations, in the authority
  // order of the incoming pair, the feeder services, then the mill locals.
  const held=new Map()
  function add(item,who){
    if(!held.has(item.resource))held.set(item.resource,[])
    held.get(item.resource).push({...item,who})
  }
  if(work)for(const resource of protection(model,work.units))add({resource,start:work.from,end:work.until},0)
  for(const r of routes){
    const {t,uses}=r
    const earliest=r.s.depart+t.power+t.crew
    let shift=earliest-t.go
    while(true){
      let found
      for(const use of uses)for(const other of held.get(use.resource)??[]){
        if(intersects(use,other,shift)){
          const next=other.end-use.start
          if(!found||next>found.next)found={use,other,shift,next}
        }
      }
      if(!found)break
      expect(found.next>shift,"Non-advancing resource conflict")
      r.proof.push(found)
      shift=found.next
    }
    expect(shift===0&&t.go-earliest===t.traffic,
      "Track reservations do not explain the actual departure of "+title(t.id))
    for(const use of uses)add(use,t.id)
  }
  return held
}
function build(arm){
  const {state,entry,row}=arm,model=(row.run??row.control).model
  const [east]=model.trains.values()
  const nodes=[null,east.endpoints[0],east.endpoints.at(-1)]
  const table=tables[entry.mask]
  const routes=state.trains.map(t=>route(t,table[t.id-1],model,nodes))
  const work=entry.start===null?null:{from:tick(entry.start),until:tick(entry.start+entry.work+2),units:model.work[0].units}
  const held=claims(routes,model,work)
  const times=new Set([tick(-15),zero,horizon])
  if(work)for(const value of [work.from,work.from+minute,work.until-minute,work.until])times.add(value)
  for(const r of routes){
    const {t,s}=r
    for(const value of [t.report,s.cut,s.depart,t.go,t.tail,t.release])times.add(value)
    for(const p of r.path)for(const value of [p.enter,p.exit,p.clear])times.add(value)
  }
  const cards=new Map()
  const origin=model.events.find(e=>e.action.kind==="switch")
  expect(origin?.t===-1n&&origin.action.pick_up.join()==="18,19","Different origin pickup")
  for(const c of state.journeys){
    const events=history(c,state,table,origin)
    for(const e of events)times.add(e.at)
    cards.set(c.id,{c,events})
  }
  return {state,entry,row,routes,held,work,model,nodes,table,cards,times:[...times].sort((a,b)=>a-b)}
}
function stock(r,performance){
  let distance=0
  const vehicles=[engine(r.t.id),...r.t.consist].map((id,i)=>{
    const length=i?width:card.east.locomotive_length_mm
    const loaded=id>19?id<39:card.cars.find(c=>c.id===id).loaded
    const v=equipmentFor(performance,id,i?loaded?"loaded":"empty":"locomotive",length,distance)
    distance+=length
    return {vehicle:v}
  })
  expect(distance===r.length,"Wrong rolling stock length")
  return {distance,cars:vehicles}
}
// A fixed sight line at the destination end of the last section. Crossings
// include the final draw into terminal storage, even after head movement ends.
function passage(r,formation,at){
  const m=motion(r,at),nose=m.advance-r.distance
  let vehicle=null,passed=0,axles=0
  for(const {vehicle:v} of formation.cars){
    const front=nose-v.offset
    if(front>=0&&front<v.length)vehicle=v
    for(const a of v.axles){
      axles++
      if(front>=a)passed++
    }
  }
  return {vehicle,passed,axles,nose,start:endTime(r),advance:m.advance,tail:m.tail-r.distance}
}
function history(c,state,table,origin){
  const events=[]
  const push=(at,k,what,train,yard,note="")=>events.push({at,k,what,train,yard,note})
  push(tick(-15),"book","Reserved "+c.booked.map(title).join(" → "),c.booked[0],null)
  if(origin.action.pick_up.map(Number).includes(c.id)){
    push(zero+Number(origin.t),"origin","East picks up car "+c.id,1,1,"Input switch · train sheet #"+origin.i)
  }
  let a=0,activation=tick(-15)
  for(const [i,v] of c.visits.entries()){
    const train=v.train,t=trainOf(state,train),s=table[train-1]
    const name=yardNames[s.to],out=title(train)
    push(t.go,"go",out+" departs",train,s.from,"Engine "+engine(train))
    push(t.tail,"tail",out+" arrives at "+name,train,s.to,"Rear clear · #"+t.tailSeq)
    push(v.start,"start",name+" starts work",train,s.to,"Team "+(v.server+1)+" · #"+v.sequence)
    push(v.done,"done",name+" finishes work",train,s.to,"Team "+(v.server+1)+" · #"+(v.sequence+1))
    if(v.out)push(v.out[0],"out","Set out at "+name,train,s.to,"Carrier 1 · #"+v.out[1])
    while(a<c.attempts.length){
      const step=c.attempts[a++],next=table[step.train-1],label=title(step.train)
      if(a===1)push(c.readiness[0],"ready","Ready for "+label,step.train,s.to,
        "Yard round 1 · #"+c.readiness[2])
      else{
        const at=transferReady(v.done,t.tail,next.standard,activation)
        push(at,"ready","Ready for "+label,step.train,s.to,
          step.miss?"Observed in miss report":"Computed transfer · revision "+step.revision)
      }
      push(next.cut,step.miss?"miss":"made",label+(step.miss?" missed":" cutoff met"),step.train,s.to,
        a===1?"Yard round 0 · #"+c.readiness[3]:"Scheduled close · revision "+step.revision)
      if(!step.miss)break
      const {ready,at,replace,blocked}=step.miss
      if(replace)activation=at
      push(Math.max(ready,next.cut),"seen","Miss observed",step.train,s.to,"Ready and closed")
      push(at,"report",replace?"Rebooked on "+replace.map(title).join(" → "):
        blocked.owners.length?title(blocked.train)+" is full":"No later train",
        step.train,s.to,replace?"Revision "+(step.revision+1):
          blocked.owners.length?"Places held by "+blocked.owners.join(", "):"Last cutoff passed")
    }
    if(v.pickup){
      const next=c.visits[i+1].train
      push(v.pickup[0],"pickup",title(next)+" picks up car "+c.id,next,s.to,"Carrier 1 · #"+v.pickup[1])
    }
  }
  push(c.due,"due","Original promise",null,requestsDestination(c))
  if(!c.arrival)push(horizon,"end","Still awaiting arrival",null,table[c.visits.at(-1).train-1].to)
  return events.sort((a,b)=>a.at-b.at)
}
function requestsDestination(c){
  return c.booked[0]===1?5:4
}
function carAt(plan,id,at){
  const {c,events}=plan.cards.get(id)
  let booked=c.booked
  const occurred=e=>e.at<=at
  const reports=c.attempts.filter(a=>a.miss&&a.miss.at<=at)
  const problem=reports.at(-1)?.miss.blocked
  for(const a of reports)if(a.miss.replace){
    const index=booked.indexOf(a.train)
    expect(index>0,"Report outside reserved itinerary")
    booked=[...booked.slice(0,index),...a.miss.replace]
  }
  const last=events.findLast(occurred),next=events.find(e=>!occurred(e))
  const located=(stage,train,yard,visit=null)=>({id,stage,train,yard,visit,last,next,
    booked:at>=tick(-15)?booked:[],reports,problem,overdue:at>c.due&&(c.arrival===null||at<c.arrival)})
  if(at<zero-1&&events.some(e=>e.k==="origin"))return located("Awaiting pickup",null,1)
  for(const [i,v] of c.visits.entries()){
    const train=v.train,t=trainOf(plan.state,train),s=plan.table[train-1]
    if(at<t.go)return located("Staged",train,s.from)
    if(at<t.tail)return located("On train",train,null)
    const terminal=s.to
    if(at<v.start)return located("Queued",train,terminal,v)
    if(at<v.done)return located("Handling",train,terminal,v)
    if(c.arrival===t.tail)return located("Complete",train,terminal,v)
    if(at<v.out[0])return located("Awaiting setout",train,terminal,v)
    if(!v.pickup||at<v.pickup[0])return located(problem?"Held":"Waiting",null,terminal,v)
    expect(i+1<c.visits.length,"Committed pickup without carriage")
  }
  throw Error("Missing car state")
}
function frame(plan,at){
  expect(Number.isSafeInteger(at)&&at>=tick(-15)&&at<=horizon,"Outside the operating day")
  const cars=plan.state.journeys.map(c=>carAt(plan,c.id,at))
  const runs=plan.routes.map(r=>motion(r,at))
  const delivered=plan.state.journeys.filter(c=>c.arrival!==null&&at>=c.arrival)
  const holding=plan.work&&at>=plan.work.from&&at<plan.work.until
  return {at,cars,runs,delivered,holding,reserved:capacityAt(plan.state,at)}
}
function focalTime(plan,id){
  const {c}=plan.cards.get(id)
  const report=c.attempts.findLast(a=>a.miss)?.miss
  return report?.at??c.visits[0].start
}
function step(times,now,delta){
  return (delta<0?times.findLast(t=>t<now):times.find(t=>t>now))??now
}
module.exports={build,frame,crossing,motion,endTime,stock,passage,requestsDestination,carAt,focalTime,step}
