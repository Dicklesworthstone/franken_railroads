// A decision is a start time at ONE physical site. No work is a cost
// reference only. Keep native records separate from the service assumptions.
const sheet=require("./sheet.js")
const conflicts=require("./work_conflicts.js")
const {pairOf}=require("./sheet_compare.js")
const {edition}=require("./formation.js")
const freight=require("../../fixtures/shortline/retimed-freight.json")
const fuel=require("../../fixtures/shortline/replay-fuel.json")
const roster=require("../../fixtures/shortline/replay-crews.json")
const minute=60000,hour=60*minute
const seeds=["42","7"]
const starts=Array.from({length:13},(_,i)=>i*5)
const lastStart=starts.at(-1),maxSlip=10
const minutes=Array.from({length:lastStart+1},(_,i)=>i)
const extraStarts=Array.from({length:lastStart+maxSlip+1},(_,i)=>i).filter(t=>!starts.includes(t))
const normal=[3,8,18],durations=[...normal,400]
const sites={
  west:"West approach",central:"Central main",loop:"Passing track",
  east:"East approach",all:"Entire line"
}
const layout={
  "42":"819fe5acfd305974d66e69e7e137ebc89ff1e87f4921cc16c436ad0afe930189",
  "7":"aeed4e66fdc381bd0cfdf7dc9b2bb097529ad96047c420b2a4b1431cf74018e6"
}
const schema="frr.work-windows/v1",edgeSchema="frr.work-boundaries/v1",edges=["early","exact"]
const startSchema="frr.work-starts/v1"
function sweep(mode){
  if(mode==="grid")return {type:schema,times:starts,jobs:durations,name:"work-windows.json"}
  if(mode==="boundaries")return {type:edgeSchema,times:edges,jobs:normal,name:"work-boundaries.json"}
  if(mode==="minutes")return {type:startSchema,times:extraStarts,jobs:normal,name:"work-starts.json"}
  throw Error("Unexpected sweep")
}
function expect(value,message){
  if(!value)throw Error(message)
}
function key(seed,start,work){
  return [seed,start,work].join("/")
}
function siteUnits(control,site){
  const [east,west]=control.trains.values()
  const unit={west:east.route[1],central:east.route[2],loop:east.route[4],east:west.route[1]}
  expect(east.route.length===8&&west.route.length===7&&
    unit.west===west.route[5]&&unit.central===west.route[4]&&
    !west.route.includes(unit.loop)&&unit.east===east.route[6],"Unexpected meet geometry")
  if(site==="all")return [...control.units.keys()].sort((a,b)=>a-b)
  expect(Object.hasOwn(unit,site),"Unknown work site")
  return [unit[site]]
}
function program(control,site,start,work){
  let grant
  if(edges.includes(start)&&normal.includes(work)){
    const free=conflicts.clearance(control,siteUnits(control.model,site),(work+2)*minute)
    grant=free.end-(start==="early"?1:0)
  }else{
    expect(starts.includes(start)&&durations.includes(work)||
      extraStarts.includes(start)&&normal.includes(work),"Unknown work interval")
    grant=start*minute
  }
  return {possessions:[{id:17,tracks:site==="all"?"all":siteUnits(control.model,site),
    window:{start:grant,end:grant+10*minute},setup_ms:minute,work_ms:work*minute,clearance_ms:minute}]}
}
function time(model,index){
  const n=Number(model.events[index-1]?.t)
  expect(Number.isSafeInteger(n),"Missing event or unsupported time")
  return n
}
function manifest(model,t){
  const cars=freight[t.dir.toLowerCase()].cars.slice()
  const changes=model.events.filter(e=>e.action.kind==="switch"&&e.action.train===t.train)
  for(const op of freight.switches.filter(op=>op.train===t.dir.toLowerCase())){
    const e=changes.shift()
    expect(e&&e.t===BigInt(op.at_ms)&&e.action.pick_up.join()===op.pick_up.join()&&
      !op.set_out.length&&!e.action.set_out.length&&op.after===cars.at(-1),"Unexpected consist change")
    cars.push(...op.pick_up)
  }
  expect(!changes.length&&cars.length===t.cars&&new Set(cars).size===t.cars,"Unexpected car count")
  return cars.map(id=>{
    const car=freight.cars.find(c=>c.id===id)
    expect(typeof car?.loaded==="boolean","Missing load state")
    return {id,loaded:car.loaded}
  })
}
function observation(model){
  const src=model.source
  expect(src.schema==="frr.train-sheet/v2"&&src.card==="gen:shortline-mini/v1"&&
    src.operation==="haulage"&&src.fuel_enabled&&!src.pending&&seeds.includes(src.seed)&&
    layout[src.seed]===src.topology_digest,"Expected the complete seeded Shortline meet")
  const {stock,crew:{total}}=sheet.at(model,src.events)
  expect(total.released===4&&total.cost!==null&&src.crew_pay,"Incomplete crew price or release")
  const trains=[...model.trains.values()].map(t=>{
    const first=t.spans[0],last=t.spans.at(-1)
    const release=t.duty.steps.find(e=>e.action.stage==="released")
    const report=t.duty.steps.find(e=>e.action.stage==="other_mandatory_service")
    expect(release&&report&&t.duty.checks.every(e=>!e.action.checks.incomplete&&!e.action.checks.with_violation),
      "Unreleased or unverified duty")
    const due=Number(report.t)+roster.roster.regimes[0].max_tour_duty_ms
    expect(release.t<=BigInt(due),"Crew release past tour limit")
    const engines=t.power.filter(p=>p.powered).map(p=>p.locomotive)
    expect(engines.length===1,"Expected one powered unit on each train")
    const engine=engines[0],tank=fuel.tanks.find(r=>String(r.locomotive)===engine)
    const remaining=tank.opening_ml+model.events.flatMap(e=>e.fuel)
      .filter(f=>f.locomotive===engine).reduce((n,f)=>n+(f.kind==="consumed"?-1:1)*Number(f.millilitres),0)
    expect(remaining>=0&&remaining<=tank.capacity_ml,"Inconsistent tank")
    return {id:t.train,dir:t.dir,engine,remaining,cars:manifest(model,t),
      enter:first.enter,head:last.exit,tail:last.clear,release:release.i,
      entryMs:time(model,first.enter),headMs:time(model,last.exit),tailMs:time(model,last.clear),
      releaseMs:time(model,release.i),deadlineMs:due,
      cost:release.action.pay.reduce((sum,p)=>sum+Number(p.cost_cents),0)}
  })
  expect(trains[0].cost+trains[1].cost===Number(total.cost)&&Number.isSafeInteger(Number(total.cost)),
    "Unreconciled crew price")
  return {model,trains,pay:Number(total.cost),employeeMs:Number(total.closed),headMl:Number(stock.consumed)}
}
function verifyWork(control,run,site,start,work){
  const {model}=run,base=control.model
  const paired=pairOf(base,model)
  expect(paired.complete&&paired.sameRates&&model.work.length===1&&base.work.length===0,
    "Wrong control, rates or work program")
  const p=model.work[0],actual=i=>time(model,i)
  const {window}=program(control,site,start,work).possessions[0]
  expect(p.id==="17"&&p.units.join()===siteUnits(base,site).join()&&
    actual(p.proposed)===window.start&&actual(p.granted)===window.start&&
    actual(p.work_started)===window.start+minute&&actual(p.work_completed)===window.start+(work+1)*minute&&
    actual(p.released)===window.start+(work+2)*minute&&
    (work>8?actual(p.overrun)===window.end:!p.overrun),"Work stages disagree with the selected window")
  let totalDelay=0
  for(const [i,t] of run.trains.entries()){
    const other=control.trains[i],hold=t.entryMs-other.entryMs
    expect(hold>=0&&t.releaseMs===other.releaseMs+hold&&t.deadlineMs===other.deadlineMs&&
      t.remaining===other.remaining,"Hold, crew or tank changed unexpectedly")
    const spans=base.trains.get(t.id).spans
    for(const span of model.trains.get(t.id).spans)for(const k of ["enter","exit","clear"]){
      expect(actual(span[k])===time(base,spans[span.step][k])+hold,"Unexpected en-route retiming")
    }
    totalDelay+=hold
  }
  expect(run.headMl===control.headMl&&run.employeeMs===control.employeeMs+2*totalDelay,
    "Unexplained head fuel or duty difference")
  if(edges.includes(start))expect(start==="exact"?totalDelay===0:totalDelay>0,"No physical boundary at this instant")
  return conflicts.trace(control,run)
}
function checkRefusal(row){
  const {refused,sheet,work}=row
  expect(!sheet&&work===400&&refused.reason==="TourDuty"&&[1,2].includes(refused.train)&&
    refused.at===27900001&&refused.used===28800001&&refused.limit===28800000&&
    /^[0-9a-f]{64}$/.test(refused.stderrSha256),"Unexpected native refusal")
}
// A site is decoded as a unit. Missing or repeated observations invalidate
// the comparison, including a dropped refusal at a less attractive time.
function unpack(site,data,mode="grid"){
  const {times,jobs,type}=sweep(mode)
  expect(data.site===site&&data.schema===type&&Object.hasOwn(sites,site),"Wrong site or edition")
  const controls=new Map(),rows=new Map(),inputs=new Set()
  for(const source of data.controls){
    const c=observation(sheet.validate(source))
    expect(!controls.has(source.seed)&&!c.model.work.length,"Duplicate or protected control")
    controls.set(source.seed,c)
  }
  expect(controls.size===seeds.length,"Missing control")
  for(const {seed,start,work,...cell} of data.runs){
    const id=key(seed,start,work),control=controls.get(seed)
    expect(control&&times.includes(start)&&jobs.includes(work)&&!rows.has(id),"Unknown or repeated work window")
    const row={seed,start,work,site,control}
    if(cell.refused){
      checkRefusal({...row,...cell})
      row.refused=cell.refused
    }else{
      expect(cell.sheet?.seed===seed&&!inputs.has(cell.sheet.input_digest),"Mismatched world or duplicate input")
      inputs.add(cell.sheet.input_digest)
      row.run=observation(sheet.validate(cell.sheet))
      row.proofs=verifyWork(control,row.run,site,start,work)
    }
    rows.set(id,row)
  }
  expect(rows.size===times.length*seeds.length*jobs.length,"Incomplete work grid")
  return {site,controls,rows}
}

