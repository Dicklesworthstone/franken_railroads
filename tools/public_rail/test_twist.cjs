// BDX-0097. Offline. FRR_TWIN points to a built Mojave viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {edition}=require("./formation.js")
const {simulate}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {Suspension,seats,comparison,compareRide,validate,profile,windowAt}=require("./suspension.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)

const train={engines:1,cars:6,load:.35,mph:18,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:0,rear:0,after:0,delay_s:0,loading:0,changes:[]}
const options={command:1,coupling:{},drive:{},patch_side:"left",ride:{length_m:.6,depth_mm:8,side:"right"},power}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}

const close=(x,y,tol=1e-7)=>assert.ok(Math.abs(x-y)<=tol,x+" vs "+y)
const record={schema:"frr.rail-pair/v1",profile_id:"paired",source:"Synthetic opposing offsets",
  positive:"up",datum:"initial_pilot",facing:"pilot",rows:[
    {station_m:18,left_mm:0,right_mm:0},{station_m:18.4,left_mm:2,right_mm:-4},
    {station_m:19,left_mm:0,right_mm:0}]}
const observations={schema:"frr.crosslevel-observations/v1",source:"Synthetic time windows",
  unit_id:"fixture",profile_id:"paired",time_zero:"command",positive:"up",facing:"pilot",unit:1,slot:1,axle:1,
  rows:[{start_s:2.367125,end_s:2.368375,left_N:154000,right_N:140000},
    {start_s:2.39625,end_s:2.4165,left_N:165000,right_N:151000}]}

function mechanics(){
  const baseline=run({...options,duration_s:1})
  const m=baseline.coupling.masses_kg[0],geom=baseline.geometry,dt=.00025
  const u={i:0,slot:0,body:{distance:17,v:11},normal:m*9.80665,transfer:0,offset:0}
  const ride=new Suspension([u],m,geom,options.ride,dt)
  const {M,arm,links}=ride.roll,r=ride.units[0].roll
  assert.equal(M.length,9)
  close(arm,(geom.gauge_m+.074)/2)
  let work=0,loss=0
  for(let step=1;step<=9000;step++){
    const old=r.v.slice(),height=r.rail.slice(),speed=u.body.v
    assert.equal(ride.prepare(),null)
    ride.advance(step)
    u.body.distance+=speed*dt
    let torque=0
    for(let j=0;j<6;j++){
      const axle=u.body.distance-geom.offsets_m[j]
      const right=axle>18&&axle<18.6?-.008*Math.sin(Math.PI*(axle-18)/.6)**2:0
      close(2*r.rail[j],right,1e-11)
      torque+=arm*r.normal[j]
      work+=r.normal[j]*(r.rail[j]-height[j])
    }
    close(M.reduce((t,m,i)=>t+m*(r.v[i]-old[i]),0),dt*torque,1e-8)
    for(const {B,c,axle} of links){
      const rate=B.reduce((v,[i,b])=>v+b*(old[i]+r.v[i])/2,0)
      loss+=dt*c*(rate-(axle<0?0:(r.rail[axle]-height[axle])/dt))**2
    }
  }
  const kinetic=M.reduce((e,m,i)=>e+.5*m*r.v[i]**2,0)
  const elastic=links.reduce((e,{k,B,axle})=>e+.5*k*(B.reduce((q,[i,b])=>q+b*r.q[i],0)-
    (axle<0?0:r.rail[axle]))**2,0)
  close(work,kinetic+elastic+loss)
  close(loss,r.stats.loss_J)
  assert.ok(loss>500&&r.stats.peak_deck_rad>0&&r.stats.peak_wheel_rad>.005)
  const refinement=[.001,.0005,.00025,.000125].map(dt_s=>{
    const a=run({...options,duration_s:3,dt_s})
    const c=comparison(a,x=>run(x))
    return [a.ride.units[0].axles[0].right.min_N,a.peak_slip_mps,c.selected_minus_mean.peak_slip_mps]
  })
  for(const i of [0,1,2])assert.ok(Math.abs(refinement[2][i]-refinement[3][i])<Math.abs(refinement[0][i]-refinement[3][i]))
  close(refinement[2][0],refinement[3][0],5)
  console.log("Roll angular impulse, six delayed inputs, independent work and damping, refinement [N, m/s, matched Δ m/s]",work,loss,refinement)
}

