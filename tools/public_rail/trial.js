// BDX-0099. An opened experiment supplies a recipe, never live solver states.
// Keep this path independent of the DOM so a refusal precedes any UI change.
const axles=require("./axles.js")
const physics=require("./pass_run.js")
const {edition,arrange,comparison}=require("./formation.js")
const ride=require("./suspension.js")
const drive=require("./drivetrain.js")
const brakes=require("./brakes.js")
const wheels=require("./freight_wheels.js")

const sequences={steady:[],reverse:[[4,-1],[8,1]],cycle:[[4,0],[6,-.5]],reapply:[[3,0],[6,.5]],release:[[4,0]]}
const limit=96000000
const object=v=>v!==null&&typeof v==="object"&&!Array.isArray(v)
const index=(v,n)=>Number.isInteger(v)&&v>=0&&v<n
const grid=(v,n,scale=1)=>index(Math.round(v*scale),n+1)&&Math.round(v*scale)/scale===v
function check(ok,reason){
  if(!ok)throw RangeError(reason)
}
function keys(v,required,additional=[]){
  check(object(v)&&required.every(k=>Object.hasOwn(v,k))&&
    Object.keys(v).every(k=>required.includes(k)||additional.includes(k)),"Missing or unsupported experiment fields")
}
function parse(text){
  check(text.length<=limit,"Trial exceeds 96 MB")
  const value=JSON.parse(text)
  function visit(v,level){
    check(level<=40,"Trial nesting exceeds 40 levels")
    if(typeof v==="number")check(Number.isFinite(v),"Non-finite trial value")
    if(Array.isArray(v))for(const item of v)visit(item,level+1)
    else if(object(v))for(const k in v){
      check(!["__proto__","constructor","prototype"].includes(k),"Unsupported object key")
      visit(v[k],level+1)
    }
  }
  visit(value,0)
  return value
}
// Compare all JSON-visible values, independent of property order. The JS
// solver has absent optional fields represented by undefined before export.
function mismatch(a,b,path="trial"){
  if(a===b)return null
  if(Array.isArray(a)){
    if(!Array.isArray(b)||a.length!==b.length)return path+".length"
    for(let i=0;i<a.length;i++){
      const key=mismatch(a[i],b[i],path+"["+i+"]")
      if(key)return key
    }
    return null
  }
  if(!object(a)||!object(b))return path
  for(const k of Object.keys(a)){
    const change=mismatch(a[k],Object.hasOwn(b,k)?b[k]:undefined,path+"."+k)
    if(change)return change
  }
  for(const k of Object.keys(b))if(!Object.hasOwn(a,k)&&b[k]!==undefined)return path+"."+k
  return null
}