// Load the extra 58 starts only when minute resolution is requested. The
// no-work runs must be identical, including their event order and prices.
function extend(book,supplement,sha256){
  expect(book.site===supplement.site&&/^[0-9a-f]{64}$/.test(sha256),"Unexpected timing source")
  for(const [seed,c] of book.controls){
    expect(JSON.stringify(c.model.source)===JSON.stringify(supplement.controls.get(seed)?.model.source),
      "Fine and coarse controls differ")
  }
  const rows=new Map(book.rows),inputs=new Set()
  for(const row of rows.values())if(row.run)inputs.add(row.run.model.source.input_digest)
  for(const start of extraStarts)for(const seed of seeds)for(const work of normal){
    const id=key(seed,start,work),row=supplement.rows.get(id),hash=row?.run?.model.source.input_digest
    expect(!rows.has(id)&&hash&&!inputs.has(hash)&&row.seed===seed&&row.work===work&&
      row.start===start&&row.site===book.site,"Missing or repeated minute run")
    inputs.add(hash)
    rows.set(id,row)
  }
  expect(rows.size===book.rows.size+supplement.rows.size,"Unexpected minute grid")
  return {...book,rows,minuteDigest:sha256}
}

// All policy inputs are editable synthetic assumptions. The onward service
// takes available cars in ID order for simultaneous arrivals. Later departures
// have room for one complete inbound consist. No car can leave before ready.
const limits={
  eastCut:[58,0,600],westCut:[72,0,600],turn:[12,0,180],queueMs:[0,0,36000000],cycle:[120,1,1440],
  eastSlots:[8,0,10],westSlots:[6,0,9],loaded:[300,0,10000],empty:[80,0,10000],
  idle:[12000,0,100000],fuelPrice:[100,0,1000],by:[45,0,600]
}
const defaults=Object.fromEntries(Object.entries(limits).map(([k,[v]])=>[k,v]))
function validatePolicy(p){
  for(const [k,[,lo,hi]] of Object.entries(limits)){
    expect(Number.isSafeInteger(p[k])&&p[k]>=lo&&p[k]<=hi,"Expected "+k+" between "+lo+" and "+hi)
  }
}
function connections(t,p){
  const east=t.dir==="East",slots=east?p.eastSlots:p.westSlots
  const cutoff=(east?p.eastCut:p.westCut)*minute,period=p.cycle*minute
  const ready=t.tailMs+p.turn*minute+p.queueMs
  const late=Math.max(0,Math.ceil((ready-cutoff)/period))
  const cars=t.cars.toSorted((a,b)=>a.id-b.id).map(({id,loaded},i)=>{
    const cycle=late||Number(i>=slots)
    return {id,loaded,cycle,departure:cutoff+5*minute+period*cycle}
  })
  return {ready,cutoff,margin:cutoff-ready,slots,cars}
}
// Time from rear clearance through the actual onward departure. A train
// delay can consume a terminal wait without changing the departure at all.
function itinerary(comparison,id,p){
  const {base,t,a,b,hold,cars}=comparison
  const car=cars.find(v=>v.id===id)
  expect(car,"Car not in this consist")
  function stop(observation,service){
    const match=service.cars.find(v=>v.id===id)
    const cycle=match.cycle,arrival=observation.tailMs,handled=arrival+p.turn*minute
    const cutoff=service.cutoff+cycle*p.cycle*minute
    const ready=service.ready,depart=match.departure,slack=cutoff-ready
    const dwell=depart-arrival,wait=depart-ready
    expect(handled+p.queueMs===ready&&slack>=0&&depart===cutoff+5*minute&&
      wait===slack+5*minute&&dwell===p.turn*minute+p.queueMs+wait,"Inconsistent connection times")
    return {cycle,arrival,handled,ready,cutoff,depart,slack,dwell,wait}
  }
  const before=stop(base,a),after=stop(t,b)
  const change=after.dwell-before.dwell
  expect(car.original===before.depart&&car.departure===after.depart&&hold+change===car.delay,
    "Train delay and terminal change do not recover the departure delay")
  return {before,after,hold,change,delay:car.delay,queueLimit:p.queueMs+after.slack}
}
// The first outbound has a limited number of free slots. Let the user
// place a terminal queue on the inclusive cutoff or the next millisecond.
function boundary(t,p){
  const c=connections(t,p)
  const limit=p.queueMs+c.margin
  return c.slots&&limit>=0&&limit<limits.queueMs[2]?limit:null
}
function nearest(n,d){
  expect(Number.isSafeInteger(n)&&n>=0&&Number.isSafeInteger(n+Math.floor(d/2)),"Out of range estimate")
  return Math.floor((n+Math.floor(d/2))/d)
}
function score(row,p){
  validatePolicy(p)
  const {refused,control,run}=row
  if(refused)return {row,eligible:false,reason:"Crew hold",total:null}
  const release=time(run.model,run.model.work[0].released)
  const trains=run.trains.map((t,i)=>{
    const base=control.trains[i],a=connections(base,p),b=connections(t,p)
    const hold=t.entryMs-base.entryMs
    const idleMl=nearest(hold*p.idle,hour)
    const cars=b.cars.map((c,j)=>{
      const ref=a.cars[j],delay=c.departure-ref.departure
      expect(c.id===ref.id&&c.loaded===ref.loaded&&delay>=0,"Car identity or movement changed")
      return {...c,original:ref.departure,delay}
    })
    return {t,base,a,b,hold,idleMl,cars,later:cars.filter(c=>c.delay>0).length,
      margin:t.deadlineMs-t.releaseMs,crew:t.cost-base.cost}
  })
  const cars=trains.flatMap(t=>t.cars)
  const delayed=loaded=>cars.reduce((n,c)=>n+(c.loaded===loaded?c.delay:0),0)
  const loadedMs=delayed(true),emptyMs=delayed(false)
  const service=nearest(loadedMs*p.loaded+emptyMs*p.empty,hour)
  const idleMl=trains[0].idleMl+trains[1].idleMl,idle=nearest(idleMl*p.fuelPrice,1000)
  const crew=run.pay-control.pay
  const fuelShort=trains.some(x=>x.idleMl>x.t.remaining)
  const reason=release>p.by*minute?"Late handback":fuelShort?"Fuel shortfall":null
  const grant=time(run.model,run.model.work[0].granted)
  return {row,trains,eligible:reason===null,reason,fuelShort,grant,release,overrun:Math.max(0,release-grant-10*minute),
    crew,idleMl,idle,loadedMs,emptyMs,service,later:trains[0].later+trains[1].later,
    total:crew+idle+service,margin:Math.min(...trains.map(t=>t.margin))}
}
function rank(book,p,workSet,late=null){
  validatePolicy(p)
  expect(workSet.length&&new Set(workSet).size===workSet.length&&workSet.every(w=>durations.includes(w)),
    "Missing or unknown duration")
  const fine=late!==null
  expect(!fine||book.minuteDigest&&Number.isSafeInteger(late)&&late>=0&&late<=maxSlip&&
    workSet.every(w=>normal.includes(w)),"Incomplete or invalid minute study")
  // Cache each physical run once within this calculation. An access delay
  // chooses a different native run, never an offset applied to a train clock.
  const cache=new Map()
  function casesAt(start){
    if(!cache.has(start))cache.set(start,workSet.flatMap(work=>seeds.map(seed=>{
      const row=book.rows.get(key(seed,start,work))
      expect(row&&row.seed===seed&&row.work===work&&row.start===start&&row.site===book.site,
        "Missing or misplaced native case")
      return score(row,p)
    })))
    return cache.get(start)
  }
  const choices=(fine?minutes:starts).map(start=>{
    const cases=[]
    for(let i=0;i<=(late??0);i++)cases.push(...casesAt(start+i))
    const failed=cases.filter(c=>!c.eligible)
    const priced=cases.filter(c=>c.total!==null)
    const worst=priced.toSorted((a,b)=>b.total-a.total)[0]
    const complete=priced.length===cases.length
    // Moving the deadline can only cure a late handback. It can never
    // turn an unpriced refusal or a fuel shortfall into a feasible start.
    const requiredBy=complete&&!cases.some(c=>c.fuelShort)?
      Math.ceil(Math.max(...cases.map(c=>c.release))/minute):null
    return {start,cases,failed,eligible:!failed.length,worst,requiredBy,
      maxCost:complete?worst.total:null,maxLater:complete?Math.max(...cases.map(c=>c.later)):null,
      minMargin:complete?Math.min(...cases.map(c=>c.margin)):null}
  })
  // No scenario probabilities. Compare worst incremental cost, then the most
  // cars delayed, then the earliest start. Never optimize over surviving rows.
  const compare=(a,b)=>a.maxCost-b.maxCost||a.maxLater-b.maxLater||a.start-b.start
  const feasible=choices.filter(x=>x.eligible).sort(compare)
  const frontier=[]
  const candidates=choices.filter(x=>x.requiredBy!==null&&x.requiredBy<=limits.by[2])
    .sort((a,b)=>a.requiredBy-b.requiredBy||compare(a,b))
  for(const proposal of candidates){
    if(!frontier.length||compare(proposal,frontier.at(-1))<0)frontier.push(proposal)
  }
  return {choices,feasible,best:feasible[0]??null,frontier}
}