function coupled(){
  const opts={...options,duration_s:5}
  const replay=cb=>run(opts,train,cb)
  let peak=0,oldOmega,sticking=false
  const a=replay(({wheels,r,inertia,dt,ledger})=>{
    const w=wheels[0]
    if(oldOmega!=null)close(inertia*(w.omega-oldOmega),dt*(w.torque-w.f*r),1e-8)
    oldOmega=w.omega
    for(const w of wheels){
      const [l,h]=w.pair
      close(w.normal,l.normal+h.normal)
      close(w.f,l.f+h.f)
      close(w.heat,l.heat+h.heat)
      for(const p of w.pair)assert.ok(Math.abs(p.f)<=p.normal*p.mu+1e-6)
      if(l.mu===.09&&h.mu===.34&&Math.abs(l.f-l.normal*l.mu)<1e-5&&h.f<h.normal*h.mu-100&&
        Math.abs(l.a-h.a)>1e-6)sticking=true
    }
    peak=Math.max(peak,Math.abs(ledger.residual_J))
  })
  assert.ok(sticking&&peak<.001)
  const mirror=run({...opts,patch_side:"right",ride:{...opts.ride,side:"left"}})
  const control=run({...opts,patch_side:"both",ride:{...opts.ride,side:"mean"}})
  const legacy=run({...opts,patch_side:undefined,ride:{length_m:.6,depth_mm:4}})
  for(const [i,f] of a.frames.entries()){
    for(const [j,w] of f.axles.entries()){
      const rev=mirror.frames[i].axles[j]
      close(w.pair.left.contact_N,rev.pair.right.contact_N)
      close(w.pair.right.normal_N,rev.pair.left.normal_N)
      close(f.ride[0].roll.wheel_rad[j],-mirror.frames[i].ride[0].roll.wheel_rad[j],1e-12)
      const c=control.frames[i].axles[j],b=legacy.frames[i].axles[j]
      close(c.pair.left.normal_N,b.normal_N/2)
      close(c.pair.right.contact_N,b.contact_N/2)
      close(c.omega_rad_s,b.omega_rad_s)
      close(c.heat_J,b.heat_J)
    }
  }
  const result=comparison(a,x=>run(x))
  assert.ok(result.selected_minus_mean.min_N < -30000&&result.selected_minus_mean.peak_slip_mps>.001)
  assert.equal(result.mean.peak_roll_rad,0)
  const trace=windowAt(a,0,replay)
  assert.equal(trace.rows.length,801)
  const wheel=a.ride.units[0].axles[0].right
  assert.equal(trace.rows[400].pair.right.normal_N,wheel.min_N)
  assert.ok(Math.min(...a.frames.map(f=>f.axles[0].pair.right.normal_N))>wheel.min_N)
  const fast={...train,mph:30},bad=run({...opts,patch_side:"both",ride:{...opts.ride,depth_mm:10}},fast)
  assert.match(bad.reason,/right wheel support/)
  assert.ok(bad.ride.refused.axle_N>100000&&bad.ride.refused.wheel_N<=0)
  assert.ok(bad.ride.units[0].axles.every(w=>w.left.min_N>0&&w.right.min_N>0))
  assert.equal(comparison(bad,x=>run(x,fast)).selected_minus_mean,null)
  assert.equal(comparison(run({...opts,duration_s:1}),x=>run(x)).selected_minus_mean,null)
  assert.throws(()=>run({...opts,patch_side:"starboard"}))
  const remote=run({...opts,drive:null,power:{...power,rear:1}}, {...train,engines:2})
  assert.equal(remote.ride.units[1].slot,8)
  assert.equal(remote.ride.units[1].roll.peak_wheel_rad,0)
  assert.ok(remote.ride.units[0].roll.peak_wheel_rad>.004)
  for(const w of remote.frames.at(-1).axles.slice(6))close(w.pair.left.normal_N,w.pair.right.normal_N)
  console.log("Mirrored, symmetric, one shaft, split saturation, matched minimum, early stop",peak,bad.ride.refused)
}