function recipe({car,train,reverse,origin_m,requested_origin_m,input}){
  return {car,train,reverse,origin_m,requested_origin_m,input}
}
function validate({car,train:p,reverse,origin_m,requested_origin_m,input:x},{models,engine}){
  const model=models.find(m=>m.id===car)
  keys(p,["engines","cars","load","mph","rolling","efficiency","grade"])
  check(model&&typeof reverse==="boolean"&&Number.isFinite(origin_m)&&Number.isFinite(requested_origin_m)&&
    index(p.engines,7)&&p.engines>0&&index(p.cars,61)&&p.cars>0&&index(p.mph,61)&&p.mph>=2&&
    grid(p.load,20,20)&&grid(p.rolling,20,2000)&&p.rolling>=.001&&
    grid(p.efficiency,50,100)&&p.efficiency>=.15&&p.grade===0,"Invalid corridor, train or entry controls")
  keys(x,["command","mu","patch_mu","patch_start_m","patch_length_m","control","duration_s","dt_s","overrides"],
    ["power","coupling","ride","patch_side","drive","air","freight"])
  check(x.duration_s===12&&x.dt_s===.00025&&x.patch_start_m===18&&typeof x.control==="boolean"&&
    [1,.5,0,-1].includes(x.command)&&[.18,.34,.46].includes(x.mu)&&
    (x.patch_length_m===0?x.patch_mu===x.mu:x.patch_length_m===26&&[.004,.012,.025,.05,.09,.18].includes(x.patch_mu)),
    "Expected 12 s at 4 kHz with viewer command and patch settings")
  keys(x.overrides,[],[...Object.keys(axles.adjustable),"truck_centers_m"])
  for(const [key,v] of Object.entries(x.overrides)){
    const [lo,hi]=axles.adjustable[key]??axles.geometry(engine).landmark_range_m
    const step={drive_lag_s:.01,wheelset_kg_m2:10,brake_power_W:50000}[key]
    check(Number.isFinite(v)&&v>=lo&&v<=hi&&(!step||Math.abs(v/step-Math.round(v/step))<1e-10),"Invalid override "+key)
  }
  for(const k of ["power","coupling","ride","drive","air","freight"])if(Object.hasOwn(x,k))
    check(object(x[k])&&x.coupling,"Partial or hidden "+k+" input")
  const {power,coupling,air,freight,drive:d,ride:r}=x
  if(coupling){
    keys(coupling,["slack_m","stiffness_factor"])
    keys(power,["mid","rear","after","delay_s","loading","changes"])
    check([0,.012,.025].includes(coupling.slack_m)&&[.5,1,2].includes(coupling.stiffness_factor)&&
      [0,.25,1,2,4].includes(power.delay_s)&&Object.values(sequences).some(s=>!mismatch(s,power.changes))&&
      (!power.loading||p.load>0&&p.load<1),"Unsupported draft gear, command sequence or loading")
    // arrange() verifies the car split, head, remotes and command timing.
    arrange(engine,model,p,x)
  }
  if(air){
    keys(air,["drop_psi","cutout","release"])
    check([6,10,15].includes(air.drop_psi)&&index(air.cutout,p.cars+1)&&typeof air.release==="boolean","Invalid brake setting")
  }
  if(freight){
    keys(freight,["inertia_kg_m2"])
    check(air&&[100,220,350,500].includes(freight.inertia_kg_m2),"Freight wheels need service brakes and a supported inertia")
  }
  if(d){
    keys(d,["clearance_mm","stiffness_Nm_rad","damping_Nms_rad"])
    check([0,.6,1.2].includes(d.clearance_mm)&&[4e6,12e6,24e6].includes(d.stiffness_Nm_rad)&&
      [0,24000,40000].includes(d.damping_Nms_rad),"Unsupported geared drive settings")
  }
  const split=r?.side!==undefined||r?.record?.schema==="frr.rail-pair/v1"
  check(split?["left","right","both"].includes(x.patch_side):!Object.hasOwn(x,"patch_side"),"Invalid patch side")
  if(r){
    const required=r.record?["record"]:["length_m","depth_mm",...(split?["side"]:[])]
    keys(r,["damping",...required,...(split?["rail_k_factor","rail_c_factor"]:[])],split?["unilateral"]:[])
    check([.5,1,2].includes(r.damping)&&(!split||[.5,1,2].includes(r.rail_k_factor)&&[.5,1,2].includes(r.rail_c_factor))&&
      (r.unilateral===undefined||r.unilateral===true),"Invalid support settings")
    if(r.record){
      check(new TextEncoder().encode(JSON.stringify(r.record)).length<=2000000,"Profile exceeds 2 MB")
      ride.validate(r.record)
    }else check([-5,0,2,5,8,10].includes(r.depth_mm)&&[.6,1.2,1.8,3,6].includes(r.length_m)&&
      (!split||["left","right"].includes(r.side)),"Unsupported synthetic rail input")
  }
  return model
}

