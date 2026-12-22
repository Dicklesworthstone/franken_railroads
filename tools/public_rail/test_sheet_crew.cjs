// BDX-0104. Check genuine native movement and pricing exports. Constructed
// gaps and negative cases below are importer tests, not new kernel evidence.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {validate,parse,at,filename}=require("./sheet.js")
const {edition}=require("./formation.js")
const pair=require("../../fixtures/shortline/crew-sheet-example.json")
const held=validate(pair.protected),base=validate(pair.control)
const native=process.env.FRR_DUTY_SHEETS?fs.readFileSync(process.env.FRR_DUTY_SHEETS,"utf8").trimEnd().split("\n").map(parse):[]
const final=m=>at(m,m.events.length)
const current=i=>at(held,i).crew
const crew=(s,stage,which=0)=>s.commits.filter(e=>e.action.kind==="crew"&&e.action.stage===stage)[which]
const release=(s,i=0)=>crew(s,"released",i).action
const index=(m,k)=>m.events.find(e=>e.key.target===k.target&&e.key.oseq===k.oseq).i
const point=(stage,j=0)=>index(held,crew(pair.protected,stage,j).key)
const lastClear=(m,j)=>m.events.findLast(e=>e.action.train===m.source.trains[j].train&&e.action.kind==="rear_clear")

function timeline(){
  assert.equal(held.events.length,67)
  assert.equal(base.events.length,61)
  assert.deepEqual(held.source.trains,base.source.trains)
  assert.deepEqual(held.source.crew_pay,base.source.crew_pay)
  assert.equal(held.source.crew_card_digest,base.source.crew_card_digest)
  assert.deepEqual(held.events.slice(13,18).map(e=>[e.t,e.key.phase,e.action.stage??e.action.kind]),
    [[300000n,2,"released"],[300000n,3,"enter"],[300000n,3,"enter"],[300000n,6,"operating"],[300000n,6,"operating"]])
  assert.deepEqual([0,1,2,14,15,16,17,18].map(i=>[current(i).total.open,current(i).total.closed]),
    [[0,0n],[2,0n],[4,0n],[4,0n],[4,0n],[4,0n],[4,2400000n],[4,4800000n]])
  assert.equal(current(1).trains[1].open,null)
  assert.equal(current(16).trains[0].open.from,-900000n)
  assert.equal(current(17).trains[0].open.activity,"operating")
  assert.equal(current(17).trains[1].open.activity,"other_mandatory_service")
  for(const [j,serials] of [["101","102"],["201","202"]].entries()){
    const end=lastClear(held,j),secure=point("securement",j),hand=point("administrative_handover",j),done=point("released",j)
    assert.equal(end.t,held.events[secure-1].t)
    assert.ok(end.i<secure&&secure<hand&&hand<done)
    assert.equal(current(end.i).trains[j].open.activity,"operating")
    assert.equal(current(secure).trains[j].open.activity,"securement")
    assert.equal(current(hand).trains[j].open.activity,"administrative_handover")
    assert.equal(current(done-1).trains[j].cost,null)
    assert.equal(current(done).trains[j].open,null)
    assert.deepEqual(current(done).trains[j].people.map(p=>p.id),serials)
    assert.deepEqual(current(done).trains[j].closed.map(c=>c.ms),[1200000n,j?3116122n:2426135n,600000n,300000n])
    assert.equal(held.events[done-1].t-end.t,900000n)
    assert.equal(current(done).trains[j].checks.count,10)
    for(let i=0;i<done;i++){
      const t=current(i).trains[j]
      assert.equal(t.release,null)
      assert.ok(t.people.every(p=>p.pay===null&&p.cost===null&&p.known===null))
      assert.ok(t.closed.every(c=>c.closed<=i))
    }
  }
  const a=final(base),b=final(held)
  assert.equal(a.stock.consumed,339285n)
  assert.deepEqual(a.stock,b.stock)
  assert.deepEqual(a.crew.trains.flatMap(t=>t.people.map(p=>p.cost)),[7902n,6089n,9282n,7124n])
  assert.deepEqual(b.crew.trains.flatMap(t=>t.people.map(p=>p.cost)),[8352n,6439n,9732n,7474n])
  assert.deepEqual(b.crew.trains.map(t=>t.cost),[14791n,17206n])
  assert.deepEqual([a.crew.total.cost,b.crew.total.cost],[30397n,31997n])
  assert.deepEqual([a.crew.total.closed,b.crew.total.closed],[18284514n,19484514n])
  assert.equal(current(66).total.cost,null)
  assert.equal(current(66).total.known,14791n)
  assert.equal(current(66).total.released,2)
  console.log("Native pair · 128 commits, 4 employee reconciliations each, 339285 mL both, +1200000 employee-ms and +1600 cents")
}