function records(){
  const opts={...options,ride:{record},duration_s:3}
  const bed=seats([[0],[80]],10,opts.ride)
  close(bed.rise(28.2),-.0005)
  close(bed.difference(28.2),-.0015)
  for(const x of [0,18,19,21])close(profile(opts.ride).difference(x),0)
  assert.throws(()=>profile({...opts.ride,side:"right"}))
  for(const bad of [{facing:"rear"},{source:""},{positive:"down"},{rows:record.rows.toReversed()},
    ...[{right_mm:null},{left_mm:16},{right_mm:9,station_m:18.05},{station_m:19}].map(
      change=>({rows:[record.rows[0],{...record.rows[1],...change},record.rows[2]]}))])
    assert.throws(()=>validate({...record,...bad}))
  const replay=cb=>run(opts,train,cb),loads=[]
  const a=replay(({wheels})=>loads.push(wheels[0].pair.map(p=>p.normal)))
  const residual=compareRide(a,observations,replay)
  for(const [i,{start_s,end_s}] of observations.rows.entries()){
    for(const j of [0,1]){
      let sum=0
      // Each synthetic boundary falls on a half-step. Count both halves.
      for(let t=Math.round(8000*start_s);t<Math.round(8000*end_s);t++)sum+=loads[Math.floor(t/2)][j]
      close(residual.rows[i][j?"modeled_right_N":"modeled_left_N"],sum/(8000*(end_s-start_s)),1e-5)
    }
  }
  assert.ok(residual.rows[0].modeled_left_N>residual.rows[0].modeled_right_N)
  assert.equal(residual.residuals.length,3)
  assert.equal(residual.independent_validation,null)
  for(const bad of [{slot:2},{axle:7},{profile_id:"x"},{facing:"reverse"},{time_zero:"GPS"},
    {rows:observations.rows.toReversed()},...[{end_s:4},{left_N:0},{right_N:null},{start_s:2.3671}].map(
      change=>({rows:[observations.rows[0],{...observations.rows[1],...change}]}))])
    assert.throws(()=>compareRide(a,{...observations,...bad},replay))
  console.log("Both rails, matching identifiers, signed channels, half-step exposure windows, malformed input")
}

