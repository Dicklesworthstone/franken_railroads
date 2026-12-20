// BDX-0092. Offline. FRR_TWIN points to a built Mojave viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {arrange,edition}=require("./formation.js")
const {simulate,defaults}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {AirLine,design,psi,benchmark,contrast,comparePressure}=require("./brakes.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)

const train={engines:3,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:1,rear:1,after:9,delay_s:0,loading:0,changes:[]}
const options={command:0,coupling:{},power,air:{drop_psi:15,release:false,cutout:0}}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}
function near(a,b,eps,key){
  assert.ok(Math.abs(a-b)<=eps,key+" · "+a+" vs "+b+" ± "+eps)
}
const order=arrange(engine,car,train,{...defaults,...options}).order
const {initial_pipe_Pa:charged,atmosphere_Pa:atm}=design
function stepper(config,dt=.00025,formation=order){
  const line=new AirLine(formation,config,dt)
  const bodies=formation.map(()=>({mid:8})),ledger={air_brake_J:0}
  let i=0
  return t=>{
    while(i<Math.round(t/dt))line.advance(++i*dt,bodies,ledger)
    const state=line.sample(i*dt)
    near(state.residual_kg,0,1e-10,"conserved air")
    return {state,line}
  }
}
function pipe(){
  const rest=stepper({drop_psi:0})(12).state
  assert.ok(rest.pipe_Pa.every(x=>x===charged))
  assert.equal(rest.vented_kg+rest.supplied_kg,0)
  assert.equal(rest.residual_kg,0)
  const advance=stepper({})
  const start=advance(1.7).state
  assert.ok(start.pipe_Pa[0]<charged-psi)
  near(start.pipe_Pa.at(-1),charged,.01,"no instantaneous arrival")
  const {line,state}=advance(12)
  assert.ok(state.vented_kg>0)
  // The sealed tail reflects the pulse. Threshold crossings there can
  // occur before the preceding tap, but never before acoustic arrival.
  assert.ok(line.cars.every((a,i)=>a.drop_s>1+a.at/Math.sqrt(design.RT_m2_s2)&&
    a.contact_s>a.drop_s&&(!i||a.contact_s>line.cars[i-1].contact_s)))
  assert.ok(line.cars.at(-1).drop_s<line.cars.at(-2).drop_s)
  for(const [dt,cell_m] of [[.000125,2],[.00025,1],[.000125,1]]){
    const other=stepper({cell_m},dt)(12).line
    const max=key=>Math.max(...line.cars.map((a,j)=>Math.abs(a[key]-other.cars[j][key])))
    console.log("pipe · 18 cars · dt, dx and maximum differences in drop s, contact s, final cylinder psi",
      dt,other.dx,max("drop_s"),max("contact_s"),max("cylinder")/psi)
    assert.ok(max("drop_s")<.02&&max("contact_s")<.025&&max("cylinder")/psi<.08)
  }
  const broken=new AirLine(order,{},.00025)
  broken.p[1]=-charged
  assert.throws(()=>broken.advance(.00025,[],{}),/pressure/)
}
function valve(){
  const next=stepper({cutout:10,release:true})
  const {state:s}=next(7)
  for(let j=0;j<18;j++){
    assert.ok(s.pipe_Pa[j]<charged-8*psi)
    if(j===9){
      assert.equal(s.mode[j],"isolated")
      assert.equal(s.cylinder_Pa[j],atm)
      assert.equal(s.aux_Pa[j],charged)
      assert.equal(s.work_J[j]+s.brake_N[j]+s.stroke_m[j],0)
      continue
    }
    const v=design.cylinder_dead_m3+design.piston_m2*s.stroke_m[j]
    near(s.cylinder_Pa[j]*v-atm*design.cylinder_dead_m3,
      (charged-s.aux_Pa[j])*design.auxiliary_m3,1e-7,"local inventory")
    assert.ok(s.brake_N[j]>0&&s.stroke_m[j]===design.travel_m)
    near(s.brake_N[j],(s.cylinder_Pa[j]-atm-4*psi)*.05*8*.85*.30,1e-7,"shoe force")
  }
  const end=next(24).state
  assert.ok(end.supplied_kg>0&&end.vented_kg>s.vented_kg)
  assert.ok(end.aux_Pa[0]>s.aux_Pa[0]&&end.brake_N.every(v=>v===0))
  assert.ok(end.stroke_m.every(s=>s>=0&&s<.001))
  for(const o of [{drop_psi:16},{drop_psi:NaN},{release:1},{cutout:19},{cutout:-1},{cell_m:0},false])
    assert.throws(()=>new AirLine(order,o,.00025),RangeError)
  assert.throws(()=>new AirLine(order,{},.01),RangeError)
  assert.throws(()=>run({air:{}}),/individual motion/)
  console.log("valve · conservation, piston, isolated car 10 after mid-train locomotive, vent and recharge, invalid inputs")
}
function dynamics(){
  let last=0,steps=0
  const forceAtStart=order.map(()=>0)
  const active=run(options,train,({chain,ledger,dt})=>{
    let work=0
    for(const [slot,b] of chain.bodies.entries()){
      if(order[slot].unit!=null)assert.equal(b.air_N,0)
      // Recover the applied force from independent body balance.
      const force=-b.kg*b.accel-b.drag-b.draw
      if(order[slot].unit===null){
        near(force,forceAtStart[slot],1e-6,"brake impulse at vehicle "+(slot+1))
        work+=force*b.mid*dt
      }
      forceAtStart[slot]=b.air_N
    }
    near(ledger.air_brake_J-last,work,1e-7,"local brake work step "+steps++)
    last=ledger.air_brake_J
  })
  assert.equal(active.reason,null)
  assert.equal(steps,48000)
  pressure(active)
  for(const f of active.frames){
    near(f.air.work_J.reduce((x,y)=>x+y,0),f.air_brake_J,1e-5,"integrated work")
    near(f.residual_J,0,.001,"mechanical balance")
    near(f.air.residual_kg,0,1e-10,"air balance")
    for(const [i,a] of active.air.taps.entries())assert.equal(order[a.slot].car,i)
  }
  const c=contrast(active,run)
  assert.ok(c.matched&&c.difference.lead_mps<0&&c.difference.lead_m<0&&c.difference.air_brake_J>0)
  assert.equal(c.service.dynamic_J,0)
  const cut=run({...options,air:{cutout:10}})
  assert.equal(cut.air.taps[9].contact_s,null)
  assert.ok(cut.frames.at(-1).speed_mps>c.service.lead_mps)
  const combined=run({...options,command:-.5,air:{release:true}})
  const end=combined.frames.at(-1)
  assert.ok(end.brake_J>0&&end.air_brake_J>0)
  near(end.residual_J,0,.001,"simultaneous electrical and pneumatic work")
  console.log("combined · sampled seconds, electric and air brake MJ",end.seconds,end.brake_J/1e6,end.air_brake_J/1e6)
  const reduced=run({...options,dt_s:.000125})
  near(reduced.frames.at(-1).speed_mps,c.service.lead_mps,.001,"halved step")
  const reverse=run(options,train,null,orient(read("relief").route,true))
  assert.deepEqual(reverse.air.taps,active.air.taps)
  assert.notEqual(reverse.frames.at(-1).speed_mps,c.service.lead_mps)
  const slow={...train,mph:1}
  const short=run(options,slow)
  assert.equal(short.reason,"End of forward motion")
  assert.equal(contrast(short,o=>run(o,slow)).difference,null)
  assert.ok(short.air.taps.at(-1).drop_s===null&&short.last_sample_s<=short.integrated_s)
  console.log("dynamics · all 48,000 accepted steps, comparison, cutout, reversal and stop",c)
}
function evidence(){
  const b=benchmark()
  assert.equal(b.aggregates,1)
  assert.equal(b.cars,13)
  assert.equal(b.timing_observations,0)
  assert.match(b.status,/403/)
  assert.equal(b.mean_psi,21)
  assert.equal(b.theoretical_psi,38)
  assert.ok(b.error_vs_mean_psi>16&&Math.abs(b.error_vs_theory_psi)<1)
  near(b.sealed_equilibrium_psi,(.005*atm+.03*15*psi)/(.01*psi)-atm/psi,1e-9,"isothermal limit")
  // This is a convergence test for the sealed model. No observed
  // intermediate timestamps or valve geometry enter this run.
  const thirteen=arrange(engine,car,{...train,cars:13,engines:1},{...defaults,coupling:{}}).order
  const {state}=stepper({drop_psi:15},.00025,thirteen)(18)
  const computed=state.cylinder_Pa.map(v=>(v-atm)/psi)
  assert.equal(computed.length,13)
  for(const value of computed)near(value,b.sealed_equilibrium_psi,.001,"settled cylinder")
  console.log("evidence · sealed range at 18 s",Math.min(...computed),Math.max(...computed),
    "psi, one reported aggregate, no timing or calibration",b)
}

