// BDX-0094. Offline. FRR_TWIN points to a built Mojave viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {arrange,edition}=require("./formation.js")
const {simulate,defaults}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {contrast,windowAt,compareDrive,rpm,teeth}=require("./drivetrain.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)

const train={engines:1,cars:6,load:.35,mph:18,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:0,rear:0,after:0,delay_s:0,loading:0,changes:[]}
const options={command:1,coupling:{},drive:{},power:{...power,changes:[[4,-1],[8,1]]}}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}

const replay=observe=>run(options,train,observe)
const rerun=(input,observe)=>run(input,train,observe)
function near(x,y,eps,label){
  if(!(Math.abs(x-y)<=eps))assert.fail(label+" expected "+y+" ± "+eps+", got "+x)
}

function mechanics(){
  const r=engine.wheel_m/2,g=83/20,I=540,J=14*g*g,v=train.mph*.44704
  const old=Array.from({length:6},()=>({wheel:v/r,u:v/r,loss:0,stored:0}))
  let work=0,steps=0,residual=0,powerLimited=false
  const a=replay(({wheels,ledger,dt,inertia,chain})=>{
    steps++
    assert.equal(inertia,I)
    let kinetic=0
    for(const b of chain.bodies)kinetic+=.5*b.kg*(b.v*b.v-v*v)
    for(const [j,w] of wheels.entries()){
      const {u,command:M,phi,x,out,loss}=w.drive,p=old[j],T=w.torque
      const input=M*(p.u+u)*dt/2
      near(J*(u-p.u),(M-T)*dt,2e-10,"rotor impulse")
      near(I*(w.omega-p.wheel),(T-r*w.f)*dt,2e-10,"axle impulse")
      near(x,phi-w.angle,1e-9,"signed relative angle")
      near(T*(u+p.u-w.omega-p.wheel)*.5*dt,out.stored-p.stored+out.loss,2e-9,"potential and loading loss")
      near(loss,p.loss+out.loss,1e-10,"cumulative dissipation")
      assert.ok(out.loss>=0&&out.stored>=0)
      const watts=(M<0?3000000:engine.kw*1000)/6
      const bound=(M<0?engine.brake_kn:engine.continuous_kn)*1000*r/6
      const used=Math.abs(M)*Math.max(Math.abs(u),Math.abs(p.u))
      if(Math.abs(used-watts)<1e-5)powerLimited=true
      assert.ok(used<=watts+1e-5&&Math.abs(M)<=bound+1e-7)
      work+=input
      kinetic+=.5*(I*w.omega**2+J*u**2-(I+J)*(v/r)**2)
      Object.assign(p,{wheel:w.omega,u,loss,stored:out.stored})
    }
    near(work,ledger.drive_J-ledger.brake_J,1e-5,"net motor work")
    near(kinetic,ledger.kinetic_change_J,1e-5,"independent kinetic energy")
    residual=Math.max(residual,Math.abs(ledger.residual_J))
  })
  assert.equal(steps,48000)
  assert.ok(powerLimited&&residual<.001)
  assert.equal(a.drive.calibration,null)
  assert.equal(a.drive.reflected_rotor_kg_m2,J)
  console.log("mechanics ·",steps*6,"axle steps, two angular impulses, power, torque, motor work and energy, max residual J",residual)
  return a
}
function transitions(a){
  const s=a.drive.axles[0]
  assert.equal(s.flank_changes,2)
  assert.ok(s.min_Nm<0&&s.max_Nm>0&&s.free_steps>0&&s.peak_delta_rpm>1)
  const win=windowAt(a,1,1,s.first_change_s,replay,rerun)
  const rows=win.rows
  assert.ok(win.locked.matched&&win.locked.max_abs_difference_Nm>1000)
  assert.ok(rows.every(w=>Number.isFinite(w.locked_Nm)))
  console.log("transitions · max absolute torque difference in reversal window",win.locked.max_abs_difference_Nm)
  assert.equal(rows.length,401)
  assert.ok(rows[0].drive.twist_rad>0)
  assert.ok(rows[199].drive.twist_rad===0&&rows[200].drive.twist_rad<0)
  assert.ok(rows.some(w=>w.axle_Nm===0&&Math.abs(w.drive.motor_Nm)>10))
  for(const w of rows){
    near(w.drive.delta_rpm,w.motor_rpm-w.omega_rad_s*rpm,1e-8,"independent shaft speeds")
    near(w.drive.pinion_rad,83/20*(w.angle_rad+Math.max(-a.drive.half_gap_rad,
      Math.min(a.drive.half_gap_rad,w.drive.relative_rad))),1e-8,"pinion respects rigid teeth")
  }
  const coarse=run({...options,dt_s:.0005}),fine=run({...options,dt_s:.000125})
  for(const get of [r=>r.drive.axles[0].peak_abs_Nm,r=>r.peak_slip_mps,r=>r.frames.at(-1).drive_loss_J]){
    assert.ok(Math.abs(get(a)-get(fine))<Math.abs(get(coarse)-get(a)))
    console.log("transitions · 500/250/125 µs",...[coarse,a,fine].map(get))
  }
  function event(trial){
    const input=trial.input
    return windowAt(trial,1,1,trial.drive.axles[0].first_change_s,
      obs=>run(input,train,obs),rerun).locked.max_abs_difference_Nm
  }
  const low=event(coarse),mid=win.locked.max_abs_difference_Nm,high=event(fine)
  console.log("transitions · local shaft difference at 500/250/125 µs",low,mid,high)
  assert.ok(Math.abs(mid-high)<Math.abs(low-mid))
  near(fine.drive.axles[0].first_change_s,s.first_change_s,.00025,"event time refinement")
  const elastic=run({...options,drive:{damping_Nms_rad:0}})
  assert.equal(elastic.frames.at(-1).drive_loss_J,0)
  for(const drive of [{clearance_mm:-.001},{stiffness_Nm_rad:NaN},{damping_Nms_rad:40001},true])
    assert.throws(()=>run({...options,drive}),/Invalid drive/)
  assert.throws(()=>run({drive:{}}),/individual motion/)
}
function trace(a){
  const c=contrast(a,rerun)
  assert.ok(c.matched&&c.geared.peak_Nm[0]>c.geared.sampled_Nm[0])
  for(const j of [0,5]){
    const s=a.drive.axles[j],rows=windowAt(a,1,j+1,s.peak_s,replay).rows
    assert.equal(s.peak_abs_Nm,Math.abs(rows[200].axle_Nm))
    assert.equal(s.peak_abs_Nm,Math.max(...rows.map(w=>Math.abs(w.axle_Nm))))
    near(c.delta_peak_Nm[j],s.peak_abs_Nm-c.rigid.peak_Nm[j],1e-10,"rigid reference")
  }
  assert.throws(()=>windowAt(a,1,7,0,replay),/powered/)
  assert.throws(()=>windowAt(a,1,1,12.1,replay),/Outside/)
  assert.throws(()=>windowAt(a,1,1,0,()=>{}),/Incomplete/)
  const p={...train,engines:3},input={...options,power:{...options.power,mid:1,after:3,rear:1,delay_s:1},
    air:{drop_psi:15,release:true,cutout:0},freight:{inertia_kg_m2:220}}
  const multi=run(input,p)
  assert.deepEqual([0,6,12].map(i=>multi.drive.axles[i].slot),[1,5,9])
  assert.equal(multi.frames[30].axles[12].drive.motor_Nm,0)
  assert.ok(multi.frames[30].axles[0].drive.motor_Nm>0)
  const rear=windowAt(multi,3,6,1.5,fn=>run(input,p,fn))
  near(rear.rows[200].motor_rpm,multi.frames[75].axles[17].motor_rpm,1e-9,"rear channel")
  assert.ok(Math.abs(multi.frames.at(-1).residual_J)<.001)
  const slow={...train,mph:2}
  const cut=run({...options,command:-1,power},slow)
  assert.ok(cut.reason)
  const partial=contrast(cut,(o,fn)=>run(o,slow,fn))
  assert.equal(partial.matched,false)
  assert.equal(partial.delta_peak_Nm,null)
  assert.equal(partial.delta_shaft_Nm,null)
  const locked=run({...options,drive:null,locked_drive:true},train,({wheels,r})=>{
    for(const w of wheels)near((w.shaft-r*w.f)/540,(w.torque-w.shaft)/(14*(83/20)**2),1e-9,"locked acceleration")
  })
  near(Math.max(...locked.frames.map(f=>Math.abs(f.axles[0].axle_Nm))),c.locked.sampled_Nm[0],1e-8,"locked sample")
  assert.ok(Math.abs(locked.frames.at(-1).residual_J)<.001)
  console.log("trace · peak vs 50 Hz, three units with air and freight rotation, delay, incomplete trial",cut.reason)
}
const gauge={schema:"frr.drive-observations/v1",unit_id:"synthetic",source:"arithmetic only",
  time_zero:"command",cars:6,powered_slots:[1],unit:1,axle:1,
  rows:[{seconds:0,wheel_rad_s:14,motor_rpm:610},{seconds:4.145125,wheel_rad_s:16,motor_rpm:705}]}
