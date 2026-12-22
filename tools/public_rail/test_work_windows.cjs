// Exercise real exports without running a browser. With --native, reconcile
// every saved report and key, then compare two independently generated trees.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {gunzipSync}=require("node:zlib")
const d=require("./work_book.js")
const conflicts=require("./work_conflicts.js")
const {digest,reconcile,refusal,hashes}=require("./work_windows.cjs")
const sheet=require("./sheet.js")
const line=require("./sheet_line.js")
const stock=require("./sheet_stock.js")
const source=require("../../fixtures/shortline/work-windows.json")
const example=require("../../fixtures/shortline/crew-sheet-example.json")
const {minute,hour,defaults,key}=d
const native=process.argv.includes("--native")
const read=file=>fs.readFileSync(file,"utf8")
const load=name=>read(join(__dirname,"../../crates/frr-gen/cards",name+"-sl1-v1.toml"))
const cards=stock.cards(load("davis"),load("tedb"))
const books=new Map()
function decoded(site,file=source){
  const block=file.blocks[site],bytes=gunzipSync(Buffer.from(block.gzip,"base64"))
  assert.equal(bytes.length,block.bytes)
  assert.equal(digest(bytes),block.sha256)
  return JSON.parse(bytes)
}
function testIntactPopulation(){
  assert.deepEqual(source.inputs,hashes())
  assert.deepEqual(Object.keys(source.blocks),Object.keys(d.sites))
  let cases=0,holds=0,overruns=0
  const ids=new Set()
  const controls=new Map()
  const expected={west:8,central:12,loop:2,east:4,all:22}
  for(const site in d.sites){
    const book=d.unpack(site,decoded(site))
    books.set(site,book)
    assert.equal(book.rows.size,104)
    assert.deepEqual(book.controls.get("42").model.source,example.control)
    for(const [seed,c] of book.controls){
      if(controls.has(seed))assert.deepEqual(c.model.source,controls.get(seed))
      else controls.set(seed,c.model.source)
    }
    let failures=0
    for(const c of book.rows.values()){
      cases++
      if(c.refused){
        failures++
        holds++
        assert.equal(c.work,400)
        assert.equal(c.run,undefined)
        continue
      }
      const {model,trains}=c.run
      const {input_digest:id}=model.source
      assert.ok(!ids.has(id))
      ids.add(id)
      assert.equal(!!model.work[0].overrun,c.work>8)
      if(c.work>8)overruns++
      const physical=stock.bind(cards,line.prepare(model))
      for(const [j,t] of trains.entries()){
        const vehicles=physical.services[j].final.cars.filter(v=>!v.locomotive)
        assert.deepEqual(vehicles.map(v=>[Number(v.id),v.type==="loaded"]),t.cars.map(car=>[car.id,car.loaded]))
        assert.equal(t.tailMs-t.headMs,j?13188:20939)
        assert.equal(t.releaseMs-t.tailMs,900000)
        assert.equal(t.deadlineMs,27900000)
        assert.equal(t.remaining,Number(physical.stocks.at(-1).tanks.find(v=>v.id===t.engine).ml))
      }
    }
    assert.equal(failures,expected[site])
  }
  assert.deepEqual([cases,holds,ids.size,overruns,controls.size],[520,48,472,212,2])
  assert.deepEqual(source.stats,{completed:472,refused:48,controls:2})
  console.log("520 native jobs, 2 controls, 48 TourDuty holds, 212 overruns, 472 physical consist and inventory matches")
}
function job(site,seed,start,work){
  return books.get(site).rows.get(key(String(seed),start,work))
}
function testGridMutants(){
  const rejects=(change,re)=>{
    const data=decoded("central")
    change(data,data.runs[0],data.runs.find(c=>c.refused))
    assert.throws(()=>d.unpack("central",data),re)
  }
  rejects(data=>data.runs.pop(),/Incomplete work grid/)
  rejects(data=>data.runs.push(data.runs[0]),/repeated work window/)
  rejects((data,a)=>a.sheet.seed="7",/Mismatched world/)
  rejects((data,a)=>a.start=15,/Work stages/)
  rejects((data,a)=>a.sheet=data.runs[1].sheet,/Work stages/)
  rejects((data,a)=>a.sheet.commits.find(e=>e.action.stage==="released"&&e.action.pay).action.pay[0].cost_cents="0",/crew amount/)
  rejects((data,a)=>{
    a.sheet.commits=a.sheet.commits.filter(e=>e.action.kind!=="work"||e.action.stage!=="released")
    a.sheet.events--
  },/Section is occupied or protected|Turnout protected/)
  rejects((data,a,r)=>r.refused.reason="timeout",/Unexpected native refusal/)
  rejects((data,a,r)=>r.sheet=a.sheet,/Unexpected native refusal/)
  rejects(data=>data.controls[0].pending=1,/event count|status/)
  rejects(data=>data.controls[0].topology_digest=data.controls[1].topology_digest,/seeded/)
  assert.throws(()=>refusal({status:1,stderr:"command failed"},400),/Unexpected execution failure/)
  assert.throws(()=>refusal({status:1,stderr:"CrewHold"},8),/Unexpected execution failure/)
  console.log("Rejected missing or duplicated runs, swaps, wrong pay, missing release, spurious refusal, partial and mixed controls")
}
function testConnectionEdges(){
  const t=job("central",42,25,18).run.trains[1]
  assert.equal(d.boundary(t,defaults),9375)
  for(const [queueMs,miss] of [[9374,0],[9375,0],[9376,6]]){
    const c=d.score(job("central",42,25,18),{...defaults,queueMs})
    assert.equal(c.trains[1].b.margin,9375-queueMs)
    assert.equal(c.later,miss)
    assert.equal(c.service,miss*160)
    assert.equal(c.total,1424+miss*160)
    assert.equal(c.trains[1].t.tailMs,t.tailMs)
    if(miss)assert.ok(t.headMs+12*minute+queueMs<72*minute,"Head clears but the rear misses")
  }
  const a=d.score(job("central",42,15,8),defaults)
  assert.deepEqual([a.crew,a.idleMl,a.idle,a.later,a.service,a.total],[4701,5876,588,14,5760,11049])
  assert.deepEqual(a.trains.flatMap(t=>t.cars.filter(c=>!c.delay).map(c=>c.id)),[18,19,15,16,17])
  assert.deepEqual(a.trains.map(t=>t.hold),[929099,833635])
  assert.equal(a.loadedMs,16*hour)
  assert.equal(a.emptyMs,12*hour)
  const b=d.score(job("central",42,15,8),{...defaults,eastSlots:0,westSlots:0})
  assert.equal(b.later,0)
  assert.equal(b.total,5289)
  const early=d.score(job("west",42,0,3),defaults),late=d.score(job("west",42,10,3),defaults)
  assert.deepEqual(early.trains.map(t=>t.hold),[263898,168434])
  assert.equal(late.total,0)
  console.log("Head vs rear, exact cutoff ±1 ms, capacity spill, asymmetric waits, extra engine and car costs")
}
function testTerminal(){
  const row=job("central",42,15,8)
  const [east,west]=d.score(row,defaults).trains
  const nine=d.itinerary(west,9,defaults),nineteen=d.itinerary(east,19,defaults)
  assert.deepEqual([nine.hold,nine.change,nine.delay,nine.queueLimit],[833635,6366365,7200000,6850243])
  assert.deepEqual([nineteen.hold,nineteen.change,nineteen.delay,nineteen.queueLimit],[929099,-929099,0,6604766])
  for(const [id,j,trip] of [[9,1,nine],[19,0,nineteen]]){
    for(const bump of [-1,0,1]){
      const p={...defaults,queueMs:trip.queueLimit+bump}
      const c=d.score(row,p)
      const observed=d.itinerary(c.trains[j],id,p)
      assert.equal(observed.after.cycle,bump===1?2:1)
      assert.equal(observed.after.depart,trip.after.depart+(bump===1?2*hour:0))
      assert.equal(observed.after.slack,[1,0,2*hour-1][bump+1])
    }
  }
  assert.throws(()=>d.itinerary(west,19,defaults),/Car not in this consist/)
  assert.throws(()=>d.itinerary({...west,hold:0},9,defaults),/terminal change/)
  assert.throws(()=>d.itinerary(west,9,{...defaults,queueMs:1}),/connection times/)
  console.log("Terminal time conserved, capacity-limited second departures and exact queue boundaries for cars 9 and 19")
}
// Independent event-by-event loading oracle, no division to select a cycle.
function board(t,p){
  const east=t.dir==="East",result=[]
  const ready=t.tailMs+p.turn*minute+p.queueMs
  const slots=east?p.eastSlots:p.westSlots
  let left=t.cars.length
  for(let at=(east?p.eastCut:p.westCut)*minute,n=0;left>0;at+=p.cycle*minute,n++){
    if(at<ready)continue
    const take=n?left:Math.min(slots,left)
    for(let j=0;j<take;j++)result.push(at+5*minute)
    left-=take
  }
  return result
}
function rounded(n,den){
  const a=BigInt(n),b=BigInt(den)
  return Number(a/b+(a%b*2n>=b?1n:0n))
}
function testAllCosts(population=books,completed=472,holds=48){
  let priced=0,rejected=0
  for(const p of [defaults,{...defaults,turn:0,eastCut:0,westCut:0,eastSlots:1,westSlots:0,cycle:1,idle:99999},
    {...defaults,idle:0,empty:0,loaded:0,by:600},{...defaults,eastSlots:7,westSlots:9,cycle:117,queueMs:9376,fuelPrice:0}]){
    for(const book of population.values())for(const row of book.rows.values()){
      const c=d.score(row,p)
      if(row.refused){
        assert.equal(c.total,null)
        assert.equal(c.eligible,false)
        assert.equal(c.trains,undefined)
        rejected++
        continue
      }
      const {run,control}=row
      let weighted=0,ml=0,later=0
      for(const [j,t] of run.trains.entries()){
        const base=control.trains[j],a=board(base,p),b=board(t,p)
        assert.deepEqual(c.trains[j].cars.map(v=>v.original),a)
        assert.deepEqual(c.trains[j].cars.map(v=>v.departure),b)
        ml+=rounded((t.tailMs-base.tailMs)*p.idle,hour)
        for(const [i,car] of t.cars.entries()){
          const trip=d.itinerary(c.trains[j],car.id,p)
          assert.deepEqual([trip.before.depart,trip.after.depart],[a[i],b[i]])
          assert.equal(trip.after.dwell,b[i]-t.tailMs)
          assert.equal(trip.before.dwell,a[i]-base.tailMs)
          assert.equal(trip.change+trip.hold,b[i]-a[i])
          assert.equal(trip.queueLimit,b[i]-5*minute-t.tailMs-p.turn*minute)
          weighted+=(b[i]-a[i])*(car.loaded?p.loaded:p.empty)
          if(a[i]<b[i])later++
        }
      }
      const total=run.pay-control.pay+rounded(weighted,hour)+rounded(ml*p.fuelPrice,1000)
      assert.deepEqual([c.total,c.later,c.idleMl,c.eligible],[total,later,ml,row.start+row.work+2<=p.by])
      priced++
    }
  }
  assert.equal(priced,4*completed)
  assert.equal(rejected,4*holds)
  console.log(priced,"prices and",priced*19,"car departures vs independent loading oracle,",rejected,"unpriced holds")
}
function testRiskAndReplay(){
  const book=books.get("central")
  const rank=(by,work=d.normal)=>d.rank(book,{...defaults,by},work)
  const r=rank(45)
  assert.equal(r.feasible.length,6)
  assert.equal(r.best.start,25)
  assert.equal(r.best.maxCost,1424)
  assert.equal(r.best.maxLater,0)
  assert.equal(r.choices[3].maxCost,14708)
  assert.equal(rank(44).best.start,0)
  assert.equal(rank(44).best.maxCost,9308)
  assert.equal(rank(19).best,null)
  assert.equal(rank(45,[400]).best,null)
  const stress=rank(600,[400])
  assert.equal(stress.best.start,50)
  assert.equal(stress.feasible.length,7)
  assert.ok(stress.choices.some(x=>!x.eligible&&x.maxCost===null))
  assert.equal(d.rank(books.get("west"),defaults,d.normal).best.start,10)
  assert.equal(d.rank(books.get("all"),defaults,d.normal).best.start,0)
  assert.throws(()=>rank(45,[]),/duration/)
  assert.throws(()=>rank(45,[8,8]),/duration/)
  const choice={seed:"42",start:15,work:8,scope:"normal",policy:{...defaults}}
  const block=source.blocks.central,saved=d.recipe(book,choice,block)
  assert.deepEqual(d.checkRecipe(JSON.parse(JSON.stringify(saved)),book,block),choice)
  for(const change of [x=>x.site="west",x=>x.choice.policy.turn=-1,x=>x.choice.start=3,
    x=>x.choice.policy.eastSlots=11,x=>x.choice.policy.queueMs=.5,x=>x.native.control.trace="other",
    x=>x.hypothesis.total_cents=0,x=>x.choice.policy.by=null,x=>x.source_sha256="stale",x=>x.decision.cases=0]){
    const bad=structuredClone(saved)
    change(bad)
    assert.throws(()=>d.checkRecipe(bad,book,block))
  }
  console.log("Eligibility, deadline equality, stress holds, earliest ties, genuine plan and 10 altered or stale plans")
}
function testBlockingPaths(){
  let trains=0,blocked=0,turnouts=0,other=0,cascades=0,steps=0
  const touch={start:12,end:15}
  assert.equal(conflicts.intersects(touch,{start:7,end:12},0),false)
  assert.equal(conflicts.intersects(touch,{start:15,end:17},0),false)
  assert.equal(conflicts.intersects(touch,{start:15,end:17},1),true)
  for(const book of books.values())for(const row of book.rows.values())if(row.run){
    for(const [j,proof] of row.proofs.entries()){
      trains++
      if(proof.length)blocked++
      if(proof.length>1)cascades++
      let prior=0
      for(const {use,blocker,delay,next} of proof){
        assert.equal(delay,prior)
        assert.ok(next>prior)
        // Every integer in [delay,next) conflicts with this reservation.
        assert.ok(use.end+delay>blocker.start&&use.start+next-1<blocker.end)
        assert.equal(use.start+next,blocker.end)
        const release=row.run.model.events[blocker.until-1]
        assert.equal(Number(release.t),blocker.end)
        if(blocker.who==="East"){
          assert.equal(j,1)
          assert.equal(release.action.kind,"rear_clear")
          other++
        }else{
          assert.equal(blocker.who,"Work")
          assert.equal(release.action.stage,"released")
        }
        assert.equal(use.resource,blocker.resource)
        if(use.resource.startsWith("turnout/"))turnouts++
        prior=next
        steps++
      }
      assert.equal(prior,row.run.trains[j].entryMs-row.control.trains[j].entryMs)
    }
  }
  assert.deepEqual([trains,blocked,steps,turnouts,other,cascades],[944,388,635,152,118,145])
  const q=job("central",42,15,8)
  assert.deepEqual(q.proofs.map(p=>p.map(x=>[x.use.where,x.blocker.who,x.next])),
    [[["section 11","Work",929099]],[["section 2","East",833635]]])
  const changed=structuredClone(q.run)
  changed.model.events[changed.model.work[0].released-1].t++
  assert.throws(()=>conflicts.trace(q.control,changed),/disagrees/)
  console.log("944 paths, 388 held,",steps,"conflicts including",turnouts,"turnouts and",other,"prior train reservations")
}
function testClearancePairs(){
  const edges=require("../../fixtures/shortline/work-boundaries.json")
  assert.deepEqual(edges.inputs,source.inputs)
  assert.equal(edges.xtaskSha256,source.xtaskSha256)
  assert.equal(edges.crewSha256,source.crewSha256)
  assert.deepEqual(edges.stats,{completed:60,refused:0,controls:2})
  let pairs=0
  for(const site in d.sites){
    const data=decoded(site,edges)
    const book=d.unpack(site,data,"boundaries")
    for(const seed of d.seeds){
      const control=book.controls.get(seed)
      assert.deepEqual(control.model.source,books.get(site).controls.get(seed).model.source)
      const units=d.siteUnits(control.model,site)
      for(const work of d.normal){
        const [a,b]=d.edges.map(start=>d.score(book.rows.get(key(seed,start,work)),defaults))
        const anchor=conflicts.clearance(control,units,(work+2)*minute)
        assert.equal(a.grant+1,b.grant)
        assert.equal(b.grant,anchor.end)
        assert.ok(a.trains.some(t=>t.hold>0))
        assert.ok(b.trains.every(t=>t.hold===0))
        assert.equal(b.total,0)
        const model=b.row.run.model
        const tied=model.events.filter(e=>e.t===BigInt(b.grant))
        const clear=tied.findIndex(e=>e.action.kind==="rear_clear")
        const grant=tied.findIndex(e=>e.action.stage==="granted")
        assert.ok(clear>=0&&clear<grant)
        assert.equal(tied[clear].key.phase,2)
        assert.equal(tied[grant].key.phase,4)
        for(const score of [a,b]){
          const {row}=score
          stock.bind(cards,line.prepare(row.run.model))
          if(native){
            const name=[row.seed,row.site,row.start,row.work].join("-")
            const file=suffix=>JSON.parse(read(join(process.env.FRR_WORK_EDGES,name+suffix)))
            const plan=d.program(control,site,row.start,row.work)
            assert.deepEqual(file(".work.json"),plan)
            assert.deepEqual(file(".sheet.json"),row.run.model.source)
            reconcile(row.run,file(".report.json"),control,plan)
          }
        }
        if(seed==="42"&&site==="central"&&work===8){
          assert.deepEqual([a.grant,a.total,a.later,...a.trains.map(t=>t.hold)],[1287996,13376,14,1317095,1221631])
        }
        if(site==="loop"){
          assert.ok(anchor.resource.startsWith("turnout/"))
          assert.ok(a.row.proofs[1].some(p=>p.blocker.who==="Work"&&p.use.resource.startsWith("turnout/")))
          assert.ok(!control.trains[1].cars.some(c=>c.loaded))
          assert.ok(!control.model.source.trains[1].route.includes(units[0]))
        }
        pairs++
      }
    }
    const bad=structuredClone(data)
    bad.runs[0].start="exact"
    assert.throws(()=>d.unpack(site,bad,"boundaries"),/Work stages disagree/)
  }
  assert.equal(pairs,30)
  if(native){
    const a=process.env.FRR_WORK_EDGES,b=process.env.FRR_WORK_EDGES_REPEAT
    const names=fs.readdirSync(a).sort()
    assert.deepEqual(names,fs.readdirSync(b).sort())
    assert.equal(names.length,186)
    for(const name of names){
      const x=join(a,name),y=join(b,name)
      assert.notEqual(fs.statSync(x).ino,fs.statSync(y).ino)
      assert.ok(fs.readFileSync(x).equals(fs.readFileSync(y)))
    }
    assert.deepEqual(JSON.parse(read(join(a,"work-boundaries.json"))),edges)
    for(const seed of d.seeds)for(const kind of ["report","sheet"]){
      const name=seed+"-control."+kind+".json"
      assert.ok(fs.readFileSync(join(a,name)).equals(fs.readFileSync(join(process.env.FRR_WORK_SWEEP,name))))
    }
    console.log("186 boundary files byte-identical with exact control reports shared across both experiments")
  }
  console.log("30 one-millisecond boundaries including 6 blocks through adjacent turnout protection")
}
function testNative(){
  const root=process.env.FRR_WORK_SWEEP,repeat=process.env.FRR_WORK_REPEAT
  assert.ok(root&&repeat&&root!==repeat,"Set FRR_WORK_SWEEP and FRR_WORK_REPEAT to independent sweeps")
  const ids=fs.readdirSync(root).sort()
  assert.deepEqual(ids,fs.readdirSync(repeat).sort())
  assert.equal(ids.length,1518)
  for(const id of ids){
    const a=join(root,id),b=join(repeat,id)
    assert.notEqual(fs.statSync(a).ino,fs.statSync(b).ino)
    assert.ok(fs.readFileSync(a).equals(fs.readFileSync(b)),id+" differs")
  }
  const readFile=name=>read(join(root,name))
  assert.deepEqual(JSON.parse(readFile("work-windows.json")),source)
  assert.equal(digest(readFile("meet-duties.json")),source.crewSha256)
  assert.equal(digest(fs.readFileSync(process.env.FRR_XTASK)),source.xtaskSha256)
  function verify(name,run,control,job){
    assert.deepEqual(JSON.parse(readFile(name+".sheet.json")),run.model.source)
    const report=JSON.parse(readFile(name+".report.json"))
    reconcile(run,report,control,job)
  }
  for(const [seed,c] of books.get("central").controls)verify(seed+"-control",c)
  for(const book of books.values())for(const row of book.rows.values()){
    const {seed,site,start,work,control}=row,name=[seed,site,start,work].join("-")
    const job=d.program(control,site,start,work)
    assert.deepEqual(JSON.parse(readFile(name+".work.json")),job)
    if(row.refused){
      const stderr=readFile(name+".stderr")
      assert.deepEqual(refusal({status:1,stderr,stdout:""},work),row.refused)
      assert.throws(()=>refusal({status:1,stderr:stderr+"unexpected\n"},work))
      assert.throws(()=>refusal({status:1,stderr:stderr.replace("MissingCertificate","UnknownRefusal")},work))
      assert.throws(()=>refusal({status:1,stderr:stderr.replace("LimitExceeded","OtherLimit")},work))
      assert.ok(!fs.existsSync(join(root,name+".sheet.json")))
    }else verify(name,row.run,control,job)
  }
  const q=job("central",42,15,8),plan=d.program(q.control,q.site,q.start,q.work)
  for(const [change,re] of [
    [r=>r.maintenance.summary.plan.trains[0].hold_ms++,/Phantom hold/],
    [r=>r.maintenance.events[0].window.end++,/Window/],
    [r=>r.car_arrivals[0].tick_ms=q.run.trains[0].headMs,/Car missing/],
    [r=>r.car_arrivals[1].committed_by.oseq++,/Car arrival key/],
    [r=>r.crew.actual.pricing.charges[0].cents++,/Price differs/],
    [r=>r.crew.actual.journals[0].released_by.phase=1,/release differs/],
    [r=>r.fuel.tanks[1].remainder="0",/Tank or carry/],
    [r=>r.fuel.pads.pop(),/Fuel record count/]]){
    const report=JSON.parse(readFile("42-central-15-8.report.json"))
    change(report)
    assert.throws(()=>reconcile(q.run,report,q.control,plan),re)
  }
  console.log("All 1,518 files match across two native sweeps. 474 reports, 520 programs, 48 refusal diagnostics and 8 planted report changes checked.")
}
if(require.main===module){
  testIntactPopulation()
  testGridMutants()
  testConnectionEdges()
  testTerminal()
  testBlockingPaths()
  testClearancePairs()
  testAllCosts()
  testRiskAndReplay()
  if(native)testNative()
}
module.exports={decoded,testAllCosts}
