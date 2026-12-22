// BDX-0099. Inputs and inspection controls are separate from the reference.
// The reference keeps compact, fresh 50 Hz traces, not a second full export.
import trial from "./trial.js"
const $=id=>document.getElementById(id)

function inspection(run){
  const n=id=>Number($(id).value)
  return {frame:n("timeStep"),unit:n("showUnit"),lens:$("lens").value,
    car:run.air?n("airCar"):0,wheel:run.freight?n("wheelPick"):0,link:run.coupling?n("drawLink"):0,
    ride_axle:run.ride?n("ridePick"):1,drive_axle:run.drive?n("drivePick"):1,
    section:run.ride?.roll?$("sectionView").value:"pair",
    gap:run.ride?.unilateral&&!$("gapPick").disabled?$("gapPick").selectedIndex:null,focus:trial.focus(run)}
}

// Resolve numeric HTML option aliases (0.6 vs .6) and check native range
// constraints on detached controls before replacing anything on screen.
function controls({run,view}){
  const {train:p,input:x}=run,{power:t,ride:r,drive:d,coupling:g,air:a,freight:f}=x
  const sequence=t?Object.keys(trial.sequences).find(k=>!trial.mismatch(t.changes,trial.sequences[k])):"steady"
  const values={model:run.car,engines:p.engines,cars:p.cars,mph:p.mph,load:Math.round(p.load*100),
    efficiency:Math.round(p.efficiency*100),rolling:p.rolling*1000,friction:x.mu,effortStep:x.command,
    lowRail:x.patch_length_m?x.patch_mu:"none",slipControl:x.control,individualCars:!!g,
    freePlay:g?g.slack_m*1000:12,stiffness:g?.stiffness_factor??1,sequence,loading:t?.loading??0,powerDelay:t?.delay_s??0,
    airEnabled:!!a,airDrop:a?.drop_psi??15,airRelease:a?.release??false,resolveWheels:!!f,wheelInertia:f?.inertia_kg_m2??220,
    driveEnabled:!!d,clearance:d?.clearance_mm??.6,shaft:d?d.stiffness_Nm_rad/1e6:12,shaftDamping:d?d.damping_Nms_rad/1000:24,
    rideEnabled:!!r,dipSide:r?.side??"both",rideLength:r?.length_m??1.2,rideDepth:r?.depth_mm??5,
    patchSide:x.patch_side??"both",unilateral:r?.unilateral??false,rideDamping:r?.damping??1,
    railK:r?.rail_k_factor??1,railC:r?.rail_c_factor??1,lens:view.lens,sectionView:view.section,
    ridePick:view.ride_axle,drivePick:view.drive_axle,wheelPick:view.wheel}
  for(const [id,value] of Object.entries(values)){
    const el=$(id)
    if(el.type==="range"){
      const temp=el.cloneNode()
      temp.value=value
      if(temp.valueAsNumber!==value)throw RangeError("Unrepresentable "+id)
    }else if(el.options){
      const match=Array.from(el.options).find(o=>typeof value==="number"?Number(o.value)===value:o.value===value)
      if(!match)throw RangeError("Unrecognized "+id)
      values[id]=match.value
    }
  }
  return ()=>{
    for(const [id,value] of Object.entries(values))$(id)[typeof value==="boolean"?"checked":"value"]=value
    for(const [id,n] of Object.entries({midUnits:t?.mid??0,rearUnits:t?.rear??0,afterCar:t?.after??0,
      airCut:a?.cutout??0,airCar:view.car,drawLink:view.link,showUnit:view.unit})){
      $(id).replaceChildren(new Option(String(n),n))
    }
  }
}