// A saved decision is a recipe, with the results provided for comparison.
// Only bundled movement may drive a replay, never data from the file.
function evaluate(book,choice){
  const {seed,start,work,scope,policy,timing}=choice
  const fine=Object.hasOwn(choice,"timing")
  const fields=fine?"policy,scope,seed,start,timing,work":"policy,scope,seed,start,work"
  expect(Object.keys(choice).sort().join()===fields&&seeds.includes(seed)&&
    (fine?minutes:starts).includes(start)&&durations.includes(work)&&
    (scope==="pair"||scope==="normal"&&normal.includes(work)),"Unknown experiment selection")
  expect(policy&&Object.keys(policy).sort().join()===Object.keys(limits).sort().join(),"Invalid service terms")
  expect(!fine||timing&&Object.keys(timing).sort().join()==="late,offset"&&
    Number.isSafeInteger(timing.late)&&Number.isSafeInteger(timing.offset)&&timing.offset>=0&&
    timing.offset<=timing.late,"Invalid access delay")
  const ranking=rank(book,policy,scope==="pair"?[work]:normal,fine?timing.late:null)
  const selected=ranking.choices.find(c=>c.start===start)
  const actual=start+(timing?.offset??0)
  const result=selected.cases.find(c=>c.row.seed===seed&&c.row.work===work&&c.row.start===actual)
  expect(result,"No matching movement for this access delay")
  return {ranking,selected,result}
}
function recipe(book,choice,block){
  const {ranking,selected,result:c}=evaluate(book,choice)
  const source=obs=>({input:obs.model.source.input_digest,trace:obs.model.source.trace,
    checkpoint:obs.model.source.checkpoint_digest})
  const native={control:source(c.row.control),protected:c.row.run?source(c.row.run):null,
    refusal:c.row.refused??null}
  const service=c.row.run?{crew_cents:c.crew,extra_idle_ml:c.idleMl,idle_cents:c.idle,
    cars_later:c.later,service_cents:c.service,total_cents:c.total,
    trains:c.trains.map(x=>({direction:x.t.dir,tail_ms:x.t.tailMs,ready_ms:x.b.ready,cutoff_ms:x.b.cutoff,
      crew_margin_ms:x.margin,cars:x.cars.map(k=>({id:k.id,loaded:k.loaded,
        original_ms:k.original,departure_ms:k.departure}))}))}:null
  const timing=choice.timing?{minute_sha256:book.minuteDigest,actual_start_min:c.row.start}:{}
  return {schema:"frr.work-plan/v1",edition,site:book.site,source_sha256:block.sha256,...timing,choice,native,
    hypothesis:service,decision:{eligible:selected.eligible,cases:selected.cases.length,
      worst_cents:selected.maxCost,best_start_min:ranking.best?.start??null}}
}
function supportedEdition(value){
  return value===edition||value==="BDX-0105"
}
function checkRecipe(saved,book,block){
  expect(supportedEdition(saved.edition),"Different or missing edition")
  // 0105 introduced this schema. Preserve the source edition for the
  // equality check while recomputing every field on the current grid.
  const expected={...recipe(book,saved.choice,block),edition:saved.edition}
  expect(JSON.stringify(expected)===JSON.stringify(saved),"Plan inputs, native source or results have changed")
  return saved.choice
}
module.exports={schema,sites,seeds,starts,durations,normal,layout,minute,hour,limits,defaults,expect,
  sweep,minutes,maxSlip,startSchema,extend,itinerary,
  key,program,siteUnits,time,observation,verifyWork,checkRefusal,unpack,validatePolicy,connections,score,rank,
  evaluate,recipe,checkRecipe,supportedEdition,boundary,edges,edgeSchema}
