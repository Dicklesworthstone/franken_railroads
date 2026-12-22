// A late grant changes the native run. Treat every intermediate minute
// as its own possible outcome, including minutes beyond the last proposal.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const d=require("./work_book.js")
const {hashes,digest,reconcile}=require("./work_windows.cjs")
const {decoded,testAllCosts}=require("./test_work_windows.cjs")
const grid=require("../../fixtures/shortline/work-windows.json")
const timing=require("../../fixtures/shortline/work-starts.json")
const {defaults:p,minute}=d

function population(){
  const extra=new Map(),all=new Map(),inputs=new Set()
  assert.deepEqual(timing.inputs,hashes())
  assert.equal(timing.xtaskSha256,grid.xtaskSha256)
  assert.equal(timing.crewSha256,grid.crewSha256)
  assert.deepEqual(timing.stats,{completed:1740,refused:0,controls:2})
  assert.equal(timing.schema,d.startSchema)
  assert.deepEqual(Object.keys(timing.blocks),Object.keys(d.sites))
  let cases=0,held=0,steps=0,overruns=0
  for(const site in d.sites){
    const block=timing.blocks[site],raw=decoded(site,timing)
    const base=d.unpack(site,decoded(site))
    assert.throws(()=>d.rank(base,p,d.normal,0),/minute study/)
    assert.throws(()=>d.unpack(site,raw),/Wrong site/)
    const part=d.unpack(site,raw,"minutes")
    assert.equal(part.rows.size,348)
    extra.set(site,part)
    const book=d.extend(base,part,block.sha256)
    all.set(site,book)
    assert.equal(book.rows.size,452)
    assert.equal(base.rows.size,104)
    for(let t=0;t<=70;t++)for(const seed of ["7","42"])for(const work of [3,8,18]){
      const row=book.rows.get(d.key(seed,t,work))
      const {model}=row.run
      assert.equal(Number(model.events[model.work[0].granted-1].t),t*minute)
      const id=model.source.input_digest
      assert.ok(!inputs.has(id))
      inputs.add(id)
      if(t%5===0&&t<=60)continue
      cases++
      if(model.work[0].overrun)overruns++
      for(const [j,proof] of row.proofs.entries()){
        if(proof.length)held++
        steps+=proof.length
        const first=row.run.trains[j].entryMs
        const delay=first-row.control.trains[j].entryMs
        assert.equal(delay,proof.at(-1)?.next??0)
        for(const q of proof){
          assert.ok(q.blocker.start<q.use.end+q.delay)
          assert.equal(q.blocker.end,q.use.start+q.next)
        }
      }
    }
    const key=d.key("7",70,18)
    const missing={...part,rows:new Map(part.rows)}
    missing.rows.delete(key)
    assert.throws(()=>d.extend(base,missing,block.sha256),/Missing/)
    const broken={...book,rows:new Map(book.rows)}
    broken.rows.delete(key)
    assert.throws(()=>d.rank(broken,p,d.normal,10),/Missing/)
    broken.rows.set(key,book.rows.get(d.key("7",69,18)))
    assert.throws(()=>d.rank(broken,p,d.normal,10),/misplaced/)
    const wrong={...part,controls:new Map(part.controls)}
    wrong.controls.set("42",part.controls.get("7"))
    assert.throws(()=>d.extend(base,wrong,block.sha256),/controls differ/)
  }
  assert.deepEqual([cases,overruns,inputs.size],[1740,580,2130])
  console.log(cases,"extra minute runs,",overruns,"overruns,",held,"of",cases*2,"trains held,",steps,"overlap witnesses")
  return {extra,all}
}

function minimax(all){
  // Independent, uncached enumeration over the actual grant times. It
  // computes the ordering from individual scores and rejects any missing row.
  let scores=0,comparisons=0
  for(const book of all.values())for(const jobs of [[3],[8],[18],[3,8,18]]){
    for(const late of [0,1,2,3,4,5,6,7,8,9,10]){
      const r=d.rank(book,p,jobs,late)
      let winner=null
      assert.equal(r.choices.length,61)
      for(let start=0;start<=60;start++){
        const choice=r.choices[start],ids=new Set()
        let total=-Infinity,cars=-Infinity,missed=0
        for(const work of jobs)for(const seed of ["7","42"])for(let t=start;t<=start+late;t++){
          const id=d.key(seed,t,work),row=book.rows.get(id)
          assert.ok(row)
          ids.add(id)
          const result=d.score(row,p)
          total=Math.max(total,result.total)
          cars=Math.max(cars,result.later)
          if(t+work+2>p.by)missed++
          scores++
        }
        assert.deepEqual([choice.start,choice.cases.length,choice.maxCost,choice.maxLater,choice.failed.length],
          [start,ids.size,total,cars,missed])
        for(const {row} of choice.cases)assert.ok(ids.delete(d.key(row.seed,row.start,row.work)))
        if(!missed&&(!winner||winner.total>total||winner.total===total&&winner.cars>cars))winner={start,total,cars}
        comparisons++
      }
      assert.equal(r.best?.start,winner?.start)
      // Compare each breakpoint against the entire eligible set at every
      // minute, even when the currently applied deadline has no solution.
      for(let by=0;by<=90;by++){
        const best=r.choices.filter(x=>x.start+late+Math.max(...jobs)+2<=by)
          .sort((a,b)=>a.maxCost-b.maxCost||a.maxLater-b.maxLater||a.start-b.start)[0]
        assert.equal(r.frontier.findLast(x=>x.requiredBy<=by)?.start,best?.start)
      }
    }
  }
  assert.equal(comparisons,13420)
  assert.equal(scores,241560)
  console.log(comparisons,"starts and",scores,"case memberships under 220 duration and late-access comparisons")
}

