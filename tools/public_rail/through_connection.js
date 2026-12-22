// Account for the time to each attempted connection, including failed
// revisions. Every interval comes from one observed operating day. The
// comparison never moves a car or backdates a replacement in either run.
const {expect}=require("./work_book.js")
const {tables,trainOf,boarded,transferReady}=require("./through_book.js")
const {tick,policy}=require("./through_scenarios.js")
const components=["close","tail","waiting","handling","standardWait","reportWait"]

function occupancy(state,table,yard,start,end,count){
  const teams=Array.from({length:count},()=>[])
  for(const car of state.journeys)for(const v of car.visits){
    if(table[v.train-1].to!==yard||v.done<=start||v.start>=end||start===end)continue
    expect(teams[v.server],"Unstaffed terminal job")
    teams[v.server].push({car:car.id,train:v.train,first:Math.max(v.start,start),
      last:Math.min(v.done,end),start:v.start,done:v.done})
  }
  for(const lane of teams){
    let at=start
    for(const job of lane.sort((a,b)=>a.first-b.first)){
      expect(job.first===at&&job.last>at,"Gap or overlap while the car was queued")
      at=job.last
    }
    expect(at===end,"Idle team during a terminal wait")
  }
  return teams
}

function analyze(arm,id){
  const {entry,state}=arm
  if(!state)return null
  const car=state.journeys.find(c=>c.id===id)
  expect(car,"No observation for this car")
  const table=tables[entry.mask],p=policy(entry.mask)
  let stop=0,approved=tick(-15)
  const attempts=car.attempts.map((a,i)=>{
    const visit=car.visits[stop],incoming=visit.train
    const yard=table[incoming-1].to,out=table[a.train-1]
    expect(yard===out.from&&yard<=3,"Wrong connecting terminal")
    const tail=trainOf(state,incoming).tail,close=out.cut
    const waiting=visit.start-tail,handling=visit.done-visit.start
    const standardWait=Math.max(0,tail+out.standard-visit.done)
    const ready=transferReady(visit.done,tail,out.standard,approved)
    const reportWait=ready-visit.done-standardWait
    const margin=close-ready
    expect(waiting>=0&&handling>0&&reportWait>=0&&ready===tail+waiting+handling+standardWait+reportWait,
      "Connection time does not balance")
    expect((i||ready===car.readiness[0])&&(!a.miss||ready===a.miss.ready)&&
      boarded(ready,close,ready===visit.done)===!a.miss,"Connection differs from the recorded outcome")
    const teams=occupancy(state,table,yard,tail,visit.start,yard===3?p.junction:p.crews)
    const record={id,arrival:car.arrival,due:car.due,incoming,outgoing:a.train,yard,visit,
      revision:a.revision,tail,close,waiting,handling,standardWait,reportWait,approved,
      ready,margin,teams,made:!a.miss}
    if(!a.miss)stop++
    else if(a.miss.replace)approved=a.miss.at
    return record
  })
  expect(stop===car.visits.length-1,"Inconsistent number of connections")
  return {attempts,car}
}

// Only compare the same car and the same outgoing service on paired days.
// A new itinerary can skip a leg. Its slack cannot be inferred from another.
function compare(from,to){
  expect(from.id===to.id&&from.outgoing===to.outgoing&&from.due===to.due&&from.yard===to.yard,
    "Different car, commitment or transfer")
  const impact={}
  for(const key of components)impact[key]=key==="close"?to[key]-from[key]:from[key]-to[key]
  const gain=to.margin-from.margin
  expect(Object.values(impact).reduce((a,b)=>a+b,0)===gain,"Changes do not explain the margin")
  return {gain,impact}
}
function match(arm,other,selected){
  const a=arm.entry,b=other.entry
  const sameProgram=a.start===b.start&&a.work===b.work&&a.sheet===b.sheet&&
    [1,2,4,8].includes(a.mask^b.mask)
  const pairedControl=(a.start===null)!==(b.start===null)&&a.mask===b.mask
  expect(a.seed===b.seed&&(sameProgram||pairedControl),"Select a matched day")
  const next=analyze(other,selected.id)
  if(!next)return {status:"refused"}
  const alternative=next.attempts.find(e=>e.outgoing===selected.outgoing)
  if(!alternative)return {status:"absent",car:next.car}
  return {status:"matched",alternative,...compare(selected,alternative)}
}
module.exports={analyze,compare,match,components}
