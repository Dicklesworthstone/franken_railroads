// Static coverage is over the complete installed projection. --native
// requires both independently captured source sets and both cutoff series.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join,resolve,basename,delimiter}=require("node:path")
const {gunzipSync}=require("node:zlib")
const {digest}=require("./work_windows.cjs")
const {extract}=require("./through_evidence.cjs")
const g=require("./through_freight.cjs")
const {pack,index}=require("./through_pack.cjs")
const s=require("./through_scenarios.js")
const work=require("./work_book.js")
const b=require("./through_book.js")
const lab=require("./through_close.js")
const close=require("./through_close.cjs")
const file=join(__dirname,"../../fixtures/shortline/through-freight.json")
const data=()=>require(file)
const decode=block=>{
  const raw=gunzipSync(Buffer.from(block.gzip,"base64"))
  assert.equal(raw.length,block.bytes)
  assert.equal(digest(raw),block.sha256)
  return JSON.parse(raw)
}
const book=site=>b.unpack(site,decode(data().blocks[site]),g.pages(site))
const alter=(x,change)=>{const copy=structuredClone(x);change(copy);return copy}
function deny(label,fn,re){
  assert.throws(fn,re,label)
  console.log("rejected",label)
}

function calendar(){
  const diagnostic="run-freight: onward continuation changed an earlier boarding outcome\n"
  assert.ok(g.refusal(2,diagnostic,0))
  for(const status of [null,0,1,3,127,255])assert.ok(!g.refusal(status,diagnostic,0))
  assert.ok(!g.refusal(2,diagnostic,1))
  assert.ok(!g.refusal(2,diagnostic+"usage\n",0))
  assert.ok(!g.refusal(2,"run-freight: other\n",0))
  console.log("Only exact scenario refusal with exit 2 and no report may be retained")
  const tasks=s.grid()
  assert.equal(tasks.length,7712)
  assert.equal(tasks.filter(g.sample).length,352+192)
  assert.equal(new Set(tasks.map(g.name)).size,tasks.length)
  const slices=[0,1].map(i=>g.select({slice:i+"/2"}))
  assert.deepEqual(tasks,slices[0].flatMap((t,i)=>[t,slices[1][i]]))
  deny("unrecognized trip",()=>g.select({only:"42-west-1-3-p0"}),/unknown/)
  deny("selected twice",()=>g.select({only:"7-control-p5,7-control-p5"}),/Duplicate/)
  deny("invalid grid partition",()=>g.select({slice:"1/1"}),/slice/)
  for(const seed of ["42","7"]){
    const control=g.controls().get(seed)
    const baseline=s.scenario(control,null,0)
    const customers=baseline.batches[0].requests
    assert.deepEqual(customers.map(x=>x.release.car).sort((a,b)=>a-b),Array.from({length:19},(_,i)=>i+1))
    assert.equal(baseline.physical.freight.switches[0].at_ms,s.zero-1)
    assert.deepEqual(baseline.physical.freight.switches[0].pick_up,[18,19])
    assert.equal(baseline.physical.crew.roster.employees.length,22)
    assert.equal(baseline.physical.power.units.length,9)
    for(const mask of s.variants){
      const input=s.scenario(control,{site:"central",start:15,work:8},mask)
      assert.deepEqual(input.batches,baseline.batches)
      assert.deepEqual(input.physical.freight,baseline.physical.freight)
      assert.deepEqual(input.physical.jobs,baseline.physical.jobs)
      const duration=mask&2?12:0
      const [east,west]=input.timetable.services.slice(2,4)
      assert.deepEqual([east.cutoff_ms,west.cutoff_ms],[s.tick(58+duration),s.tick(72+duration)])
      assert.deepEqual(input.physical.yards.map(y=>y.servers),
        [1+(mask&1),1+(mask&1),mask&4?2:1,2,1])
      assert.deepEqual(input.capacities.slice(2).map(r=>r.cars),
        [7,6,4,4,mask&8?6:4,mask&8?5:4,7,4,mask&8?6:4])
      assert.deepEqual(input.physical.onward.flatMap(row=>row.cars),[33,34,35,36,37,38,39,40,41])
    }
    deny("repair without a native day",()=>s.scenario(control,{site:"central",start:23,work:8},0),/Unknown/)
  }
  console.log("calendar · 7712 unique days, both worlds, 544 repeats, 16 interventions on identical demand")
}
function closeCheck(cutoff){
  const controls=g.controls(),map=lab.validate(cutoff,controls)
  for(const seed of work.seeds){
    const control=controls.get(seed)
    const arrivals=[]
    for(const offset of lab.offsets){
      const entry=map.get(lab.key(seed,offset))
      const input=lab.one(control,offset)
      assert.equal(digest(JSON.stringify(input)+"\n"),entry.input)
      const standard=s.scenario(control,null,0)
      input.physical.jobs[0].duration_ms=standard.physical.jobs[0].duration_ms
      assert.deepEqual(input,standard)
      const [earlier,exact,later,left,prior,at,last]=entry.shots
      assert.equal(earlier.close,null)
      assert.equal(exact.close,offset<0?"eligible":"missed")
      assert.equal(later.ready,lab.cut+offset)
      assert.equal(left.carried,offset<0)
      assert.equal(prior.revision,0)
      assert.equal(at.revision,Number(offset>=0))
      assert.equal(entry.resume,last.output)
      arrivals.push(last.arrival)
    }
    assert.equal(arrivals[1]-arrivals[0],3303938)
    assert.equal(arrivals[2],arrivals[1])
    console.log("cutoff",seed,"actual arrival times",arrivals)
  }
  const reject=(label,f)=>deny(label,()=>lab.validate(alter(cutoff,x=>f(x[1].shots)),controls),/Backdated|prefix|cutoff/)
  reject("same tick counted as made",x=>x[1].close="eligible")
  reject("report used before delivery",x=>x[4].revision=1)
  reject("replacement counted as delivery",x=>x[5].arrival=x[5].at)
  reject("premature handling",x=>x[0].ready=lab.cut)
  reject("dropped cutoff observation",x=>x.pop())
  deny("unrelated resume",()=>lab.validate(alter(cutoff,x=>x[0].resume=x[1].resume),controls),/Resume/)
}
function rawMutations(sample){
  const pilot=index(sample,s.grid().filter(g.sample))
  const t=g.select({only:"42-central-15-8-p0"})[0]
  const grid=g.pages("central"),run=grid.rows.get(work.key("42",15,8)).run
  const original=g.report(pilot,t,grid.controls.get("42"))
  const state=extract(original,run,0).state
  b.validate(state,0,run)
  const must=(label,change,re)=>deny(label,()=>{
    const raw=alter(original,x=>change(x.report,x.input))
    b.validate(extract(raw,run,0).state,0,run)
  },re)
  must("different demand",(_,x)=>x.batches[0].requests[0].promised_delivery_ms++,/booking|demand|promise/i)
  must("wrong world",v=>v.physical.seed="7",/different native day/)
  must("lost capacity",v=>v.utilization[0].capacity_cars++,/capacity/)
  must("altered switch",v=>v.onward.committed_transfers[0].at_ms++,/switch/)
  must("dropped transfer",v=>v.onward.committed_transfers.pop(),/transfer|setout|carriage/i)
  must("dropped job",v=>v.onward.terminal_completions.pop(),/terminal job|active booking/i)
  must("wrong meter",v=>v.fuel.events[0].millilitres="0",/fuel/i)
  must("incorrect employee",v=>v.onward.crews.actual_duties[0].employee="0000000000000000",/crew/i)
  must("invented arrival",v=>v.onward.destination_arrivals[0].arrived_ms++,/arrival|destination/i)
  must("late report",v=>v.delivered_reports[0].delivered_ms++,/report|clock/i)
  must("bad close round",v=>v.boarding_outcomes[0].close_event.round++,/event key/)
  must("missing owner",v=>v.events.find(e=>e.reservation_owners?.length).reservation_owners.pop(),/space/)
  must("premature completion",v=>v.pending_planning_events++,/Incomplete/)
  must("duplicated car",v=>v.terminal_service.cars[2]=v.terminal_service.cars[1],/duplicated cars/)
  must("member missing from departure",v=>v.onward.car_departures.pop(),/departure/)
  must("changing protection",v=>v.physical.maintenance.events.pop(),/Maintenance/)
  deny("unknown native error",()=>extract({stderr:"run-freight: unexpected\n"},run,0),/Unreviewed/)
  deny("duplicate files",()=>g.locate([...sample.split(delimiter),...sample.split(delimiter)]),/Repeated trip/)
}
function coverage(){
  const current=data(),initial=g.source()
  for(const [key,value] of Object.entries(initial))assert.deepEqual(current[key],value)
  const inventory=new Set(),controls=new Map()
  const counts={attempts:0,refusals:0,completed:0,controls:0,repeated:0,misses:0,replacements:0,
    arrived:0,overdue:0,handled:0}
  const failures=[]
  assert.deepEqual(Object.keys(current.blocks),Object.keys(work.sites))
  for(const site of Object.keys(work.sites)){
    const grid=book(site)
    const block=current.blocks[site]
    assert.equal(block.work,require("../../fixtures/shortline/work-windows.json").blocks[site].sha256)
    assert.equal(block.minutes,require("../../fixtures/shortline/work-starts.json").blocks[site].sha256)
    for(const {entry:e,state,row} of grid.rows.values()){
      const job=e.start===null?null:{site,start:e.start,work:e.work}
      const t={job,mask:e.mask,seed:e.seed},name=g.name(t)
      assert.equal(e.input,digest(g.inputs(row.control,t)),name)
      if(!job&&controls.has(name)){
        assert.deepEqual({e,state},controls.get(name))
        continue
      }
      if(!job){
        counts.controls++
        controls.set(name,{e,state})
      }
      assert.equal(inventory.has(name),false)
      inventory.add(name)
      counts.attempts++
      if(g.sample(t))counts.repeated++
      if(!state){
        counts.refusals++
        assert.equal(e.refusal,"boarding",name)
        assert.ok(g.sample(t),"Refusal outside independently repeated cases "+name)
        assert.equal(e.error,digest("run-freight: onward continuation changed an earlier boarding outcome\n"))
        failures.push(name)
        continue
      }
      counts.completed++
      assert.deepEqual(b.capacityAt(state,s.horizon).map(o=>o.length),state.reserved,name)
      for(const c of state.journeys){
        counts.handled+=c.visits.length
        if(c.arrival===null)counts.overdue++
        else counts.arrived++
        for(const a of c.attempts)if(a.miss){
          counts.misses++
          if(a.miss.replace)counts.replacements++
        }
      }
    }
    console.log("matched",site,grid.rows.size,"input files including 32 shared controls")
  }
  assert.deepEqual(counts,current.stats)
  assert.equal(counts.arrived+counts.overdue,counts.completed*19)
  assert.deepEqual(inventory,new Set(s.grid().map(g.name)))
  console.log("native refusals",failures.length,failures.slice(0,4))
  console.log("verified coverage",JSON.stringify(counts))
}
function projectionMutations(test){
  const {row,state}=b.item(test,"42",15,8,0)
  const reject=(label,f,re)=>deny(label,()=>b.validate(alter(state,f),0,row.run),re)
  reject("power unit reused too early",x=>x.trains[2].power--,/Departure/)
  reject("incorrect route clock",x=>x.trains[0].path[0][1]++,/meter/)
  reject("wrong server",x=>x.journeys[0].visits[0].server=2,/Terminal order/)
  reject("out-of-order completion",x=>x.journeys[2].visits[0].sequence++,/Terminal order/)
  reject("shifted handling",x=>x.journeys[0].visits[0].done++,/Terminal order/)
  reject("ghost car on E1",x=>x.trains[2].consist.push(7),/Manifest/)
  reject("missing pickup",x=>x.journeys[0].visits[0].pickup=null,/pickup/)
  reject("missing report",x=>x.journeys[0].attempts[0].miss=null,/boarding/)
  reject("lag one millisecond short",x=>x.journeys[0].attempts[0].miss.at--,/lag/)
  reject("invented replacement",x=>x.journeys[6].attempts[0].miss.replace=[5,10],/replacement|order/)
  reject("false arrival on the booking",x=>x.journeys[6].arrival=x.trains[8].tail,/arrival/)
  reject("missing reservation",x=>x.reserved[3]--,/Reservation/)
  reject("incorrect booking owner",x=>x.journeys[6].attempts[0].miss.blocked.owners[0]=4,/owners/)
  reject("changed original promise",x=>x.journeys[8].due++,/promise/)
  reject("duplicated car",x=>x.journeys[2]=x.journeys[0],/population/)
  reject("dropped car",x=>x.journeys.pop(),/population/)
}
function gridMutations(){
  const {blocks}=data(),raw=decode(blocks.central),grid=g.pages("central")
  const reject=(label,change,re)=>deny(label,()=>b.unpack("central",alter(raw,change),grid),re)
  reject("missing day",x=>x.rows.pop(),/Missing case/)
  reject("repeated day",x=>x.rows[1]=x.rows[0],/repeated/)
  reject("wrong source sheet",x=>x.rows[0].sheet=x.rows[16].sheet,/incoming run/)
  reject("duplicated input",x=>x.rows[1].input=x.rows[0].input,/repeated/)
  reject("unused projection",x=>x.states.push(x.states[0]),/unused/)
  reject("output paired with a refusal",x=>x.rows[35].refusal="boarding",/refusal/)
  deny("wrong gzip length",()=>decode({...blocks.central,bytes:99}),/strictly equal/)
}
function linkedCaptures(runs,repeat,c,d){
  // Exercise actual filesystem identities without writing into a capture.
  const dir=fs.mkdtempSync(join(require("node:os").tmpdir(),"through-links-"))
  const alias=join(dir,"alias")
  fs.symlinkSync(resolve(c),alias,"dir")
  deny("cutoff recounted via directory alias",()=>pack(runs,repeat,c,alias),/Reused native output/)
  const sample=g.locate(repeat.split(delimiter))
  const original=sample.get("42-central-15-8-p0")+".report.json.gz"
  const error=sample.get("7-all-45-18-p15")
  for(const [label,file] of [["report",original],["exit",error+".exit"],["refusal",error+".stderr"],
    ["checkpoint",join(c,"s42-equal.checkpoint")],["resume",join(c,"s42-equal-resumed.json.gz")]]){
    const a=join(dir,label+"-a"),b=join(dir,label+"-b"),name=basename(file)
    fs.mkdirSync(a)
    fs.mkdirSync(b)
    fs.copyFileSync(file,join(a,name),fs.constants.COPYFILE_EXCL)
    fs.linkSync(join(a,name),join(b,name))
    deny("hard-linked "+label,()=>pack(a,b,c,d),/Reused native output/)
  }
  const links=join(dir,"links")
  fs.mkdirSync(links)
  fs.symlinkSync(resolve(original),join(links,"42-central-15-8-p0.report.json.gz"))
  deny("linked report",()=>pack(runs,links,c,d),/regular native output/)
  const resumed=join(dir,"cutoff"),name="s42-equal-resumed.json.gz"
  fs.mkdirSync(resumed)
  for(const file of fs.readdirSync(c))if(file!==name)
    fs.copyFileSync(join(c,file),join(resumed,file),fs.constants.COPYFILE_EXCL)
  fs.linkSync(join(resumed,"s42-equal-6.json.gz"),join(resumed,name))
  deny("checkpoint resume linked to direct report",()=>close.collect(resumed),/Reused native output/)
}
function native(){
  const {FRR_THROUGH_RUNS:runs,FRR_THROUGH_SAMPLE:repeat,FRR_THROUGH_CLOSE:c,FRR_THROUGH_REPEAT_CLOSE:d}=process.env
  assert.ok(runs&&repeat&&c&&d,"Need primary and repeat captures for both sweeps")
  linkedCaptures(runs,repeat,c,d)
  rawMutations(repeat)
  const result=pack(runs,repeat,c,d)
  assert.deepEqual(result,data())
  assert.ok(Buffer.from(JSON.stringify(result)+"\n").equals(fs.readFileSync(file)))
  console.log("native archive reproduced byte for byte",digest(fs.readFileSync(file)))
}
module.exports={data,book,deny,alter,decode}
if(require.main===module){
  calendar()
  closeCheck(data().cutoff)
  projectionMutations(book("central"))
  gridMutations()
  coverage()
  if(process.argv.includes("--native"))native()
  else console.log("Fixture checks only. Use --native to replay the archive checks.")
}