function prefixes(){
  const seen=new Set()
  const other=[]
  let completed=0,controls=0
  for(const m of native){
    if(m.source.seed==="7"){
      assert.equal(m.source.status,"completed")
      other.push(m)
      continue
    }
    assert.equal(m.source.seed,"42")
    if(m.source.input_digest!==held.source.input_digest){
      assert.deepEqual(m.source,pair.control)
      controls++
      continue
    }
    const i=m.events.length
    seen.add(i)
    assert.equal(m.source.pending,67-i)
    assert.deepEqual(m.events,held.events.slice(0,i))
    assert.deepEqual(at(m,i),at(held,i),"duty cursor leaked or omitted work at "+i)
    if(i===67){
      assert.deepEqual(m.source,pair.protected)
      completed++
    }
  }
  if(native.length){
    assert.equal(seen.size,68)
    const restores=[...seen].filter(i=>i===12||held.events[i-1]?.action.kind==="crew"||held.events[i]?.action.kind==="crew")
    assert.deepEqual([controls,other.length,completed,native.length],[1,2,restores.length+2,72+restores.length])
    const plain=final(other.find(m=>!m.work.length)),work=final(other.find(m=>m.work.length))
    assert.equal(plain.stock.consumed,work.stock.consumed)
    assert.equal(work.crew.total.closed-plain.crew.total.closed,1200000n)
    assert.equal(work.crew.total.cost-plain.crew.total.cost,1600n)
    console.log(native.length,"native exports · 2 seed pairs, all 68 protected cuts and",restores.length,"resumes matched")
  }else console.log("FRR_DUTY_SHEETS unset. Native cut comparison omitted.")
}

function variant(fn){
  const s=structuredClone(pair.protected)
  fn(s)
  return s
}

const unpriced=()=>variant(s=>{
  s.crew_pay=null
  for(const i of [0,1])release(s,i).pay=[]
})
const gap=()=>variant(s=>{
  s.crew_pay.rates.pop()
  const employee=release(s,1).pay[1]
  Object.assign(employee,{components:{duty:"missing_rate"},known_component_cents:"0",cost_cents:null})
})
const free=()=>variant(s=>{
  for(const rate of s.crew_pay.rates){
    rate.start_cents="0"
    for(const a of Object.keys(rate.cents_per_hour))rate.cents_per_hour[a]="0"
  }
  for(const i of [0,1])for(const p of release(s,i).pay)Object.assign(p,{components:{},known_component_cents:"0",cost_cents:"0"})
})

// Constructed importer cases. The native overdue check is exercised in
// physical_duties::due_alarm_is_a_commit_inside_an_open_activity.
const withAlarm=()=>variant(s=>{
  const alarm=structuredClone(s.commits[0])
  alarm.key.t="-799999"
  alarm.key.oseq=String(BigInt(crew(s,"released").key.oseq)+1n)
  alarm.action.stage="audit"
  alarm.action.checks.with_violation=1
  s.commits.splice(2,0,alarm)
  s.events++
})

