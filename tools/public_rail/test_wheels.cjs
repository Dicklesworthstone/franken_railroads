// BDX-0093. Offline. FRR_TWIN points to a built Mojave viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {arrange,edition}=require("./formation.js")
const {simulate,defaults}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {contrast,radius,compareWheel}=require("./freight_wheels.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)

const train={engines:1,cars:6,load:.35,mph:18,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:0,rear:0,after:0,delay_s:0,loading:0,changes:[]}
const options={command:0,coupling:{},patch_mu:.004,freight:{inertia_kg_m2:220},power,air:{drop_psi:15,release:false,cutout:0}}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}

function near(x,y,eps,label){
  if(!(Math.abs(x-y)<=eps))assert.fail(label+" · "+x+" vs "+y+" ± "+eps)
}
const sum=a=>a.reduce((x,y)=>x+y,0)
function contact(){
  let ticks=0,held=0,recovered=0
  const last=Array(24).fill(train.mph*.44704/radius)
  let lastSpeed=Array(7).fill(train.mph*.44704)
  const trial=run(options,train,({dt,ledger,chain,wheels,freight})=>{
    ticks++
    const force=chain.bodies.map(b=>-b.drag)
    for(const w of wheels)force[w.unit.slot]+=w.f
    for(const [i,w] of freight.wheels.entries()){
      const previous=last[i]
      near(freight.I*(w.omega-previous),-dt*(w.torque+radius*w.f),1e-9,"wheel impulse")
      assert.ok(w.omega>=0&&Math.abs(w.torque)<=w.capacity&&Math.abs(w.f)<=w.cap+1e-7)
      if(previous===0&&w.omega===0){
        held++
        assert.ok(w.torque<w.capacity&&w.torque>0&&w.f<0)
      }
      if(previous===0&&w.omega>0)recovered++
      force[w.slot]+=w.f
      last[i]=w.omega
    }
    for(const [j,b] of chain.bodies.entries()){
      const net=force[j]+(chain.links[j-1]?.force??0)-(chain.links[j]?.force??0)
      near((b.v-lastSpeed[j])*b.kg,net*dt,1e-8,"independent body impulse")
      assert.equal(b.air_N,0)
      lastSpeed[j]=b.v
    }
    near(ledger.residual_J,0,.0001,"accepted step energy")
  })
  assert.match(trial.contact_model,/tribo/i)
  assert.equal(trial.frankensim_revision,require("./contact.json").revision)
  assert.equal(ticks,48000)
  assert.ok(held>30000&&recovered===2)
  console.log("contact ·",ticks,"accepted steps,",held,"stationary wheel intervals,",recovered,"restarts, shoe bounds and body impulses")
  return trial
}
function history(a){
  const ax=a.freight.axles
  assert.deepEqual(ax.map(w=>w.slot),Array.from({length:24},(_,j)=>1+(j>>2)))
  assert.ok(ax.slice(0,8).every((w,i)=>w.entry_s!==null&&(!i||w.entry_s>ax[i-1].entry_s)))
  assert.equal(ax[8].entry_s,null)
  const w=ax[0]
  assert.ok(w.entry_s<w.lock_s&&w.lock_s<w.exit_s&&w.exit_s<=w.restart_s)
  const f=a.frames[400],g=a.frames[450]
  assert.equal(f.freight.omega_rad_s[0],0)
  assert.ok(f.vehicles.speed_mps[1]>5)
  for(const k of ["angle_rad","shoe_J"])assert.equal(f.freight[k][0],g.freight[k][0])
  assert.ok(g.freight.contact_J[0]>f.freight.contact_J[0])
  assert.ok(a.frames.at(-1).freight.omega_rad_s[0]>8)
  const cut=run({...options,air:{cutout:1}})
  assert.ok(cut.freight.axles.slice(0,4).every(w=>w.lock_s===null&&w.shoe_J===0))
  const remote=run({...options,power:{...power,mid:1,after:2,rear:1},duration_s:2},{...train,engines:3})
  assert.deepEqual(remote.freight.axles.filter(w=>!w.axle).map(w=>w.slot),[1,2,4,5,6,7])
  for(const bad of [{freight:{inertia_kg_m2:-1}},{freight:[]},{coupling:null,power:null,air:null}])
    assert.throws(()=>run({...options,...bad}),RangeError)
  console.log("history · distinct patch arrivals, stationary phase and shoe work, cutout, powered slots and invalid geometry inputs")
}
function balance(a){
  const ax=a.freight.axles,f=a.frames.at(-1)
  for(const w of ax){
    assert.equal(w.sector_contact_J.length,72)
    assert.ok(w.sector_contact_J.every(v=>v>=0))
    assert.ok(w.slip_path_m>=w.locked_m)
    assert.ok(w.slip_path_m>=Math.abs(w.travel_m-w.rim_travel_m)-1e-8)
    near(sum(w.sector_contact_J),w.contact_J,1e-6,"sector work")
  }
  assert.ok(Math.max(...ax[0].sector_contact_J)>.2*ax[0].contact_J)
  near(sum(ax.map(w=>w.contact_J)),f.freight_heat_J,1e-5,"freight contact")
  near(sum(ax.map(w=>w.shoe_J)),f.air_brake_J,1e-5,"shoe work")
  near(sum(f.air.work_J),f.air_brake_J,1e-5,"valve totals")
  const fine=run({...options,dt_s:.000125}),end=fine.frames.at(-1)
  near(f.speed_mps,end.speed_mps,.001,"refined head speed")
  near(f.freight_heat_J,end.freight_heat_J,100,"refined contact loss")
  near(ax[0].locked_m,fine.freight.axles[0].locked_m,.01,"refined full lock travel")
  console.log("balance · sector totals, car work, half step head m/s, contact J and lock m",
    end.speed_mps,end.freight_heat_J,fine.freight.axles[0].locked_m)
}
const gauge={schema:"frr.wheel-observations/v1",unit_id:"arithmetic fixture",source:"synthetic",
  car:1,axle:1,powered_slots:[1],cars:6,time_zero:"trial_start",
  rows:[{seconds:8.01,speed_mps:5,omega_rad_s:2},{seconds:9,speed_mps:6,omega_rad_s:4}]}
