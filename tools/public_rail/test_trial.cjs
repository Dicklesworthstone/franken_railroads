// BDX-0099. Use the actual embedded corridor and equipment records.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {edition}=require("./formation.js")
const {simulate}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const source=read("relief").route
const trials=require("./trial.js")
const context={engine,models,source,edition_mode:read("relief").standalone?"standalone":"archive",
  build_id:html.match(/id="edition" data-build="([a-f0-9]{64})"/)[1]}
const modes=["distributed","coupled","axles","brakes","slide","geared","suspension","crosslevel","separation"]
const oldFiles=["0091/distributed","0092/distributed","0092/service","0093/wheel-slide","0094/geared",
  "0095/suspension","0097/crosslevel","0098/separation","0098/reload","0098/reopening",
  ...modes.map(mode=>"0099/"+mode),"0099/comparison","0099/stopped","0099/rechecked","0103/distributed",
  ...["0104","0105","0106"].flatMap(rev=>[...modes,"comparison","stopped","rechecked"].map(mode=>rev+"/standalone/"+mode))]
const unstamped=()=>join(process.env.FRR_EVIDENCE,"coupled-views","coupled-trial.json")
function evidence(name){
  return join(process.env.FRR_EVIDENCE,"evidence-"+name+".json")
}
function calculate({car,reverse,train,origin_m,requested_origin_m,input}){
  const m=models.find(x=>x.id===car)
  const route=orient(source,reverse)
  const run=simulate(route,evaluate(route,engine,m,train),engine,m,train,origin_m,input)
  // The viewer records the station request separately from the clamped
  // station used for integration.
  run.requested_origin_m=requested_origin_m
  return run
}
function legacy(){
  assert.equal(new Set(oldFiles).size,59)
  const early=trials.parse(fs.readFileSync(unstamped(),"utf8"))
  assert.equal(early.schema,"frr.axle-experiment/v1")
  assert.equal(early.build_id,undefined)
  assert.throws(()=>trials.prepare(early,context),/Missing edition, build ID/)
  for(const name of oldFiles){
    const saved=trials.parse(fs.readFileSync(evidence(name),"utf8"))
    const {run,origin,detail,ref}=trials.prepare(saved,context)
    const fresh=calculate(run)
    assert.deepEqual(run.frames,fresh.frames)
    assert.equal(run.edition,edition)
    assert.equal(origin.edition,saved.edition)
    assert.equal(detail?.seconds,saved.ride_window?.cursor_s??saved.drive_window?.cursor_s)
    if(saved.reference_comparison){
      const other=calculate(saved.reference_comparison.reference)
      assert.deepEqual(ref.history,trials.history(other))
      assert.deepEqual(ref.inspection,saved.reference_comparison.inspection)
      assert.equal(ref.summary.metrics.speed_mps,other.frames.at(-1).speed_mps)
    }
    console.log(name,run.frames.length,"frames · first difference",origin.difference,"· cursor",detail?.seconds)
  }
}
if(process.argv.includes("--legacy"))legacy()