function paired(other){
  return {control:other.input.control,peak_slip_mps:other.peak_slip_mps,
    end_speed_mps:other.frames.at(-1).speed_mps,last_sample_s:other.last_sample_s,reason:other.reason}
}
function solve(settings,context){
  const {engine,source}=context,model=validate(settings,context)
  const {train,reverse,origin_m,requested_origin_m,input}=settings
  const route=physics.orient(source,reverse),base=physics.evaluate(route,engine,model,train)
  check(requested_origin_m>=0&&requested_origin_m<=route.end&&
    origin_m===Math.min(route.end-500,Math.max(base.start,requested_origin_m)),"Inconsistent starting position")
  const rerun=(options,observe)=>axles.simulate(route,base,engine,model,train,origin_m,options,observe)
  const replay=observe=>rerun(input,observe)
  const run=replay()
  run.paired_trial=paired(rerun({...input,control:!input.control}))
  run.requested_origin_m=requested_origin_m
  return {run,rerun,replay,model}
}
function sensors(run,record,replay){
  switch(record?.schema){
    case "frr.ride-observations/v1":
    case "frr.crosslevel-observations/v1":return ride.compareRide(run,record,replay)
    case "frr.drive-observations/v1":return drive.compareDrive(run,record,replay)
    case "frr.wheel-observations/v1":return wheels.compareWheel(run,record)
    case "frr.pressure-observations/v1":return brakes.comparePressure(run,record)
    case "frr.coupler-observations/v1":return axles.compareForce(run,record,replay)
    default:return axles.compare(run,record)
  }
}

function focus(run){
  const w=run.ride_window??run.drive_window
  if(!w)return null
  const {center_s,cursor_s,reload}=w
  return {channel:run.ride_window?"ride":"drive",center_s,cursor_s,
    ...(reload?{side:reload.side,return_step:reload.return_step}:{})}
}
function events(run,view){
  return run.ride?.unilateral?.events.filter(e=>e.unit===view.unit+1&&e.axle===view.ride_axle)??[]
}
function legacyView(saved,run){
  const w=saved.ride_window??saved.drive_window
  const lens=run.ride?"ride":run.drive?"motor":run.freight?"tread":run.air?"brake":"cab"
  const view={frame:Math.min(run.frames.length-1,Math.round((w?.cursor_s??3.2)/run.frame_period_s)),
    unit:(w?.unit??1)-1,lens,link:0,car:0,wheel:0,drive_axle:saved.drive_window?.axle??1,
    ride_axle:saved.ride_window?.axle??1,section:"pair",gap:null,focus:focus(saved)}
  const list=events(run,view)
  if(list.length){
    const i=list.findIndex(e=>w?.reload?e.return_step===w.reload.return_step&&e.side===w.reload.side:
      w?.cursor_s>=e.open_s&&w.cursor_s<(e.return_s??Infinity))
    view.gap=Math.max(0,i)
  }
  return view
}
function drawingLimit(m){
  const {width,height,length,diameter,barrel}=m.size
  if(!width||!height)return "Missing extreme dimensions. Only the rated length is drawn."
  if(m.family!=="tank")return ""
  // The raw catalog includes outside diameters of 50 and 60 feet on
  // cars less than 11 feet wide. Never infer a swap with another field.
  if(diameter>width||diameter>height||barrel>length)
    return "Conflicting tank dimensions. Showing the envelope and running gear."
  if(!barrel||!diameter)return "Missing outside tank dimensions. Showing the envelope and running gear."
  return ""
}
function inspect(prepared,v){
  const {run,model,rerun,replay}=prepared
  keys(v,["frame","unit","lens","link","car","wheel","drive_axle","ride_axle","section","gap","focus"])
  const {engines,cars}=run.train
  const allowed=["cab","track","gear","unit","freight","chase","air","wide"]
  if(run.coupling)allowed.push("draw")
  if(run.ride)allowed.push("ride")
  if(run.drive)allowed.push("motor","mesh")
  if(run.air&&!drawingLimit(model))allowed.push("brake")
  if(run.freight&&!drawingLimit(model))allowed.push("tread")
  const list=events(run,v)
  check(index(v.frame,run.frames.length)&&index(v.unit,engines)&&index(v.link,cars+engines-1)&&
    index(v.car,cars)&&index(v.wheel,4)&&[1,2,3,4,5,6].includes(v.drive_axle)&&[1,2,3,4,5,6].includes(v.ride_axle)&&
    ["pair","left","right"].includes(v.section)&&allowed.includes(v.lens)&&
    (list.length?index(v.gap,list.length):v.gap===null),"Invalid inspection position")
  prepared.view=v
  if(v.focus===null)return
  const {channel,center_s,cursor_s,return_step,side}=v.focus
  check(Number.isFinite(center_s)&&Number.isFinite(cursor_s)&&
    Math.min(run.frames.length-1,Math.round(cursor_s/run.frame_period_s))===v.frame,"Invalid event clock")
  let window
  if(channel==="ride"&&v.lens==="ride"){
    const event=return_step!==undefined?list[v.gap]:undefined
    if(return_step!==undefined)check(event&&event.return_step===return_step&&event.side===side,"Unmatched reload event")
    window=run.ride_window=ride.windowAt(run,v.unit*6+v.ride_axle-1,replay,center_s,event)
  }else if(channel==="drive"&&["motor","mesh"].includes(v.lens)){
    window=run.drive_window=drive.windowAt(run,v.unit+1,v.drive_axle,center_s,replay,rerun)
  }else throw RangeError("Wrong view for solver event")
  window.cursor_s=cursor_s
  prepared.detail=window.rows.find(row=>row.seconds===cursor_s)
  check(prepared.detail&&!mismatch(focus(run),v.focus),"Inspection is outside the solver window")
}

