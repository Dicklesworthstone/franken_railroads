// BDX-0095. Offline. FRR_TWIN points to a built Mojave viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {arrange,edition}=require("./formation.js")
const {simulate,defaults}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {Suspension,design,seats,comparison,compareRide,validate,profile,travel,windowAt}=require("./suspension.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const route=orient(read("relief").route,false)

const train={engines:1,cars:6,load:.35,mph:18,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:0,rear:0,after:0,delay_s:0,loading:0,changes:[]}
const options={command:1,coupling:{},drive:{},ride:{length_m:1.2},power}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}

const close=(x,y,tol=1e-7)=>assert.ok(Math.abs(x-y)<=tol,x+" vs "+y)
const record={schema:"frr.rail-profile/v1",profile_id:"hollow",source:"Synthetic triangle",
  positive:"up",datum:"initial_pilot",rows:[{station_m:18,offset_mm:0},
    {station_m:18.8,offset_mm:-5},{station_m:19.6,offset_mm:0}]}
const observations={schema:"frr.ride-observations/v1",unit_id:"test",profile_id:"hollow",
  source:"Synthetic channels",positive:"up",time_zero:"command",unit:1,slot:1,axle:1,rows:[
    {start_s:2.400125,end_s:2.400625,normal_N:306000,deck_mps2:.05},
    {start_s:2.49025,end_s:2.4905,normal_N:300000,deck_mps2:0}]}

