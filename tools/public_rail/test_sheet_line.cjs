// Numerics from native Shortline exports. Explicit --track-only is useful
// when checking the original v1 data independently of crew attribution.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {validate,parse,at}=require("./sheet.js")
const {indexAt,prepare,project,atTime,occupation,waits}=require("./sheet_line.js")
const track=require("../../fixtures/shortline/train-sheet-example.json")
const legacy=process.argv.includes("--track-only")
const duty=legacy?null:require("../../fixtures/shortline/crew-sheet-example.json")

function closeToSource(plan){
  const {model:m}=plan
  for(let i=0;i<=m.events.length;i++){
    const v=project(plan,i)
    assert.deepEqual(v.frame,at(m,i))
    for(const w of waits(plan,v)){
      assert.ok(w.exit<=i&&w.entry<=i&&w.clear<=i)
      assert.equal(w.dt,w.occupied+w.work+w.free)
      assert.equal(w.dt,w.intervals.reduce((a,x)=>a+x.b-x.a,0n))
      assert.ok(w.intervals.every(x=>x.b<=v.t&&(!x.from||x.from<=i)&&(!x.to||x.to<=i)))
    }
    assert.equal(v.trains[0].fuel+v.trains[1].fuel,v.frame.stock.consumed)
    assert.equal([...plan.sections.keys()].reduce((n,u)=>n+occupation(plan,v,u).fuel,0n),v.frame.stock.consumed)
    for(const [j,t] of v.trains.entries()){
      const {head,tail,finished}=v.frame.trains[j]
      assert.equal(t.finished,finished)
      assert.equal(t.head?.unit??null,head)
      assert.deepEqual(t.blocks.filter(b=>b.rear).map(b=>b.unit),tail)
      for(const b of t.blocks){
        assert.ok(b.back>=0n&&b.back<=b.offset&&b.offset<=b.length)
        assert.deepEqual(v.frame.tracks.get(b.unit),{dir:t.dir,rear:b.rear})
      }
      if(t.head)assert.ok(t.head.offset>=0n&&t.head.offset<=t.head.length)
    }
    for(const unit of plan.sections.keys()){
      const o=occupation(plan,v,unit)
      assert.equal(!!o.open,v.frame.tracks.has(unit))
      assert.ok(o.head+o.rear+o.protection<=o.elapsed)
    }
    if(!i)continue
    const next=m.events[i]
    const t=v.t
    assert.ok(indexAt(m.events,t)>=i)
    assert.ok(indexAt(m.events,t-1n)<i)
    if(next&&next.t>t){
      assert.equal(indexAt(m.events,next.t-1n),i)
      assert.deepEqual(project(plan,i,next.t-1n).frame,v.frame)
      assert.throws(()=>project(plan,i,next.t))
    }else assert.throws(()=>project(plan,i,t+1n))
  }
  assert.equal(atTime(plan,plan.start-1n).frame.index,0)
  assert.equal(atTime(plan,plan.end+1n).frame.index,m.events.length)
  assert.throws(()=>atTime(plan,0))
  assert.throws(()=>occupation(plan,project(plan,0),-1))
}