function comparison(a){
  const c=compareDrive(a,gauge,replay),base=a.frames[0].axles[0]
  const rows=windowAt(a,1,1,4.145,replay).rows
  const e0=base.motor_rpm-610,e1=(rows[200].motor_rpm+rows[201].motor_rpm)/2-705
  near(c.residuals[0].bias,(base.omega_rad_s-14+(rows[200].omega_rad_s+rows[201].omega_rad_s)/2-16)/2,1e-10,"wheel bias")
  near(c.residuals[1].rmse,Math.hypot(e0,e1)/Math.SQRT2,1e-9,"rotor RMSE")
  near(c.residuals[2].max_abs,Math.max(Math.abs(14*rpm-610),Math.abs(16*rpm-705)),1e-10,"locked reference")
  assert.equal(c.independent_validation,null)
  for(const patch of [{unit_id:""},{source:""},{time_zero:"first"},{cars:7},{unit:0},{axle:7},{powered_slots:[2]},
    {rows:gauge.rows.slice().reverse()},...[{seconds:14},{motor_rpm:null},{wheel_rad_s:NaN},{seconds:0}].map(v=>
      ({rows:[gauge.rows[0],{...gauge.rows[1],...v}]}))])
    assert.throws(()=>compareDrive(a,{...gauge,...patch},replay))
  console.log("comparison · paired time interpolation, locked baseline, malformed and missing tachometers")
}

