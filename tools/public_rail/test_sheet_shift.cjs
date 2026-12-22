// Independent event integration for the two crew clocks. The altered pay
// inputs here exercise the reader only. No synthetic replay is a Rust result.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const sheet=require("./sheet.js")
const line=require("./sheet_line.js")
const {shift,component}=require("./sheet_shift.js")
const pair=require("../../fixtures/shortline/crew-sheet-example.json")
const original=require("../../fixtures/shortline/train-sheet-example.json")
const kinds=["other_mandatory_service","operating","securement","administrative_handover","start"]
const prepare=src=>line.prepare(sheet.validate(src))
const project=(p,i,j,t)=>shift(p,line.project(p,i,t),j)
const rate=(p,id)=>p.model.duties.rates.get(id)
function integrate(s,i,t,j){
  const train=s.trains[j]
  const ms={other_mandatory_service:0n,rolling:0n,waiting:0n,tail:0n,securement:0n,administrative_handover:0n}
  let phase=null,started=null,released=null,at
  for(let k=0;k<i;k++){
    const {key,action:a}=s.commits[k]
    if(a.train!==train.train)continue
    const next=BigInt(key.t)
    if(phase)ms[phase]+=next-at
    at=next
    if(a.kind==="crew"&&a.stage!=="audit"){
      started??=at
      if(a.stage==="released"){released=at;phase=null}
      else phase=a.stage==="operating"?"rolling":a.stage
    }else if(a.kind==="enter")phase="rolling"
    else if(a.kind==="head_exit")phase=a.step+1===train.route.length?"tail":"waiting"
  }
  if(phase)ms[phase]+=t-at
  return {ms,started,released}
}
function check(p,i,t,count){
  const v=line.project(p,i,t)
  for(const j of [0,1]){
    const row=shift(p,v,j),ref=integrate(p.model.source,i,v.t,j)
    assert.deepEqual(row.parts,ref.ms,"time allocation at "+i+" for "+j)
    assert.equal(row.start,ref.started)
    assert.equal(row.release,ref.released)
    assert.equal(row.elapsed,(ref.released??v.t)-(ref.started??v.t))
    assert.equal(row.open+row.duty.time,row.elapsed)
    for(const employee of row.duty.people){
      for(const kind of kinds){
        const charge=component(row,employee,rate(p,employee.id),kind)
        if(charge.row){
          assert.ok(charge.row.opened<=i)
          if(charge.row.closed)assert.ok(charge.row.closed<=i)
        }
        if(!row.duty.release){
          assert.equal(charge.cents,null)
          assert.equal(charge.whole,undefined)
        }else{
          const key=kind==="start"?kind:"activity:"+kind
          const pay=p.model.source.commits[row.duty.release-1].action.pay.find(a=>a.employee===employee.id)
          assert.equal(charge.cents,BigInt(pay.components[key]))
          if(kind!=="start"){
            const numerator=BigInt(rate(p,employee.id).cents_per_hour[kind])*charge.row.ms
            assert.equal(3600000n*charge.whole+charge.remaining,numerator)
            assert.equal(charge.cents,(numerator+1800000n-(numerator%7200000n===1800000n?1n:0n))/3600000n)
          }
          count.posted++
        }
      }
    }
    count.shifts++
  }
}
function example(v){
  const p=prepare(v)
  const count={shifts:0,posted:0}
  for(let i=0;i<=v.events;i++){
    check(p,i,undefined,count)
    if(!i||i===v.events)continue
    const current=BigInt(v.commits[i-1].key.t),next=BigInt(v.commits[i].key.t)
    for(const t of new Set([current+1n,current+(next-current)/2n,next-1n])){
      if(current<t&&t<next)check(p,i,t,count)
    }
  }
  const east=project(p,v.events,0),west=project(p,v.events,1)
  const hold=west.stopped[0]
  assert.equal(west.stopped.length,1)
  assert.deepEqual([hold.unit,hold.ms,east.stopped.length],[7,1436713n,0])
  assert.deepEqual([east.parts.rolling,west.parts.rolling],[2405196n,1666221n])
  assert.deepEqual([east.parts.tail,west.parts.tail],[20939n,13188n])
  assert.deepEqual([east.running,west.running],[2426135n,3116122n])
  assert.deepEqual(project(p,hold.start,1).stopped,[])
  assert.deepEqual(project(p,hold.start,1,p.model.events[hold.start-1].t+1n).stopped,
    [{unit:7,ms:1n,start:hold.start,end:null}])
  assert.equal(project(p,hold.end-1,1).stopped[0].end,null)
  assert.equal(project(p,hold.end,1).stopped[0].end,hold.end)
  const post=component(east,east.duty.people[0],rate(p,"101"),"operating")
  assert.deepEqual([post.whole,post.remaining,post.cents],[4852n,972000n,4852n])
  const pre=project(p,east.duty.release-1,0)
  assert.equal(component(pre,pre.duty.people[0],rate(p,"101"),"operating").state,"pending")
  console.log(v.events,"commits",count.shifts,"crew observations",count.posted,"released component readings, same-tick and interior times")
}
function local(caseName){
  const s=structuredClone(pair.protected)
  const release=s.commits.filter(c=>c.action.stage==="released"&&c.action.kind==="crew")
  const r=s.crew_pay.rates[0],e=release[0].action.pay[0]
  r.id="Reader example"
  if(caseName==="none"){
    s.crew_pay=null
    for(const c of release)c.action.pay=[]
  }else if(caseName==="employee"){
    s.crew_pay.rates.shift()
    Object.assign(e,{cost_cents:null,known_component_cents:"0",components:{duty:"missing_rate"}})
  }else if(caseName==="fee"){
    r.start_cents="18446744073709551615"
    e.components.start="overflow"
    Object.assign(e,{cost_cents:null,known_component_cents:"8052"})
  }else if(caseName==="activity"){
    delete r.cents_per_hour.securement
    e.components["activity:securement"]="missing_activity_rate"
    Object.assign(e,{cost_cents:null,known_component_cents:"7352"})
  }else if(caseName==="tie"){
    r.cents_per_hour.securement="3"
    delete e.components["activity:securement"]
    e.known_component_cents=e.cost_cents="7352"
  }else throw Error("Unknown importer test")
  return s
}
function edgeCases(){
  for(const [name,kind,state] of [["none","start","unpriced"],["employee","operating","missing_rate"],
    ["activity","securement","missing_activity_rate"],["fee","start","overflow"],["tie","securement","zero"]]){
    const p=prepare(local(name)),row=project(p,p.model.events.length,0)
    const c=component(row,row.duty.people[0],rate(p,"101"),kind)
    assert.equal(c.state,state)
    assert.equal(c.cents,name==="tie"?0n:null)
    if(name==="tie")assert.equal(c.remaining,1800000n)
  }
  assert.equal(project(prepare(original.control),0,1),null)
  console.log("Track only, no rates, missing employee, missing stage, overflow and an omitted half-cent rounded to zero")
}
example(pair.control)
example(pair.protected)
edgeCases()
if(process.env.FRR_DUTY_SHEETS){
  const native=fs.readFileSync(process.env.FRR_DUTY_SHEETS,"utf8").trimEnd().split("\n").map(sheet.parse)
  const count={shifts:0,posted:0},cuts=new Set()
  for(const m of native){
    check(line.prepare(m),m.events.length,undefined,count)
    if(m.source.input_digest===pair.protected.input_digest)cuts.add(m.events.length)
  }
  assert.equal(cuts.size,68)
  console.log(count.shifts,"native endpoint observations, including every seed-42 protected prefix")
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({offline:true,hasTouch:true,viewport:{width:1450,height:1100}})
    const errors=[]
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#sheet"
    await page.goto(process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#sheet":url)
    await page.waitForURL(url)
    const el=id=>page.locator("#"+id),click=id=>el(id).click(),text=id=>el(id).textContent()
    const choose=(id,value)=>el(id).selectOption(String(value)),jump=i=>choose("sheetJump",i)
    const check=async(id,want)=>assert.equal(await text(id),want,id)
    async function snap(width){
      await page.setViewportSize({width,height:width===1450?1100:896})
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))))
      for(const id of ["sheet","shiftPanel","shiftReceipt","linePanel"]){
        assert.equal(await el(id).evaluate(e=>e.scrollWidth-e.clientWidth),0,id+" at "+width)
      }
      if(process.env.FRR_SHOTS){
        const save=(suffix,bytes)=>fs.writeFileSync(join(process.env.FRR_SHOTS,"shift-"+width+suffix+".png"),bytes,{flag:"wx"})
        if(width>=768)save("",await el("shiftPanel").screenshot())
        else{
          // The panel is taller than a phone. Keep both visible viewports
          // so the image cannot include the obscured page below the dialog.
          await el("shiftPanel").evaluate(e=>e.scrollIntoView({block:"start"}))
          save("",await page.screenshot())
          await el("shiftStop").evaluate(e=>e.scrollIntoView({block:"end"}))
          save("-pay",await page.screenshot())
        }
      }
      assert.deepEqual(errors,[])
    }
    await el("showShift").tap()
    await el("shiftPanel").waitFor()
    assert.equal(await el("lineTwin").isHidden(),true)
    assert.equal(await el("shiftPerson").inputValue(),"2")
    await check("shiftAmount","Activity open")
    assert.doesNotMatch(await text("shiftReceipt"),/\$/)
    await jump(1)
    await check("shiftWest","Not reported")
    await check("shiftAmount","Awaiting report")
    await jump(16)
    await choose("shiftKind","other_mandatory_service")
    await check("shiftAmount","Activity open")
    await check("shiftWest","20 min")
    await check("dutyTime","0.000 s")
    await jump(17)
    await check("shiftAmount","Activity open")
    await choose("shiftPerson",0)
    await check("shiftAmount","Awaiting release")
    await check("dutyTime","40 min")
    await click("shiftTo")
    await check("sheetCount","17 / 67")
    await click("lineEnd")
    await check("shiftAmount","$18.00")
    await choose("shiftKind","operating")
    await check("shiftAmount","$48.52")
    assert.match(await text("shiftMath"),/2,426,135 ms × 7,200 cents\/h ÷ 3,600,000 ms\/h/)
    assert.match(await text("shiftMath"),/4,852 whole cents \+ 972,000\/3,600,000/)
    assert.match(await text("shiftPayNote"),/83\.52/)
    await check("shiftWestRunning","51 min 56.122 s")
    await check("shiftEastRunning","40 min 26.135 s")
    assert.match(await text("shiftParts"),/23 min 56.713 s/)
    await snap(1450)
    await click("shiftEarned")
    await check("dutyPay","$147.91 released · partial")
    await choose("shiftPerson",2)
    // At East's release (#65), West has closed operating (#64)
    // but the following securement is still open.
    await check("sheetCount","65 / 67")
    await check("shiftTo","Closed #64 · 00:56:56.122")
    await check("shiftAmount","Awaiting release")
    await choose("shiftKind","securement")
    await check("shiftAmount","Activity open")
    await click("lineEnd")
    await choose("shiftKind","start")
    await check("shiftAmount","$3.00")
    await choose("shiftPerson",3)
    await check("shiftAmount","$2.00")
    await choose("shiftKind","operating")
    await check("shiftAmount","$46.74")
    await snap(768)
    await snap(390)
    await snap(320)
    await click("shiftIn")
    await check("sheetCount","44 / 67")
    await click("shiftOut")
    await check("sheetCount","28 / 67")
    assert.ok(await el("shiftStop").isHidden())
    await jump(43)
    assert.match(await text("shiftAt"),/still waiting/)
    assert.ok(await el("shiftIn").isHidden())
    await el("sheetPosition").focus()
    await page.keyboard.press("ArrowRight")
    assert.ok(await el("shiftIn").isVisible())
    await click("shiftFrom")
    await check("sheetCount","18 / 67")
    await choose("lineSpeed","900")
    await click("linePlay")
    await el("linePlay").filter({hasText:"Replay"}).waitFor({timeout:20000})
    await check("sheetCount","67 / 67")
    await check("shiftWest","86 min 56.122 s")
    await check("shiftEast","75 min 26.135 s")
    await click("sheetBase")
    await check("shiftAmount","$46.74")
    await check("shiftWest","81 min 56.122 s")
    await choose("shiftPerson",0)
    await choose("shiftKind","securement")
    for(const [name,want] of [["none","No rate card"],["employee","No employee rate"],["activity","No activity rate"],
      ["tie","$0.00"],["fee","Outside ledger range"]]){
      if(name==="fee")await choose("shiftKind","start")
      await el("sheetFile").setInputFiles({name:name+".json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(local(name)))})
      await el("shiftAmount").filter({hasText:want}).waitFor({timeout:5000})
      await check("shiftAmount",want)
      if(name==="tie")assert.match(await text("shiftMath"),/exact half-cent tie.*No charge line/)
      if(name==="activity")assert.match(await text("shiftPayNote"),/73\.52 known.*incomplete/)
    }
    await click("sheetTrack")
    assert.ok(await el("showShift").isHidden())
    assert.ok(await el("shiftPanel").isHidden())
    await click("sheetCrew")
    await click("showShift")
    await click("lineEnd")
    await check("dutyPay","$319.97")
    assert.deepEqual(errors,[])
    console.log("Shift clock · four widths, four employees, jumps, release, same-tick open intervals, live playback and five constructed price cases")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