function timing(pair){
  const p=prepare(validate(pair.protected)),c=prepare(validate(pair.control))
  closeToSource(p)
  closeToSource(c)
  assert.equal(p.map.columns,8)
  assert.equal(p.map.links.size,9)
  assert.equal(p.sections.size,12)
  assert.deepEqual([...p.map.links.values()].map(l=>[l.unit,l.start.rank,l.end.rank,l.traffic]),
    [[8,0,1,3],[5,1,2,3],[11,2,3,3],[2,3,4,3],[3,4,5,1],[10,5,6,1],[4,6,7,3],[1,7,8,3],[7,4,6,2]])
  // 3 and 10 are one branch of the meet, 7 the other branch.
  assert.equal(p.map.links.get(3).start,p.map.links.get(7).start)
  assert.equal(p.map.links.get(10).end,p.map.links.get(7).end)
  assert.notEqual(p.map.links.get(3).end.lane,p.map.links.get(3).start.lane)
  const before=atTime(p,299999n)
  assert.equal(before.frame.held[0].overrun,true)
  assert.equal(before.frame.held[0].finished,true)
  assert.equal(before.frame.tracks.size,12)
  assert.equal(atTime(p,300000n).frame.tracks.size,2)
  assert.equal(occupation(p,atTime(p,300000n),9).protection,300000n)
  for(const [t,n] of [[300000n,0n],[300001n,11n],[300100n,1108n],[301000n,11080n],[336101n,399999n]]){
    assert.equal(atTime(p,t).trains[0].head.offset,n)
  }
  const motion=atTime(p,325000n)
  assert.equal(motion.trains[0].blocks[0].back,45000n)
  assert.equal(motion.trains[1].blocks[0].back,189000n)
  assert.equal(motion.frame.stock.consumed,0n)
  assert.equal(atTime(p,331250n).trains[1].fuel,2604n)
  assert.equal(atTime(p,331250n).trains[1].locks.length,1)
  assert.equal(atTime(p,344438n).trains[1].locks.length,0)
  const stay=atTime(p,1900000n)
  assert.deepEqual(stay.trains[1].boundary,{from:7,to:2})
  assert.equal(stay.trains[1].distance,7108125n)
  assert.equal(stay.trains[1].halt,1155742n)
  assert.equal(stay.trains[1].blocks[0].back,856726n)
  assert.equal(stay.trains[1].locks.length,0)
  const [partial]=waits(p,stay)
  assert.equal(partial.occupied,332942n)
  assert.equal(partial.entry,null)
  assert.equal(partial.clear,null)
  assert.equal(partial.intervals.at(-1).to,null)
  const {events}=p.model
  const enter=events.find(e=>e.t===2180971n&&e.action.kind==="enter")
  const beforeClear=project(p,enter.i-2,2180970n)
  assert.equal(beforeClear.trains[0].locks.length,1)
  assert.equal(beforeClear.trains[1].locks.length,0)
  const released=project(p,enter.i-1),entered=project(p,enter.i)
  assert.equal(released.t,entered.t)
  assert.ok(!released.frame.tracks.has(10)&&!released.frame.tracks.has(2))
  assert.deepEqual(released.trains[1].locks,[])
  assert.deepEqual(entered.trains[1].locks,[p.map.links.get(7).start.id])
  assert.deepEqual(atTime(p,entered.t),entered)
  assert.equal(entered.trains[1].waiting,1436713n)
  assert.equal(occupation(p,entered,7).rear,1436713n)
  assert.equal(occupation(p,atTime(p,2194159n),7).rear,1449901n)
  const drawing=atTime(p,2710196n).trains[0]
  assert.ok(drawing.terminal&&!drawing.finished)
  assert.equal(drawing.blocks[0].back,323400n)
  assert.ok(atTime(p,2726135n).trains[0].finished)
  // Compare every second during the common movement. The independent
  // exports differ by exactly 300 s, including the rear-only hold.
  let samples=0
  for(let t=0n;t<=3116122n;t+=1000n){
    const withWork=atTime(p,t+300000n),withoutWork=atTime(c,t)
    assert.deepEqual(withWork.trains.map(t=>[t.distance,t.waiting,t.rolling,t.locks,t.blocks]),
      withoutWork.trains.map(t=>[t.distance,t.waiting,t.rolling,t.locks,t.blocks]))
    assert.deepEqual(withWork.frame.tracks,withoutWork.frame.tracks)
    samples++
  }
  const final=atTime(p,p.end)
  const pressure=waits(p,final)
  assert.equal(pressure.length,1)
  const [w]=pressure
  assert.deepEqual([w.dir,w.unit,w.next,w.dt,w.occupied,w.work,w.free,w.rear],
    ["West",7,2,1436713n,518449n,0n,918264n,13188n])
  assert.deepEqual(w.intervals.map(r=>[r.owner,r.a,r.b]),[
    [null,744258n,1567058n],["East",1567058n,2085507n],[null,2085507n,2180971n]])
  assert.deepEqual(final.trains.map(t=>[t.distance,t.rolling,t.waiting,t.fuel]),[
    [26649504n,2405196n,0n,200433n],[26659504n,1666221n,1436713n,138852n]])
  if(p.model.duties){
    const rel=atTime(c,c.end)
    assert.equal(atTime(p,c.end).frame.crew.total.cost,null)
    assert.equal(rel.frame.crew.total.cost,30397n)
    assert.equal(atTime(p,p.end).frame.crew.total.cost,31997n)
  }
  console.log(p.model.source.schema,samples,"clock comparisons, branch identities, track occupations, rolling and holding times, meters and turnout locks")
  return p
}
function cuts(file,p){
  if(!file)return
  const seen=new Set()
  for(const raw of fs.readFileSync(file,"utf8").trim().split("\n")){
    const m=parse(raw)
    if(m.source.input_digest!==p.model.source.input_digest)continue
    const sub=prepare(m),n=m.events.length
    const v=project(sub,n),ref=project(p,n)
    assert.deepEqual(v.frame,ref.frame)
    assert.deepEqual(v.trains,ref.trains)
    assert.deepEqual(waits(sub,v),waits(p,ref))
    if(n)for(const u of sub.sections.keys())assert.deepEqual(occupation(sub,v,u),occupation(p,ref,u))
    assert.throws(()=>project(sub,n,sub.end+1n))
    assert.equal(atTime(sub,sub.end+5000000n).frame.index,n)
    seen.add(n)
  }
  assert.equal(seen.size,p.model.events.length+1)
  console.log(p.model.source.schema,seen.size,"native cut states, no extrapolation past the frontier")
}
cuts(process.env.FRR_SHEETS,timing(track))
if(duty)cuts(process.env.FRR_DUTY_SHEETS,timing(duty))

