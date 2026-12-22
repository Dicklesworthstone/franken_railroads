const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {book,data,deny}=require("./test_through_freight.cjs")
const s=require("./through_scenarios.js")
const records=require("./through_book.js")
const w=require("./work_book.js")
const play=require("./through_timeline.js")
const stock=require("./sheet_stock.js")
const settings=stock.cards(...["davis","tedb"].map(name=>fs.readFileSync(
  join(__dirname,"../../crates/frr-gen/cards/"+name+"-sl1-v1.toml"),"utf8")))

function passage(route,counts){
  const {t,distance,path}=route,form=play.stock(route,settings)
  const expected=[s.engine(t.id),...t.consist]
  assert.deepEqual(form.cars.map(v=>Number(v.vehicle.id)),expected)
  assert.equal(form.distance,22000+21000*t.consist.length)
  const head=play.endTime(route)
  assert.equal(play.passage(route,form,head-1).vehicle,null)
  assert.ok(play.passage(route,form,head).vehicle.locomotive)
  let crossed=0,total=0
  for(const [i,{vehicle:v}] of form.cars.entries()){
    assert.equal(v.offset,total)
    const correct=i===0?"locomotive":expected[i]>19?(t.id<9?"loaded":"empty"):
      expected[i]<9||expected[i]>=18?"loaded":"empty"
    assert.equal(v.type,correct)
    const hit=point=>head+Number((BigInt(point)*1000n+BigInt(t.speed-1))/BigInt(t.speed))
    const end=hit(v.offset+v.length)
    assert.equal(play.passage(route,form,end-1).vehicle,v)
    assert.equal(play.passage(route,form,end).vehicle,form.cars[i+1]?.vehicle??null)
    for(const offset of v.axles){
      const stamp=hit(total+offset)
      assert.equal(play.crossing(route,distance+total+offset),stamp)
      assert.equal(play.passage(route,form,stamp-1).passed,crossed)
      assert.equal(play.passage(route,form,stamp).passed,++crossed)
    }
    total+=v.length
  }
  const last=play.passage(route,form,t.tail)
  assert.equal(crossed,6+4*t.consist.length)
  assert.equal(last.passed,last.axles)
  assert.equal(last.tail,0)
  counts.axles+=crossed
  counts.trains++
  for(const p of path){
    const when=m=>play.motion(route,m)
    assert.equal(when(p.enter).head,p)
    assert.equal(when(p.exit-1).head,p)
    assert.ok(when(p.clear-1).blocks.includes(p))
    assert.ok(!when(p.clear).blocks.includes(p))
    assert.ok(when(p.clear-1).tail<p.end)
    assert.ok(when(p.clear).tail>=p.end)
    assert.equal(when(p.enter).advance,p.start)
    assert.equal(when(p.exit).advance,p.end)
    counts.sections++
  }
  assert.equal(play.motion(route,t.tail-1).active,true)
  assert.equal(play.motion(route,t.tail).active,false)
}
function restraints(plan,counts){
  for(const entries of plan.held.values()){
    const ordered=entries.toSorted((a,b)=>a.start-b.start)
    for(const [i,item] of ordered.entries()){
      assert.ok(item.start<item.end)
      if(i)assert.ok(item.start>=ordered[i-1].end)
    }
  }
  for(const {t,s:schedule,proof} of plan.routes){
    let leave=schedule.depart+t.power+t.crew
    for(const {use,other,shift,next} of proof){
      assert.equal(t.go+shift,leave)
      assert.equal(use.resource,other.resource)
      assert.ok(use.start+shift<other.end&&use.end+shift>other.start)
      assert.equal(use.start+next,other.end)
      assert.ok(next>shift)
      assert.ok(!other.who||other.who<t.id)
      leave=t.go+next
      counts.holds++
      if(use.resource.startsWith("turnout/"))counts.turnouts++
    }
    assert.equal(leave,t.go)
  }
}
function cars(plan,counts){
  const {times,work}=plan
  assert.equal(times[0],s.tick(-15))
  assert.equal(times.at(-1),s.horizon)
  assert.ok(times.every((t,i)=>!i||times[i-1]<t))
  if(work){
    assert.equal(play.frame(plan,work.from-1).holding,false)
    assert.equal(play.frame(plan,work.from).holding,true)
    assert.equal(play.frame(plan,work.until-1).holding,true)
    assert.equal(play.frame(plan,work.until).holding,false)
  }
  const final=play.frame(plan,s.horizon)
  assert.deepEqual(final.reserved.map(set=>set.length),plan.state.reserved)
  assert.equal(final.cars.length,19)
  for(const {c,events} of plan.cards.values()){
    counts.cars++
    const at=t=>play.carAt(plan,c.id,t)
    assert.equal(events[0].k,"book")
    assert.deepEqual(at(s.tick(-15)).booked,c.booked)
    if(c.id>=18){
      assert.equal(at(s.zero-2).stage,"Awaiting pickup")
      assert.equal(at(s.zero-1).train,1)
    }
    for(const v of c.visits){
      const {t,s:schedule}=plan.routes[v.train-1]
      assert.equal(at(t.go).train,t.id)
      assert.equal(at(t.go).stage,"On train")
      assert.equal(at(t.tail-1).train,t.id)
      assert.equal(at(t.tail-1).stage,"On train")
      assert.equal(at(t.tail).yard,schedule.to)
      if(v.start>t.tail)assert.equal(at(v.start-1).stage,"Queued")
      assert.equal(at(v.start).stage,"Handling")
      assert.equal(at(v.done-1).stage,"Handling")
      assert.equal(at(v.done).stage,v.out?"Awaiting setout":"Complete")
      if(v.pickup){
        assert.equal(at(v.pickup[0]-1).train,null)
        assert.ok(at(v.pickup[0]).train)
      }
      counts.jobs++
    }
    const readiness=events.filter(e=>e.k==="ready")
    assert.equal(readiness.length,c.attempts.length)
    let from=0,authorized=s.tick(-15)
    for(const [i,a] of c.attempts.entries()){
      const v=c.visits[from],ready=readiness[i],out=plan.table[a.train-1]
      assert.equal(ready.train,a.train)
      assert.equal(ready.yard,plan.table[v.train-1].to)
      assert.ok(ready.at>=v.done&&ready.at>authorized)
      assert.ok(ready.at>=plan.routes[v.train-1].t.tail+out.standard)
      if(!i)assert.equal(ready.at,c.readiness[0])
      if(a.miss){
        assert.equal(ready.at,a.miss.ready)
        if(a.miss.replace)authorized=a.miss.at
      }else{
        assert.ok(ready.at<out.cut||ready.at===out.cut&&ready.at!==v.done)
        from++
      }
      counts.connections++
    }
    let before=c.booked
    for(const a of c.attempts)if(a.miss){
      const m=a.miss
      assert.deepEqual(at(m.at-1).booked,before)
      assert.ok(!at(m.at-1).reports.includes(a))
      assert.ok(at(m.at).reports.includes(a))
      const after=m.replace?[...before.slice(0,before.indexOf(a.train)),...m.replace]:before
      assert.deepEqual(at(m.at).booked,after)
      if(m.blocked)assert.equal(at(m.at).problem,m.blocked)
      const reserved=records.capacityAt(plan.state,m.at)
      for(const t of s.trains)assert.equal(reserved[t-1].includes(c.id),after.includes(t))
      before=after
      counts.reports++
    }
    const delivered=final.delivered.includes(c)
    assert.equal(delivered,!!c.arrival)
    assert.equal(at(s.horizon).stage,delivered?"Complete":"Held")
    assert.equal(at(s.horizon).overdue,!delivered)
    if(delivered){
      assert.equal(at(c.arrival-1).stage,"On train")
      assert.equal(at(c.arrival).yard,play.requestsDestination(c))
      const visit=c.visits.at(-1)
      assert.equal(at(c.arrival).stage,visit.start===c.arrival?"Handling":"Queued")
      assert.ok(play.frame(plan,c.arrival).delivered.includes(c))
      assert.ok(!play.frame(plan,c.arrival-1).delivered.includes(c))
    }else assert.ok(!events.some(e=>e.k==="go"&&e.train===c.attempts.at(-1).train))
  }
}
function boundaries(grid){
  const row=records.item(grid,"42",15,8,0)
  const plan=play.build(row)
  const first=plan.cards.get(7).c
  const t=play.focalTime(plan,7)
  assert.equal(t,30979234)
  assert.equal(t,first.attempts[0].miss.at)
  assert.equal(play.step(plan.times,t-1,1),t)
  assert.equal(play.step(plan.times,t+1,-1),t)
  assert.equal(play.step(plan.times,s.horizon,1),s.horizon)
  assert.equal(play.step(plan.times,s.tick(-15),-1),s.tick(-15))
  assert.equal(plan.routes[0].proof[0].other.who,0)
  assert.equal(plan.routes[2].t.power,175234)
  assert.equal(plan.routes[3].t.traffic,212822)
  assert.equal(plan.routes[3].proof[0].other.who,3)
  assert.equal(play.carAt(plan,7,first.due).overdue,false)
  assert.equal(play.carAt(plan,7,first.due+1).overdue,true)
  const previous=records.item(grid,"42",15,8,8)
  const plan8=play.build(previous)
  assert.equal(play.carAt(plan8,7,t-1).problem,undefined)
  assert.deepEqual(play.carAt(plan8,7,t).booked,[1,7,11])
  assert.equal(play.carAt(plan8,7,s.horizon).yard,3)
  deny("clock before release",()=>play.frame(plan,s.tick(-15)-1),/Outside/)
  deny("clock after horizon",()=>play.frame(plan,s.horizon+1),/Outside/)
  deny("fictional crossing",()=>play.crossing(plan.routes[0],-1),/outside/)
  const reject=(label,f,re)=>{
    const state=structuredClone(row.state)
    f(state.trains)
    deny(label,()=>play.build({...row,state}),re)
  }
  reject("disconnected path",trains=>trains[0].path[0][0]=trains[0].path[3][0],/Disconnected/)
  reject("impossible velocity",trains=>trains[0].speed++,/duration/)
  reject("extra unrecorded car",trains=>trains[0].consist.push(9),/rear clearance/)
  reject("wrong traffic delay",trains=>trains[3].traffic--,/reservations/)
}
function measure(sites){
  const counts={days:0,trains:0,cars:0,sections:0,axles:0,holds:0,turnouts:0,jobs:0,connections:0,reports:0,refused:0}
  for(const [i,site] of sites.entries()){
    const grid=book(site)
    if(site==="central")boundaries(grid)
    for(const arm of grid.rows.values()){
      if(i&&arm.entry.start===null)continue
      if(!arm.state){counts.refused++;continue}
      try{
        const plan=play.build(arm)
        for(const r of plan.routes)passage(r,counts)
        restraints(plan,counts)
        cars(plan,counts)
        counts.days++
      }catch(e){
        const {seed,mask,start}=arm.entry
        console.error("failed",s.nameOf(seed,start===null?null:arm.entry,mask))
        throw e
      }
    }
    console.log(site,"cumulative",counts)
  }
  return counts
}
if(require.main===module){
  const counts=measure(Object.keys(w.sites))
  const stats=data().stats
  assert.equal(counts.days,stats.completed)
  assert.equal(counts.refused,stats.refusals)
  assert.equal(counts.trains,counts.days*11)
  assert.equal(counts.cars,counts.days*19)
  assert.equal(counts.jobs,stats.handled)
  assert.equal(counts.reports,stats.misses)
  console.log("before and at every axle passage, rear crossing, handling, transfer, report and protection boundary")
}
