// Compare the four visual projections directly against per-train and
// per-car records, with missing arrivals included through the last tick.
const assert=require("node:assert/strict")
const {book,data,deny,alter}=require("./test_through_freight.cjs")
const s=require("./through_scenarios.js")
const w=require("./work_book.js")
const b=require("./through_book.js")
const play=require("./through_timeline.js")
const chart=require("./through_chart.js")

function spans(lanes,counts){
  for(const lane of lanes){
    const moments=lane.marks.map(k=>k.at)
    let last=s.tick(-15)
    for(const x of lane.spans){
      assert.ok(x.start<x.end&&x.start>=last&&x.end<=s.horizon)
      assert.equal(chart.instant(lane,x.start),x)
      assert.equal(chart.instant(lane,x.end-1),x)
      assert.notEqual(chart.instant(lane,x.end),x)
      assert.notEqual(chart.instant(lane,x.start-1),x)
      moments.push(x.start,x.end)
      last=x.end
      counts.intervals++
    }
    assert.deepEqual(lane.ticks,[...new Set(moments)].sort((a,b)=>a-b))
  }
}
function use(plan,counts){
  const tracks=chart.rows(plan,"sections",7),people=chart.rows(plan,"trains",7)
  spans(tracks,counts)
  spans(people,counts)
  assert.deepEqual(tracks.map(t=>t.id).sort((a,b)=>a-b),Array.from({length:12},(_,i)=>1+i))
  assert.equal(people.length,11)
  const n=tracks.flatMap(t=>t.spans)
  assert.equal(n.length,plan.routes.reduce((k,r)=>k+r.path.length,0)+(plan.work?.units.length??0))
  assert.equal(n.filter(t=>t.key==="work").length,plan.work?.units.length??0)
  if(plan.work)for(const unit of plan.work.units){
    const row=tracks.find(r=>r.id===unit)
    const v=chart.instant(row,plan.work.from)
    assert.equal(v.key,"work")
    assert.equal(v.end,plan.work.until)
  }
  for(const [i,{t,s:service,path}] of plan.routes.entries()){
    const lane=people[i]
    assert.deepEqual(lane.scheduled,{start:service.depart,end:service.arrive})
    assert.equal(lane.marks.find(m=>m.type==="cut").at,service.cut)
    assert.equal(lane.marks.find(m=>m.type==="arrive").at,t.tail)
    assert.equal(lane.spans[0].start,t.report)
    assert.equal(lane.spans.at(-1).end,t.release)
    const total=key=>lane.spans.filter(x=>x.key===key).reduce((sum,x)=>sum+x.end-x.start,0)
    assert.equal(total("duty"),30*60000)
    assert.equal(total("wait"),t.traffic+t.crew+t.power)
    assert.equal(total("movement")+total("dwell"),t.tail-t.go)
    assert.equal(total("dwell"),path.reduce((a,p,k)=>a+(k?p.enter-path[k-1].exit:0),0))
    for(const p of path){
      const row=tracks.find(r=>r.id===p.unit)
      const span=chart.instant(row,p.enter)
      assert.equal(span.train,t.id)
      assert.equal(span.key,t.consist.includes(7)?"movement":"other")
      assert.equal(span.start,p.enter)
      assert.equal(span.end,p.clear)
      assert.equal(chart.instant(lane,p.enter).key,"movement")
    }
  }
}
function accounts(plan,counts){
  const people=chart.rows(plan,"teams",7),cars=chart.rows(plan,"cars",7)
  spans(people,counts)
  spans(cars,counts)
  const mask=plan.entry.mask
  assert.equal(people.length,6+2*Number(!!(mask&1))+Number(!!(mask&4)))
  assert.equal(cars.length,19)
  let jobs=0
  for(const c of plan.state.journeys){
    const row=cars.find(r=>r.id===c.id)
    const {totals:t,elapsed,arrived}=row.transit
    assert.equal(row.marks.find(m=>m.type==="due").at,c.due)
    assert.equal(row.marks.filter(m=>m.type==="report").length,c.attempts.filter(a=>a.miss).length)
    assert.equal(row.marks.find(m=>m.type==="arrive")?.at??null,c.arrival)
    assert.equal(elapsed,(c.arrival??s.horizon)-24900000)
    assert.equal(arrived,c.arrival!==null)
    assert.equal(t.origin,plan.state.trains[c.booked[0]-1].go-24900000)
    assert.equal(Object.values(t).reduce((a,b)=>a+b,0),elapsed)
    let ride=0,queued=0,handled=0
    for(const v of c.visits){
      const {t:train,s:service}=plan.routes[v.train-1]
      const owner=people.find(y=>y.id===service.to+"-"+v.server)
      const visit=chart.instant(owner,v.start)
      assert.equal(visit.start,v.start)
      assert.equal(visit.end,v.done)
      assert.equal(visit.car,c.id)
      assert.equal(visit.train,v.train)
      assert.equal(chart.instant(row,train.go).train,v.train)
      assert.equal(chart.instant(row,train.tail-1).train,v.train)
      ride+=train.tail-train.go
      if(c.arrival!==train.tail){
        queued+=v.start-train.tail
        handled+=v.done-v.start
      }else assert.equal(chart.instant(row,train.tail),undefined)
      jobs++
    }
    assert.equal(t.movement,ride)
    assert.equal(t.queue??0,queued)
    assert.equal(t.job,handled)
    assert.equal(t.held??0,arrived?0:s.horizon-c.attempts.at(-1).miss.at)
    if(!arrived)counts.censored++
    counts.cars++
  }
  assert.equal(people.flatMap(l=>l.spans).length,jobs)
  counts.jobs+=jobs
}
function traps(grid){
  const plan=play.build(b.item(grid,"42",15,8,0))
  const t=chart.rows(plan,"trains",7)
  assert.equal(t[2].spans.find(s=>s.key==="wait").detail,"Waiting for power")
  assert.equal(t[3].spans.find(s=>s.key==="wait").detail,"Conflict hold")
  const c=plan.cards.get(7).c
  const row=chart.journey(plan,c)
  assert.equal(row.transit.totals.held,18220766)
  assert.equal(row.transit.totals.queue,1143000)
  assert.equal(row.transit.totals.connection,480000)
  deny("claim arrival without a trip",()=>chart.journey(plan,alter(c,j=>j.arrival=j.due)),/end of car/)
  deny("booked is not carried",()=>chart.journey(plan,alter(c,j=>j.visits[0].train=3)),/absent/)
  deny("negative queue",()=>chart.journey(plan,alter(c,j=>j.visits[0].start=s.zero)),/period/)
  const extra=structuredClone(plan.held),section=extra.get("section/11")
  section.push({...section[0]})
  deny("parallel use of the same section",()=>chart.rows({...plan,held:extra},"sections",7),/Simultaneous/)
  deny("unseen chart mode",()=>chart.rows(plan,"future",7),/Unknown time/)
  deny("out of range car",()=>chart.rows(plan,"cars",33),/Unknown focus/)
  for(const m of [0,2,20,90])for(const t of [s.tick(-15),s.tick(1),s.tick(250),s.horizon]){
    const {start,end}=chart.zoom(t,m)
    assert.ok(start<=t&&t<=end&&start>=s.tick(-15)&&end<=s.horizon)
    assert.equal(end-start,(m||405)*60000)
  }
  deny("clock before first reservation",()=>chart.zoom(s.tick(-15)-1,20),/range/)
  deny("fractional zoom",()=>chart.zoom(s.tick(0),.5),/range/)
}
function review(sites){
  const counts={days:0,cars:0,censored:0,jobs:0,intervals:0,refused:0}
  for(const [i,site] of sites.entries()){
    const grid=book(site)
    if(site==="central")traps(grid)
    for(const a of grid.rows.values()){
      if(i&&a.entry.start===null)continue
      if(!a.state){counts.refused++;continue}
      try{
        const plan=play.build(a)
        use(plan,counts)
        accounts(plan,counts)
        counts.days++
      }catch(e){
        const {seed,mask,start}=a.entry
        console.error(s.nameOf(seed,start===null?null:a.entry,mask))
        throw e
      }
    }
    console.log(site,"cumulative",counts)
  }
  return counts
}
if(require.main===module){
  const stats=data().stats,result=review(Object.keys(w.sites))
  assert.equal(result.days,stats.completed)
  assert.equal(result.cars,stats.completed*19)
  assert.equal(result.refused,stats.refusals)
  assert.equal(result.censored,stats.overdue)
  assert.equal(result.jobs,stats.handled)
  console.log("Time charts cover all sections, duties, terminal jobs and car journeys to observation end.")
}
