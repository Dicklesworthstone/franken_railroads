// BDX-0103. Exercise the actual built-in sheets and optional independent
// run-physical files at every stopping point. No browser network access.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {edition}=require("./formation.js")
const {validate,parse,at,clock,longestTail,byteLimit,filename}=require("./sheet.js")
const pair=require("../../fixtures/shortline/train-sheet-example.json")
const held=validate(pair.protected),base=validate(pair.control)
const native=process.env.FRR_SHEETS?fs.readFileSync(process.env.FRR_SHEETS,"utf8").trimEnd().split("\n").map(parse):[]
function chronology(){
  assert.equal(filename(held),"shortline-v1-42-57-completed-"+held.source.input_digest.slice(0,12)+"-"+held.source.trace.slice(0,12)+".json")
  assert.notEqual(filename(held),filename(base))
  assert.equal(held.events.length,57)
  assert.equal(base.events.length,51)
  assert.deepEqual(held.source.trains,base.source.trains)
  assert.deepEqual(held.source.units,base.source.units)
  assert.notEqual(held.source.trace,base.source.trace)
  assert.equal(clock(held.events[0].t),"−00:00:00.001")
  assert.deepEqual(held.events.slice(11,14).map(e=>[e.t,e.key.phase,e.action.kind]),
    [[300000n,2,"work"],[300000n,3,"enter"],[300000n,3,"enter"]])
  const after=i=>at(held,i)
  assert.equal(after(2).tracks.size,0)
  assert.equal(after(3).tracks.size,12)
  assert.equal(after(3).held[0].overrun,false)
  assert.equal(after(10).held[0].overrun,true)
  assert.equal(after(11).tracks.size,12)
  assert.equal(after(12).tracks.size,0)
  assert.equal(after(13).tracks.size,1)
  assert.equal(after(14).tracks.size,2)
  assert.equal(after(23).tracks.get(7).rear,false)
  for(let i=24;i<41;i++)assert.deepEqual(after(i).tracks.get(7),{dir:"West",rear:true})
  assert.equal(after(41).tracks.has(7),false)
  assert.equal(after(57).tracks.size,0)
  assert.ok(after(57).trains.every(t=>t.finished))
  assert.deepEqual([longestTail(held).unit,longestTail(held).dt],[7,1449901n])
  assert.equal(held.events[39].t-held.events[23].t,1436713n)
  assert.deepEqual(after(57).stock,{acquired:400000n,refuelled:350000n,consumed:339285n})
  assert.equal(after(8).stock.consumed,0n)
  assert.equal(at(base,8).stock.consumed,2834n)
  assert.deepEqual(after(57).stock,at(base,51).stock)
  const movement=m=>m.events.filter(e=>e.action.unit)
  const actual=movement(held)
  assert.equal(actual.length,45)
  for(const [i,row] of movement(base).entries()){
    assert.deepEqual(actual[i].action,row.action)
    assert.equal(actual[i].t-row.t,300000n)
  }
  console.log("45/45 movement stages shifted by 300 s, 3 idle meters, 12 protected sections, 24 min rear hold and equal whole fuel")
}
function prefixes(){
  if(!native.length){
    console.log("FRR_SHEETS absent. Native cut comparison omitted.")
    return
  }
  const cuts=new Set()
  let controls=0,completed=0
  for(const cut of native){
    if(cut.source.input_digest!==held.source.input_digest){
      assert.deepEqual(cut.source,base.source)
      controls++
      continue
    }
    const i=cut.events.length
    cuts.add(i)
    assert.deepEqual(cut.events,held.events.slice(0,i))
    if(i===57){
      assert.deepEqual(cut.source,held.source)
      completed++
    }else assert.equal(cut.source.pending,57-i)
    assert.deepEqual(at(cut,i),at(held,i),"full trajectory leaked into cursor "+i)
  }
  assert.deepEqual([cuts.size,controls,completed,native.length],[58,1,8,66])
  console.log("66 native outputs · control, every one of 58 cut states and all six resumes matched the bundle")
}
function corruptions(){
  const reject=mutate=>{
    const raw=structuredClone(pair.protected)
    mutate(raw,raw.commits)
    assert.throws(()=>parse(JSON.stringify(raw)),String(mutate))
  }
  const bad=[
    s=>s.schema="frr.physical-replay/v1",s=>s.extra=1,s=>s.seed=42,s=>s.seed="18446744073709551616",
    s=>s.events--,s=>s.pending++,s=>s.trace="unknown",s=>s.topology_digest=null,
    s=>s.card="<img onerror='fail'>",s=>s.frontier.oseq="123",
    s=>s.trains[0].origin=s.trains[1].origin,s=>s.trains[0].route[2]=12,s=>s.trains[0].carrier=2,
    s=>s.trains[0].crew.engineer=s.trains[0].crew.conductor,s=>s.units[2].unit=2,
    s=>s.trains[0].speed_mm_per_s="1",s=>s.trains[1].length_mm="100000000",
    (_,r)=>r[0].key.t="-9223372036854775809",(_,r)=>r[0].key.oseq="01",
    (_,r)=>r[0].action.pick_up=["18","18"],(_,r)=>r[0].key.origin=r[1].key.origin,
    (_,r)=>r[8].key.t="500",(_,r)=>r[13].key.phase=2,(_,r)=>r[11].key.oseq=r[2].key.oseq,
    (_,r)=>r[12].action.kind="head_exit",(_,r)=>r[14].action.unit=11,(_,r)=>r[20].action.step=-1,
    (_,r)=>r[21].action.train="0200000000000003",(_,r)=>r[19].key.t="357040",
    (_,r)=>r[2].action.units.pop(),(_,r)=>r[8].action.stage="work_completed",
    (_,r)=>r[9].action.stage="released",(_,r)=>r[10].action.stage="head_exit",
    (_,r)=>r[11].action.id="19",(_,r)=>r.splice(11,2,r[12],r[11]),
    (_,r)=>{for(const e of r)if(e.action.kind==="work"){
      e.action.id="0"
      e.key.target=e.key.origin="0400000000000000"
    }},
    (_,r)=>{for(const e of r)if(e.action.kind==="work")e.action.units.reverse()},
    (_,r)=>r[9].key.oseq="333",(_,r)=>r[7].key.oseq="777",
    (_,r)=>r[3].fuel[0].pad=0,(_,r)=>r[4].fuel[0].refuel="0",(_,r)=>r[3].fuel[0].supply="0",
    // Commit both entries before the grant is released, still in key order.
    (_,r)=>{const [release]=r.splice(11,1);release.key.t="300001";r.splice(13,0,release)},
    s=>s.fuel_enabled=false,(_,r)=>r[3].fuel=[],(_,r)=>r[4].fuel[0].refuel=-1,
    (_,r)=>r[14].fuel[0].millilitres="0",(_,r)=>r[14].fuel[0].from_ms="0",
    (_,r)=>r[14].fuel=[],(_,r)=>r[14].fuel[0].locomotive="101",(_,r)=>r[10].fuel=r[14].fuel,
    (s,r)=>{r.pop();s.events--;s.frontier=r.at(-1).key}
  ]
  for(const mutate of bad)reject(mutate)
  const text=JSON.stringify(pair.control)
  assert.throws(()=>parse('{"seed":"42",'+text.slice(1)),/original field/)
  assert.throws(()=>parse(" ".repeat(byteLimit+1)),/8 MiB/)
  assert.throws(()=>at(held,58))
  assert.throws(()=>at(held,-1))
  const high={...pair.control,seed:"18446744073709551615"}
  assert.equal(parse(JSON.stringify(high)).source.seed,high.seed)
  console.log(bad.length+4,"malformed sheets and cursor bounds refused, maximum 64-bit seed retained")
}
if(!process.argv.includes("--browser")){
  chronology()
  prefixes()
  corruptions()
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1430,height:930},offline:true,reducedMotion:"reduce"})
    page.setDefaultTimeout(180000)
    const errors=[]
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href
    const el=id=>page.locator("#sheet"+id)
    const text=id=>el(id).textContent()
    const click=id=>el(id).click()
    const jump=n=>el("Jump").selectOption(String(n))
    const sheet=el("")
    const button=(area,name)=>el(area).getByRole("button",{name,exact:true})
    const save=(name,data)=>{
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name),data,{flag:"wx"})
    }
    async function download(){
      const action=page.waitForEvent("download")
      await click("Save")
      const file=await action
      const stream=await file.createReadStream(),chunks=[]
      for await(const bytes of stream)chunks.push(bytes)
      const data=Buffer.concat(chunks)
      assert.equal(file.suggestedFilename(),filename(parse(data.toString())))
      return data
    }
    async function upload(data,pattern){
      await el("File").setInputFiles({name:"record.json",mimeType:"application/json",
        buffer:Buffer.isBuffer(data)?data:Buffer.from(JSON.stringify(data))})
      await el(pattern?"Status":"Error").filter({hasText:pattern||/refused/}).waitFor()
    }
    async function layout(width){
      await page.setViewportSize({width,height:width<550?866:930})
      await sheet.evaluate(e=>{e.scrollTop=0})
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))))
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width)
      assert.equal(await sheet.evaluate(e=>e.scrollWidth-e.clientWidth),0)
      assert.ok(await el("Plot").evaluate(e=>[...e.querySelectorAll("text")].every(t=>{
        const b=t.getBBox()
        return b.x>=-1&&b.x+b.width<=e.viewBox.baseVal.width+1
      })),"axis text must fit even on a phone")
    }
    const stage=page.locator("#stage canvas")
    async function ready(){
      await page.waitForFunction(require("./stage_ready.cjs"))
      assert.equal(await stage.getAttribute("data-ready"),"true")
      assert.deepEqual(errors,[])
    }
    await page.goto(process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await page.locator("#edition").textContent(),edition)
    await page.locator("#timeStep").fill("317")
    await ready()
    const underlying=()=>page.evaluate(()=>["timeStep","lens","play","labels","showUnit","sectionView"].map(id=>{
      const e=document.getElementById(id)
      return [e.value,e.textContent,e.getAttribute("aria-pressed")]
    }))
    const initial=await underlying()
    await click("Button")
    assert.equal(await el("Crew").getAttribute("aria-pressed"),"true")
    await click("Track")
    await layout(1430)
    assert.equal(await text("Clock"),"00:12:24.258")
    assert.match(await text("Text"),/23 min 56.713 s.*24 min 9.901 s/)
    assert.match(await text("West"),/Rear on 7/)
    assert.equal(await el("Plot").locator("[data-band=tail]").count(),15)
    assert.match(await text("Comparison"),/adds 5 min.*00:51:56.122.*00:56:56.122.*339,285/)
    const original=await download()
    assert.deepEqual(JSON.parse(original),pair.protected)
    save("work-sheet.json",original)
    save("train-sheet.png",await page.screenshot())
    await page.keyboard.press("h")
    await click("Base")
    assert.equal(await text("Clock"),"00:07:24.258")
    assert.equal(await el("Plot").locator("[data-band=work]").count(),0)
    const baseline=await download()
    assert.deepEqual(JSON.parse(baseline),pair.control)
    save("baseline-sheet.json",baseline)
    await click("Work")
    await button("Stages","Rear clear").click()
    assert.equal(await text("Clock"),"00:36:34.159")
    assert.doesNotMatch(await text("West"),/Rear on 7/)
    await el("Plot").locator('[data-section="7"][data-band="tail"]').click()
    assert.equal(await text("Count"),"24 / 57")
    await button("Jumps","Overrun").click()
    assert.equal(await text("Clock"),"00:03:45.000")
    assert.match(await text("Text"),/holds 12 sections/)
    await button("Stages","Released").click()
    assert.equal(await text("Count"),"12 / 57")
    assert.equal(await text("Clock"),"00:05:00.000")
    assert.match(await text("East"),/Awaiting entry/)
    await page.keyboard.press("ArrowRight")
    assert.equal(await text("Count"),"13 / 57")
    assert.equal(await text("Clock"),"00:05:00.000")
    assert.match(await text("East"),/Head on 8/)
    assert.match(await text("West"),/Awaiting entry/)
    await click("Next")
    assert.match(await text("West"),/Head on 1/)
    await el("Position").focus()
    await page.keyboard.press("Home")
    assert.ok(await el("Prev").isDisabled())
    await page.keyboard.press("ArrowRight")
    assert.match(await text("Text"),/Picked up 18, 19/)
    await page.keyboard.press("End")
    assert.equal(await text("Count"),"57 / 57")
    assert.ok(await el("Next").isDisabled())
    assert.match(await text("Fuel"),/Used 339,285/)
    await page.keyboard.press("Escape")
    await sheet.waitFor({state:"hidden"})
    assert.deepEqual(await underlying(),initial,"inspection changed the underlying experiment")
    await ready()
    await page.locator("#drive").click()
    await page.waitForFunction(()=>document.getElementById("drive").classList.contains("playing"))
    await click("Button")
    assert.ok(!await page.locator("#drive").evaluate(e=>e.classList.contains("playing")))
    assert.equal(await page.locator("#drive").textContent(),"Resume")
    await click("Close")
    await page.goto("about:blank")
    await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
    await page.goto(url+"#sheet")
    await sheet.waitFor()
    await ready()
    assert.equal(await stage.getAttribute("data-backend"),"exact-webgl")
    await click("Track")
    await layout(390)
    save("train-sheet-phone.png",await page.screenshot())
    await jump(4)
    assert.match(await text("Text"),/400,000/)
    await jump(5)
    assert.match(await text("Text"),/350,000.*102/)
    await jump(6)
    assert.match(await text("Text"),/No active traversal/)
    await upload(original,/Local file/)
    assert.equal(await text("Count"),"57 / 57")
    assert.deepEqual(JSON.parse(await download()),pair.protected)
    await upload({...pair.control,trace:"<img onerror=alert(1)>"})
    assert.match(await text("Error"),/Invalid trace/)
    assert.equal(await sheet.locator("img").count(),0)
    assert.deepEqual(JSON.parse(await download()),pair.protected)
    await click("Base")
    await upload(Buffer.alloc(byteLimit+1))
    assert.match(await text("Error"),/8 MiB/)
    assert.deepEqual(JSON.parse(await download()),pair.control)
    await click("Work")
    if(native.length){
      for(const n of [0,10,12,13,24]){
        const cut=native.find(m=>m.events.length===n)
        await upload(cut.source,new RegExp("Paused.* "+n+" commits"))
        assert.equal(await text("Count"),n+" / "+n)
        assert.deepEqual(JSON.parse(await download()),cut.source)
        assert.ok(await el("Next").isDisabled())
        assert.equal(await el("Plot").locator("[data-band=head]").count(),cut.events.filter(e=>e.action.kind==="enter").length)
        if(n===10)assert.equal(await button("Stages","Released").count(),0)
        if(n===24){
          assert.match(await text("Text"),/ends before the rear clears/)
          assert.equal(await button("Stages","Rear clear").count(),0)
          await layout(390)
          save("paused-sheet.png",await page.screenshot())
        }
      }
    }
    await click("Work")
    await layout(320)
    await layout(780)
    await layout(1280)
    await click("Close")
    assert.deepEqual(errors,[])
    console.log("Offline train sheet",edition,"actual paired exports, phase boundary, rear hold, restored trial, mobile, WebGL, bad imports, native cuts",native.length?5:0)
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