function summary(run){
  const f=run.frames.at(-1),gear=run.coupling?.peak
  const pair=run.ride?.roll&&run.ride.units.flatMap(u=>u.axles.flatMap(a=>[a.left,a.right]))
  const gaps=run.ride?.unilateral?.events
  return {reason:run.reason,integrated_s:run.integrated_s,last_sample_s:f.seconds,
    metrics:{speed_mps:f.speed_mps,distance_m:f.station_m-run.origin_m,
      peak_slip_mps:run.peak_slip_mps,draft_N:gear?.draft_N??null,buff_N:gear?.buff_N??null,
      drive_J:f.drive_J,brake_J:f.brake_J,air_brake_J:f.air_brake_J??null,
      heat_J:f.heat_J,locked_m:run.freight?Math.max(...run.freight.axles.map(a=>a.locked_m)):null,
      shaft_Nm:run.drive?Math.max(...run.drive.axles.map(a=>a.peak_abs_Nm)):null,
      min_N:pair?Math.min(...pair.map(a=>a.min_N)):null,max_N:pair?Math.max(...pair.map(a=>a.max_N)):null,
      openings:gaps?.length??null,gap_m:gaps?gaps.reduce((m,e)=>Math.max(m,e.peak_gap_m),0):null}}
}
function history(run){
  return run.frames.map(f=>({seconds:f.seconds,speed_mps:f.speed_mps,force_N:f.force_N,
    slip_mps:Math.max(...f.axles.map(a=>Math.abs(a.slip_mps))),
    draft_N:f.vehicles?Math.max(0,...f.vehicles.force_N):null,
    buff_N:f.vehicles?-Math.min(0,...f.vehicles.force_N):null,
    min_N:f.axles[0].pair?Math.min(...f.axles.flatMap(a=>[a.pair.left.normal_N,a.pair.right.normal_N])):null}))
}
function reference(run,view,{observations,comparison}={}){
  const options={}
  for(const name of ["placement","air","wheel","drive","ride"]){
    const key=name+"_comparison"
    if(run[key])options[key]=true
  }
  if(observations)options.observations=observations
  return {settings:recipe(run),inspection:view,summary:summary(run),history:history(run),
    options,residuals:comparison?.residuals??null}
}
// A pinned instrument can be applied to a different mechanical assumption
// only at the same site, formation, initial state, commands and rail input.
function sameExperiment(ref,run){
  function conditions({train,car,reverse,origin_m,input}){
    const {power,ride,command,control,air,patch_start_m,patch_length_m,patch_side}=input
    const {length_m,depth_mm,record,side}=ride??{}
    return {train,car,reverse,origin_m,power,command,control,air,patch_start_m,patch_length_m,patch_side,
      profile:{length_m,depth_mm,record,side}}
  }
  return !mismatch(conditions(ref.settings),conditions(run))
}
function readings(ref,run,{observations,comparison}={}){
  if(!ref.residuals||!comparison||!sameExperiment(ref,run)||mismatch(ref.options.observations,observations))return null
  const complete=[ref.summary,run].every(x=>!x.reason&&x.integrated_s===run.input.duration_s)
  const rows=ref.residuals.map(({name,rmse},i)=>{
    const current=comparison.residuals[i]
    check(current?.name===name,"Different measurement channels")
    return {name,reference:rmse,current:current.rmse,change:complete?current.rmse-rmse:null}
  })
  return {unit_id:observations.unit_id,count:comparison.count,complete,rmse:rows,independent_validation:null}
}
// Report interventions separately from effects. Do not expand an entire
// uploaded profile into thousands of line items on screen.
function changes(before,after){
  const result=[]
  function walk(a,b,path){
    if(!mismatch(a,b))return
    if((object(a)||object(b))&&!path.endsWith(".record")){
      const fields=new Set([...Object.keys(a??{}),...Object.keys(b??{})])
      for(const key of [...fields].sort())walk(a?.[key],b?.[key],path?path+"."+key:key)
    }else{
      const value=v=>object(v)?{profile_id:v.profile_id,rows:v.rows.length}:v??null
      result.push({field:path,before:value(a),after:value(b)})
    }
  }
  walk(before,after,"")
  return result
}
function contrast(ref,run,measurements){
  const active=summary(run),base=ref.summary
  const complete=s=>!s.reason&&s.last_sample_s===run.input.duration_s&&s.integrated_s===run.input.duration_s
  const matched=complete(active)&&complete(base)&&ref.settings.input.duration_s===run.input.duration_s
  const delta=matched?{}:null
  if(matched)for(const [k,b] of Object.entries(base.metrics)){
    const a=active.metrics[k]
    delta[k]=Number.isFinite(a)&&Number.isFinite(b)?a-b:null
  }
  return {schema:"frr.trial-contrast/v1",reference:ref.settings,inspection:ref.inspection,
    reference_options:ref.options,reference_residuals:ref.residuals,readings:readings(ref,run,measurements),
    changes:changes(ref.settings,recipe(run)),base,active,matched,active_minus_reference:delta}
}