function save(name,bytes){
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name),bytes,{flag:"wx"})
}
function sameResult(a,b){
  for(const key of Object.keys(a)){
    if(["edition_mode","build_id","reopened_from","reference_comparison"].includes(key))continue
    assert.deepEqual(a[key],b[key],"changed "+key)
  }
}
async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:1000},offline:true}),errors=[]
    page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>{errors.push(e.stack);console.error(e.stack)})
    page.on("console",m=>{if(m.type()==="error")errors.push(m.text())})
    page.setDefaultTimeout(120000)
    const el=id=>page.locator("#"+id),canvas=page.locator("#stage canvas"),url=pathToFileURL(file).href
    async function ready(){
      await page.waitForFunction(require("./stage_ready.cjs"))
      assert.deepEqual(errors,[])
      assert.equal(await canvas.getAttribute("data-ready"),"true")
      assert.equal(await canvas.getAttribute("data-poses"),"FrankenThreeD Wasm")
    }
    async function start(mode){
      await page.goto("about:blank")
      const launch=mode==="distributed"&&process.env.FRR_LAUNCH
      await page.goto(launch?pathToFileURL(launch).href:url+"#"+mode)
      await page.waitForURL(url+"#"+mode)
      await ready()
      assert.equal(await el("edition").textContent(),edition)
      assert.ok(await el("refPanel").isHidden())
    }
    async function download(name){
      const event=page.waitForEvent("download")
      await el("saveTrace").click()
      const record=await event
      const label=context.edition_mode==="archive"?"national":"standalone"
      assert.equal(record.suggestedFilename(),"et44ac-"+edition+"-"+label+"-"+context.build_id.slice(0,12)+".json")
      const stream=await record.createReadStream(),parts=[]
      for await(const block of stream)parts.push(block)
      const bytes=Buffer.concat(parts)
      if(name)save(name,bytes)
      return JSON.parse(bytes)
    }
    const upload=(id,obj)=>el(id).setInputFiles(typeof obj==="string"?obj:{name:"local.json",mimeType:"application/json",
      buffer:Buffer.isBuffer(obj)?obj:Buffer.from(JSON.stringify(obj))})
    async function open(data,expected="Reference ready"){
      await upload("openTrial",data)
      await page.waitForFunction(()=>/ready|differs|refused/i.test(document.getElementById("openStatus").textContent))
      const msg=await el("openStatus").textContent()
      assert.ok(msg.includes(expected),msg)
      await ready()
      return msg
    }
    const api={page,el,ready,start,download,upload,open,canvas}
    if(process.argv.includes("--older"))await older(api)
    else if(process.argv.includes("--edits"))await edits(api)
    else await roundtrip(api)
    assert.deepEqual(errors,[])
  }finally{await b.close()}
}
async function roundtrip({page,start,el,download,open,ready}){
  let count=0
  for(const mode of modes){
    await start(mode)
    if(mode==="distributed"){
      await el("comparePower").click()
      await el("drawLink").selectOption("8")
      await el("inspectLink").click()
    }
    if(mode==="coupled"){
      await el("flipTrial").click()
      await el("lowRail").selectOption("none")
      await el("freePlay").selectOption("25")
      await el("showUnit").selectOption("1")
      await el("inspectTruck").click()
    }
    if(mode==="axles"){
      await page.getByText("Vary mechanical assumptions").click()
      await el("drive_lag_s").fill("0.57")
      await el("slipControl").uncheck()
      await el("timeStep").fill("479")
    }
    if(mode==="brakes"){
      await el("airCut").selectOption("4")
      await el("airRelease").check()
      await el("airCar").selectOption("5")
      await el("contrastAir").click()
    }
    if(mode==="slide"){
      await el("wheelCar").selectOption("2")
      await el("wheelPick").selectOption("3")
      await el("uniformTest").click()
    }
    if(mode==="geared"){
      await el("drivePick").selectOption("3")
      await el("driveChange").click()
      await el("microStep").fill("272")
      await el("inspectMesh").click()
      await el("driveMatch").click()
    }
    if(mode==="suspension"){
      await el("ridePick").selectOption("4")
      await el("rideEntry").click()
      await el("rideMatch").click()
    }
    if(mode==="crosslevel"){
      await el("rideMin").click()
      await el("rideStep").fill("527")
      await el("sectionView").selectOption("left")
      await el("rideMatch").click()
    }
    if(mode==="separation"){
      await el("gapReload").click()
      await el("rideStep").fill("50")
      await el("rideMatch").click()
    }
    await ready()
    const original=await download(mode+".json")
    assert.equal(original.reference_comparison,undefined)
    assert.equal(original.edition,edition)
    if(mode==="geared")assert.equal(original.drive_window.rows[272].seconds,original.inspection.focus.cursor_s)
    if(mode==="separation")assert.equal(original.ride_window.rows.length,81)
    if(mode==="axles")assert.equal(original.input.overrides.drive_lag_s,.57)
    if(mode==="coupled")assert.equal(original.reverse,true)
    await el(mode==="distributed"||mode==="axles"?"demoRide":"demoPower").click()
    await ready()
    await open(original)
    assert.match(await el("refSource").textContent(),/same build.*outputs agree/)
    assert.equal(await el("lens").inputValue(),original.inspection.lens)
    const copy=await download()
    sameResult(original,copy)
    assert.equal(copy.reopened_from.difference,null)
    assert.deepEqual(copy.reference_comparison.changes,[])
    assert.deepEqual(copy.reference_comparison.base,copy.reference_comparison.active)
    assert.equal(await el("timeStep").inputValue(),String(original.inspection.frame))
    console.log("roundtrip",mode,original.frames.length,original.inspection.lens,original.inspection.focus?.cursor_s??original.inspection.frame*.02)
    count++
  }
  assert.equal(count,9)
  console.log("roundtrip",count,"of",modes.length,context.edition_mode)
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})

