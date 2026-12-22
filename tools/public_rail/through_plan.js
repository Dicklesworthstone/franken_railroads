// Compare service across the same set of operating days. A promise sticks
// to a car, even after several revisions. Missing arrivals have no final cost.
const {normal,seeds,sites,minute,hour,expect}=require("./work_book.js")
const {trainOf,item,wages,round,tables}=require("./through_book.js")
const spec=require("./through_scenarios.js")
const {edition}=require("./formation.js")
const limits={by:[45,0,120],minimum:[0,0,19],loaded:[3500,0,100000],
  empty:[900,0,100000],team:[3500,0,100000],slot:[500,0,50000],diesel:[100,0,1000]}
const defaults=Object.fromEntries(Object.entries(limits).map(([k,[v]])=>[k,v]))
const names={by:"Hand back by · min",minimum:"At least on time · cars",loaded:"Loads · ¢/late car-h",
  empty:"Empties · ¢/late car-h",team:"Extra team · ¢/day",slot:"Extra space · ¢/leg",diesel:"Diesel · ¢/L"}
const base={site:"central",seed:"42",work:8,start:15,mask:0,scope:"all",aim:"service",terms:defaults}
const schema="frr.through-plan/v1"
const shape=(a,b)=>a&&typeof a==="object"&&!Array.isArray(a)&&Object.keys(a).sort().join()===Object.keys(b).sort().join()
const loaded=id=>id<=8||id>=18
function valid(choice){
  expect(shape(choice,base)&&Object.hasOwn(sites,choice.site)&&seeds.includes(choice.seed)&&
    normal.includes(choice.work)&&spec.starts.includes(choice.start)&&spec.variants.includes(choice.mask)&&
    ["all","pair"].includes(choice.scope)&&["service","cost"].includes(choice.aim)&&
    shape(choice.terms,defaults),"Unknown through-service experiment")
  for(const [k,[,min,max]] of Object.entries(limits)){
    const x=choice.terms[k]
    expect(Number.isSafeInteger(x)&&x>=min&&x<=max,"Expected "+names[k]+" between "+min+" and "+max)
  }
}
function value(arm,terms){
  const {entry,state}=arm
  const release=entry.start===null?null:entry.start+entry.work+2
  if(!state)return {arm,release,total:null,onTime:null,missing:null,eligible:false,reason:"Native refusal"}
  const {crews,junction}=spec.policy(entry.mask)
  const extraSlots=tables[entry.mask].reduce((n,s,i)=>n+s.slots-tables[0][i].slots,0)
  const teams=2*(crews-1)+junction-1
  const payroll=state.trains.reduce((sum,t)=>sum+wages(t).reduce((a,b)=>a+b),0)
  const diesel=round(state.fuel*terms.diesel,1000)
  const staff=teams*terms.team,reserve=extraSlots*terms.slot
  let loadedMs=0,emptyMs=0,missing=0,onTime=0,queue=0,busy=0,last=0,latest=0
  let misses=0,rebooked=0,transfers=0,missedCars=0,recovered=0,lastArrival=0
  for(const c of state.journeys){
    const missed=c.attempts.filter(a=>a.miss)
    misses+=missed.length
    rebooked+=missed.filter(a=>a.miss.replace).length
    transfers+=c.visits.length-1
    missedCars+=Number(missed.length>0)
    recovered+=Number(missed.length>0&&c.arrival!==null)
    for(const v of c.visits){
      queue+=v.start-trainOf(state,v.train).tail
      busy+=v.done-v.start
    }
    if(c.arrival===null){
      missing++
      continue
    }
    const delay=Math.max(0,c.arrival-c.due)
    onTime+=Number(!delay)
    if(loaded(c.id))loadedMs+=delay
    else emptyMs+=delay
    last=Math.max(last,c.visits.at(-1).done)
    lastArrival=Math.max(lastArrival,c.arrival)
    latest=Math.max(latest,delay)
  }
  const penalty=missing?null:round(loadedMs*terms.loaded+emptyMs*terms.empty,hour)
  const operating=payroll+diesel+staff+reserve
  const reason=release!==null&&release>terms.by?"Late handback":missing?"Missing arrival":
    onTime<terms.minimum?"Below target":null
  return {arm,release,teams,extraSlots,payroll,diesel,staff,reserve,operating,loadedMs,emptyMs,
    onTime,missing,late:19-onTime-missing,latest,queue,busy,last:missing?null:last,
    lastArrival:missing?null:lastArrival,misses,missedCars,transfers,rebooked,recovered,penalty,
    total:missing?null:operating+penalty,reason,eligible:!reason}
}
function summarize(start,mask,cases){
  const refused=cases.filter(c=>!c.arm.state).length
  const worst=select=>cases.reduce((a,b)=>select(a,b)?a:b)
  // Never take a mean over a surviving subset of days.
  const complete=cases.every(c=>c.total!==null)
  const price=complete?worst((a,b)=>a.extra>=b.extra):null
  const service=refused?null:worst((a,b)=>a.onTime===b.onTime?a.latest>=b.latest:a.onTime<b.onTime)
  const worstEnd=complete?Math.max(...cases.map(c=>c.last)):null
  const worstMiss=refused?null:Math.max(...cases.map(c=>c.missing))
  const by=Math.max(...cases.map(c=>c.release))
  const reason=refused?"Native refusal":!complete?"Missing arrival":
    cases.find(c=>c.reason==="Late handback")?"Late handback":cases.find(c=>c.reason)?.reason??null
  return {start,mask,cases,price,service,eligible:!reason,reason,complete,by,worstEnd,worstMiss,
    refused,minOnTime:service?.onTime??null,maxCost:price?.extra??null}
}
function compare(aim){
  return (a,b)=>{
    const cost=a.maxCost-b.maxCost,promises=b.minOnTime-a.minOnTime
    return (aim==="service"?promises||cost:cost||promises)||
      a.worstEnd-b.worstEnd||a.start-b.start||a.mask-b.mask
  }
}
function evaluate(book,choice){
  valid(choice)
  const {site,seed,start,work,mask,terms,scope,aim}=choice
  expect(site===book.site,"Wrong operating day for this site")
  const jobs=scope==="all"?normal:[work]
  const reference=new Map(seeds.map(seed=>[seed,value(item(book,seed,null,null,0),terms)]))
  expect([...reference.values()].every(x=>x.total!==null),"Missing standard control")
  const choices=spec.starts.flatMap(start=>spec.variants.map(mask=>{
    const cases=jobs.flatMap(work=>seeds.map(seed=>{
      const c=value(item(book,seed,start,work,mask),terms)
      c.extra=c.total===null?null:c.total-reference.get(seed).total
      return c
    }))
    return summarize(start,mask,cases)
  }))
  const feasible=choices.filter(x=>x.eligible).sort(compare(aim))
  const windows=choices.filter(x=>x.mask===mask),plans=choices.filter(x=>x.start===start)
  const best=feasible[0]??null,here=feasible.find(x=>x.start===start)??null
  const selected=plans[mask]
  const current=p=>p.cases.find(c=>c.arm.entry.seed===seed&&c.arm.entry.work===work)
  const result=current(selected),standard=current(plans[0])
  const control=value(item(book,seed,null,null,mask),terms)
  // If no proposal qualifies, distinguish a time constraint from a service
  // target that cannot be reached by any complete plan.
  const complete=choices.filter(x=>x.complete)
  const possible=complete.filter(x=>x.by<=terms.by)
  const first=complete.filter(x=>x.minOnTime>=terms.minimum)
    .sort((a,b)=>a.by-b.by||compare(aim)(a,b))[0]??null
  const ceiling=possible.sort(compare("service"))[0]??null
  return {result,selected,plans,windows,choices,feasible,best,here,first,ceiling,standard,control,
    baseline:reference.get(seed),current}
}
// Matched comparisons hold the seed, work window and demand constant.
// An arrival taking the place of a missing one is counted separately from
// a time gain. Never subtract the censoring time from an arrival time.
function contrast(base,other,bit){
  const a=base.arm,b=other.arm
  expect([1,2,4,8].includes(bit)&&(a.entry.mask^b.entry.mask)===bit&&
    a.entry.seed===b.entry.seed&&a.entry.start===b.entry.start&&a.entry.work===b.entry.work&&
    a.entry.sheet===b.entry.sheet,"Expected one change on this same operating day")
  if(!a.state||!b.state)return null
  const changed={earlier:[],later:[],restored:[],lost:[],unchanged:[]}
  const close=arm=>{
    const at=[0,0,0],table=tables[arm.entry.mask]
    for(const c of arm.state.journeys)for(const attempt of c.attempts){
      if(attempt.miss)at[table[attempt.train-1].from-1]++
    }
    return at
  }
  expect(a.state.journeys.length===19&&b.state.journeys.length===19,"Incomplete comparison")
  for(const [i,j] of a.state.journeys.entries()){
    const k=b.state.journeys[i]
    expect(j.id===spec.cars[i]&&j.id===k.id&&j.due===k.due,"Different comparison demand")
    const key=j.arrival===k.arrival?"unchanged":k.arrival===null?"lost":j.arrival===null?"restored":
      k.arrival<j.arrival?"earlier":"later"
    changed[key].push(j.id)
  }
  return {changed,missedBefore:close(a),missedAfter:close(b),
    deltaCents:base.total===null||other.total===null?null:other.total-base.total}
}
function limiting(plan,aim){
  expect(plan.eligible,"Cannot select a winner with incomplete evidence")
  const c=aim==="service"?plan.service:plan.price
  const {work,seed}=c.arm.entry
  return {start:plan.start,mask:plan.mask,work,seed}
}
function summary(p){
  return p&&{start:p.start,mask:p.mask,cases:p.cases.length,eligible:p.eligible,refused:p.refused,
    min_on_time:p.minOnTime,max_cost_cents:p.maxCost,finish_ms:p.worstEnd}
}
function recipe(book,choice,focus,pin){
  const {selected,result,best,feasible}=evaluate(book,choice)
  expect(spec.cars.includes(focus)&&/^[0-9a-f]{64}$/.test(pin),"Wrong car or freight source")
  const {entry,state}=result.arm
  // Keep saved bytes independent of the sequence of edits and links.
  const selectedChoice={...base,...choice,terms:{...defaults,...choice.terms}}
  return {schema,edition,source_sha256:pin,choice:selectedChoice,focus,native:entry,
    service:state?{on_time:result.onTime,late:result.late,without_arrival:result.missing,
      missed_connections:result.misses,replacements:result.rebooked,head_ml:state.fuel,
      cars:state.journeys.map(c=>({id:c.id,arrival_ms:c.arrival,promise_ms:c.due,
        trains:c.visits.map(v=>v.train),status:c.status}))}:null,
    estimated_cents:result.total,decision:{selected:summary(selected),best:summary(best),eligible:feasible.length}}
}
function restore(book,saved,pin){
  expect(saved?.schema===schema&&saved.edition===edition,"Choose a current Through freight plan.")
  const expected=recipe(book,saved.choice,saved.focus,pin)
  expect(JSON.stringify(expected)===JSON.stringify(saved),"Freight source, car or result changed.")
  return {choice:saved.choice,focus:saved.focus}
}
module.exports={limits,defaults,names,base,schema,loaded,valid,value,summarize,compare,evaluate,limiting,contrast,recipe,restore}
