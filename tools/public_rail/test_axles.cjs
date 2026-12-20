// BDX-0088. Requires the offline Mojave export. No traffic to source sites.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {geometry,simulate,contact,compare,challenge,rectify,design}=require("./axles.js")
const reference=require("./contact.json")
const {orient,evaluate}=require("./pass_run.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const model=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const p={engines:2,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
const origin=60889,source=read("relief").route
const route=orient(source,false),base=evaluate(route,engine,model,p)
const study=(options,audit)=>simulate(route,base,engine,model,p,origin,options,audit)
function close(a,b,tol=1e-8){
  if(!(Math.abs(a-b)<=tol))assert.fail(a+" differs from "+b+" beyond "+tol)
}

function referenceHistory(){
  assert.equal(reference.model,"fs-tribo/two-region-iwan-frame-transport-v3")
  assert.equal(reference.revision,"12ff9346957c8e31bee7763d2f09ff585e01c3c6")
  assert.equal(reference.samples.length,15)
  let a=0,b=0
  for(const [um,kn,f,stored,heat,num] of reference.samples){
    const state=contact(a,b,um*1e-6,3e8,.3*kn*1000)
    close(-state.force,f)
    close(state.stored,stored)
    close(state.heat,heat)
    close(state.numerical,num)
    a=state.a
    b=state.b
  }
  console.log("contact: 15/15 pinned fs-tribo increments, 3 identification and 12 continuation. Force, storage, heat and loss.")
}

function dimensions(){
  const d=geometry(engine)
  close(engine.pulling_m,.0254*884.26)
  close(d.radius_m,.0254*43/2)
  close(d.gauge_m,1.435)
  assert.equal(d.offsets_m.length,6)
  close(d.offsets_m[2]-d.offsets_m[0],.0254*158)
  close(d.offsets_m[5]-d.offsets_m[3],.0254*158)
  close(d.offsets_m[5]+d.offsets_m[0],engine.pulling_m)
  assert.ok(d.landmark_range_m[0]>13.8&&d.landmark_range_m[1]<15)
  assert.ok(Math.abs(d.held_out_residual_px)<1)
  // Synthetic pinhole projection with an independently chosen spacing.
  const points=[0,1,2,8,9].map(x=>200+92*x/(1+.03*x))
  close(rectify(points).p,8)
  points[1]+=10
  close(rectify(points).residual_px,-10)
  assert.throws(()=>geometry({...engine,pulling_m:17}))
  assert.throws(()=>geometry({...engine,wheel_m:2.4}))
  console.log("geometry: six axles, two nominal spans, radius, gauge, inferred centers",d.truck_centers_m,d.landmark_range_m)
}

function balance(options){
  let previous=p.mph*.44704,heat=0,checks=0,peak=0
  const old=Array(p.engines*6).fill(previous/.5461)
  const run=study(options,({wheels,units,force,accel,drag,mass,v,ledger,inertia,r,dt})=>{
    close((v-previous)*mass,(force-drag)*dt,1e-7)
    close(accel*mass,force-drag)
    close(force,wheels.reduce((n,w)=>n+w.f,0))
    for(const u of units){
      let normal=0
      for(let i=u.i*6;i<u.i*6+6;i++){
        const w=wheels[i]
        normal+=w.normal
        assert.ok(Math.abs(w.f)<=w.mu*w.normal+1e-7&&w.normal>0)
        close((w.omega-old[i])*inertia,dt*(w.torque-w.f*r))
        close(w.dx,r*dt*(w.omega+old[i])/2-dt*(v+previous)/2,1e-12)
        const kw=w.torque*w.omega/1000
        assert.ok(kw<=3255/6+1e-8&&kw>=-500-1e-8)
        assert.ok(w.torque/r<=739000/6+1e-8&&w.torque/r>=-436000/6-1e-8)
        old[i]=w.omega
      }
      close(normal,u.normal)
    }
    assert.ok(ledger.heat_J>=heat-1e-8&&ledger.numerical_J>=0&&ledger.renewal_J>=0)
    heat=ledger.heat_J
    peak=Math.max(peak,Math.abs(ledger.residual_J))
    previous=v
    checks++
  })
  assert.equal(checks,48000)
  assert.ok(peak<.001)
  console.log("balance:",options,checks,"steps,",checks*12,"axle intervals, peak absolute energy residual J",peak)
  return run
}
function transient(){
  const run=balance({}),brake=balance({command:-1})
  const raw=balance({control:false})
  const free=study({command:0}),dry=study({patch_length_m:0})
  const half=study({dt_s:.000125})
  const last=run.frames.at(-1),fine=half.frames.at(-1)
  assert.ok(run.peak_slip_mps>dry.peak_slip_mps*3)
  assert.ok(raw.peak_slip_mps>run.peak_slip_mps*5)
  assert.ok(raw.frames.at(-1).heat_J>last.heat_J)
  assert.ok(last.drive_J>0&&last.brake_J===0&&last.heat_J>0)
  assert.ok(last.speed_mps>free.frames.at(-1).speed_mps)
  assert.ok(brake.frames.at(-1).speed_mps<free.frames.at(-1).speed_mps)
  assert.equal(brake.frames.at(-1).drive_J,0)
  assert.equal(free.frames.at(-1).drive_J+free.frames.at(-1).brake_J,0)
  const axle=brake.frames.at(-1).axles[0]
  assert.ok(axle.axle_Nm<0&&-axle.axle_Nm/.5461<436000/6*.8)
  const first=run.frames[0].axles.map((_,i)=>run.frames.findIndex(f=>f.axles[i].mu===.09))
  assert.ok(first.every((x,i)=>x>0&&(!i||x>first[i-1])))
  assert.ok(run.frames[100].axles[0].normal_N<run.frames[100].axles[5].normal_N)
  assert.ok(brake.frames[100].axles[0].normal_N>brake.frames[100].axles[5].normal_N)
  close(fine.speed_mps,last.speed_mps,.002)
  close(fine.station_m,last.station_m,.015)
  close(half.peak_slip_mps,run.peak_slip_mps,.002)
  assert.ok(fine.numerical_J<last.numerical_J)
  assert.ok(Math.abs(fine.heat_J/last.heat_J-1)<.02)
  assert.deepEqual(study({}).frames,run.frames)
  const reverse=orient(source,true),other=evaluate(reverse,engine,model,p)
  const ascent=simulate(reverse,other,engine,model,p,reverse.end-origin+base.start,{command:0})
  assert.ok(ascent.frames.at(-1).speed_mps>free.frames.at(-1).speed_mps)
  const slow={...p,mph:2}
  const stopped=simulate(route,evaluate(route,engine,model,slow),engine,model,slow,origin,{command:-1})
  assert.equal(stopped.reason,"End of forward motion")
  assert.ok(stopped.frames.at(-1).speed_mps>=0&&stopped.last_sample_s<12)
  for(const key of ["command","mu","dt_s","duration_s","patch_mu","control"])
    assert.throws(()=>study({[key]:NaN}),/Invalid axle/)
  const changed=study({overrides:{drive_lag_s:.8,truck_centers_m:14,wheelset_kg_m2:820}})
  close(changed.geometry.offsets_m[4]-changed.geometry.offsets_m[1],14)
  assert.ok(changed.reflected_kg_m2>run.reflected_kg_m2)
  assert.ok(changed.frames[1].force_N<run.frames[1].force_N)
  assert.throws(()=>study({overrides:{truck_centers_m:16}}))
  assert.throws(()=>study({overrides:{brake_power_W:-1}}))
  assert.throws(()=>study({overrides:{made_up:2}}))
  console.log("transient: ordered wet patch, power-off, brake fade, control sensitivity, reversal, stop, replay and step halving",
    {controlled:run.peak_slip_mps,uncontrolled:raw.peak_slip_mps,dry:dry.peak_slip_mps,
      speed_change_mps:fine.speed_mps-last.speed_mps,heat_change:fine.heat_J/last.heat_J-1})
  return run
}
function fixture(run){
  return {schema:"frr.axle-observations/v1",unit_id:"test",source:"deliberately biased numerical test",time_zero:"command",
    rows:run.frames.slice(0,4).map(f=>({seconds:f.seconds,speed_mps:f.speed_mps+.5,
      omega_rad_s:f.axles.map((w,i)=>w.omega_rad_s-(i+1))}))}
}
function observations(run){
  const record=fixture(run),result=compare(run,record)
  close(result.residuals[0].bias,-.5)
  close(result.residuals[12].rmse,12)
  assert.equal(result.independent_validation,null)
  for(const change of [{source:""},{time_zero:"start"},{rows:[]},{schema:"mph"}])
    assert.throws(()=>compare(run,{...record,...change}))
  for(const change of [{omega_rad_s:[1]},{speed_mps:null},{seconds:0},{seconds:13}]){
    const test=fixture(run)
    Object.assign(test.rows[1],change)
    assert.throws(()=>compare(run,test))
  }
  const test=fixture(run)
  test.rows[1].seconds=.01
  test.rows[1].speed_mps=(run.frames[0].speed_mps+run.frames[1].speed_mps)/2
  close(compare(run,test).residuals[0].rmse,Math.sqrt(3/16))
  console.log("observations: intentional bias, interpolation and mismatched fields, no promotion")
}
function reported(){
  const c=challenge(engine)
  close(c.constant_speed.position_rmse_m,5.36448)
  close(c.length_m/.3048,4652.441666666667)
  close(c.mass_kg/.45359237,102*286000+5*427500,1e-6)
  assert.equal(c.axle_validation,null)
  for(const r of c.scores){
    assert.equal(r.steps,184000)
    assert.equal(r.residuals.length,5)
    close(r.residuals.at(-1).observed_m,.36*1609.344)
    assert.equal(r.residuals.filter(e=>e.error_mph!=null).length,1)
    const disabled=r.last_axle_torques_Nm.flatMap((x,i)=>x===0?[i]:[])
    assert.deepEqual(disabled,[12,13,14,15,16,17])
    assert.ok(r.position_rmse_m>c.constant_speed.position_rmse_m)
    assert.ok(Math.abs(r.final_error_mph)<1)
    console.log("external transfer: five timed positions, one exit speed, grade, RMSE m, max m, exit error mph",
      r.grade,r.position_rmse_m,r.position_max_m,r.final_error_mph)
  }
  assert.ok(c.scores[0].final_error_mph<0&&c.scores[1].final_error_mph>0)
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({offline:true,viewport:{width:1440,height:1060}})
    const errors=[]
    page.on("pageerror",e=>{errors.push(e.stack);console.error(e.stack)})
    page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
    page.on("console",m=>{if(m.type()==="error")errors.push(m.text())})
    const el=id=>page.locator("#"+id)
    const click=async id=>{await el(id).click();assert.deepEqual(errors,[])}
    async function save(name){
      await page.locator('#stage canvas[data-ready="true"]').waitFor()
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name+".png"),
        await page.screenshot(),{flag:"wx"})
    }
    async function download(id){
      const event=page.waitForEvent("download")
      await click(id)
      const stream=await (await event).createReadStream(),chunks=[]
      for await(const data of stream)chunks.push(data)
      return JSON.parse(Buffer.concat(chunks))
    }
    page.setDefaultTimeout(90000)
    await page.goto(pathToFileURL(file).href+"#axles")
    await save("axles")
    await click("inspectTruck")
    const tags=page.locator(".axleTag:visible")
    assert.equal(await tags.count(),3)
    const first=await tags.allTextContents()
    await save("journals")
    const run=await download("saveTrace")
    const i=Number(await el("timeStep").inputValue())
    for(let j=0;j<3;j++)assert.ok(first[j].includes(run.frames[i].axles[j].slip_mps.toFixed(2)))
    assert.equal(run.comparison,null)
    assert.equal(run.steps,48000)
    assert.equal(run.frames.at(-1).axles.length,12)
    assert.match(run.profile_sha256.dem,/^[a-f0-9]{64}$/)
    await page.getByText("Vary mechanical assumptions").click()
    await el("truck_centers_m").fill("14.2")
    await el("drive_lag_s").fill("0.6")
    const variant=await download("saveTrace")
    close(variant.geometry.truck_centers_m,14.2)
    close(variant.assumptions.drive_lag_s,.6)
    await click("nominal")
    await page.getByText("Vary mechanical assumptions").click()
    await el("timeStep").fill("0")
    assert.notDeepEqual(await tags.allTextContents(),first)
    await click("drive")
    await page.waitForFunction(()=>Number(document.querySelector("#timeStep").value)>1)
    await click("drive")
    assert.equal(await el("drive").textContent(),"Resume")
    await el("timeStep").fill("598")
    await click("drive")
    await page.waitForFunction(()=>document.querySelector("#drive").textContent==="Replay")
    await click("drive")
    await page.waitForFunction(()=>Number(document.querySelector("#timeStep").value)<550)
    await click("drive")
    await el("showUnit").selectOption("1")
    await el("timeStep").fill("160")
    await el("slipControl").uncheck()
    const raw=await download("saveTrace")
    close(raw.peak_slip_mps,run.paired_trial.peak_slip_mps)
    const upload=obj=>el("readSensors").setInputFiles({name:"numeric-test.json",
      mimeType:"application/json",buffer:Buffer.from(JSON.stringify(obj))})
    await upload({rows:[]})
    await page.getByText(/Comparison refused/).waitFor({state:"attached"})
    await upload(fixture(raw))
    await page.locator("#residuals table").waitFor({state:"attached"})
    const checked=await download("saveTrace")
    close(checked.comparison.residuals[0].rmse,.5)
    assert.equal(checked.comparison.independent_validation,null)
    await el("effortStep").selectOption("-1")
    const brake=await download("saveTrace")
    assert.equal(brake.comparison,null)
    assert.ok(brake.frames.at(-1).brake_J>0)
    await click("flipTrial")
    const other=await download("saveTrace")
    assert.equal(other.reverse,true)
    close(other.origin_m,route.end-origin+base.start)
    await click("seeRecord")
    await page.locator("#fieldReport table").waitFor()
    await save("comparison")
    assert.equal(await page.locator("#fieldReport tr").count(),4)
    for(const width of [390,340]){
      await page.setViewportSize({width,height:844})
      await page.evaluate(()=>window.scrollTo(0,0))
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
      if(width===390)await save("axles-phone")
    }
    await click("pickSite")
    assert.ok(await el("itinerary").isVisible())
    await el("station").fill("62000")
    await click("axles")
    close((await download("saveTrace")).origin_m,62000)
    await click("loop")
    assert.ok(await el("play").isEnabled())
    assert.ok(await el("tracePanel").isHidden())
    assert.ok(await el("efficiency").isVisible())
    assert.deepEqual(errors,[])
    console.log("browser: real axle playback and replay, figures and downloads, sensor errors, field comparison, 390 / 340 px and return. Offline.")
  }finally{await b.close()}
}

if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else{
  referenceHistory()
  dimensions()
  observations(transient())
  reported()
}