async function older({start,el,download,upload,ready}){
  await start("axles")
  const before=await download()
  await upload("openTrial",unstamped())
  await el("openStatus").filter({hasText:/Trial refused.*Missing edition, build ID.*unchanged/}).waitFor()
  assert.ok(await el("reuseInputs").isHidden())
  assert.deepEqual(await download(),before)
  console.log("Unidentified coupled trial refused without changing the active experiment")
  const result=[]
  for(const name of oldFiles){
    const original=JSON.parse(fs.readFileSync(evidence(name),"utf8"))
    await upload("openTrial",evidence(name))
    await el("openStatus").filter({hasText:/ready|differs|refused/i}).waitFor()
    const response=await el("openStatus").textContent()
    assert.doesNotMatch(response,/refused/)
    if(response.includes("differs")){
      assert.match(response,/Current trial unchanged/)
      await el("reuseInputs").click()
    }
    await ready()
    const copy=await download()
    assert.equal(copy.reopened_from.edition,original.edition)
    assert.equal(copy.reopened_from.same_build,false)
    assert.equal(copy.reopened_from.difference==null,!response.includes("differs"))
    assert.equal(copy.edition,edition)
    assert.equal(copy.build_id,context.build_id)
    assert.deepEqual(copy.train,original.train)
    if(["0099","0103","0104","0105","0106"].includes(name.split("/")[0])){
      assert.deepEqual(copy.inspection,original.inspection)
      if(original.reference_comparison)assert.deepEqual(copy.reference_comparison,original.reference_comparison)
      if(original.observations){
        assert.deepEqual(copy.observations,original.observations)
        assert.deepEqual(copy.comparison,original.comparison)
      }
    }
    if(name==="0097/crosslevel")original.input.ride={rail_k_factor:1,rail_c_factor:1,...original.input.ride}
    assert.deepEqual(copy.input,original.input)
    assert.equal(copy.inspection.focus?.cursor_s,original.ride_window?.cursor_s??original.drive_window?.cursor_s)
    if(!copy.reopened_from.difference)assert.deepEqual(copy.frames,original.frames)
    if(name==="0098/reopening"){
      assert.ok(await el("dipSide").isDisabled())
      assert.equal(copy.ride_window.reload.reload_Ns,null)
      assert.ok(copy.ride_window.reload.samples.length>0)
    }
    const row={name,difference:copy.reopened_from.difference,frames:copy.frames.length,cursor:copy.inspection.focus?.cursor_s,
      delta_slip_mps:copy.peak_slip_mps-original.peak_slip_mps}
    console.log("historical",row)
    result.push(row)
  }
  const matches=result.filter(x=>!x.difference).length
  assert.equal(result.length,59)
  console.log("older",result.length,"rerun,",matches,"exact matches,",result.length-matches,"different")
  save("older.json",JSON.stringify(result,null,2))
}

