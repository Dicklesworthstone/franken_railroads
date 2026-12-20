// BDX-0090. Run against a real offline Mojave export, with FRR_TWIN set.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {settings,effort}=require("./coupling.js")
const {geometry,simulate,challenge}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {pound}=require("./traction.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const m=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const p={engines:2,cars:18,load:.8,mph:18,rolling:.002,efficiency:.33}
const route=orient(read("relief").route,false)
const base=evaluate(route,engine,m,p),origin=60889
const study=(options,check,at=origin)=>simulate(route,base,engine,m,p,at,{coupling:{},...options},check)
function near(value,expected,tolerance,label){
  if(!(Math.abs(value-expected)<=tolerance))assert.fail(label+" · "+value+" vs "+expected+" ± "+tolerance)
}

function gear(){
  const reference=require("./gear_reference.json")
  const g={half_gap_m:.006,stiffness_N_m:7500000,damping_Ns_m:640000}
  assert.equal(reference.samples.length,16)
  assert.equal(reference.revision,require("./contact.json").revision)
  for(const [x,dx,dt,force,change,loss] of reference.samples){
    const f=effort(g,x,dx,dt)
    const initial=.5*g.stiffness_N_m*Math.max(0,Math.abs(x)-g.half_gap_m)**2
    near(f.mean,force,1e-6,"fs-time mean effort")
    near(f.stored-initial,change,1e-8,"fs-time potential")
    near(f.loss,loss,1e-8,"fs-time damping")
    near(f.mean*dx,f.stored-initial+f.loss,1e-8,"link work")
    assert.ok(f.loss>=0)
  }
  for(const invalid of [{slack_m:NaN},{slack_m:-.001},{damping_Ns_m:-1},{stiffness_factor:0}]){
    assert.throws(()=>settings(invalid),/Invalid coupling/)
  }
  console.log("gear · 16 fs-time effort, energy and loss samples including both flanks and slack")
}

function consist(command,at=origin){
  const n=p.engines+p.cars,initial=p.mph*.44704
  const v=Array(n).fill(initial),x=Array(n).fill(0),omega=Array(6*p.engines).fill(initial/geometry(engine).radius_m)
  const grades=route.grades.filter(([s])=>s<at+1000).reverse()
  let steps=0,worst=0,loss=0,ext=0,difference=0,draft=0,buff=0
  const seen=new Set()
  const trial=study({command},({chain,units,wheels,ledger,inertia,r,dt})=>{
    const {bodies,links,gear:g}=chain
    assert.equal(bodies.length,n)
    assert.equal(links.length,n-1)
    let stored=0,offset=0
    for(const [j,w] of wheels.entries()){
      const i=Math.floor(j/6)
      near(inertia*(w.omega-omega[j]),dt*(w.torque-r*w.f),1e-10,"wheel torque impulse")
      near(w.dx,dt*.5*(r*(omega[j]+w.omega)-v[i]-bodies[i].v),2e-14,"local wheel creep")
      omega[j]=w.omega
    }
    for(let i=0;i<n;i++){
      const b=bodies[i]
      const kg=(i<p.engines?engine.nominal_lb:m.dimensions.light_lb+p.load*m.dimensions.limit_lb)*pound
      const length=i<p.engines?engine.pulling_m:m.size.length
      const station=at+x[i]-offset-length/2
      const grade=grades.find(([s])=>station>=s)[1]
      seen.add(grade)
      const drag=9.80665*kg*(grade+p.rolling)/Math.hypot(1,grade)
      const draw=(links[i]?.force??0)-(links[i-1]?.force??0)
      near(b.draw,draw,1e-8,"pair forces")
      near(b.drag,drag,1e-7,"center grade and rolling load")
      near(kg*(b.v-v[i])/dt,(units[i]?.pull??0)-drag-draw,1e-5,"body impulse")
      const dx=dt*.5*(v[i]+b.v)
      near(b.distance,x[i]+dx,1e-11,"body distance")
      ext+=drag*dx
      x[i]=b.distance
      v[i]=b.v
      offset+=length
      if(i){
        const l=links[i-1],separation=x[i-1]-x[i]
        const stroke=Math.sign(separation)*Math.max(0,Math.abs(separation)-g.half_gap_m)
        near(l.stroke,stroke,1e-10,"stroke excluding slack")
        assert.ok(l.loss>=0&&Math.abs(stroke)<=g.travel_m)
        stored+=.5*g.stiffness_N_m*stroke**2
        loss+=l.loss
        draft=Math.max(draft,l.force)
        buff=Math.max(buff,-l.force)
      }
    }
    near(ledger.gear_stored_J,stored,1e-4,"gear potential from distances")
    near(ledger.gear_loss_J,loss,1e-6,"gear dissipation")
    near(ledger.external_J,ext,1e-5,"external work")
    worst=Math.max(worst,Math.abs(ledger.residual_J))
    difference=Math.max(difference,Math.abs(v[0]-v[n-1]))
    steps++
  },at)
  assert.equal(trial.reason,null)
  assert.equal(steps,48000)
  assert.equal(trial.frames.length,601)
  assert.ok(worst<.001&&loss>0&&difference>.2)
  assert.equal(draft,trial.coupling.peak.draft_N)
  assert.equal(buff,trial.coupling.peak.buff_N)
  assert.ok(command>0?draft>buff:buff>draft)
  if(at!==origin)assert.ok(seen.size>=3)
  for(const f of trial.frames){
    near(f.station_m-at,f.vehicles.distance_m[0],1e-7,"head station")
    f.axles.forEach((a,j)=>near(a.slip_mps,a.omega_rad_s*trial.geometry.radius_m-
      f.vehicles.speed_mps[Math.floor(j/6)],1e-12,"exported slip"))
  }
  console.log("consist · 20 bodies, 19 links, 12 wheelsets",{command,at,steps,worst_J:worst,draft,buff,grades:seen.size})
  return trial
}

function refinement(run){
  const fine=study({dt_s:.000125})
  near(fine.coupling.peak.draft_N/run.coupling.peak.draft_N,1,.002,"peak draft refinement")
  near(fine.frames.at(-1).speed_mps,run.frames.at(-1).speed_mps,.005,"head speed refinement")
  const flat={...route,grades:[[0,0]]},params={...p,rolling:0}
  const coast=simulate(flat,evaluate(flat,engine,m,params),engine,m,params,origin,{coupling:{},command:0})
  for(const f of coast.frames){
    for(const force of f.vehicles.force_N)near(force,0,1e-6,"free roll force")
    for(const speed of f.vehicles.speed_mps)near(speed,p.mph*.44704,1e-10,"free roll speed")
  }
  const arrival=t=>t.frames.find(f=>f.vehicles.force_N.at(-1)>10000).seconds
  const nominal=arrival(run),stiff=arrival(study({coupling:{stiffness_factor:2}}))
  const loose=arrival(study({coupling:{slack_m:.025}}))
  assert.ok(stiff>0&&stiff<nominal&&nominal<loose)
  const short=study({coupling:{stiffness_factor:.5}})
  assert.equal(short.reason,"Draft gear travel exceeded")
  assert.ok(short.coupling.peak.stroke_m<=short.coupling.travel_m&&short.integrated_s<12)
  assert.ok(short.last_sample_s<=short.integrated_s&&short.integrated_s-short.last_sample_s<.02)
  console.log("refinement · half step, free roll, stroke stop, first rear sample above 10 kN",
    {nominal,stiff,loose,refined_N:fine.coupling.peak.draft_N,stop_s:short.integrated_s})
}

// Synthetic, deliberately biased load-cell data exercise import and
// quadrature only. No physical validation is claimed for these rows.
function measurements(run){
  const {compareForce}=require("./axles.js")
  const force=[]
  const replay=observe=>study({},observe)
  replay(({chain})=>force.push(chain.links[1].force))
  const j=12804,dt=run.input.dt_s
  const a=(.5*force[j]+force[j+1]+force[j+2]+.5*force[j+3])/3
  const b=force.slice(-6).reduce((x,y)=>x+y)/6
  const record={schema:"frr.coupler-observations/v1",unit_id:"numerics",source:"synthetic",
    engines:2,cars:18,link:2,time_zero:"command",positive:"draft",rows:[
      {start_s:(j+.5)*dt,end_s:(j+3.5)*dt,mean_force_N:a+50},
      {start_s:12-6*dt,end_s:12,mean_force_N:b-100}]}
  const result=compareForce(run,record,replay)
  near(result.rows[0].modeled_N,a,1e-6,"fractional boundaries")
  near(result.rows[1].modeled_N,b,1e-6,"final measurement")
  near(result.residuals[0].bias,50,1e-6,"duration weighted bias")
  near(result.residuals[0].rmse,Math.sqrt(7500),1e-6,"duration weighted RMSE")
  assert.equal(result.independent_validation,null)
  for(const change of [{source:""},{positive:"buff"},{link:0},{link:20},{cars:17},{time_zero:"entry"},
    ...[{end_s:13},{start_s:3},{mean_force_N:null},{start_s:12}].map(v=>
      ({rows:[record.rows[0],{...record.rows[1],...v}]}))]){
    assert.throws(()=>compareForce(run,{...record,...change},replay),/Check/)
  }
  assert.throws(()=>compareForce({...run,coupling:null},record,replay),/coupled mode/)
  console.log("measurements · synthetic force windows, bias, gaps, timing and wrong consist")
}

function evidence(){
  const result=challenge(engine,true)
  assert.equal(result.axle_validation,null)
  assert.equal(result.scores.length,2)
  near(result.constant_speed.position_rmse_m,5.36448,.0001,"constant-speed countermetric")
  for(const s of result.scores){
    assert.equal(s.steps,184000)
    assert.equal(s.coupling.force_validation,null)
    assert.equal(s.coupling.masses_kg.length,107)
    assert.equal(s.residuals.length,5)
    assert.equal(s.residuals.filter(r=>r.error_mph!==null).length,1)
    assert.ok(s.last_axle_torques_Nm.every((v,i)=>i>=12&&i<18?v===0:v<0))
    assert.ok(s.position_rmse_m>result.constant_speed.position_rmse_m)
    near(s.position_rmse_m,s.grade===-.0076?9.5882:6.16477,.0001,"TSB position RMSE")
    near(s.final_error_mph,s.grade===-.0076?-.82856:.07705,.0001,"exit speed error")
    console.log("evidence · TSB five positions, one exit speed, no force measurements",
      s.grade,s.position_rmse_m,s.final_error_mph)
  }
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({offline:true,viewport:{width:1440,height:1000}})
    const errors=[]
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.setDefaultTimeout(90000)
    const el=id=>page.locator("#"+id),canvas=page.locator("#stage canvas")
    const ready=async()=>{
      await page.waitForFunction(()=>["true","failed"].includes(document.querySelector("#stage canvas")?.dataset.ready))
      assert.deepEqual(errors,[])
      assert.equal(await canvas.getAttribute("data-ready"),"true")
    }
    const save=(name,data)=>{
      if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name),data,{flag:"wx"})
    }
    async function download(keep=false){
      const event=page.waitForEvent("download")
      await el("saveTrace").click()
      const stream=await (await event).createReadStream(),chunks=[]
      for await(const chunk of stream)chunks.push(chunk)
      const data=Buffer.concat(chunks)
      if(keep)save("coupled-trial.json",data)
      return JSON.parse(data)
    }
    const num=(x,n)=>x.toLocaleString("en-US",{maximumFractionDigits:n})
    async function match(run,j){
      await ready()
      assert.equal(await el("drawLink").inputValue(),String(j))
      const f=run.frames[Number(await el("timeStep").inputValue())],v=f.vehicles
      assert.equal(await el("title").textContent(),"Link "+(j+1)+" · "+
        num(v.force_N[j]/1000,1)+" kN · "+num(v.stroke_m[j]*1000,1)+" mm")
      const offset=Math.min(j+1,run.train.engines)*run.engine.pulling_m+
        Math.max(0,j+1-run.train.engines)*run.car_length_m
      const faces=[j,j+1].map(i=>num(run.origin_m+v.distance_m[i]-offset,3))
      assert.ok((await el("gearPositions").textContent()).endsWith(faces.join(" / ")+" m"))
      assert.ok((await el("gearNow").textContent()).includes(num(v.stroke_m[j]*1000,2)+" mm stroke"))
    }
    await page.goto(pathToFileURL(file).href+"#coupled")
    await ready()
    assert.ok(await el("individualCars").isChecked())
    assert.equal(await canvas.getAttribute("data-poses"),"FrankenThreeD Wasm")
    assert.ok((await el("stage").boundingBox()).y>=0,"direct link framed from top")
    save("locomotive.png",await el("stage").screenshot())
    const run=await download(true)
    assert.equal(run.frames.length,601)
    assert.equal(run.coupling.force_validation,null)
    assert.equal(run.frames[160].vehicles.speed_mps.length,20)
    assert.equal(run.frames[160].vehicles.force_N.length,19)
    near(run.coupling.peak.draft_N,study({}).coupling.peak.draft_N,.01,"browser vs Node")
    await el("inspectLink").click()
    await match(run,1)
    const loaded=await canvas.screenshot()
    save("coupler.png",await el("stage").screenshot())
    save("force-history.png",await el("gearPanel").screenshot())
    await el("timeStep").fill("0")
    await match(run,1)
    assert.ok(!loaded.equals(await canvas.screenshot()))
    await el("drive").click()
    await page.waitForFunction(()=>Number(document.querySelector("#timeStep").value)>1)
    await el("drive").click()
    assert.equal(await el("drive").textContent(),"Resume")
    await match(run,1)
    await el("drawLink").selectOption("18")
    await el("timeStep").fill("450")
    await match(run,18)
    await el("gearPlot").click()
    assert.ok(Math.abs(Number(await el("timeStep").inputValue())-300)<=1)
    await match(run,10)
    await el("lens").selectOption("wide")
    await ready()
    assert.doesNotMatch(await el("title").textContent(),/Link/)
    const sample={schema:"frr.coupler-observations/v1",source:"synthetic test only",unit_id:"fixture",
      cars:18,engines:2,link:2,time_zero:"command",positive:"draft",rows:[
        {start_s:0,end_s:.001,mean_force_N:20},{start_s:3.19975,end_s:3.2,mean_force_N:0}]}
    await el("readSensors").setInputFiles({name:"numeric.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(sample))})
    await page.locator("#residuals table").waitFor({state:"attached"})
    const {comparison}=await download()
    near(comparison.rows[0].error_N,-20,1e-6,"initial slack")
    near(comparison.rows[1].modeled_N,run.frames[160].vehicles.force_N[1],1e-5,"recorded interval")
    assert.equal(comparison.independent_validation,null)
    await el("stiffness").selectOption(".5")
    await ready()
    assert.match(await el("sensitivity").textContent(),/travel exceeded/)
    const stopped=await download()
    assert.equal(stopped.comparison,null)
    assert.equal(stopped.reason,"Draft gear travel exceeded")
    assert.equal(Number(await el("timeStep").getAttribute("max")),stopped.frames.length-1)
    await el("stiffness").selectOption("2")
    await el("freePlay").selectOption("25")
    await el("flipTrial").click()
    await el("inspectLink").click()
    await ready()
    const reverse=await download()
    assert.equal(reverse.reverse,true)
    assert.equal(reverse.coupling.slack_m,.025)
    assert.equal(reverse.coupling.stiffness_factor,2)
    await match(reverse,10)
    await page.setViewportSize({width:390,height:960})
    await el("gearPanel").scrollIntoViewIfNeeded()
    await ready()
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=390))
    await el("individualCars").uncheck()
    await ready()
    assert.ok(await el("gearPanel").isHidden())
    assert.equal(await el("lens").inputValue(),"cab")
    const rigid=await download()
    assert.equal(rigid.coupling,null)
    assert.ok(rigid.frames.every(f=>!("vehicles" in f)))
    assert.deepEqual(errors,[])
    console.log("browser · offline download, head and rear poses, replay, plot seek, travel stop, reverse, mobile, rigid")
  }finally{await b.close()}
}

if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
else{
  gear()
  const run=consist(1)
  consist(-1)
  consist(1,60200)
  measurements(run)
  refinement(run)
  evidence()
}