function sweep(){
  // All 36 scheduled cases. Retain truncations. Compare work and exit
  // speed with both coupler extrema and count cars reaching shoe contact.
  const lines=["cars,drop_psi,case,reason,integrated_s,contacts,first_s,last_s,air_J,lead_mps,draft_N,buff_N"]
  for(const cars of [6,18,36,60])for(const drop_psi of [6,10,15])for(const kind of ["hold","release","isolate"]){
    const air={drop_psi,release:kind==="release",cutout:kind==="isolate"?cars/2+1:0}
    const r=run({...options,power:{...power,after:cars/2},air},{...train,cars})
    const f=r.frames.at(-1),peak=r.coupling.peak
    const times=r.air.taps.map(a=>a.contact_s).filter(t=>t!==null)
    lines.push([cars,drop_psi,kind,r.reason,r.integrated_s,times.length,times[0],times.at(-1),
      f.air_brake_J,f.speed_mps,peak.draft_N,peak.buff_N].join(","))
  }
  assert.equal(lines.length,37)
  const csv=lines.join("\n")+"\n"
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"service.csv"),csv,{flag:"wx"})
  else process.stdout.write(csv)
}

// Arithmetic fixtures only. Deliberately miss a midpoint by a known amount.
function gauges(){
  return {schema:"frr.pressure-observations/v1",unit_id:"test gauges",source:"arithmetic fixture",
    time_zero:"service_request",cars:18,powered_slots:[1,11,21],
    sensors:[{car:10,channel:"cylinder",rows:[{seconds:0,gauge_psi:0},{seconds:5.01,gauge_psi:1}]},
      {car:1,channel:"pipe",rows:[{seconds:0,gauge_psi:90},{seconds:11,gauge_psi:90}]}]}
}
function pressure(active){
  const data=gauges()
  const r=comparePressure(active,data)
  const [model,fixed]=r.residuals
  const psiAt=i=>(active.frames[i].air.cylinder_Pa[9]-atm)/psi
  const delta=(psiAt(300)+psiAt(301))/2-1
  near(model.bias,delta/2,1e-10,"time anchored to request")
  near(model.rmse,delta/Math.sqrt(2),1e-10,"interpolation")
  near(fixed.initial_rmse,0,1e-10,"flat reference")
  assert.ok(fixed.rmse>10&&model.rmse>model.initial_rmse)
  assert.equal(r.count,4)
  for(const edit of [{powered_slots:[1,10,21]},{cars:19},{time_zero:"command"},{source:""},
    {sensors:[data.sensors[0],data.sensors[0]]}])
    assert.throws(()=>comparePressure(active,{...data,...edit}),RangeError)
  for(const edit of [{car:0},{channel:"motor"},{rows:[]},
    ...[0,11.01,Infinity].map(seconds=>({rows:[{seconds:0,gauge_psi:0},{seconds,gauge_psi:0}]})),
    {rows:[{seconds:0,gauge_psi:0},{seconds:1,gauge_psi:-3}]}])
    assert.throws(()=>comparePressure(active,{...data,sensors:[{...data.sensors[0],...edit}]}),RangeError)
  console.log("pressure · two gauge fixtures, between-frame bias, worse than fixed, clock, order and domain refusals")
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
      if(keep)save("service.json",bytes)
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
    await el("demoAir").click()
    await ready()
    const expected=run()
    const trial=await download()
    assert.equal(trial.edition,edition)
    assert.equal(trial.build_id,await el("edition").getAttribute("data-build"))
    assert.deepEqual(trial.input.air,options.air)
    assert.equal(trial.air.calibration,null)
    assert.equal(trial.air_comparison,undefined)
    assert.deepEqual(trial.air.taps,expected.air.taps)
    const heat=el("airHeat")
    const box=await heat.boundingBox()
    await heat.click({position:{x:box.width/2,y:box.height*9.5/18}})
    await ready()
    assert.equal(await el("airCar").inputValue(),"9")
    assert.equal(await el("lens").inputValue(),"brake")
    const i=Number(await el("timeStep").inputValue())
    near(i,300,1,"heatmap seek")
    const f=expected.frames[i]
    const fmt=(n,d)=>n.toLocaleString("en-US",{maximumFractionDigits:d})
    assert.equal(await el("velocity").textContent(),fmt(f.vehicles.speed_mps[11]/.44704,2)+" mph")
    assert.ok((await el("title").textContent()).includes("Car 10 · "+f.air.mode[9]+" · "+
      fmt((f.air.cylinder_Pa[9]-atm)/psi,2)+" psi · 100 mm"))
    assert.match(await el("airTimes").textContent(),/position 12/)
    save("cylinder.png",await el("stage").screenshot())
    await el("findContact").click()
    assert.equal(Number(await el("timeStep").inputValue()),Math.ceil(expected.air.taps[9].contact_s/.02))
    await el("contrastAir").click()
    assert.match(await el("airComparison").textContent(),/Matched 12 s/)
    const actual=await download(true)
    const ref=contrast(expected,run)
    for(const k of Object.keys(ref.difference))
      near(actual.air_comparison.difference[k],ref.difference[k],1e-4,"saved change "+k)
    await el("timeStep").fill("600")
    save("response.png",await el("airPanel").screenshot())
    const upload=record=>el("readSensors").setInputFiles({name:"gauges.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(record))})
    await upload(gauges())
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("Fixed RMSE"))
    assert.equal((await download()).comparison.traces.length,2)
    await upload({...gauges(),cars:17})
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("refused"))
    assert.equal((await download()).comparison,null)
    await el("airCut").selectOption("10")
    await ready()
    assert.equal(await el("airComparison").textContent(),"")
    assert.equal(await el("saveTrace").getAttribute("href"),null)
    const disabled=await download()
    assert.equal(disabled.air_comparison,undefined)
    assert.equal(disabled.frames.at(-1).air.work_J[9],0)
    assert.match(await el("title").textContent(),/Car 10 · isolated/)
    assert.ok(await el("findContact").isDisabled())
    await el("airCar").selectOption("17")
    await el("airRelease").check()
    await el("airDrop").selectOption("10")
    await ready()
    assert.match(await el("title").textContent(),/Car 18 · release/)
    const released=await download()
    assert.equal(released.air.command.release_s,7)
    assert.equal(released.air.command.drop_psi,10)
    assert.ok(released.frames.at(-1).air.supplied_kg>0)
    await page.setViewportSize({width:390,height:900})
    await el("contrastAir").click()
    await el("airPanel").evaluate(e=>e.scrollIntoView({block:"center"}))
    await ready()
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("service-phone.png",await page.screenshot())
    await el("inspectBrake").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"brake")
    await el("airEnabled").uncheck()
    assert.ok(await el("airPanel").isHidden())
    assert.equal(await el("lens").inputValue(),"cab")
    assert.equal((await download()).air,undefined)
    await el("demoAir").click()
    await el("individualCars").uncheck()
    assert.ok(await el("airPanel").isHidden())
    await el("individualCars").check()
    await el("demoPower").click()
    const back=await download()
    assert.equal(back.air,undefined)
    assert.equal(back.input.power.delay_s,1)
    assert.equal(back.frames.at(-1).air_brake_J,undefined)
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href)
      await page.waitForURL(url+"#distributed")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
    }
    // Open a new document, as with a direct bookmark. Changing a fragment
    // on the already running viewer would not run its startup selection.
    await page.goto("about:blank")
    await page.goto(url+"#brakes")
    await ready()
    assert.equal(await el("lens").inputValue(),"brake")
    assert.deepEqual(errors,[])
    console.log("browser ·",actual.edition_mode,actual.build_id,"car 10 after U2, contact, force map, gauge import, matched control, cutout, release, 390 px, reset, direct link, offline",
      FRR_LAUNCH?"via launcher":"direct",FRR_BOOKMARK?"and prior bookmark":"")
  }finally{await b.close()}
}

if(process.argv.includes("--sweep"))sweep()
else if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else {pipe();valve();dynamics();evidence()}