function optional(saved,result){
  const {run,replay,rerun}=result
  if(saved.placement_comparison){
    check(run.input.power?.mid||run.input.power?.rear,"Missing distributed units")
    run.placement_comparison=comparison(run,power=>rerun({...run.input,power}))
  }
  if(saved.air_comparison)run.air_comparison=brakes.contrast(run,rerun)
  if(saved.wheel_comparison)run.wheel_comparison=wheels.contrast(run,rerun)
  if(saved.drive_comparison)run.drive_comparison=drive.contrast(run,rerun)
  if(saved.ride_comparison)run.ride_comparison=ride.comparison(run,rerun)
  if(saved.observations){
    check(new TextEncoder().encode(JSON.stringify(saved.observations)).length<=16000000,"Observation file exceeds 16 MB")
    result.observations=saved.observations
    result.comparison=sensors(run,saved.observations,replay)
  }
}
function prepare(saved,context){
  if(saved?.schema==="frr.axle-experiment/v1"&&(!saved.edition||!saved.build_id||!saved.edition_mode)){
    throw Error("Missing edition, build ID or edition mode. Keep this original for inspection. Current trial unchanged.")
  }
  const older=saved?.edition!==edition
  check(saved?.schema==="frr.axle-experiment/v1"&&typeof saved.edition==="string"&&
    (!older||/^BDX-(?:009[1-57-9]|010[3-6])$/.test(saved.edition))&&
    ["standalone","archive"].includes(saved.edition_mode)&&typeof saved.build_id==="string"&&
    /^[a-f0-9]{64}$/.test(saved.build_id),"Expected an identified ET44AC trial from a supported edition")
  const same=saved.build_id===context.build_id
  check(!same||!older&&saved.edition_mode===context.edition_mode,"Conflicting build identity")
  check(!mismatch(saved.profile_sha256,{dem:context.source.dem_sha256,layer:context.source.layer_sha256})&&
    saved.engine?.source?.sha256===context.engine.source.sha256,"Different corridor or locomotive source")
  check(Array.isArray(saved.frames)&&saved.frames.length>=1&&saved.frames.length<=601&&
    !(saved.ride_window&&saved.drive_window),"Invalid trial history")
  const settings=recipe(saved)
  // BDX-0097 used fixed rail coefficients. Unit factors reproduce that
  // assumption in the adjustable model without changing the file.
  if(saved.edition==="BDX-0097"&&settings.input?.patch_side!==undefined){
    settings.input={...settings.input,ride:{rail_k_factor:1,rail_c_factor:1,...settings.input.ride}}
  }
  const result=solve(settings,context),{run}=result
  for(const k of ["engine","car_source","dimensions","grade_sections_m","contact_model","frankensim_revision",
    "arcs","calibrated_unit","measured_grade"])
    check(!mismatch(run[k],saved[k]),"Source or route mismatch in "+k)
  // Only pages before BDX-0099 lack a saved inspection. Intervening
  // native CLI work never shipped a browser experiment format.
  const view=saved.edition<"BDX-0099"?legacyView(saved,run):saved.inspection
  inspect(result,view)
  optional(saved,result)
  const source={edition:saved.edition,edition_mode:saved.edition_mode,build_id:saved.build_id,same_build:same}
  // Compare the complete fresh core, including all sampled channels, paired
  // control, selected solver window and any requested secondary experiments.
  const expected={...run,edition:saved.edition,comparison:result.comparison??null}
  const supplied={...saved,input:settings.input}
  for(const k of ["inspection","build_id","edition_mode","profile_sha256","reference_comparison","observations","reopened_from"])
    delete supplied[k]
  const change=mismatch(expected,supplied)
  if(change&&!older)throw Error("Recomputed result differs at "+change)
  result.origin={...source,difference:change}
  if(saved.reference_comparison){
    const c=saved.reference_comparison
    check(saved.edition>="BDX-0099"&&c.schema==="frr.trial-contrast/v1","Unsupported reference comparison")
    keys(c,["schema","reference","inspection","reference_options","reference_residuals","readings",
      "changes","base","active","matched","active_minus_reference"])
    const base=solve(c.reference,context)
    check(!mismatch(recipe(base.run),c.reference),"Invalid reference inputs")
    inspect(base,c.inspection)
    optional(c.reference_options,base)
    result.ref=reference(base.run,base.view,base)
    check(!mismatch(result.ref.options,c.reference_options),"Invalid reference options")
    const difference=mismatch(contrast(result.ref,run,result),c,"reference_comparison")
    // A second solver run can diverge independently of the active one.
    // Keep the first mismatch and require explicit reuse of both recipes.
    if(difference&&!older)throw Error("Recomputed result differs at "+difference)
    result.origin.difference??=difference
  }else result.ref=reference(run,view,result)
  return result
}
function restore(ref,context){
  const result=solve(ref.settings,context)
  inspect(result,ref.inspection)
  optional(ref.options,result)
  check(!mismatch(ref,reference(result.run,result.view,result)),"Reference changed under current solver")
  return result
}

module.exports={limit,sequences,parse,mismatch,validate,recipe,paired,solve,sensors,focus,reference,history,contrast,prepare,restore,
  drawingLimit,sameExperiment,readings}