async function edits({start,el,download,upload,open,ready,page,canvas}){
  await start("separation")
  await el("gapReload").click()
  await el("rideStep").fill("55")
  await el("pinTrial").click()
  const baseline=await download()
  assert.equal(baseline.inspection.focus.cursor_s,baseline.ride_window.rows[55].seconds)
  await el("railC").selectOption(".5")
  await ready()
  await el("refChannel").selectOption("min_N")
  const first=await download(),c=first.reference_comparison
  assert.equal(first.ride_window,undefined)
  assert.deepEqual(c.changes,[{field:"input.ride.rail_c_factor",before:1,after:.5}])
  assert.deepEqual(c.reference,trials.recipe(baseline))
  assert.equal(c.matched,true)
  assert.equal(c.active_minus_reference.draft_N,first.coupling.peak.draft_N-baseline.coupling.peak.draft_N)
  assert.equal(c.active_minus_reference.gap_m,Math.max(...first.ride.unilateral.events.map(e=>e.peak_gap_m))-
    Math.max(...baseline.ride.unilateral.events.map(e=>e.peak_gap_m)))
  const light=f=>Math.min(...f.axles.flatMap(w=>[w.pair.left.normal_N,w.pair.right.normal_N]))
  const differences=first.frames.map((f,i)=>Math.abs(light(f)-light(baseline.frames[i])))
  await el("refDifference").check()
  await el("refLargest").click()
  assert.equal(Number(await el("timeStep").inputValue()),differences.indexOf(Math.max(...differences)))
  assert.match(await el("refScale").textContent(),/^Δ /)
  assert.doesNotMatch(await el("refTable").textContent(),/−0(?:[A-Z]|$)/)
  save("difference.png",await el("refPanel").screenshot())
  await el("refDifference").uncheck()
  const box=await el("refPlot").boundingBox()
  await el("refPlot").click({position:{x:box.width*.5,y:35}})
  assert.equal(await el("timeStep").inputValue(),"300")
  assert.match(await el("refNow").textContent(),/^6 s .*reference .*current /)
  const branch=await download("comparison.json")
  assert.equal(branch.inspection.frame,300)
  save("comparison.png",await el("refPanel").screenshot())
  await el("forgetTrial").click()
  assert.ok(await el("refPanel").isHidden())
  assert.equal((await download()).reference_comparison,undefined)
  await el("demoSlide").click()
  await open(branch)
  const copy=await download()
  sameResult(branch,copy)
  assert.deepEqual(copy.reference_comparison,c)
  await el("restoreTrial").click()
  await ready()
  const restored=await download()
  sameResult(baseline,restored)
  assert.equal(await el("rideStep").inputValue(),"55")
  assert.equal(await el("railC").inputValue(),"1")
  assert.equal(restored.reference_comparison.changes.length,0)
  await el("unilateral").uncheck()
  await ready()
  const stopped=await download("stopped.json")
  assert.match(stopped.reason,/support/)
  assert.ok(stopped.integrated_s<12)
  assert.equal(stopped.reference_comparison.active_minus_reference,null)
  assert.ok(await el("refDifference").isDisabled()&&await el("refLargest").isHidden())
  assert.match(await el("refMatch").textContent(),/withheld/)
  await el("restoreTrial").click()
  await open(stopped)
  sameResult(stopped,await download())
  assert.equal((await download()).reference_comparison.active_minus_reference,null)
  save("stopped.png",await el("refPanel").screenshot())
  console.log("branch · 4 kHz selection restored, 50 Hz seek, damping effects",c.active_minus_reference,
    "· censored",stopped.integrated_s,stopped.last_sample_s)
  await el("forgetTrial").click()
  await el("demoSeparation").click()
  const profile={schema:"frr.rail-pair/v1",profile_id:"pair",source:"Synthetic <b>notch</b>",
    datum:"initial_pilot",facing:"pilot",positive:"up",
    rows:[{station_m:18,left_mm:0,right_mm:0},{station_m:18.2,left_mm:-15,right_mm:-15},{station_m:18.4,left_mm:0,right_mm:0}]}
  const observations={schema:"frr.crosslevel-observations/v1",profile_id:"pair",unit_id:"fixture",
    source:"Synthetic windows",time_zero:"command",positive:"up",facing:"pilot",unit:1,axle:1,slot:1,
    rows:[{start_s:.990125,end_s:.993375,left_N:0,right_N:35000},{start_s:.997125,end_s:1.003375,left_N:0,right_N:0}]}
  await upload("rideFile",profile)
  await el("rideSource").filter({hasText:"Synthetic"}).waitFor()
  await page.getByText("Compare with recorded speeds, coupler forces or brake pressures").click()
  await upload("readSensors",observations)
  await el("residuals").filter({hasText:"paired windows"}).waitFor()
  const measured=await download()
  assert.deepEqual(measured.observations,observations)
  assert.equal(measured.comparison.independent_validation,null)
  await el("demoPower").click()
  await open(measured)
  const check=await download()
  sameResult(measured,check)
  assert.ok(await el("dipSide").isDisabled())
  assert.match(await el("residuals").textContent(),/paired windows/)
  assert.equal(await el("rideSource").locator("b").count(),0)
  assert.ok(await el("recheckTrial").isDisabled())
  await el("railC").selectOption("2")
  await ready()
  assert.ok(await el("recheckTrial").isEnabled())
  assert.equal((await download()).comparison,null)
  await el("recheckTrial").click()
  const paired=await download("rechecked.json"),errors=paired.reference_comparison.readings
  assert.equal(errors.independent_validation,null)
  assert.equal(errors.rmse.length,3)
  assert.equal(errors.count,2)
  assert.ok(errors.rmse.some(x=>Math.abs(x.change)>1))
  for(const [i,r] of errors.rmse.entries()){
    assert.equal(r.reference,measured.comparison.residuals[i].rmse)
    assert.equal(r.current,paired.comparison.residuals[i].rmse)
    assert.equal(r.change,r.current-r.reference)
  }
  await open(paired)
  assert.deepEqual((await download()).reference_comparison,paired.reference_comparison)
  await el("flipTrial").click()
  assert.ok(await el("recheckTrial").isDisabled())
  assert.equal((await download()).reference_comparison.readings,null)
  await el("restoreTrial").click()
  await ready()
  sameResult(measured,await download())
  console.log("readings · synthetic, same windows across damping settings",errors.rmse)
  // A late read must not replace an intervening experiment. Use the actual
  // file contents, holding only completion of its asynchronous text read.
  await page.evaluate(()=>{
    const read=File.prototype.text
    File.prototype.text=async function(){
      File.prototype.text=read
      const text=await read.call(this)
      await new Promise(done=>{window.finishTrialRead=done})
      return text
    }
  })
  await upload("openTrial",branch)
  await page.waitForFunction(()=>!!window.finishTrialRead)
  await el("demoPower").click()
  await page.evaluate(()=>window.finishTrialRead())
  await ready()
  const intact=await download()
  assert.equal(intact.train.engines,3)
  assert.equal(intact.comparison,null)
  assert.equal(intact.observations,undefined)
  assert.equal(intact.reference_comparison.changes.some(x=>x.field==="input.ride.record"),true)
  const corrupt=structuredClone(measured)
  corrupt.comparison.rows[0].modeled_left_N+=1
  const hidden=structuredClone(branch)
  hidden.input.locked_drive=true
  const frame=structuredClone(branch)
  frame.frames[555].axles[4].pair.right.normal_N+=1
  const cursor=structuredClone(branch)
  cursor.inspection.frame=601
  const wrong=structuredClone(branch)
  wrong.reference_comparison.active_minus_reference.gap_m=999
  const corruptions=[Buffer.from("["),{...branch,profile_sha256:{...branch.profile_sha256,dem:"a".repeat(64)}},
    {...branch,input:{...branch.input,dt_s:.001}},hidden,frame,cursor,corrupt,wrong]
  for(const data of corruptions){
    const message=await open(data,"Trial refused")
    assert.ok(await el("reuseInputs").isHidden(),message)
    const after=await download()
    sameResult(intact,after)
    assert.deepEqual(after.reference_comparison,intact.reference_comparison)
    console.log("refusal",message.slice(0,150))
  }
  const prior=JSON.parse(fs.readFileSync(evidence("0097/crosslevel"),"utf8"))
  prior.frames.at(-1).speed_mps+=.1
  await open(prior,"differs")
  assert.equal((await download()).train.engines,3)
  await el("reuseInputs").click()
  await ready()
  const fresh=await download()
  assert.match(fresh.reopened_from.difference,/frames/)
  assert.notEqual(fresh.frames.at(-1).speed_mps,prior.frames.at(-1).speed_mps)
  assert.match(await el("refSource").textContent(),/inputs only/)
  const savedPair=JSON.parse(fs.readFileSync(evidence("0099/comparison"),"utf8"))
  const drift=structuredClone(savedPair)
  drift.reference_comparison.base.metrics.speed_mps+=.01
  await open(drift,"differs at reference_comparison.base.metrics.speed_mps")
  assert.deepEqual((await download()).reference_comparison,fresh.reference_comparison)
  await el("reuseInputs").click()
  await ready()
  const redone=await download()
  assert.equal(redone.reopened_from.difference,"reference_comparison.base.metrics.speed_mps")
  assert.deepEqual(redone.reference_comparison,savedPair.reference_comparison)
  assert.match(await el("refSource").textContent(),/inputs only/)
  drift.reference_comparison.reference_options.extra=true
  await open(drift,"Invalid reference options")
  assert.ok(await el("reuseInputs").isHidden())
  assert.deepEqual((await download()).reference_comparison,redone.reference_comparison)
  await page.setViewportSize({width:390,height:900})
  await open(branch)
  await el("refChannel").selectOption("min_N")
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
  assert.equal(await el("refTable").evaluate(x=>x.scrollWidth<=x.clientWidth),true)
  save("comparison-phone.png",await el("refPanel").screenshot())
  await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
  await start("axles")
  await open(baseline)
  assert.equal(await canvas.getAttribute("data-backend"),"exact-webgl")
  assert.equal(await el("rideStep").inputValue(),"55")
  if(process.env.FRR_COMPARE_TRIAL){
    const other=JSON.parse(fs.readFileSync(process.env.FRR_COMPARE_TRIAL,"utf8"))
    assert.notEqual(other.build_id,context.build_id)
    await open(other)
    assert.match(await el("refSource").textContent(),/different build.*outputs agree/)
    const here=await download()
    sameResult(other,here)
    assert.deepEqual(other.reference_comparison,here.reference_comparison)
    assert.equal(here.build_id,context.build_id)
  }
  console.log("edits · linked graph, unpin, restore, branch, stopped, mixed clocks, observations, stale read,",
    corruptions.length+1,"refusals, older active and reference mismatches, 390px, WebGL, cross-edition",!!process.env.FRR_COMPARE_TRIAL)
}