function comparison(a){
  const pair=contrast(a,v=>run(v))
  assert.equal(pair.selected.locked_count,6)
  assert.equal(pair.selected.max_slip_path_m,Math.max(...a.frames.at(-1).freight.slip_path_m))
  assert.ok(pair.selected.max_slip_path_m>pair.selected.max_locked_m)
  assert.ok(Object.values(pair.difference).every(Number.isFinite))
  assert.equal(pair.uniform.locked_count,0)
  assert.ok(pair.difference.lead_mps>0&&pair.difference.shoe_J<0)
  const slow={...train,mph:5},early=run(options,slow)
  assert.ok(early.reason&&early.integrated_s>early.last_sample_s)
  assert.equal(contrast(early,v=>run(v,slow)).difference,null)
  const r=compareWheel(a,gauge)
  near(r.residuals[1].bias,-3,1e-10,"tach bias")
  near(r.residuals[1].rmse,Math.sqrt(10),1e-10,"tach RMSE")
  near(r.rolling_rmse_rad_s,Math.hypot(5/radius-2,6/radius-4)/Math.SQRT2,1e-10,"rolling RMSE")
  const v=i=>a.frames[i].vehicles.speed_mps[1]
  near(r.residuals[0].bias,((v(400)+v(401))/2-5+v(450)-6)/2,1e-10,"unaligned sensor time")
  for(const bad of [{source:" "},{time_zero:"lock"},{car:0},{axle:5},{powered_slots:[2]},{cars:7},
    {rows:gauge.rows.slice().reverse()},...[{seconds:13},{omega_rad_s:null},{speed_mps:NaN}].map(x=>
      ({rows:[gauge.rows[0],{...gauge.rows[1],...x}]}))])
    assert.throws(()=>compareWheel(a,{...gauge,...bad}),RangeError)
  console.log("comparison · uniform control, truncated forward motion, sensor interpolation, rolling null and invalid records")
}