const measures={
  speed_mps:["Head speed","m/s",1,4],distance_m:["Head travel","m",1,3],
  peak_slip_mps:["Peak powered slip","m/s",1,5],draft_N:["Peak draft","kN",.001,2],
  buff_N:["Peak buff","kN",.001,2],drive_J:["Drive work","MJ",1e-6,3],
  brake_J:["Electric brake work","MJ",1e-6,3],air_brake_J:["Air brake work","MJ",1e-6,3],
  heat_J:["Powered contact heat","kJ",.001,2],locked_m:["Longest locked travel","m",1,3],
  shaft_Nm:["Peak shaft torque","kN·m",.001,2],min_N:["Lightest wheel","kN",.001,3],
  max_N:["Heaviest wheel","kN",.001,3],openings:["Openings","",1,0],gap_m:["Largest gap","mm",1000,4]
}
const channels={speed_mps:["Head speed","m/s",1,4],force_N:["Powered rail force","kN",.001,2],
  slip_mps:["Largest powered slip","m/s",1,5],draft_N:["Largest draft","kN",.001,2],
  buff_N:["Largest buff","kN",.001,2],min_N:["Lightest powered wheel","kN",.001,2]}
const labels={mph:"Entry speed (mph)",engines:"Locomotives",cars:"Freight cars",reverse:"Direction",load:"Load fraction",
  car:"Car model",origin_m:"Head station (m)",requested_origin_m:"Requested station (m)",control:"Slip control",
  patch_mu:"Patch μ",mu:"Rail μ",delay_s:"Remote delay (s)",mid:"Middle units",rear:"Rear units",after:"After car",
  side:"Dip side",unilateral:"Allow separation",record:"Rail profile",changes:"Command edges (s, fraction)",
  rail_k_factor:"Rail stiffness scale",rail_c_factor:"Rail damping scale",damping:"Suspension damping scale",
  rolling:"Rolling drag",efficiency:"Thermal efficiency",patch_side:"Locomotive patch",length_m:"Dip length (m)",
  depth_mm:"Dip depth (mm)",drop_psi:"Brake reduction (psi)",cutout:"Isolated car",patch_length_m:"Patch length (m)",
  clearance_mm:"Gear clearance (mm)",stiffness_Nm_rad:"Shaft stiffness (N·m/rad)",damping_Nms_rad:"Shaft damping (N·m·s/rad)"}
function describe({field,before,after}){
  const key=field.split(".").at(-1)
  function show(v){
    if(v==null)return "off"
    if(key==="reverse")return v?"west":"east"
    if(typeof v==="boolean")return v?"on":"off"
    if(key==="record")return v.profile_id+" ("+v.rows+" rows)"
    if(Array.isArray(v))return v.length?v.map(pair=>pair.join(" s → ")).join(", "):"steady"
    return String(v)
  }
  const label=labels[key]??field.replace(/^input\.|^train\./,"").replaceAll("_"," ").replaceAll("."," · ")
  return label+" "+show(before)+" → "+show(after)+(key==="record"?" · check profile rows":"")
}