function auditCases(){
  const run=withAlarm()
  const m=validate(run)
  assert.deepEqual(at(m,3).crew.total,current(2).total)
  assert.deepEqual(at(m,3).crew.trains[0].open,current(2).trains[0].open)
  assert.equal(at(m,3).crew.trains[0].checks.with_violation,1)
  assert.equal(final(m).crew.total.cost,final(held).crew.total.cost)
  const alarm=run.commits[2]
  run.pending=run.events-3
  run.events=run.commits.length=3
  run.frontier=alarm.key
  run.status="paused"
  assert.deepEqual(final(validate(run)),at(m,3))
  for(const change of [
    e=>e.key.oseq="777",e=>e.key.t="-900000",
    e=>e.action.checks.with_violation=0,e=>e.action.pay=release(pair.protected).pay
  ]){
    const s=structuredClone(run)
    change(s.commits[2])
    assert.throws(()=>validate(s),String(change))
  }
  console.log("Constructed duty alarm kept the open interval, no charge, 4 malformed alarms refused")
}

function edgeCases(){
  const another=validate(variant(s=>s.crew_pay.digest="b".repeat(64)))
  assert.equal(held.source.trace,another.source.trace)
  assert.match(filename(held),/^shortline-v2-42-67-completed-[0-9a-f]{12}-[0-9a-f]{12}-rates-[0-9a-f]{12}\.json$/)
  assert.notEqual(filename(held),filename(another))
  assert.match(filename(validate(unpriced())),/-unpriced\.json$/)
  const total=s=>final(parse(JSON.stringify(s,null,2))).crew.total
  const maxId=unpriced()
  maxId.trains[0].crew.engineer="281474976710655"
  assert.equal(total(maxId).priced,false)
  maxId.trains[0].crew.engineer="281474976710656"
  assert.throws(()=>validate(maxId),/Integer out of range/)
  assert.equal(total(unpriced()).priced,false)
  assert.equal(total(unpriced()).cost,null)
  assert.equal(total(free()).cost,0n)
  assert.equal(total(gap()).cost,null)
  assert.equal(total(gap()).known,24523n)
  assert.equal(total(gap()).gaps,1)
  const s=variant(s=>{
    s.crew_pay.rates[0].id='Night crew "A"'
    s.crew_pay.rates[0].start_cents="18446744073709551615"
    const p=release(s).pay[0]
    Object.assign(p,{cost_cents:null,known_component_cents:"8052"})
    p.components.start="overflow"
  })
  assert.equal(total(s).gaps,1)
  assert.equal(total(s).cost,null)
  const max=variant(s=>{
    s.crew_pay.rates[0].id="Large"
    s.crew_pay.rates[0].start_cents="9223372036854775807"
    const p=release(s).pay[0]
    p.cost_cents=p.known_component_cents="9223372036854783859"
    p.components.start="9223372036854775807"
  })
  assert.equal(total(max).cost,9223372036854775807n+31697n)
  const missing=variant(s=>{
    const rate=s.crew_pay.rates[0],p=release(s).pay[0]
    rate.id="Different"
    delete rate.cents_per_hour.securement
    p.components["activity:securement"]="missing_activity_rate"
    p.cost_cents=null
    p.known_component_cents="7352"
  })
  assert.equal(total(missing).gaps,1)
  for(const [rule,expected] of [["half_even",0],["floor",0],["ceiling",1]]){
    const t=variant(s=>{
      const r=s.crew_pay.rates[0],p=release(s).pay[0]
      r.id="Small"
      r.rounding=rule
      r.cents_per_hour.securement="3"
      if(expected)p.components["activity:securement"]="1"
      else delete p.components["activity:securement"]
      // Departure time is 2426135 ms, hence ceiling adds a cent to operations.
      if(rule==="ceiling")p.components["activity:operating"]="4853"
      p.cost_cents=p.known_component_cents=String(7352+expected*2)
    })
    assert.equal(total(t).cost,30997n+BigInt(expected*2))
  }
  console.log("Importer edge cases · 48-bit employee serials, no rates, explicit zero, 3 gap classes, exact 64-bit cents and all 3 rounding laws")
}