function boundary(){
  const p={...train,engines:6,cars:60,load:1,mph:2}
  const input={...options,command:-1,freight:{inertia_kg_m2:100},
    power:{...power,mid:2,rear:2,after:21,delay_s:2}}
  const a=run(input,p)
  assert.equal(a.reason,"End of forward motion")
  near(a.integrated_s,3.5035,1e-9,"last accepted body step")
  assert.equal(a.frames.at(-1).seconds,a.last_sample_s)
  assert.ok(a.frames.every(f=>f.freight.omega_rad_s.every(v=>v>=0)))
  assert.ok(a.freight.axles.every(w=>w.lock_s===null))
  console.log("boundary · near-zero intermediate spin, 60 loaded cars, 240 wheelsets, retained",a.steps,"steps before",a.reason)
}

function limits(){
  const counts={full:0,body:0,gear:0}
  for(const mph of [2,18,60])for(const [cars,engines] of [[1,1],[60,6]])for(const inertia of [100,500]){
    const p={...train,cars,engines,mph,load:mph===18?0:1}
    const input={...options,command:mph===60?1:-1,freight:{inertia_kg_m2:inertia},
      power:engines===1?power:{...power,mid:2,rear:2,after:21,delay_s:2}}
    const a=run(input,p)
    const worst=Math.max(...a.frames.map(f=>Math.abs(f.residual_J)))
    console.log("limits ·",cars,engines,mph,inertia,a.reason,a.integrated_s,worst)
    assert.ok(worst<.01&&a.frames.every(f=>f.freight.omega_rad_s.every(v=>v>=0)))
    if(!a.reason)counts.full++
    else if(a.reason==="End of forward motion")counts.body++
    else if(a.reason==="Draft gear travel exceeded")counts.gear++
    else assert.fail(a.reason)
  }
  assert.deepEqual(counts,{full:5,body:6,gear:1})
}