function sweep(){
  const pairs=[]
  for(const mph of [12,18,30])for(const length_m of [.6,1.2,1.8])for(const depth_mm of [5,10]){
    const p={...train,mph},opts={...options,ride:{side:"right",length_m,depth_mm}}
    const a=run(opts,p)
    const match=comparison(a,x=>run(x,p))
    pairs.push({mph,length_m,depth_mm,...match,refused:a.ride.refused??null})
  }
  const valid=pairs.filter(p=>p.selected_minus_mean)
  const span=f=>[Math.min(...valid.map(f)),Math.max(...valid.map(f))]
  const results={count:pairs.length,complete:valid.length,min_N:span(p=>p.active.min_N),
    delta_N:span(p=>p.selected_minus_mean.min_N),delta_mps:span(p=>p.selected_minus_mean.peak_slip_mps),
    residual_J:Math.max(...pairs.map(p=>p.active.roll_residual_J)),stopped:pairs.filter(p=>p.reason)}
  assert.equal(pairs.length,18)
  assert.equal(valid.length,17)
  assert.match(results.stopped[0].reason,/right wheel support/)
  assert.ok(results.stopped[0].refused.axle_N>100000)
  assert.ok(results.delta_N[1]<0&&results.delta_mps[0]<0&&results.delta_mps[1]>0)
  assert.ok(results.residual_J<1e-6&&valid.every(p=>p.active.reached===6&&p.mean.reached===6))
  console.log(JSON.stringify(results))
  const report={edition,train,options,origin,results,pairs}
  if(process.env.FRR_SWEEP_COMPARE){
    assert.deepEqual(report,JSON.parse(fs.readFileSync(process.env.FRR_SWEEP_COMPARE,"utf8")))
    console.log("All crosslevel pairs agree with the other edition")
  }
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"twist-sweep.json"),JSON.stringify(report,null,2),{flag:"wx"})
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
      if(keep)save("crosslevel.json",bytes)
      return JSON.parse(bytes)
    }
    const url=pathToFileURL(file).href
    const {FRR_LAUNCH,FRR_BOOKMARK}=process.env
    await page.goto(FRR_LAUNCH?pathToFileURL(FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    await el("demoTwist").click()
    await ready()
    await el("rideMin").click()
    await ready()
    assert.equal(await el("rideStep").inputValue(),"400")
    assert.match(await el("leftLoad").textContent(),/155.93 kN/)
    assert.match(await el("rightLoad").textContent(),/91.88 kN/)
    assert.match(await el("metrics").textContent(),/− left.*mrad.*14.03 kN.*31.24 kN/)
    await page.evaluate(()=>window.scrollTo(0,0))
    save("crosslevel.png",await page.screenshot())
    const image=await canvas.screenshot()
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/91.88 vs mean 123.8 kN/)
    save("crosslevel-history.png",await el("ridePanel").screenshot())
    const a=await download(true),ref=run()
    assert.equal(a.ride.calibration,null)
    assert.equal(a.edition,edition)
    assert.equal(a.build_id,await el("edition").getAttribute("data-build"))
    close(a.ride_comparison.selected_minus_mean.peak_slip_mps,comparison(ref,x=>run(x)).selected_minus_mean.peak_slip_mps,1e-6)
    const w=windowAt(ref,0,cb=>run(options,train,cb))
    assert.equal(a.ride_window.rows.length,801)
    assert.equal(a.ride_window.center_s,w.center_s)
    for(const [i,r] of a.ride_window.rows.entries()){
      for(const side of ["left","right"])for(const key of ["normal_N","contact_N","heat_J","mu"])
        close(r.pair[side][key],w.rows[i].pair[side][key],1e-5)
      for(const key of ["crosslevel_m","wheel_rad","truck_rad"])for(const [j,v] of r.state.roll[key].entries())
        close(v,w.rows[i].state.roll[key][j],1e-9)
    }
    await el("rideStep").fill("501")
    await ready()
    assert.ok(!image.equals(await canvas.screenshot()))
    await el("sectionView").selectOption("left")
    await ready()
    assert.ok(await el("railLoads").isHidden())
    const left=await canvas.screenshot()
    save("journal-left.png",left)
    await el("sectionView").selectOption("right")
    await ready()
    assert.ok(!left.equals(await canvas.screenshot()))
    assert.equal(await el("rideStep").inputValue(),"501")
    await el("sectionView").selectOption("pair")
    await el("ridePick").selectOption("6")
    await el("rideMax").click()
    await ready()
    assert.ok(await el("railLoads").isVisible())
    assert.ok(await el("rightLoad").isVisible()&&await el("leftLoad").isVisible())
    assert.equal((await download()).ride_window.axle,6)
    await el("ridePick").selectOption("1")
    await el("patchSide").selectOption("right")
    await ready()
    assert.equal((await download()).ride_comparison,undefined)
    assert.equal(await el("rideDelta").textContent(),"")
    await el("patchSide").selectOption("left")
    const upload=(id,obj)=>el(id).setInputFiles({name:"test.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(obj))})
    const says=(id,x)=>page.waitForFunction(([key,s])=>document.getElementById(key).textContent.includes(s),[id,x])
    await upload("rideFile",record)
    await says("rideSource","paired")
    assert.ok(await el("dipSide").isDisabled())
    await upload("readSensors",observations)
    await says("residuals","paired windows")
    const local=await download()
    assert.deepEqual(local.input.ride.record,record)
    const opts={...options,ride:{record}},check=compareRide(run(opts),observations,cb=>run(opts,train,cb))
    close(local.comparison.rows[0].modeled_right_N,check.rows[0].modeled_right_N,1e-5)
    await upload("readSensors",{...observations,facing:"rear"})
    await says("residuals","refused")
    assert.equal((await download()).comparison,null)
    await upload("rideFile",{...record,facing:"rear"})
    await says("rideSource","refused")
    await el("rideReset").click()
    await el("rideDepth").selectOption("10")
    await el("patchSide").selectOption("both")
    await el("mph").fill("30")
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/withheld.*right wheel support/)
    await el("demoRide").click()
    await ready()
    assert.ok(await el("sectionView").isHidden())
    assert.ok(await el("railLoads").isHidden())
    assert.equal((await download()).ride.roll,undefined)
    await el("demoTwist").click()
    await page.setViewportSize({width:390,height:900})
    await ready()
    await el("stage").evaluate(e=>e.scrollIntoView({block:"center"}))
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    assert.ok(await el("railLoads").isVisible())
    save("crosslevel-phone.png",await page.screenshot())
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href)
      await page.waitForURL(url+"#distributed")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
    }
    await page.goto("about:blank")
    await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
    await page.goto(url+"#crosslevel")
    await ready()
    assert.equal(await canvas.getAttribute("data-backend"),"exact-webgl")
    await el("rideMin").click()
    await ready()
    assert.match(await el("rightLoad").textContent(),/91.88 kN/)
    assert.deepEqual(errors,[])
    console.log("Offline crosslevel, journals, 801 samples, matched control, paired instruments, separation, phone and WebGL",FRR_BOOKMARK||url)
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else{
  mechanics()
  coupled()
  records()
  if(process.argv.includes("--sweep"))sweep()
}