function corruptions(){
  const bad=[
    s=>s.crew_card_digest="01",s=>s.crew_pay.digest=null,s=>s.crew_pay.rates.push(s.crew_pay.rates[0]),
    s=>s.crew_pay.rates[0].employee="0",s=>s.crew_pay.rates[1].id="",
    s=>s.crew_pay.rates[0].version=0,s=>s.crew_pay.rates[0].rounding="nearest",
    s=>s.crew_pay.rates[0].start_cents="0300",s=>s.crew_pay.rates[0].cents_per_hour.invented="200",
    s=>s.crew_pay.rates[1].start_cents="18446744073709551616",
    s=>s.crew_pay.rates[0].cents_per_hour.operating="7201",
    s=>s.trains[0].crew.assignment=2,s=>s.trains[1].crew.assignment_version++,
    s=>s.trains[1].crew.engineer=s.trains[0].crew.engineer,
    s=>s.trains[0].crew=null,s=>s.crew_pay=null,
    s=>crew(s,"other_mandatory_service").action.stage="invented",
    s=>crew(s,"operating").key.t="300001",
    s=>crew(s,"operating").key.phase=5,
    s=>crew(s,"securement").key.oseq="777",
    s=>crew(s,"securement").action.stage="released",
    s=>crew(s,"administrative_handover").action.stage="operating",
    s=>crew(s,"administrative_handover").action.stage="audit",
    s=>crew(s,"released").action.train=s.trains[1].train,
    s=>crew(s,"released").action.checks.count=3,
    s=>crew(s,"operating").action.checks.incomplete=4,
    s=>crew(s,"operating").action.checks.with_violation=-1,
    s=>crew(s,"operating").action.pay=release(s).pay,
    s=>release(s).pay.pop(),s=>release(s).pay.reverse(),
    s=>release(s).pay[0].employee="201",s=>release(s).pay[0].cost_cents="0",
    s=>release(s).pay[1].cost_cents=null,s=>release(s).pay[0].known_component_cents="0",
    s=>release(s).pay[0].components.start="301",s=>release(s).pay[0].components.duty="missing_rate",
    s=>release(s).pay[0].components["activity:operating"]="overflow",
    s=>delete release(s,1).pay[1].components["activity:securement"],
    s=>{s.commits.pop();s.events--;s.frontier=s.commits.at(-1).key},
    s=>{s.commits.splice(16,1);s.events--},
    s=>{s.commits.splice(0,1);s.events--},
    s=>{s.schema="frr.train-sheet/v1";delete s.crew_pay;delete s.crew_card_digest},
  ]
  for(const mutate of bad)assert.throws(()=>parse(JSON.stringify(variant(mutate))),String(mutate))
  const raw=JSON.stringify(pair.protected)
  assert.throws(()=>parse(raw.replace('"start_cents":"300"', '"start_cents":"400","start_cents":"300"')),/original field/)
  assert.throws(()=>parse(raw.replace('"count":2','"count":2.0000000000000001')),/original field/)
  console.log(bad.length+2,"malformed duty exports refused")
}