function display(num,value,n,signed=false){
  if(!Number.isFinite(value))return "—"
  if(!value)return "0"
  const abs=Math.abs(value),small=abs<10**(-n)
  return (value<0?"−":signed?"+":"")+(small?abs.toExponential(2):num(abs,n))
}
function plot(ref,rows,duration,num,seek,matched){
  const canvas=$("refPlot"),key=$("refChannel").value,[label,unit,scale,digits]=channels[key]
  const change=$("refDifference")
  change.disabled=!matched
  if(!matched)change.checked=false
  const delta=matched?rows.map((r,i)=>({seconds:r.seconds,[key]:r[key]-ref[i][key]})):[]
  const peak=delta.reduce((j,r,i)=>Math.abs(r[key])>Math.abs(delta[j][key])?i:j,0)
  const largest=$("refLargest")
  largest.hidden=!matched||delta[peak][key]===0
  largest.onclick=()=>seek(peak)
  $("refLegend").hidden=change.checked
  const traces=change.checked?[delta]:[ref,rows],w=canvas.width=1540,h=canvas.height=302
  const c=canvas.getContext("2d")
  const values=traces.flatMap(data=>data.map(row=>row[key]*scale))
  if(change.checked)values.push(0)
  const lo=Math.min(...values),hi=Math.max(...values)
  const x=t=>t/duration*w,y=v=>hi===lo?h/2:26+(hi-v)/(hi-lo)*(h-52)
  c.fillStyle="#091217"
  c.fillRect(0,0,w,h)
  c.fillStyle="#26363c"
  for(let t=2;t<duration;t+=2)c.fillRect(x(t),0,2,h)
  for(const z of [lo,(hi+lo)/2,hi])c.fillRect(0,y(z),w,2)
  if(change.checked){
    c.fillStyle="#bdc8cd"
    c.fillRect(0,y(0)-1,w,2)
  }
  for(const [j,data] of traces.entries()){
    c.beginPath()
    c.setLineDash(j?[14,9]:[])
    c.lineWidth=j?5:7
    c.strokeStyle=change.checked?"#a4caff":j?"#ffbf61":"#75e5c1"
    data.forEach(row=>c.lineTo(x(row.seconds),y(row[key]*scale)))
    c.stroke()
    c.fillStyle=c.strokeStyle
    const end=data.at(-1)
    c.fillRect(x(end.seconds)-5,y(end[key]*scale)-5,10,10)
  }
  $("refScale").textContent=(change.checked?"Δ ":"")+display(num,lo,digits)+" to "+display(num,hi,digits)+" "+unit
  $("refTicks").replaceChildren(...Array.from({length:7},(_,j)=>{
    const el=document.createElement("span")
    el.textContent=num(duration*j/6,1)+" s"
    return el
  }))
  canvas.setAttribute("aria-label",label+" · "+$("refScale").textContent)
  return i=>{
    const r=rows[i],b=ref[i],v=row=>row?display(num,row[key]*scale,digits)+" "+unit:"no sample"
    $("refNow").textContent=num(r.seconds,2)+" s · reference "+v(b)+" · current "+v(r)+
      (matched?" · Δ "+display(num,delta[i][key]*scale,digits,true)+" "+unit:"")
    $("refCursor").style.left=100*r.seconds/duration+"%"
  }
}

