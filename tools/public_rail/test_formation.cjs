// BDX-0091. FRR_TWIN must name an actual built Mojave directory.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {arrange,comparison,edition}=require("./formation.js")
const {simulate,compareForce,defaults}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {pound}=require("./traction.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)
const origin=60889,train={engines:3,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
const power={mid:1,rear:1,after:9,delay_s:1,loading:0,changes:[[4,0],[6,-.5]]}
function run(plan=power,overrides={},audit,p=train,start=origin){
  return simulate(route,evaluate(route,engine,car,p),engine,car,p,start,{coupling:{},power:plan,...overrides},audit)
}
function near(v,w,t,name){
  if(!(Math.abs(v-w)<=t))assert.fail(name+" "+v+" vs "+w+" ± "+t)
}

function formation(){
  let count=0
  for(let engines=1;engines<=6;engines++)for(const cars of [1,2,17,60]){
    for(let mid=0;mid<(cars===1?1:engines);mid++)for(let rear=0;rear<engines-mid;rear++){
      for(const loading of (cars===1?[0]:[-1,0,1])){
        const after=mid?Math.ceil(cars/2):0
        const {units,order}=arrange(engine,car,{...train,engines,cars},{...defaults,coupling:{},
          power:{mid,after,rear,loading}})
        assert.equal(units.length,engines)
        assert.equal(order.length,cars+engines)
        const head=engines-mid-rear
        const expect="h".repeat(head)+"f".repeat(after)+"m".repeat(mid)+"f".repeat(cars-after)+"r".repeat(rear)
        assert.equal(order.map(b=>b.group[0]).join(""),expect)
        let distance=0,load=0,i=0,j=0
        for(const [slot,b] of order.entries()){
          near(b.offset,distance,1e-9,"body offset")
          if(b.unit===null){
            assert.equal(b.car,j++)
            assert.ok(0<=b.load&&b.load<=1)
            load+=b.load
            distance+=car.size.length
          }else{
            assert.equal(units[i].slot,slot)
            assert.equal(b.unit,i++)
            distance+=engine.pulling_m
          }
        }
        near(load,.8*cars,1e-10,"preserved cargo")
        count++
      }
    }
  }
  for(const delta of [{mid:-1},{mid:2},{after:0},{after:18},{rear:.5},{loading:2},
    {mid:0,after:0,rear:0,delay_s:1},{delay_s:.0001},{changes:[[1,.5],[1,0]]},
    {changes:[[NaN,.1]]},{changes:[[12,0]]},{changes:[[2,2]]}]){
    assert.throws(()=>run({...power,...delta}),RangeError)
  }
  assert.throws(()=>run(power,{coupling:null}),RangeError)
  console.log("formation ·",count,"legal layouts plus invalid assignments and command timing")
}

function commands(){
  const t=run()
  assert.equal(t.edition,edition)
  for(const [j,lag] of [0,1,1].entries()){
    const schedule=t.order.find(b=>b.unit===j).command_edges
    assert.deepEqual(schedule,[[lag,1],[4+lag,0],[6+lag,-.5]])
    const at=s=>t.frames[Math.round(s*50)]
    for(const [edge,command] of schedule){
      const before=at(edge),after=at(edge+.02)
      assert.equal(after.units[j].command,command)
      if(edge>0)assert.notEqual(before.units[j].command,command)
      const torque=f=>f.axles[j*6].axle_Nm
      if(command===1){
        assert.equal(torque(before),0)
        assert.ok(torque(after)>0&&torque(after)<torque(at(edge+.5)))
      }
      if(command===0)assert.ok(torque(before)>torque(after)&&torque(after)>0)
      if(command<0)assert.ok(torque(at(edge+.5))<torque(after)&&torque(after)<0)
    }
  }
  const record={schema:"frr.coupler-observations/v1",unit_id:"synthetic",source:"test",
    engines:3,cars:18,positive:"draft",time_zero:"command",link:10,
    rows:[{start_s:0,end_s:.1,mean_force_N:0},{start_s:1,end_s:2,mean_force_N:0}]}
  for(const powered_slots of [undefined,[1,2,3],[1,21,11]]){
    assert.throws(()=>compareForce(t,{...record,powered_slots}),/powered_slots/)
  }
  const compared=compareForce(t,{...record,powered_slots:[1,11,21]},check=>run(power,{},check))
  assert.equal(compared.independent_validation,null)
  assert.ok(Math.abs(compared.rows[1].modeled_N)>10000)
  console.log("commands · six delayed edges, motor lag and sensor placement")
  return t
}

function response(active){
  const prev=Array(21).fill(train.mph*.44704),dist=Array(21).fill(0)
  const grades=route.grades.filter(([s])=>s<61000).reverse()
  const observed=new Set(),slots=[0,10,20]
  let n=0,worst=0
  const changing=run({...power,loading:-1},{},({units,chain,dt,wheels,ledger})=>{
    for(const [i,b] of chain.bodies.entries()){
      const j=slots.indexOf(i)
      const grade=grades.find(([s])=>s<=60200+dist[i]-b.offset-b.length/2)[1]
      observed.add(grade)
      const drag=9.80665*(grade+.002)/Math.hypot(1,grade)*b.kg
      near(b.drag,drag,1e-7,"local grade")
      let pull=0
      if(j>=0){
        assert.equal(units[j].body,b)
        for(let k=0;k<6;k++){
          const w=wheels[6*j+k]
          assert.equal(w.unit,units[j])
          pull+=w.f
        }
      }
      const links=chain.links
      const net=pull-drag+(links[i-1]?.force??0)-(links[i]?.force??0)
      near(b.kg*(b.v-prev[i]),net*dt,1e-8,"impulse at actual slot "+i)
      prev[i]=b.v
      dist[i]=b.distance
    }
    worst=Math.max(worst,Math.abs(ledger.residual_J))
    n++
  },train,60200)
  assert.equal(n,48000)
  assert.ok(worst<.001&&observed.size>=3)
  const load=changing.order.filter(b=>b.unit===null).map(b=>b.load)
  near(load[0],.6,1e-12,"leading car load")
  near(load.at(-1),1,1e-12,"last car load")
  near(changing.order[10].kg,engine.nominal_lb*pound,1e-8,"powered mass")
  near(changing.mass_kg,active.mass_kg,1e-6,"unchanged total")
  for(const f of changing.frames){
    for(const [i,slot] of slots.entries()){
      assert.equal(f.units[i].speed_mps,f.vehicles.speed_mps[slot])
      const a=f.axles[6*i]
      near(a.slip_mps,a.omega_rad_s*changing.geometry.radius_m-f.units[i].speed_mps,1e-10,"slip")
    }
  }
  const fine=run(power,{dt_s:.000125})
  near(fine.frames.at(-1).speed_mps,active.frames.at(-1).speed_mps,.005,"speed refinement")
  for(const k of ["draft_N","buff_N"])near(fine.coupling.peak[k]/active.coupling.peak[k],1,.003,"peak refinement")
  const scores=comparison(active,x=>run(x))
  assert.equal(scores.matched,true)
  assert.deepEqual(scores.cases.map(c=>c.id),["head","sync","selected"])
  assert.ok(scores.cases.every(c=>c.history.length===601&&c.brake_J>0&&c.drive_J>0))
  assert.ok(scores.selected_minus_head.draft_N<0&&scores.selected_minus_head.buff_N<0)
  const late=run({...power,delay_s:4})
  const refined=run({...power,delay_s:4},{dt_s:.000125})
  assert.ok(late.coupling.peak.buff_N>scores.cases[0].peak.buff_N)
  near(refined.coupling.peak.buff_N/late.coupling.peak.buff_N,1,.003,"late brake refinement")
  assert.ok(late.frames.at(-1).brake_J<scores.cases[0].brake_J)
  console.log("4 s delay · nominal and half-step buff",late.coupling.peak.buff_N,refined.coupling.peak.buff_N)
  const long=x=>run(x,{},null,{...train,cars:30})
  const stopped=comparison(long({...power,after:15}),long)
  assert.equal(stopped.matched,false)
  assert.equal(stopped.cases[0].reason,"Draft gear travel exceeded")
  assert.equal(stopped.selected_minus_head,null)
  console.log("response ·",n,"steps",observed.size,"grades",worst,"J, refined peaks",fine.coupling.peak,
    "head limit",stopped.cases[0].integrated_s,"s")
  console.table(scores.cases.map(c=>[c.id,c.peak.draft_N,c.peak.buff_N,c.speed_mps,c.drive_J,c.brake_J]))
}

// A matched experiment grid. Each reference is reused only across delays.
// Record all cases, including trips that stop before the prescribed horizon.
function sweep(){
  const columns=["head","sync","selected"]
  const measures=["draft_N","buff_N","draft_link","buff_link","draft_s","buff_s",
    "speed_mps","tail_mps","peak_slip_mps","drive_J","brake_J","integrated_s","last_sample_s","reason"]
  const rows=[]
  function cell(c){
    return measures.map(key=>c.peak[key]??c[key]??"")
  }
  for(const start of [60200,60889])for(const slack_m of [0,.012,.025]){
    for(const loading of [-1,0,1])for(const program of ["cycle","reapply"]){
      const changes=program==="cycle"?power.changes:[[3,0],[6,.5]]
      const plan={...power,loading,changes}
      const solve=x=>run(x,{coupling:{slack_m}},null,train,start)
      const head=solve({...plan,mid:0,after:0,rear:0,delay_s:0})
      const sync=solve({...plan,delay_s:0})
      for(const delay_s of [.25,1,4]){
        const active=solve({...plan,delay_s})
        const result=comparison(active,request=>{
          const ref=request.mid?sync:head
          assert.deepEqual(request,ref.input.power)
          return ref
        })
        for(const t of [head,sync,active]){
          near(t.mass_kg,head.mass_kg,1e-6,"same mass")
          assert.equal(t.origin_m,start)
          assert.equal(t.coupling.slack_m,slack_m)
          assert.ok(Math.abs(t.frames.at(-1).residual_J)<.001)
          assert.deepEqual(t.order.filter(b=>b.unit===null).map(b=>b.load),
            head.order.filter(b=>b.unit===null).map(b=>b.load))
        }
        assert.equal(result.matched,result.selected_minus_head!==null)
        rows.push({inputs:[start,slack_m,loading,program,delay_s],...result})
      }
    }
    console.log("sweep ·",start,"m",slack_m,"m slack",rows.length,"cells so far")
  }
  assert.equal(rows.length,108)
  const completed=rows.filter(r=>r.matched)
  console.log("Complete",completed.length,"of",rows.length)
  for(const [i,name] of columns.slice(0,2).entries()){
    for(const key of ["draft_N","buff_N","speed_mps","brake_J"]){
      const value=c=>c.peak[key]??c[key]
      const diffs=completed.map(r=>value(r.cases[2])-value(r.cases[i]))
      const worst=Math.max(...diffs)
      console.log("Selected minus",name,key,"lower",diffs.filter(d=>d<0).length,
        "range",Math.min(...diffs),worst,"maximum at",completed[diffs.indexOf(worst)]?.inputs)
    }
  }
  if(process.env.FRR_SHOTS){
    const header=["origin_m","slack_m","loading","program","delay_s","matched",
      ...columns.flatMap(id=>measures.map(key=>id+"_"+key))]
    const lines=[header,...rows.map(r=>[...r.inputs,r.matched,...r.cases.flatMap(cell)])]
    for(const line of lines)assert.equal(line.length,header.length)
    const csv=lines.map(row=>row.map(v=>typeof v==="string"?'"'+v.replaceAll('"','""')+'"':v).join(",")).join("\n")
    fs.writeFileSync(join(process.env.FRR_SHOTS,"placement.csv"),csv+"\n",{flag:"wx"})
  }
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:1000},offline:true})
    const errors=[]
    page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    page.setDefaultTimeout(90000)
    const el=id=>page.locator("#"+id),canvas=page.locator("#stage canvas")
    async function ready(){
      await page.waitForFunction(()=>["true","failed"].includes(document.querySelector("#stage canvas")?.dataset.ready))
      assert.deepEqual(errors,[])
      assert.equal(await canvas.getAttribute("data-ready"),"true")
      assert.equal(await canvas.getAttribute("data-poses"),"FrankenThreeD Wasm")
    }
    const save=(name,data)=>{
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name),data,{flag:"wx"})
    }
    async function download(keep=false){
      const event=page.waitForEvent("download")
      await el("saveTrace").click()
      const stream=await(await event).createReadStream(),chunks=[]
      for await(const part of stream)chunks.push(part)
      const bytes=Buffer.concat(chunks)
      if(keep)save("distributed.json",bytes)
      return JSON.parse(bytes)
    }
    const url=pathToFileURL(file).href
    const {FRR_LAUNCH,FRR_BOOKMARK}=process.env
    await page.goto(FRR_LAUNCH?pathToFileURL(FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    assert.equal(await el("consist").locator("button").count(),21)
    assert.equal(await el("consist").locator(".unit").count(),3)
    await el("comparePower").click()
    assert.match(await el("placement").textContent(),/Matched 12 s trials/)
    const actual=await download(true)
    assert.equal(actual.build_id,await el("edition").getAttribute("data-build"))
    assert.match(actual.build_id,/^[0-9a-f]{64}$/)
    assert.equal(actual.edition,edition)
    assert.equal(actual.edition_mode,read("relief").standalone?"standalone":"archive")
    assert.deepEqual(actual.input.power,power)
    const expected=run(),cases=comparison(expected,x=>run(x)).cases
    assert.deepEqual(actual.order,expected.order)
    assert.equal(actual.placement_comparison.cases.length,3)
    for(const [i,c] of actual.placement_comparison.cases.entries()){
      const ref=cases[i]
      assert.equal(c.id,ref.id)
      assert.equal(c.history.length,601)
      for(const k of ["draft_N","buff_N"])near(c.peak[k],ref.peak[k],.01,"browser peak "+k)
      for(const k of ["drive_J","brake_J","speed_mps","tail_mps"])near(c[k],ref[k],1e-5,"browser "+k)
    }
    const num=(x,n)=>x.toLocaleString("en-US",{maximumFractionDigits:n})
    async function inspect(j,slot,group){
      await el("unitKeys").locator("button").nth(j).click()
      await ready()
      const i=Number(await el("timeStep").inputValue()),f=actual.frames[i],u=f.units[j]
      assert.equal(await el("lens").inputValue(),"gear")
      assert.equal(await el("showUnit").inputValue(),String(j))
      assert.equal(await el("title").textContent(),"U"+(j+1)+" · "+group+" · #"+slot+" · "+num(u.rail_N/1000,1)+" kN")
      assert.equal(await el("velocity").textContent(),num(u.speed_mps/.44704,2)+" mph")
      near(u.speed_mps,expected.frames[i].vehicles.speed_mps[slot-1],1e-8,"remote velocity")
      near(u.rail_N,expected.frames[i].units[j].rail_N,.01,"remote rail force")
      assert.deepEqual(await page.locator(".axleTag:visible").allTextContents(),[0,1,2].map(k=>
        "A"+(k+1)+"  "+f.axles[6*j+k].slip_mps.toFixed(2)+" m/s"))
    }
    await inspect(1,11,"middle")
    const mid=await canvas.screenshot()
    save("middle-truck.png",await el("stage").screenshot())
    await el("lens").selectOption("unit")
    await ready()
    save("middle-unit.png",await el("stage").screenshot())
    save("power.png",await el("formation").screenshot())
    save("forces.png",await el("gearPanel").screenshot())
    await inspect(2,21,"rear")
    assert.ok(!mid.equals(await canvas.screenshot()))
    for(const k of ["draft","buff"]){
      const peak=actual.coupling.peak,n=peak[k+"_link"]
      await el(k==="draft"?"findDraft":"findBuff").click()
      await ready()
      assert.equal(await el("drawLink").inputValue(),String(n-1))
      assert.equal(await el("timeStep").inputValue(),String(Math.round(peak[k+"_s"]/.02)))
      assert.ok((await el("title").textContent()).startsWith("Link "+n+" · "))
      if(k==="draft")save("draft.png",await el("stage").screenshot())
    }
    const plot=await el("powerTrace").boundingBox()
    await el("powerTrace").click({position:{x:plot.width/2,y:plot.height/2}})
    near(Number(await el("timeStep").inputValue()),300,1,"plot seek")
    await el("delayTest").click()
    await ready()
    const late=await download()
    assert.equal(late.input.power.delay_s,4)
    assert.ok(late.placement_comparison.selected_minus_head.buff_N>0)
    assert.ok(late.placement_comparison.selected_minus_head.speed_mps>0)
    assert.ok(late.placement_comparison.selected_minus_head.brake_J<0)
    assert.match(await el("placement").textContent(),/compression \+/)
    const charts=el("placement").locator("canvas")
    assert.equal(await charts.count(),3)
    const line=await charts.last().boundingBox()
    await charts.last().click({position:{x:line.width/4,y:line.height/2}})
    near(Number(await el("timeStep").inputValue()),150,1,"matched force seek")
    save("delayed-braking.png",await el("placement").screenshot())
    await el("powerDelay").selectOption("0")
    assert.equal(await el("placement").textContent(),"")
    assert.equal((await download()).placement_comparison,undefined)
    await el("loading").selectOption("-1")
    await el("afterCar").selectOption("4")
    await el("sequence").selectOption("reapply")
    const changed=await download()
    assert.equal(changed.order[5].unit,1)
    assert.deepEqual(changed.order[5].command_edges,[[0,1],[3,0],[6,.5]])
    near(changed.order[1].load,.6,1e-12,"leading load")
    await el("demoPower").click()
    await ready()
    assert.deepEqual((await download()).input.power,power)
    await el("sequence").selectOption("reapply")
    await el("comparePower").click()
    assert.match(await el("placement").textContent(),/Draft gear travel exceeded/)
    assert.equal((await download()).placement_comparison.selected_minus_head,null)
    assert.equal(await el("placement").locator(".difference").count(),0)
    await el("demoPower").click()
    await page.setViewportSize({width:390,height:900})
    await el("comparePower").click()
    await el("formation").evaluate(e=>e.scrollIntoView({block:"center"}))
    await ready()
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("phone.png",await page.screenshot())
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href+"#coupled")
      await page.waitForURL(url+"#coupled")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
      assert.equal(await el("consist").locator(".unit").count(),2)
      assert.ok(await el("comparePower").isHidden())
    }
    assert.deepEqual(errors,[])
    console.log("browser ·",actual.edition_mode,actual.build_id,"remote wheelsets, speeds, JSON, comparison, peak seek, changed order, reset, 390 px, offline",
      FRR_LAUNCH?"via launcher":"direct",FRR_BOOKMARK?"and earlier bookmark":"")
  }finally{await b.close()}
}

if(process.argv.includes("--sweep"))sweep()
else if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else{
  formation()
  response(commands())
}