function inputs(mode){
  const group=mode==="distributed"||mode==="brakes",long=group||mode==="coupled"||mode==="axles"
  const train={engines:group?3:long?2:1,cars:long?18:6,load:long?.8:.35,mph:mode==="separation"?45:18,
    efficiency:.33,rolling:.002,grade:0}
  const input={command:1,mu:.34,patch_mu:.09,patch_start_m:18,patch_length_m:26,
    control:true,duration_s:12,dt_s:.00025,overrides:{}}
  if(mode!=="axles"){
    input.coupling={slack_m:.012,stiffness_factor:1}
    input.power={mid:group?1:0,rear:group?1:0,after:group?9:0,delay_s:mode==="distributed"?1:0,loading:0,
      changes:mode==="distributed"?[[4,0],[6,-.5]]:mode==="geared"?[[4,-1],[8,1]]:[]}
  }
  if(["brakes","slide"].includes(mode)){
    input.air={drop_psi:15,cutout:0,release:false}
    input.command=0
    if(mode==="slide"){
      input.freight={inertia_kg_m2:220}
      input.patch_mu=.004
    }
  }
  if(!long&&mode!=="slide"){
    input.drive={clearance_mm:.6,stiffness_Nm_rad:12000000,damping_Nms_rad:24000}
    if(mode==="suspension")input.ride={damping:1,length_m:1.2,depth_mm:5}
    if(["crosslevel","separation"].includes(mode)){
      input.patch_side="left"
      input.ride={damping:1,length_m:.6,depth_mm:8,side:"right",rail_k_factor:1,rail_c_factor:1}
      if(mode==="separation")Object.assign(input.ride,{unilateral:true,depth_mm:10})
    }
  }
  return {car:"28600-gallon-crude-oil-tank-car",reverse:false,train,origin_m:60889,requested_origin_m:60889,input}
}
function exportTrial(settings){
  const run=calculate(settings),other=calculate({...settings,input:{...settings.input,control:!settings.input.control}})
  const inspection={unit:0,frame:5,lens:"cab",link:0,car:0,wheel:0,drive_axle:1,ride_axle:1,section:"pair",
    gap:run.ride?.unilateral?.events.some(e=>e.unit===1&&e.axle===1)?0:null,focus:null}
  return JSON.parse(JSON.stringify({...run,
    paired_trial:{control:other.input.control,peak_slip_mps:other.peak_slip_mps,
      end_speed_mps:other.frames.at(-1).speed_mps,last_sample_s:other.last_sample_s,reason:other.reason},
    edition_mode:context.edition_mode,build_id:context.build_id,inspection,comparison:null,
    profile_sha256:{dem:source.dem_sha256,layer:source.layer_sha256}}))
}
function replay(){
  const saved=new Map()
  for(const mode of modes){
    const direct=exportTrial(inputs(mode))
    const {run,ref,origin}=trials.prepare(direct,context)
    assert.equal(origin.difference,null)
    assert.equal(origin.same_build,true)
    assert.equal(run.steps,48000,mode)
    assert.equal(run.frames.length,601)
    assert.deepEqual(JSON.parse(JSON.stringify(run.frames)),direct.frames)
    assert.equal(ref.history.length,601)
    assert.equal(ref.summary.metrics.peak_slip_mps,direct.peak_slip_mps)
    for(const [i,f] of direct.frames.entries()){
      assert.equal(ref.history[i].seconds,i*.02)
      assert.equal(ref.history[i].speed_mps,f.speed_mps)
      assert.equal(ref.history[i].slip_mps,Math.max(...f.axles.map(a=>Math.abs(a.slip_mps))))
    }
    saved.set(mode,direct)
    console.log("replay",mode,run.frames.length,run.peak_slip_mps,run.last_sample_s)
  }
  assert.equal(saved.size,9)
  return saved
}
function refusal(saved){
  const d=saved.get("axles"),separate=saved.get("separation"),x=separate.input
  let count=0
  const reject=(run,message)=>{
    assert.throws(()=>trials.prepare(run,context),message)
    count++
  }
  for(const bad of [{schema:"frr.link-experiment/v1"},{edition:"BDX-9900"},{edition_mode:"unknown"},{build_id:"unidentified"},
    {profile_sha256:{dem:source.dem_sha256,layer:"f".repeat(64)}},{car:"future-car"},{engine:{}},{reverse:0},
    {origin_m:300},{origin_m:0,requested_origin_m:-20},{frames:[]}])reject({...d,...bad})
  for(const n of ["0096","0100","0101","0102","0107","0108","0110"])
    reject({...d,edition:"BDX-"+n,build_id:"5".repeat(64)},/supported edition/)
  for(const bad of [{engines:0},{cars:61},{cars:1.1},{mph:61},{mph:"12"},{load:.37},{efficiency:.55},{rolling:.0001},{grade:.01}]){
    reject({...d,train:{...d.train,...bad}})
  }
  for(const bad of [{dt_s:.001},{duration_s:3},{patch_start_m:19},{patch_length_m:0},{command:.49},{control:1},
    {patch_side:"rear"},{power:{...x.power,mid:9}},{power:{...x.power,changes:[[4,1],[6,-1]]}},
    {drive:{...x.drive,clearance_mm:.4}},{ride:{...x.ride,side:"mean"}},{ride:{...x.ride,unilateral:1}},
    {ride:{...x.ride,rail_c_factor:0}},{locked_drive:true},{air:null},{freight:{inertia_kg_m2:220}},
    {overrides:{drive_lag_s:.501}},{overrides:{truck_centers_m:0}},{overrides:{additional:0}}]){
    reject({...separate,input:{...x,...bad}})
  }
  const invalid=structuredClone(d)
  invalid.frames[599].axles[10].slip_mps+=1e-9
  reject(invalid,/frames\[599\].axles\[10\].slip_mps/)
  reject({...d,inspection:{...d.inspection,frame:601}},/inspection/)
  reject({...d,inspection:{...d.inspection,lens:"motor"}},/inspection/)
  reject({...d,inspection:{...d.inspection,focus:{channel:"ride",center_s:.1,cursor_s:.1}}},/view/)
  reject({...d,paired_trial:{...d.paired_trial,end_speed_mps:0}},/paired_trial/)
  reject({...d,measured_grade:0},/measured_grade/)
  reject({...d,comparison:{independent_validation:true}},/comparison/)
  for(const text of ["{",'{"__proto__":{}}','{"constructor":false}',"1e500","[".repeat(50)+"0"+"]".repeat(50)]){
    assert.throws(()=>trials.parse(text))
    count++
  }
  assert.throws(()=>trials.parse(" ".repeat(trials.limit+1)),/96 MB/)
  console.log("refusal",count+1,"schema, provenance, settings, hidden commands, selection, frame, parser and file size")
}
function branch(saved){
  const a=saved.get("distributed"),b=structuredClone(trials.recipe(a))
  b.input.power.delay_s=4
  const ref=trials.reference(a,a.inspection),run=calculate(b),c=trials.contrast(ref,run)
  assert.equal(c.matched,true)
  assert.deepEqual(c.changes,[{field:"input.power.delay_s",before:1,after:4}])
  assert.equal(c.active_minus_reference.speed_mps,run.frames.at(-1).speed_mps-a.frames.at(-1).speed_mps)
  assert.equal(c.active_minus_reference.buff_N,run.coupling.peak.buff_N-a.coupling.peak.buff_N)
  assert.equal(c.active_minus_reference.min_N,null)
  const early=inputs("separation")
  delete early.input.ride.unilateral
  const cut=calculate(early)
  assert.match(cut.reason,/support/)
  assert.ok(cut.last_sample_s<cut.integrated_s&&cut.integrated_s<12)
  for(const [r,s] of [[cut,a],[a,cut],[cut,cut]]){
    const report=trials.contrast(trials.reference(r,a.inspection),s)
    assert.equal(report.matched,false)
    assert.equal(report.active_minus_reference,null)
  }
  const short=calculate({...b,input:{...a.input,duration_s:3,power:{...a.input.power,changes:[]}}})
  assert.equal(short.reason,null)
  assert.equal(trials.contrast(ref,short).active_minus_reference,null)
  console.log("branch · remote delay 1 → 4 s",c.active_minus_reference,"· full change withheld at",
    cut.integrated_s,"and for an unmatched 3 s trial")
}
if(process.argv.includes("--branch"))branch(new Map([["distributed",exportTrial(inputs("distributed"))]]))
else if(!process.argv.includes("--browser")&&!process.argv.includes("--legacy")){
  const runs=replay()
  refusal(runs)
  branch(runs)
}