export function trialPanel(context,{table,num,seek,adopt,invalidate,measurements,recheck}){
  const file=$("openTrial"),status=$("openStatus"),channel=$("refChannel")
  let reference,run,report,seekPlot,origin,pending,ticket=0
  function resetPending(){
    ticket++
    pending=null
    file.value=""
    $("reuseInputs").hidden=true
    status.textContent=""
  }
  function showReadings(){
    const node=$("refErrors"),button=$("recheckTrial")
    node.replaceChildren()
    $("refReadings").hidden=!reference?.residuals
    if(!reference?.residuals||!report)return
    const paired=report.readings=trial.readings(reference,run,measurements())
    button.disabled=!trial.sameExperiment(reference,run)||!!paired
    if(!paired){
      node.textContent=button.disabled?"Check the train, direction, starting station, command history and rail profile.":
        "Recheck the pinned observations under the new assumptions. This replaces the active readings."
      return
    }
    node.append(paired.unit_id+" · "+paired.count+" paired readings · root mean square error"+
      (paired.complete?"":" · incomplete trial, differences withheld"),
      table([["Channel","Reference","Current","Change"],...paired.rmse.map(v=>
        [v.name,display(num,v.reference,4),display(num,v.current,4),display(num,v.change,4,true)])]))
  }
  $("recheckTrial").onclick=()=>{
    try{recheck(reference.options.observations)}
    catch(e){$("refErrors").textContent="Recheck refused. "+e.message}
  }
  function refresh(active){
    resetPending()
    run=active
    seekPlot=report=null
    $("refPanel").hidden=!reference
    if(!reference){
      channel.onchange=$("refDifference").onchange=$("refLargest").onclick=$("refPlot").onclick=null
      $("refDifference").checked=false
      $("refChanges").replaceChildren()
      $("refTable").replaceChildren()
      return
    }
    report=trial.contrast(reference,run,measurements())
    showReadings()
    const {base,active:now,changes,matched,active_minus_reference:delta}=report
    const fields=Object.keys(measures).filter(k=>base.metrics[k]!=null||now.metrics[k]!=null)
    const lines=fields.map(k=>{
      const [name,u,m,n]=measures[k]
      const format=(x,s=false)=>x==null?"—":display(num,x*m,n,s)
      return [name+(u?" · "+u:""),format(base.metrics[k]),format(now.metrics[k]),format(delta?.[k],true)]
    })
    $("refTable").replaceChildren(table([["Measure","Reference","Current","Change"],...lines]))
    const time=r=>num(r.integrated_s,5)+" s accepted · "+num(r.last_sample_s,2)+" s sampled"+(r.reason?" · "+r.reason:"")
    $("refMatch").textContent=matched?"Both trials finished · current minus reference. Model sensitivity only.":
      "Full differences withheld. Reference "+time(base)+". Current "+time(now)+"."
    $("refMatch").classList.toggle("warn",!matched)
    $("refChanges").replaceChildren(...changes.map(change=>{
      const li=document.createElement("li")
      li.textContent=describe(change)
      return li
    }))
    $("refTitle").textContent=changes.length?changes.length+" changed "+(changes.length===1?"setting":"settings"):"Reference pinned · change any input"
    const rows=trial.history(run),old=channel.value,duration=run.input.duration_s
    const available=Object.keys(channels).filter(k=>reference.history[0][k]!=null&&rows[0][k]!=null)
    channel.replaceChildren(...available.map(k=>new Option(channels[k][0],k)))
    if(available.includes(old))channel.value=old
    channel.onchange=$("refDifference").onchange=()=>{
      seekPlot=plot(reference.history,rows,duration,num,seek,matched)
      seekPlot(Math.min(rows.length-1,Number($("timeStep").value)))
    }
    channel.onchange()
    $("refPlot").onclick=e=>{
      const {left,width}=e.currentTarget.getBoundingClientRect()
      const i=Math.round((e.clientX-left)/width*duration/run.frame_period_s)
      if(i>=0&&i<rows.length)seek(i)
    }
  }
  function identify(source){
    const text=$("refSource")
    text.textContent=source?"Opened file · "+source.edition+" · "+source.edition_mode+" · "+source.build_id.slice(0,12)+
      (source.same_build?" · same build":" · different build")+" → "+editionName()+
      (source.difference?" · inputs only, saved results differ at "+source.difference:" · solver outputs agree"):
      "Pinned here · "+editionName()
  }
  const editionName=()=>$("edition").textContent+" · "+context.edition_mode+" · "+context.build_id.slice(0,12)
  function apply(result){
    const setControls=controls(result)
    if(result.ref){
      reference=result.ref
      origin=result.origin
    }
    setControls()
    adopt(result)
    identify(origin)
    status.textContent=result.origin?.difference?"Recomputed from older inputs. Saved results differ.":
      result.ref?"Reference ready.":"Reference restored."
    $("refPanel").scrollIntoView({block:"nearest"})
  }
  $("reuseInputs").onclick=()=>{if(pending)apply(pending)}
  $("pinTrial").onclick=()=>{
    if(!run)return
    reference=trial.reference(run,inspection(run),measurements())
    origin=null
    identify(null)
    refresh(run)
    invalidate()
  }
  $("restoreTrial").onclick=()=>apply(trial.restore(reference,context))
  $("forgetTrial").onclick=()=>{
    reference=origin=null
    refresh(run)
    invalidate()
  }
  file.onchange=async()=>{
    const selected=file.files[0]
    resetPending()
    if(!selected)return
    const job=ticket
    status.textContent="Checking file and recomputing trial…"
    try{
      if(selected.size>trial.limit)throw Error("Trial exceeds 96 MB")
      const text=await selected.text()
      if(ticket!==job)return
      const result=trial.prepare(trial.parse(text),context)
      if(result.origin.difference){
        pending=result
        $("reuseInputs").hidden=false
        status.textContent=result.origin.edition+" differs at "+result.origin.difference+". Current trial unchanged."
      }else apply(result)
    }catch(error){
      if(ticket===job)status.textContent="Trial refused. "+error.message
    }
  }
  return {refresh,showReadings,show:i=>seekPlot?.(i),cancel:resetPending,
    fields:()=>({inspection:inspection(run),...(origin?{reopened_from:origin}:{}),...(report?{reference_comparison:report}:{})})}
}