// Predeclared 36 pairs. Preserve early stops, never difference unlike horizons.
function sweep(){
  const rows=[]
  for(const load of [0,.35,1])for(const patch_mu of [.004,.012,.025,.09])for(const drop_psi of [6,10,15]){
    const p={...train,load}
    const trial=run({...options,patch_mu,air:{...options.air,drop_psi}},p)
    const result=contrast(trial,v=>run(v,p))
    if(result.matched)assert.ok(Object.values(result.difference).every(Number.isFinite))
    rows.push({load,patch_mu,drop_psi,...result})
  }
  assert.equal(rows.length,36)
  const bytes=JSON.stringify(rows,null,2)
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"wheel-sweep.json"),bytes,{flag:"wx"})
  const full=rows.filter(r=>r.matched)
  console.log("36 pairs · matched",full.length,"locks",rows.filter(r=>r.selected.locked_count).length,
    "uniform locks",rows.filter(r=>r.uniform.locked_count).length)
  if(process.env.FRR_SWEEP_COMPARE)assert.equal(bytes,fs.readFileSync(process.env.FRR_SWEEP_COMPARE,"utf8"))
}
if(process.argv.includes("--sweep"))sweep()
else if(process.argv.includes("--limits"))limits()
else if(!process.argv.includes("--browser")){
  const trial=contact()
  history(trial)
  balance(trial)
  boundary()
  comparison(trial)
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
      if(keep)save("wheel-slide.json",bytes)
      return JSON.parse(bytes)
    }
    const url=pathToFileURL(file).href
    const {FRR_LAUNCH,FRR_BOOKMARK}=process.env
    await page.goto(FRR_LAUNCH?pathToFileURL(FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    await el("demoSlide").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"tread")
    assert.equal(await el("velocity").textContent(),"Locked")
    assert.match(await el("title").textContent(),/Car 1 · axle 1 · cutaway/)
    assert.equal(await el("wheelNow").getAttribute("data-lock"),"yes")
    const expected=run(),w=expected.freight.axles[0]
    const locked=await canvas.screenshot()
    save("wheel-cutaway.png",await el("stage").screenshot())
    await el("uniformTest").click()
    assert.match(await el("wheelComparison").textContent(),/Matched 12 s/)
    const actual=await download(true)
    assert.equal(actual.edition,edition)
    assert.equal(actual.build_id,await el("edition").getAttribute("data-build"))
    assert.equal(actual.freight.axles.length,24)
    const pair=contrast(expected,v=>run(v))
    for(const key of Object.keys(pair.difference))
      near(actual.wheel_comparison.difference[key],pair.difference[key],.0001,"saved "+key)
    for(const [j,f] of actual.frames.entries()){
      const g=expected.frames[j].freight
      for(const key of ["angle_rad","omega_rad_s","contact_J","locked_m"])
        for(const [k,v] of f.freight[key].entries())near(v,g[key][k],1e-5,"saved "+key)
    }
    save("wheel-history.png",await el("wheelPanel").screenshot())
    await el("wheelEntry").click()
    await ready()
    assert.equal(Number(await el("timeStep").inputValue()),Math.ceil(w.entry_s/.02))
    assert.equal(await el("wheelNow").getAttribute("data-lock"),"no")
    assert.ok(!locked.equals(await canvas.screenshot()))
    await el("wheelLock").click()
    assert.equal(await el("velocity").textContent(),"Locked")
    await el("wheelRestart").click()
    assert.equal(Number(await el("timeStep").inputValue()),Math.ceil(w.restart_s/.02))
    assert.match(await el("velocity").textContent(),/rpm/)
    await el("slidePlot").click()
    assert.ok(Math.abs(Number(await el("timeStep").inputValue())-294)<=2)
    await el("wheelPick").selectOption({value:"3"})
    await el("wheelCar").selectOption("1")
    await ready()
    assert.match(await el("title").textContent(),/Car 2 · axle 4/)
    assert.equal(await el("airCar").inputValue(),"1")
    assert.ok(await el("wheelLock").isDisabled())
    await el("inspectBrake").click()
    await el("airCar").selectOption("0")
    assert.equal(await el("wheelCar").inputValue(),"0")
    await el("wheelPick").selectOption("0")
    await el("inspectWheel").click()
    await el("wheelLock").click()
    await ready()
    const upload=record=>el("readSensors").setInputFiles({name:"wheel.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(record))})
    await upload(gauge)
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("Pure rolling RMSE"))
    const residual=(await download()).comparison
    assert.equal(residual.traces.length,2)
    assert.equal(residual.residuals[1].bias,-3)
    await upload({...gauge,axle:7})
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("refused"))
    assert.equal((await download()).comparison,null)
    await page.setViewportSize({width:390,height:900})
    await el("wheelPanel").evaluate(e=>e.scrollIntoView({block:"center"}))
    await ready()
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("wheel-phone.png",await page.screenshot())
    await el("lowRail").selectOption("none")
    await ready()
    assert.ok(await el("wheelEntry").isDisabled())
    assert.ok(await el("wheelLock").isDisabled())
    await el("lowRail").selectOption("0.004")
    await el("airCut").selectOption("1")
    await ready()
    assert.equal(await el("saveTrace").getAttribute("href"),null)
    assert.equal(await el("wheelComparison").textContent(),"")
    const cut=await download()
    assert.equal(cut.wheel_comparison,undefined)
    assert.equal(cut.freight.axles[0].shoe_J,0)
    assert.equal(cut.freight.axles[0].lock_s,null)
    await el("resolveWheels").uncheck()
    assert.ok(await el("wheelPanel").isHidden())
    assert.equal(await el("lens").inputValue(),"cab")
    const direct=await download()
    assert.equal(direct.freight,undefined)
    assert.ok(direct.air)
    await el("demoPower").click()
    await ready()
    assert.ok(await el("airPanel").isHidden())
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href)
      await page.waitForURL(url+"#distributed")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
    }
    await page.goto("about:blank")
    await page.goto(url+"#slide")
    await ready()
    assert.equal(await el("velocity").textContent(),"Locked")
    assert.deepEqual(errors,[])
    console.log("browser ·",actual.edition_mode,actual.build_id,"offline, cutaway, entry, arrest, recovery, slot, gauge, matched report, export, mobile, cutout, reset, direct",
      FRR_LAUNCH?"via launcher":"",FRR_BOOKMARK?"and prior bookmark":"")
  }finally{await b.close()}
}
if(process.argv.includes("--browser")){
  browser().catch(e=>{console.error(e);process.exitCode=1})
}