function compareFiles(){
  const {pairOf,effects}=require("./sheet_compare.js")
  const trackBase=validate(track.control),trackWork=validate(track.protected)
  assert.equal(effects(pairOf(trackBase,trackWork)),null)
  const refuse=(data,fn)=>{
    const variant=structuredClone(data)
    fn(variant)
    assert.throws(()=>pairOf(validate(data),validate(variant)),/Reference|trace|rate digest/)
  }
  refuse(track.protected,x=>x.seed="7")
  refuse(track.control,x=>x.trains[1].cars++)
  refuse(track.control,x=>x.operation="owner")
  refuse(track.control,x=>x.topology_digest="a".repeat(64))
  refuse(track.control,x=>x.units.find(u=>u.unit===9).length_mm="1")
  const cut={...trackBase.source,commits:[],events:0,status:"paused",pending:trackBase.source.events,frontier:null}
  assert.throws(()=>pairOf(trackBase,validate(cut)),/event keys/)
  assert.equal(pairOf(trackBase,validate({...cut,trace:"9".repeat(64)})).complete,false)
  console.log("Paired track files · 6 mismatches refused and a paused reference retained")
  if(!duty)return
  const base=validate(duty.control),active=validate(duty.protected)
  const pair=pairOf(base,active)
  assert.ok(pair.complete&&!pair.sameTrace&&!pair.sameEvents&&pair.sameRates)
  assert.throws(()=>pairOf(trackWork,active),/schema/)
  refuse(duty.protected,x=>x.crew_card_digest="d".repeat(64))
  refuse(duty.protected,x=>x.crew_pay.rates[0].version++)
  const net=effects(pair)
  assert.deepEqual([net.from,net.to,net.delta,net.dt],[30397n,31997n,1600n,1200000n])
  assert.deepEqual(net.rows.map(r=>[r.id,r.delta,r.dt]),[
    ["101",450n,300000n],["102",350n,300000n],["201",450n,300000n],["202",350n,300000n]])
  assert.equal(effects(pairOf(active,base)).delta,-1600n)
  const terms=["start","activity:operating","activity:securement","activity:administrative_handover",
    "activity:other_mandatory_service"].map(k=>effects(pair,k))
  assert.deepEqual(terms.map(t=>t.delta),[0n,0n,0n,0n,1600n])
  assert.deepEqual(terms.map(t=>t.dt),[0n,0n,0n,0n,1200000n])
  for(const field of ["from","to","dt","delta"])assert.equal(terms.reduce((n,r)=>n+r[field],0n),net[field])
  assert.throws(()=>effects(pair,"not_a_rate"))
  // Constructed file variants test the reader, not the native ledger.
  const unpriced=unpricedSheet()
  const incomplete=pairOf(validate(unpriced),active)
  assert.ok(incomplete.sameTrace&&incomplete.sameEvents&&!incomplete.sameRates)
  assert.equal(effects(incomplete).from,null)
  assert.equal(effects(incomplete).delta,null)
  assert.equal(effects(incomplete,"start").delta,null)
  const b=structuredClone(duty.protected)
  b.crew_pay.digest="9".repeat(64)
  b.crew_pay.rates.pop()
  const person=b.commits.flatMap(e=>e.action.pay??[]).find(r=>r.employee==="202")
  Object.assign(person,{components:{duty:"missing_rate"},known_component_cents:"0",cost_cents:null})
  const gap=effects(pairOf(active,validate(b)))
  assert.deepEqual(gap.rows.map(r=>r.delta),[0n,0n,0n,null])
  assert.equal(gap.to,null)
  assert.equal(gap.delta,null)
  const zero=structuredClone(duty.protected)
  zero.crew_pay.digest="0".repeat(64)
  for(const rate of zero.crew_pay.rates){
    rate.start_cents="0"
    for(const name of Object.keys(rate.cents_per_hour))rate.cents_per_hour[name]="0"
  }
  for(const e of zero.commits)for(const p of e.action.pay??[])Object.assign(p,
    {components:{},cost_cents:"0",known_component_cents:"0"})
  const free=pairOf(active,validate(zero))
  assert.equal(effects(free).delta,-31997n)
  assert.equal(effects(free,"start").to,0n)
  assert.ok(free.sameTrace&&!free.sameRates&&free.sameEvents)
  console.log("Crew file comparisons · 4 employee deltas, 5 components, inverse, constructed gap, no rates and zero prices")
}