if(!process.argv.includes("--browser")){
  timeline()
  prefixes()
  auditCases()
  edgeCases()
  corruptions()
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:1050},offline:true,reducedMotion:"reduce"})
    page.setDefaultTimeout(90000)
    const errors=[]
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    const file=join(process.env.FRR_TWIN,"index.html")
    const url=pathToFileURL(file).href+"#sheet"
    await page.goto(process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#sheet":url)
    await page.waitForURL(url)
    const el=id=>page.locator("#"+id),text=id=>el(id).textContent(),click=id=>el(id).click()
    const goto=i=>el("sheetJump").selectOption(String(i))
    const key=async k=>{await el("sheetPosition").focus();await page.keyboard.press(k)}
    const snap=async name=>{
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),await page.screenshot(),{flag:"wx"})
    }
    const save=async expected=>{
      const event=page.waitForEvent("download")
      await click("sheetSave")
      const file=await event,chunks=[]
      assert.equal(file.suggestedFilename(),filename(validate(expected)))
      for await(const chunk of await file.createReadStream())chunks.push(chunk)
      const bytes=Buffer.concat(chunks)
      assert.deepEqual(parse(bytes.toString()).source,expected)
      if(process.env.FRR_SHOTS&&(expected===pair.protected||expected===pair.control)){
        fs.writeFileSync(join(process.env.FRR_SHOTS,file.suggestedFilename()),bytes,{flag:"wx"})
      }
    }
    const open=async (sheet,match)=>{
      await el("sheetFile").setInputFiles({name:"duty.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(sheet))})
      await el(match?"sheetStatus":"sheetError").filter({hasText:match??/refused/}).waitFor()
    }
    async function layout(width,height){
      await page.setViewportSize({width,height})
      await el("sheet").evaluate(e=>{e.scrollTop=0})
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))))
      assert.equal(await el("sheet").evaluate(e=>e.scrollWidth-e.clientWidth),0)
      assert.ok(await el("sheetPlot").evaluate(e=>[...e.querySelectorAll("text")].every(t=>{
        const b=t.getBBox()
        return b.x>=-1&&b.x+b.width<=e.viewBox.baseVal.width+1
      })))
      assert.deepEqual(errors,[])
    }
    assert.equal(await text("edition"),edition)
    await el("sheet").waitFor()
    assert.equal(await el("sheetCrew").getAttribute("aria-pressed"),"true")
    assert.ok((await text("sheetStatus")).endsWith("v2 · Rates "+pair.protected.crew_pay.digest.slice(0,12)))
    assert.match(await text("sheetText"),/24 min 9.901 s/)
    assert.match(await text("dutyPay"),/Pending release/)
    await click("sheetTrack")
    assert.ok(await el("dutySummary").isHidden())
    await el("sheetCrew").focus()
    await page.keyboard.press("Enter")
    await click("showChart")
    await layout(1440,1050)
    assert.equal(await text("sheetCount"),"67 / 67")
    assert.equal(await text("dutyStatus"),"0 open · 4 released")
    assert.equal(await text("dutyPay"),"$319.97")
    assert.match(await text("sheetComparison"),/adds 5 min.*00:51:56.122.*00:56:56.122.*339,285.*20 min.*303.97.*319.97.*16.00/)
    assert.match(await text("dutyEast"),/147.91.*101.*83.52.*102.*64.39/)
    assert.match(await text("dutyWest"),/172.06.*201.*97.32.*202.*74.74/)
    assert.equal(await el("sheetPlot").locator("[data-duty]").count(),10)
    await snap("crew-release")
    await save(pair.protected)
    await click("sheetBase")
    assert.equal(await text("dutyPay"),"$303.97")
    assert.equal(await text("sheetCount"),"61 / 61")
    await save(pair.control)
    await click("sheetWork")
    await key("Home")
    assert.match(await text("dutyStatus"),/4 unreported/)
    assert.equal(await text("dutyPay"),"No reports yet")
    assert.doesNotMatch(await text("sheetComparison"),/319.97|303.97|16.00/)
    await page.keyboard.press("ArrowRight")
    assert.match(await text("dutyStatus"),/2 open.*2 unreported/)
    assert.match(await text("dutyPay"),/Pending release/)
    assert.match(await text("dutyEast"),/open since −00:15:00.000/)
    await goto(14)
    assert.match(await text("sheetTitle"),/Work 17 · Released/)
    assert.equal(await text("dutyTime"),"0.000 s")
    for(const i of [15,16,17,18]){
      await key("ArrowRight")
      assert.equal(await text("sheetCount"),i+" / 67")
      assert.equal(await text("sheetClock"),"00:05:00.000")
      assert.equal(await text("dutyTime"),i<17?"0.000 s":i===17?"40 min":"80 min")
    }
    assert.match(await text("sheetPhase"),/Phase 6 · Crew/)
    await click("sheetBase")
    assert.match(await text("sheetTitle"),/West · Operating/)
    assert.equal(await text("sheetClock"),"00:00:00.000")
    await click("sheetWork")
    await el("dutyJumps").getByRole("button",{name:"Rear clear",exact:true}).click()
    assert.match(await text("sheetTitle"),/East rear clears/)
    assert.match(await text("dutyEast"),/Operating open/)
    const time=await text("sheetClock")
    await key("ArrowRight")
    assert.equal(await text("sheetClock"),time)
    assert.match(await text("dutyEast"),/Securement open/)
    assert.equal(await text("dutyPay"),"Pending release")
    await snap("crew-clear")
    await el("dutyJumps").getByRole("button",{name:"Release",exact:true}).click()
    assert.equal(await text("dutyPay"),"$147.91 released · partial")
    await key("End")
    await el("dutyEast").locator("summary").click()
    await el("dutyEast").getByRole("button",{name:/Securement/}).click()
    assert.match(await text("sheetTitle"),/Handover/)
    assert.match(await page.evaluate(()=>document.activeElement.textContent),/Securement/)
    await key("End")
    await layout(390,844)
    await snap("crew-phone")
    await el("dutyWest").locator("summary").click()
    await el("dutyLedger").scrollIntoViewIfNeeded()
    await snap("crew-phone-costs")
    await layout(320,740)
    await layout(768,980)
    await layout(390,844)
    await el("sheetPlot").locator('[data-duty="operating"]').first().click()
    assert.match(await text("sheetTitle"),/East · Operating/)
    await open(gap(),/Local file/)
    await el("dutyPay").filter({hasText:/245.23 known · 1 gap/}).waitFor()
    assert.match(await text("dutyWest"),/No employee rate/)
    assert.doesNotMatch(await text("sheetComparison"),/319.97|20 min/)
    await open(unpriced(),/Local file/)
    await el("dutyPay").filter({hasText:"No rate card"}).waitFor()
    await save(unpriced())
    await open(free(),/Local file/)
    await el("dutyPay").filter({hasText:"$0.00"}).waitFor()
    await open(variant(s=>{release(s).pay[0].cost_cents="99"}))
    assert.equal(await text("dutyPay"),"$0.00")
    await save(free())
    await open(withAlarm(),/Local file.*68 commits/)
    await el("dutyJumps").getByRole("button",{name:"Duty check",exact:true}).click()
    assert.equal(await text("sheetClock"),"−00:13:19.999")
    assert.match(await text("sheetText"),/1 with violations/)
    assert.equal(await text("dutyPay"),"Pending release")
    assert.equal(await text("dutyTime"),"0.000 s")
    const cuts=[0,1,2,14,16,17,18,lastClear(held,0).i,point("securement"),point("released"),66]
    if(native.length)for(const i of cuts){
      const m=native.find(c=>c.source.input_digest===held.source.input_digest&&c.events.length===i)
      assert.ok(m)
      await open(m.source,new RegExp("Local file.* · "+i+" commits"))
      assert.equal(await text("sheetCount"),i+" / "+i)
      assert.ok(await el("sheetNext").isDisabled())
      assert.doesNotMatch(await text("dutySummary"),/319.97/)
      assert.doesNotMatch(await text("dutyLedger"),/97.32|74.74/)
      if(i===16)await snap("crew-paused")
    }
    await open(require("../../fixtures/shortline/train-sheet-example.json").protected,/Local file.*57 commits/)
    assert.match(await text("sheetStatus"),/v1 · Track only$/)
    assert.ok(await el("dutyLedger").isHidden())
    await click("sheetCrew")
    await page.keyboard.press("Escape")
    await el("sheet").waitFor({state:"hidden"})
    await page.waitForFunction(require("./stage_ready.cjs"))
    assert.deepEqual(errors,[])
    console.log("Offline crew sheets",edition,"1440, 768, 390, 320 px, keyboard + chart, native imports",native.length?cuts.length:0,"legacy and price errors, no network")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
