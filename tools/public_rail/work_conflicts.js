// Explain, never issue, movement authority. The native RouteCalendar merges
// forbidden integer delays. Independently move forward through overlapping
// reservations and keep a concrete witness for every rejected delay range.
function clock(model,i){
  const n=Number(model.events[i-1]?.t)
  if(!Number.isSafeInteger(n))throw Error("Missing route event")
  return n
}
// Both sides of the comparison must identify the same physical resource.
// A section and a junction can share a number without sharing a lock.
const sectionKey=id=>"section/"+id
const turnoutKey=id=>"turnout/"+id
function route(model,id){
  const r=model.trains.get(id),uses=[]
  for(const [j,s] of r.spans.entries()){
    const start=clock(model,s.enter),end=clock(model,s.clear)
    uses.push({resource:sectionKey(s.unit),where:"section "+s.unit,from:s.enter,until:s.clear,start,end})
    // The next section is entered before the rear leaves the previous
    // one. Only that overlap owns the common junction, excluding dwell.
    const next=r.spans[j+1]
    if(next){
      const entry=clock(model,next.enter)
      if(entry>=end)throw Error("Expected a positive turnout lock")
      uses.push({resource:turnoutKey(r.endpoints[j+1]),where:"turnout "+s.unit+" → "+next.unit,
        from:next.enter,until:s.clear,start:entry,end})
    }
  }
  return uses
}
function protection(model,units){
  const keys=new Set()
  for(const u of units){
    const {from,to}=model.units.get(u)
    keys.add(sectionKey(u))
    keys.add(turnoutKey(from))
    keys.add(turnoutKey(to))
  }
  return keys
}
function intersects(a,b,delay){
  // Half-open ownership. A release exactly at entry does not block it.
  return a.start+delay<b.end&&b.start<a.end+delay
}
function clearance(control,units,length){
  const m=control.model,keys=protection(m,units)
  const uses=control.trains.flatMap(t=>route(m,t.id).filter(u=>keys.has(u.resource)).map(u=>({...u,who:t.dir})))
    .sort((a,b)=>a.end-b.end)
  const sections=new Set(units.map(sectionKey))
  let witness=uses.find(u=>sections.has(u.resource))
  if(!witness||!Number.isSafeInteger(length)||length<=0)throw Error("Missing section use for boundary")
  // The first gap that fits after at least one train used the job site.
  for(const u of uses)if(u.end>witness.end&&u.start<witness.end+length)witness=u
  // When two reservations end together, prefer the physical section for display.
  const end=witness.end
  const last=uses.find(u=>u.end===end&&sections.has(u.resource))??witness
  if(uses.some(u=>u.start<end+length&&u.end>end))throw Error("Window still occupied")
  return last
}
function trace(control,run){
  const m=run.model,p=m.work[0],locked=new Map()
  function reserve(use,who){
    if(!locked.has(use.resource))locked.set(use.resource,[])
    locked.get(use.resource).push({...use,who})
  }
  for(const resource of protection(m,p.units)){
    reserve({resource,start:clock(m,p.granted),end:clock(m,p.released),from:p.granted,until:p.released},"Work")
  }
  const result=new Map()
  // Stable key order matters when both original entries are at tick 0.
  for(const t of control.trains.toSorted((a,b)=>a.entryMs-b.entryMs||(a.id<b.id?-1:1))){
    const candidates=route(control.model,t.id)
    const proof=[]
    let delay=0
    for(;;){
      let limit=null
      for(const use of candidates)for(const blocker of locked.get(use.resource)??[]){
        if(!intersects(use,blocker,delay))continue
        const next=blocker.end-use.start
        if(!limit||next>limit.next)limit={use,blocker,delay,next}
      }
      if(!limit)break
      if(limit.next<=delay)throw Error("Non-increasing admission witness")
      proof.push(limit)
      delay=limit.next
    }
    const actual=route(m,t.id)
    if(actual.length!==candidates.length||actual.some((a,i)=>a.resource!==candidates[i].resource||
      a.start!==candidates[i].start+delay||a.end!==candidates[i].end+delay)){
      throw Error("Admission proof disagrees with native movement")
    }
    for(const use of actual)reserve(use,t.dir)
    result.set(t.id,proof)
  }
  return run.trains.map(t=>result.get(t.id))
}
module.exports={route,intersects,protection,clearance,trace}