function unpricedSheet(){
  const s=structuredClone(duty.protected)
  s.crew_pay=null
  for(const e of s.commits)if(e.action.kind==="crew")e.action.pay=[]
  return s
}
compareFiles()

async function browser(){
  assert.ok(!legacy,"Use both exports for the installed viewer check")
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const {edition}=require("./formation.js")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1460,height:1120},offline:true,reducedMotion:"reduce"})
    page.setDefaultTimeout(60000)
    const errors=[]
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#sheet"
    const launch=process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#sheet":url
    await page.goto(launch)
    await page.waitForURL(url)
    const el=id=>page.locator("#"+id),text=id=>el(id).textContent(),click=id=>el(id).click()
    const jump=i=>el("sheetJump").selectOption(String(i))
    const key=async k=>{await el("sheetPosition").focus();await page.keyboard.press(k)}
    const unit=n=>el("lineMap").locator('[data-unit="'+n+'"]')
    const input=async(id,value,check,pattern)=>{
      await el(id).setInputFiles({name:"run.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(value))})
      await el(check).filter({hasText:pattern}).waitFor()
    }
    const layout=async(width,height)=>{
      await page.setViewportSize({width,height})
      await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
      assert.equal(await el("sheet").evaluate(e=>e.scrollWidth-e.clientWidth),0)
      assert.equal(await el("linePanel").evaluate(e=>e.scrollWidth-e.clientWidth),0)
      assert.equal(await el("lineMap").locator("[data-unit]").count(),9)
      assert.ok(await el("lineMap").evaluate(e=>[...e.querySelectorAll("text")].every(t=>{
        const b=t.getBBox()
        return b.x>=0&&b.x+b.width<=e.viewBox.baseVal.width
      })))
      const menu=el("lineEvents").locator("select")
      if(await menu.isVisible())assert.ok((await menu.boundingBox()).width>=100)
      assert.deepEqual(errors,[])
    }
    const shot=async(name,id)=>{
      if(process.env.FRR_SHOTS){
        const panel=id&&el(id)
        const tall=panel&&(await panel.boundingBox()).height>page.viewportSize().height-42
        if(tall)await panel.evaluate(e=>e.scrollIntoView({block:"start"}))
        const bytes=panel&&!tall?await panel.screenshot():await page.screenshot()
        fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),bytes,{flag:"wx"})
      }
    }
    await el("linePanel").waitFor()
    assert.equal(await text("edition"),edition)
    assert.equal(await text("lineNow"),"00:12:24.258")
    assert.equal(await text("sheetCount"),"28 / 67")
    assert.equal(await unit(7).getAttribute("data-state"),"West rear")
    assert.equal(await el("lineSection").inputValue(),"7")
    assert.match(await text("lineCompare"),/No work.*East.*11/)
    assert.equal(await el("lineMap").locator("[data-head]").count(),2)
    await layout(1460,1120)
    await shot("dispatch-open")
    await el("lineSync").uncheck()
    assert.ok(await el("lineCompare").isHidden())
    await el("lineSync").check()
    await jump(39)
    assert.equal(await text("lineNow"),"00:35:12.300")
    assert.match(await text("lineNotice"),/1 turnout held/)
    assert.match(await text("lineEast"),/Head on 10/)
    assert.match(await text("lineWest"),/Waiting at 7/)
    await shot("dispatch-meet","linePanel")
    await unit(2).locator("rect").click()
    assert.equal(await el("lineSection").inputValue(),"2")
    assert.match(await text("lineState"),/Free.*1 cleared/)
    await el("lineSection").selectOption("7")
    await jump(43)
    assert.equal(await unit(2).getAttribute("data-state"),"Free")
    const t=await text("lineNow")
    await key("ArrowRight")
    assert.equal(await text("lineNow"),t)
    assert.equal(await unit(2).getAttribute("data-state"),"West head")
    assert.equal(await unit(7).getAttribute("data-state"),"West rear")
    await key("ArrowRight")
    assert.equal(await unit(7).getAttribute("data-state"),"Free")
    await click("lineWaitTitle")
    // Native details toggles queue a separate task. Wait for the entry
    // link to become visible, then verify the whole breakdown.
    await el("lineWaitRows").getByRole("button",{name:/Entry #33/}).waitFor({timeout:5000})
    assert.match(await text("lineWaitText"),/8 min 38.449 s occupied.*15 min 18.264 s free/)
    assert.match(await text("lineWaitTail"),/13.188 s/)
    assert.equal(await el("lineWaitStrip").locator("div").count(),3)
    await shot("wait-account","lineWait")
    await el("lineWaitRows").getByRole("button",{name:/Entry #33/}).click()
    assert.equal(await text("sheetTitle"),"East enters section 2")
    assert.doesNotMatch(await text("lineWaitRows"),/Clear #37/)
    await click("lineWaitTitle")
    await click("showChart")
    assert.ok(await el("sheetPlot").isVisible())
    assert.equal(await text("sheetCount"),"33 / 67")
    await click("showLine")
    assert.equal(await text("lineNow"),await text("sheetClock"))
    await jump(12)
    assert.match(await text("lineNotice"),/overrun.*12 held/)
    assert.equal(await el("lineMap").locator('[data-state="Work 17"]').count(),9)
    await jump(14)
    assert.equal(await unit(8).getAttribute("data-state"),"Free")
    await key("ArrowRight")
    assert.equal(await unit(8).getAttribute("data-state"),"East head")
    assert.equal(await unit(1).getAttribute("data-state"),"Free")
    await key("ArrowRight")
    assert.equal(await unit(1).getAttribute("data-state"),"West head")
    assert.equal(await text("dutyTime"),"0.000 s")
    await el("lineSeek").fill("0")
    assert.equal(await text("sheetCount"),"2 / 67")
    await el("lineSpeed").selectOption("900")
    await click("linePlay")
    await page.waitForFunction(()=>Number(document.getElementById("sheetPosition").value)>=17)
    await click("linePlay")
    assert.equal(await text("linePlay"),"Play")
    const here=await text("lineNow")
    await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
    assert.equal(await text("lineNow"),here)
    await click("linePlay")
    await el("linePlay").filter({hasText:/Replay/}).waitFor()
    assert.equal(await text("sheetCount"),"67 / 67")
    assert.equal(await text("lineNow"),await text("sheetClock"))
    assert.equal(await text("dutyPay"),"$319.97")
    assert.equal(await el("lineMap").locator("[data-head]").count(),0)
    assert.match(await text("sheetAmounts"),/303.97.*319.97.*\+\$16.00/)
    await el("sheetComponent").selectOption("activity:operating")
    assert.match(await text("sheetDifferenceNote"),/change 0 s/)
    assert.doesNotMatch(await text("sheetAmounts"),/\+\$16/)
    await el("sheetComponent").selectOption("activity:other_mandatory_service")
    assert.match(await text("sheetAmounts"),/Engineer.*4.50.*Conductor.*3.50.*16.00/)
    await shot("crew-difference","sheetDifference")
    await click("linePlay")
    await key("ArrowLeft")
    assert.equal(await text("linePlay"),"Play")
    assert.ok(await el("sheetDifference").isHidden())
    await click("lineEnd")
    await layout(768,1024)
    await layout(390,844)
    await jump(39)
    await shot("dispatch-phone","linePanel")
    await layout(320,812)
    await click("lineEnd")
    await layout(320,812)
    await shot("difference-phone","sheetDifference")
    await layout(1240,950)
    await input("sheetFile",duty.control,"sheetStatus",/Local file.*61 commits/)
    assert.ok(await el("lineTwin").isHidden())
    assert.ok(await el("sheetDifference").isHidden())
    await input("sheetRefFile",duty.protected,"sheetRefLabel",/Reference.*67 commits/)
    assert.match(await text("sheetAmounts"),/319.97.*303.97.*−\$16.00/)
    assert.equal(await text("dutyPay"),"$303.97")
    assert.match(await text("lineCompare"),/Reference.*partial/)
    const old=await text("sheetRefSource")
    await input("sheetRefFile",track.control,"sheetError",/Reference refused.*schema/)
    assert.equal(await text("sheetRefSource"),old)
    assert.equal(await text("sheetCount"),"61 / 61")
    await input("sheetRefFile",unpricedSheet(),"sheetRefLabel",/different rate inputs/)
    await el("sheetRefSource").filter({hasText:/None supplied/}).waitFor({state:"attached"})
    assert.doesNotMatch(await text("sheetAmounts"),/16.00/)
    assert.match(await text("sheetAmounts"),/—/)
    await click("sheetForget")
    assert.ok(await el("sheetReference").isHidden())
    assert.ok(await el("lineTwin").isHidden())
    if(process.env.FRR_DUTY_SHEETS){
      const m=fs.readFileSync(process.env.FRR_DUTY_SHEETS,"utf8").trim().split("\n").map(parse)
        .find(x=>x.source.seed==="42"&&x.events.length===39)
      assert.ok(m)
      await input("sheetRefFile",m.source,"sheetRefLabel",/39 commits.*paused/)
      assert.ok(await el("sheetDifference").isHidden())
      assert.match(await text("lineCompare"),/through 00:35:12.300.*paused/)
      await input("sheetFile",m.source,"sheetStatus",/Local file.*39 commits/)
      assert.ok(await el("sheetReference").isHidden())
      await el("lineSeek").fill("988000")
      await click("linePlay")
      await el("linePlay").filter({hasText:/Replay/}).waitFor()
      assert.equal(await text("lineNow"),"00:35:12.300")
      assert.equal(await text("sheetCount"),"39 / 39")
      assert.equal(await text("dutyPay"),"Pending release")
      assert.equal(await el("lineMap").locator("[data-head]").count(),2)
      assert.ok(await el("sheetDifference").isHidden())
    }
    await click("sheetTrack")
    await click("showLine")
    assert.equal(await el("sheetCount").textContent(),"24 / 57")
    assert.ok(await el("dutySummary").isHidden())
    await click("linePlay")
    await page.keyboard.press("Escape")
    await el("sheet").waitFor({state:"hidden"})
    await click("sheetButton")
    assert.equal(await text("linePlay"),"Play")
    assert.deepEqual(errors,[])
    console.log("Offline dispatch",edition,"4 widths, marker and turnout state, same-tick selection, play/pause and replay, matched local files, incompatible references and released costs")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