function sweep(){
  const cases=[]
  for(const clearance_mm of [0,.6,1.2])for(const stiffness_Nm_rad of [4e6,12e6,24e6])for(const patch_mu of [.025,.09,.18]){
    const drive={clearance_mm,stiffness_Nm_rad,damping_Nms_rad:24000}
    const a=run({...options,drive,patch_mu}),result=contrast(a,rerun)
    const {geared:g,rigid:r,locked:l,matched}=result
    const peak=Math.max(...g.peak_Nm)
    const delta=matched?{shaft_Nm:peak-Math.max(...l.peak_Nm),
      locked_slip_mps:g.peak_slip_mps-l.peak_slip_mps,locked_speed_mps:g.speed_mps-l.speed_mps,
      locked_drive_J:g.drive_J-l.drive_J,locked_brake_J:g.brake_J-l.brake_J,peak_Nm:peak-Math.max(...r.peak_Nm),missed_Nm:peak-Math.max(...g.sampled_Nm),
      slip_mps:g.peak_slip_mps-r.peak_slip_mps,speed_mps:g.speed_mps-r.speed_mps,
      drive_J:g.drive_J-r.drive_J,brake_J:g.brake_J-r.brake_J}:null
    cases.push({drive,patch_mu,...result,delta,residual_J:a.frames.at(-1).residual_J})
  }
  const matched=cases.filter(c=>c.matched)
  console.log("sweep ·",matched.length,"matched of",cases.length,"max absolute final geared residual J",Math.max(...cases.map(c=>Math.abs(c.residual_J))))
  for(const key of Object.keys(matched[0].delta)){
    const values=matched.map(c=>c.delta[key])
    console.log(key,Math.min(...values),Math.max(...values),"positive",values.filter(x=>x>0).length)
  }
  const report={edition,train,origin,options,cases}
  if(process.env.FRR_SWEEP_COMPARE){
    assert.deepEqual(report,JSON.parse(fs.readFileSync(process.env.FRR_SWEEP_COMPARE,"utf8")))
    console.log("sweep · matched the other edition in all fields")
  }
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"geared-sweep.json"),
    JSON.stringify(report,null,2),{flag:"wx"})
  assert.equal(cases.length,27)
  assert.ok(cases.every(c=>Math.abs(c.residual_J)<.001))
}
if(!process.argv.includes("--browser")){
  const a=mechanics()
  transitions(a)
  trace(a)
  comparison(a)
  if(process.argv.includes("--sweep"))sweep()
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
      if(keep)save("geared.json",bytes)
      return JSON.parse(bytes)
    }
    const url=pathToFileURL(file).href
    const {FRR_LAUNCH,FRR_BOOKMARK}=process.env
    await page.goto(FRR_LAUNCH?pathToFileURL(FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    await el("demoDrive").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"motor")
    assert.match(await el("title").textContent(),/U1 · axle 1 · coast flank/)
    const expected=run(),s=expected.drive.axles[0]
    const start=await canvas.screenshot()
    save("geared-cutaway.png",await el("stage").screenshot())
    await el("driveChange").click()
    assert.match(await el("driveMode").textContent(),/4,000 Hz/)
    await el("inspectMesh").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"mesh")
    assert.equal(await el("microStep").inputValue(),"200")
    assert.match(await el("effort").textContent(),/4.145 s/)
    const close=await canvas.screenshot()
    assert.ok(!start.equals(close))
    save("gear-mesh.png",await el("stage").screenshot())
    await el("microStep").fill("199")
    assert.match(await el("title").textContent(),/free play/)
    await el("drive").click()
    await page.waitForFunction(()=>document.querySelector("#microStep").valueAsNumber>225)
    await el("drive").click()
    await ready()
    assert.equal(await el("drive").textContent(),"Resume")
    assert.ok(!close.equals(await canvas.screenshot()))
    await el("driveChange").click()
    await el("driveMatch").click()
    await ready()
    assert.match(await el("driveDelta").textContent(),/Matched shaft peaks/)
    const actual=await download(true)
    assert.equal(actual.edition,edition)
    assert.equal(actual.build_id,await el("edition").getAttribute("data-build"))
    assert.equal(actual.drive.axles.length,6)
    const c=contrast(expected,rerun),win=windowAt(expected,1,1,s.first_change_s,replay,rerun)
    near(actual.drive_comparison.delta_shaft_Nm[0],c.delta_shaft_Nm[0],1e-5,"shaft peaks")
    assert.equal(actual.drive_window.rows.length,401)
    assert.equal(actual.drive_window.cursor_s,actual.drive_window.center_s)
    for(const [i,w] of actual.drive_window.rows.entries()){
      const e=win.rows[i]
      for(const key of ["seconds","angle_rad","omega_rad_s","axle_Nm","motor_rpm","locked_Nm"])
        near(w[key],e[key],1e-5,key)
      for(const key of Object.keys(e.drive))near(w.drive[key],e.drive[key],1e-5,key)
    }
    save("geared-history.png",await el("drivePanel").screenshot())
    await el("drivePeak").click()
    assert.match(await el("effort").textContent(),/9.389 s/)
    await el("driveWide").click()
    assert.ok(await el("microStep").isHidden())
    await el("drivePick").selectOption("6")
    assert.match(await el("title").textContent(),/U1 · axle 6/)
    await el("drivePlot").click()
    await el("driveResolve").click()
    assert.equal((await download()).drive_window.axle,6)
    const upload=record=>el("readSensors").setInputFiles({name:"drive.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(record))})
    await upload(gauge)
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("paired samples"))
    const residual=(await download()).comparison
    near(residual.residuals[1].rmse,compareDrive(expected,gauge,replay).residuals[1].rmse,1e-7,"observed motor")
    await upload({...gauge,powered_slots:[2]})
    await page.waitForFunction(()=>document.getElementById("residuals").textContent.includes("refused"))
    assert.equal((await download()).comparison,null)
    await el("clearance").selectOption("1.2")
    assert.equal(await el("saveTrace").getAttribute("href"),null)
    assert.equal(await el("driveDelta").textContent(),"")
    const change=await download()
    assert.equal(change.drive_window,undefined)
    assert.equal(change.drive_comparison,undefined)
    assert.equal(change.drive.clearance_mm,1.2)
    await el("inspectDrive").click()
    await page.setViewportSize({width:390,height:900})
    await ready()
    await el("stage").evaluate(e=>e.scrollIntoView({block:"center"}))
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("geared-phone.png",await page.screenshot())
    await el("driveEnabled").uncheck()
    assert.ok(await el("drivePanel").isHidden())
    assert.equal(await el("lens").inputValue(),"cab")
    assert.equal((await download()).drive,undefined)
    await el("demoPower").click()
    await el("driveEnabled").check()
    await el("driveUnit").selectOption({value:"2"})
    await el("inspectDrive").click()
    await ready()
    assert.match(await el("title").textContent(),/U3 · axle 6/)
    assert.match(await el("driveStats").textContent(),/Slot 21/)
    await el("demoSlide").click()
    await ready()
    assert.ok(await el("drivePanel").isHidden())
    assert.equal(await el("velocity").textContent(),"Locked")
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href)
      await page.waitForURL(url+"#distributed")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
    }
    await page.goto("about:blank")
    await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
    await page.goto(url+"#geared")
    await ready()
    assert.equal(await canvas.getAttribute("data-backend"),"exact-webgl")
    await el("inspectTruck").click()
    await el("driveChange").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"motor")
    assert.deepEqual(errors,[])
    console.log("browser ·",actual.edition_mode,actual.build_id,"offline, phases, high rate, paired replay, tachometers, export, 390px, U3, reset, slide and direct",
      FRR_LAUNCH?"via launcher":"",FRR_BOOKMARK?"and prior bookmark":"")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