function mechanics(){
  const control=run({...options,duration_s:1})
  const geom=control.geometry,h=.0005,m=control.coupling.masses_kg[0]
  const u={i:0,slot:0,body:{distance:0,v:0},normal:m*9.80665,transfer:0,offset:0}
  const ride=new Suspension([u],m,geom,{depth_mm:0},h)
  const a=ride.units[0]
  assert.equal(ride.prepare(),null)
  ride.advance(1)
  assert.ok(a.q.every(x=>x===0))
  u.transfer=25000
  const {M,links}=ride.system
  let loss=0
  // Hold the step for 20 s to let the pitch oscillation settle.
  for(let n=2;n<=40000;n++){
    const before=a.v.slice()
    assert.equal(ride.prepare(),null)
    ride.advance(n)
    const impulse=M.reduce((sum,m,i)=>sum+([1,3,5].includes(i)?0:m*(a.v[i]-before[i])),0)
    close(impulse,h*(a.normal.slice(0,6).reduce((s,x)=>s+x,0)-u.normal),1e-8)
    for(const {B,c} of links){
      const rate=B.reduce((s,[i,b])=>s+b*(a.v[i]+before[i])/2,0)
      loss+=h*c*rate**2
    }
  }
  const energy=M.reduce((s,m,i)=>s+.5*m*a.v[i]**2,0)+links.reduce((s,{k,B})=>
    s+.5*k*B.reduce((z,[i,b])=>z+b*a.q[i],0)**2,0)
  close(u.transfer*geom.truck_centers_m*a.q[1],energy+loss)
  close(a.stats.loss_J,loss)
  assert.ok(loss>0&&a.q[1]>0)
  for(let j=0;j<6;j++)close(a.normal[j],(u.normal/2+(j<3?-1:1)*u.transfer)/3,1)
  const mins=[.001,.0005,.00025,.000125].map(dt_s=>
    run({...options,dt_s,duration_s:3}).ride.units[0].axles[0].min_N)
  assert.ok(Math.abs(mins[2]-mins[3])<Math.abs(mins[0]-mins[3])&&Math.abs(mins[2]-mins[3])<100)
  console.log("Static transfer, impulse, independent pitch work, loss and refinement · N",mins)
}
function profiles(){
  const f=profile({record})
  const shape=seats([[0],[18],[38],[43]],18,{record})
  assert.deepEqual(shape.path,[[0],[18],[36],[36.8],[37.6],[38],[43]])
  close(shape.rise(36.8),-.005)
  const dip=seats([[0],[40]],0,options.ride)
  assert.ok(dip.path.length>=51)
  close(dip.rise(18.6),-.005)
  for(const [s,y] of [[0,0],[18.4,-.0025],[18.8,-.005],[19.2,-.0025],[22,0]])close(f.at(s),y)
  const changed=row=>[record.rows[0],row,record.rows[2]]
  for(const bad of [{positive:"down"},{source:" "},{datum:"GPS"},{rows:[]},
    ...[[-1,4],[18,0],[18.02,0],[18.1,10],[18.8,16],[18.8,null],[20,0]].map(
      ([station_m,offset_mm])=>({rows:changed({station_m,offset_mm})})),
    {rows:record.rows.map(r=>({...r,offset_mm:1}))}])
    assert.throws(()=>validate({...record,...bad}))
  for(const x of [{record,depth_mm:1},{record:null},{length_m:0},{damping:NaN},{depth_mm:11},{depth_m:1}])
    assert.throws(()=>profile(x))
  const config={...options,ride:{record},duration_s:5}
  const check=[]
  let n=0
  const a=run(config,train,({ride,dt})=>{
    n++
    const u=ride.units[0]
    if(n>=9601&&n<=9603)check.push([u.normal[0],u.accel])
    for(let j=0;j<6;j++)close(u.rail[j],f.at(u.station-ride.system.geom.offsets_m[j]))
    assert.ok(u.stats.peak_residual_J<1e-6)
  })
  const stats=a.ride.units[0].axles
  for(let i=1;i<6;i++)assert.ok(stats[i].entry_s>stats[i-1].entry_s)
  const replay=cb=>run(config,train,cb)
  const result=compareRide(a,observations,replay)
  const mean=j=>(check[0][j]+2*check[1][j]+check[2][j])/4
  close(result.rows[0].modeled_N,mean(0),1e-5)
  close(result.rows[0].modeled_mps2,mean(1))
  assert.equal(result.independent_validation,null)
  for(const bad of [{slot:2},{unit:2},{axle:0},{profile_id:"other"},{positive:"down"},
    {rows:observations.rows.toReversed()},{rows:observations.rows.map(r=>({...r,end_s:6}))},
    {rows:observations.rows.map(r=>({...r,deck_mps2:null}))}])
    assert.throws(()=>compareRide(a,{...observations,...bad},replay))
  console.log("Six spatial offsets, profile limits, independent paired means and timing refusals")
}
function coupled(){
  const config={...options,duration_s:5}
  let cap=false,low=Infinity,samples=0
  const a=run(config,train,({wheels,ride})=>{
    samples++
    for(const [j,w] of wheels.entries()){
      close(w.normal,ride.units[0].normal[j])
      assert.ok(Math.abs(w.f)<w.mu*w.normal+1e-6)
      if(Math.abs(w.f)>w.mu*w.normal-1e-6&&ride.units[0].rail[j]<-.001)cap=true
    }
    low=Math.min(low,wheels[0].normal)
  })
  assert.ok(cap)
  assert.equal(a.steps,samples)
  assert.equal(a.ride.units[0].axles[0].min_N,low)
  const c=comparison(a,x=>run(x))
  assert.ok(c.selected_minus_flat.min_N<-1000&&Math.abs(c.selected_minus_flat.peak_slip_mps)>1e-6)
  const trace=windowAt(a,0,cb=>run(config,train,cb))
  assert.equal(trace.rows.length,801)
  assert.equal(trace.rows[400].normal_N,low)
  // The first minimum lands exactly on a display frame, the next does not.
  assert.equal(Math.min(...a.frames.map(f=>f.axles[0].normal_N)),low)
  const second=windowAt(a,1,cb=>run(config,train,cb))
  assert.equal(second.rows[400].normal_N,a.ride.units[0].axles[1].min_N)
  assert.ok(Math.min(...a.frames.map(f=>f.axles[1].normal_N))>second.rows[400].normal_N)
  assert.ok(trace.rows.some(r=>Math.abs(travel(r.state,0,a.geometry.pitch_m))>.001))
  const remote=run({...config,drive:null,power:{...power,rear:1}}, {...train,engines:2})
  assert.equal(remote.ride.units[1].slot,8)
  assert.equal(remote.ride.units[1].axles[0].entry_s,null)
  assert.equal(remote.frames.at(-1).ride.length,2)
  const fast={...train,mph:30}
  const stop=run({...config,ride:{depth_mm:10,length_m:.6}},fast)
  assert.match(stop.reason,/Loss of support/)
  assert.ok(stop.ride.units[0].axles.every(a=>a.min_N>0&&a.max_s<=stop.integrated_s&&a.min_s<=stop.integrated_s))
  assert.equal(comparison(stop,x=>run(x,fast)).selected_minus_flat,null)
  console.log("Traction cap, changed slip, solver minimum, rear placement and separation stop",c)
}
function sweep(){
  const pairs=[]
  for(const mph of [12,18,30])for(const length_m of [.6,1.2,3])for(const damping of [.5,1,2]){
    const p={...train,mph},ride={depth_mm:8,length_m,damping}
    const a=run({...options,ride},p)
    pairs.push({mph,ride,...comparison(a,x=>run(x,p))})
  }
  assert.equal(pairs.length,27)
  const completed=pairs.filter(v=>v.selected_minus_flat)
  const range=f=>[Math.min(...completed.map(f)),Math.max(...completed.map(f))]
  const results={completed:completed.length,stopped:pairs.filter(v=>!v.selected_minus_flat).map(v=>[v.mph,v.ride,v.active.reason,v.flat.reason]),
    minimum_N:range(v=>v.active.min_N),maximum_N:range(v=>v.active.max_N),
    delta_slip_mps:range(v=>v.selected_minus_flat.peak_slip_mps),
    lower_slip:completed.filter(v=>v.selected_minus_flat.peak_slip_mps<0).length,
    residual_J:Math.max(...pairs.flatMap(v=>[v.active.peak_residual_J,v.flat.peak_residual_J]))}
  console.log(JSON.stringify(results))
  assert.ok(results.residual_J<1e-6)
  const report={edition,origin,train,options,design,results,pairs}
  if(process.env.FRR_SWEEP_COMPARE){
    assert.deepEqual(report,JSON.parse(fs.readFileSync(process.env.FRR_SWEEP_COMPARE,"utf8")))
    console.log("All fields agree with the other edition")
  }
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,"suspension-sweep.json"),
    JSON.stringify(report,null,2),{flag:"wx"})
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
      if(keep)save("suspension.json",bytes)
      return JSON.parse(bytes)
    }
    const url=pathToFileURL(file).href
    const {FRR_LAUNCH,FRR_BOOKMARK}=process.env
    await page.goto(FRR_LAUNCH?pathToFileURL(FRR_LAUNCH).href:url+"#distributed")
    await page.waitForURL(url+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    await el("demoRide").click()
    await ready()
    assert.equal(await el("lens").inputValue(),"ride")
    assert.match(await el("title").textContent(),/U1 · axle 1 · primary suspension/)
    const before=await canvas.screenshot()
    await page.evaluate(()=>window.scrollTo(0,0))
    save("suspension.png",await page.screenshot())
    await el("ridePick").selectOption("2")
    await el("rideMin").click()
    await ready()
    assert.equal(await el("rideStep").inputValue(),"400")
    assert.match(await el("rideMode").textContent(),/4,000 Hz/)
    assert.match(await el("rideStats").textContent(),/290.56 kN.*294.61 kN/)
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/vs flat/)
    save("suspension-history.png",await el("ridePanel").screenshot())
    const a=await download(true)
    assert.equal(a.build_id,await el("edition").getAttribute("data-build"))
    assert.equal(a.edition,edition)
    const expected=run(),w=windowAt(expected,1,cb=>run(options,train,cb))
    const pair=comparison(expected,x=>run(x))
    assert.equal(a.ride.calibration,null)
    assert.equal(a.ride_window.axle,2)
    assert.equal(a.ride_window.cursor_s,w.center_s)
    assert.equal(a.ride_window.rows.length,w.rows.length)
    close(a.ride_comparison.selected_minus_flat.peak_slip_mps,pair.selected_minus_flat.peak_slip_mps,1e-6)
    for(const [i,row] of a.ride_window.rows.entries()){
      for(const k of ["seconds","normal_N","contact_N","distance_m","angle_rad","slip_mps"])
        close(row[k],w.rows[i][k],1e-5)
      for(const k of Object.keys(row.state)){
        const target=[w.rows[i].state[k]].flat()
        for(const [j,x] of [row.state[k]].flat().entries())close(x,target[j],1e-8)
      }
    }
    await el("rideStep").fill("601")
    await ready()
    assert.ok(!before.equals(await canvas.screenshot()))
    assert.match(await el("metrics").textContent(),/-4.96 mm/)
    await el("drive").click()
    await page.waitForFunction(()=>document.querySelector("#rideStep").valueAsNumber>615)
    await el("drive").click()
    await ready()
    assert.equal(await el("drive").textContent(),"Resume")
    await el("rideMax").click()
    assert.equal((await download()).ride_window.center_s,expected.ride.units[0].axles[1].max_s)
    await el("drivePeak").click()
    await ready()
    assert.ok(await el("rideStep").isHidden())
    assert.equal((await download()).ride_window,undefined)
    await el("rideEntry").click()
    await ready()
    assert.ok(await el("microStep").isHidden())
    assert.equal((await download()).drive_window,undefined)
    await el("rideWide").click()
    await el("ridePlot").click()
    const upload=(id,obj)=>el(id).setInputFiles({name:"test.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(obj))})
    const says=(id,x)=>page.waitForFunction(([key,s])=>document.getElementById(key).textContent.includes(s),[id,x])
    await upload("rideFile",record)
    await says("rideSource","hollow")
    assert.equal(await el("rideDelta").textContent(),"")
    assert.ok(await el("rideDepth").isDisabled())
    await upload("readSensors",observations)
    await says("residuals","paired windows")
    const local=await download()
    assert.deepEqual(local.input.ride.record,record)
    const opts={...options,ride:{record}}
    const ref=compareRide(run(opts),observations,cb=>run(opts,train,cb))
    close(local.comparison.rows[0].modeled_N,ref.rows[0].modeled_N,1e-5)
    await upload("readSensors",{...observations,profile_id:"other"})
    await says("residuals","refused")
    assert.equal((await download()).comparison,null)
    await upload("rideFile",{...record,datum:"unknown"})
    await says("rideSource","refused")
    assert.equal((await download()).input.ride.record,undefined)
    await el("rideReset").click()
    await el("rideLength").selectOption("0.6")
    await el("rideDepth").selectOption("10")
    await el("mph").fill("30")
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/withheld.*Loss of support/)
    await el("demoPower").click()
    assert.ok(await el("ridePanel").isHidden())
    await el("rideEnabled").check()
    await el("rideUnit").selectOption({value:"2"})
    await el("inspectRide").click()
    await ready()
    assert.match(await el("title").textContent(),/U3 · axle 2/)
    assert.match(await el("rideStats").textContent(),/Slot 21/)
    assert.ok(await el("rideEntry").isDisabled())
    await el("demoRide").click()
    await page.setViewportSize({width:390,height:900})
    await ready()
    await el("stage").evaluate(e=>e.scrollIntoView({block:"center"}))
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("suspension-phone.png",await page.screenshot())
    await el("rideEnabled").uncheck()
    assert.equal(await el("lens").inputValue(),"cab")
    assert.equal((await download()).ride,undefined)
    if(FRR_BOOKMARK){
      await page.goto(pathToFileURL(FRR_BOOKMARK).href)
      await page.waitForURL(url+"#distributed")
      await ready()
      assert.equal(await el("edition").textContent(),edition)
    }
    await page.goto("about:blank")
    await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
    await page.goto(url+"#suspension")
    await ready()
    assert.equal(await canvas.getAttribute("data-backend"),"exact-webgl")
    await el("rideEntry").click()
    await ready()
    assert.equal(await el("rideStep").inputValue(),"400")
    assert.deepEqual(errors,[])
    console.log("Offline suspension, 801 samples, matched reference, cross-mode replay, paired instruments, refusal, rear unit, phone and WebGL",FRR_BOOKMARK||url)
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else{
  mechanics()
  profiles()
  coupled()
  if(process.argv.includes("--sweep"))sweep()
}