function selected(book){
  const rank=(late,by=45)=>d.rank(book,{...p,by},d.normal,late)
  for(const [late,by,start,cost,later] of [
    [0,45,22,884,0],[3,45,22,1424,0],[4,45,0,10748,14],[4,46,22,2564,6],[10,52,22,3644,6]
  ]){
    const r=rank(late,by)
    assert.deepEqual([r.best.start,r.best.maxCost,r.best.maxLater],[start,cost,later])
    assert.equal(r.best.cases.length,6*(late+1))
    assert.equal(r.best.worst.row.start,start+late)
  }
  assert.equal(rank(4).choices[22].failed.length,2)
  assert.deepEqual(rank(4).frontier.find(x=>x.requiredBy===46)?.start,22)
  // The first fully staffed proposal needs 402 minutes. Zero extra delay
  // first becomes possible at 452. A crew refusal cannot unlock a breakpoint.
  const stress=d.rank(book,p,[400])
  assert.deepEqual(stress.frontier.map(c=>[c.start,c.requiredBy]),[[0,402],[25,427],[50,452]])
  assert.ok(stress.choices.filter(c=>c.maxCost===null).every(c=>c.requiredBy===null))
  const short={...book,rows:new Map(book.rows)}
  const id=d.key("42",22,18),row=book.rows.get(id)
  short.rows.set(id,{...row,run:{...row.run,trains:row.run.trains.map(t=>({...t,remaining:0}))}})
  const noFuel=d.rank(short,{...p,by:30},d.normal,0)
  assert.equal(noFuel.choices[22].requiredBy,null)
  assert.equal(noFuel.frontier.some(x=>x.start===22),false)
  assert.equal(rank(10,29).best,null)
  assert.equal(rank(10,30).best.start,0)
  assert.equal(rank(10).choices[60].cases.at(-1).row.start,70)
  assert.equal(rank(0).choices[21].maxCost,16868)
  assert.throws(()=>rank(11),/minute study/)
  assert.throws(()=>d.rank(book,p,[400],1),/minute study/)
  // A conflict can be hidden between the endpoints of a delay interval.
  const middle=rank(10,60).choices.find(c=>c.worst.row.start>c.start&&c.worst.row.start<c.start+10&&
    c.cases.filter(x=>[c.start,c.start+10].includes(x.row.start)).every(x=>x.total<c.maxCost))
  assert.ok(middle)
  console.log("Endpoints alone miss the worst case at planned minute",middle.start,
    "when access is delayed by",middle.worst.row.start-middle.start,"minutes")
  const choice={seed:"42",start:22,work:18,scope:"normal",policy:{...p,by:46},timing:{late:4,offset:4}}
  const block=grid.blocks.central,saved=d.recipe(book,choice,block)
  assert.equal(saved.actual_start_min,26)
  assert.equal(saved.hypothesis.total_cents,2564)
  assert.equal(saved.decision.cases,30)
  assert.deepEqual(d.checkRecipe(JSON.parse(JSON.stringify(saved)),book,block),choice)
  for(const change of [x=>x.minute_sha256="stale",x=>x.choice.timing.late=11,x=>x.choice.timing.offset=0,
    x=>x.choice.timing.offset=.6,x=>x.choice.timing.offset=5,x=>x.choice.timing.late=null,
    x=>x.actual_start_min=22,x=>x.decision.worst_cents=884,x=>x.choice.work=400,x=>x.choice.start=61]){
    const bad=structuredClone(saved)
    change(bad)
    assert.throws(()=>d.checkRecipe(bad,book,block))
  }
  console.log("Deadline, interior worst case, boundary, minute source and 10 invalid timing plans")
}

function native(extra){
  const a=process.env.FRR_WORK_MINUTES,b=process.env.FRR_WORK_MINUTES_REPEAT
  assert.ok(a&&b&&a!==b,"Set both independent minute roots")
  const names=fs.readdirSync(a).sort()
  assert.deepEqual(names,fs.readdirSync(b).sort())
  assert.equal(names.length,5226)
  const json=name=>JSON.parse(fs.readFileSync(join(a,name),"utf8"))
  for(const name of names){
    const x=join(a,name),y=join(b,name)
    const id=file=>{
      const info=fs.lstatSync(file,{bigint:true})
      assert.ok(info.isFile())
      return info.dev+"/"+info.ino
    }
    assert.notEqual(id(x),id(y))
    assert.ok(fs.readFileSync(x).equals(fs.readFileSync(y)),name)
  }
  assert.deepEqual(json("work-starts.json"),timing)
  assert.equal(digest(fs.readFileSync(process.env.FRR_XTASK)),timing.xtaskSha256)
  for(const name of ["meet-duties.json",...d.seeds.flatMap(seed=>["report","sheet"].map(k=>seed+"-control."+k+".json"))]){
    assert.ok(fs.readFileSync(join(a,name)).equals(fs.readFileSync(join(process.env.FRR_WORK_SWEEP,name))))
  }
  for(const part of extra.values())for(const {seed,site,start,work,run,control} of part.rows.values()){
    const name=[seed,site,start,work].join("-")
    const job=d.program(control,site,start,work)
    assert.deepEqual(json(name+".work.json"),job)
    assert.deepEqual(json(name+".sheet.json"),run.model.source)
    reconcile(run,json(name+".report.json"),control,job)
  }
  console.log("5,226 files identical across independent runs, including all 1,740 new programs, reports and sheets")
}
const {extra,all}=population()
testAllCosts(extra,1740,0)
minimax(all)
selected(all.get("central"))
if(process.argv.includes("--native"))native(extra)
