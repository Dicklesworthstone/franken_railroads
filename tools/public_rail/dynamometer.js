// BDX-0088. Render accepted solver states only. The playback clock has
// no influence on integration and changing an input invalidates comparisons.
import axles from "./axles.js"
import physics from "./pass_run.js"
import formation from "./formation.js"
import experiments from "./trial.js"
import {trialPanel} from "./trial_panel.js"
import {railInput,ridePanel,clearRide} from "./ride_panel.js"
import {drivePanel,clearDrive} from "./drive_panel.js"
import {wheelPanel,clearWheels} from "./wheel_panel.js"
import {brakePanel,clearAir,airSettings} from "./brake_panel.js"

const palette=["#f7b74e","#e89181","#e5d3a5","#75dcc2","#8cc1fb","#ad9afb"]
const $=id=>document.getElementById(id)

function chart(trial,unit){
  const canvas=$("wheelPlot")
  const buffer=document.createElement("canvas")
  const w=buffer.width=canvas.width,h=buffer.height=canvas.height
  const c=buffer.getContext("2d")
  const x=i=>i/Math.max(1,trial.frames.length-1)*(w-136)+103
  const scale=Math.max(.01,trial.peak_slip_mps)
  const y=v=>h/2-v/scale*(h/2-28)
  c.font="23px system-ui"
  c.fillStyle="#b6c4cf"
  c.strokeStyle="#32414d"
  c.lineWidth=2
  for(const v of [scale,0,-scale]){
    c.fillText(v.toFixed(2),10,y(v)+7)
    c.beginPath()
    c.moveTo(x(0),y(v))
    c.lineTo(w-30,y(v))
    c.stroke()
  }
  for(let j=0;j<6;j++){
    c.strokeStyle=palette[j]
    c.lineWidth=3
    c.beginPath()
    trial.frames.forEach((f,i)=>c.lineTo(x(i),y(f.axles[unit*6+j].slip_mps)))
    c.stroke()
  }
  return i=>{
    const g=canvas.getContext("2d")
    g.clearRect(0,0,w,h)
    g.drawImage(buffer,0,0)
    g.fillStyle="#ffffffbd"
    g.fillRect(x(i),0,3,h)
  }
}
// Resolve conflicting choices in the controls before sending a formation
// to the solver. Never displace the lead unit or split an empty car block.
function powerSettings(p){
  function select(id,low,high,fallback){
    const node=$(id),old=Number(node.value||fallback)
    node.replaceChildren(...Array.from({length:high-low+1},(_,i)=>new Option(String(i+low),i+low)))
    const n=Math.min(high,Math.max(low,old))
    node.value=n
    node.disabled=low===high
    return n
  }
  const mid=select("midUnits",0,p.cars>1?p.engines-1:0,0)
  const rear=select("rearUnits",0,p.engines-1-mid,0)
  const after=mid?select("afterCar",1,p.cars-1,Math.ceil(p.cars/2)):select("afterCar",0,0,0)
  const delay=$("powerDelay"),load=$("loading")
  delay.disabled=mid+rear===0
  if(delay.disabled)delay.value="0"
  load.disabled=p.cars<2||p.load===0||p.load===1
  if(load.disabled)load.value="0"
  return {mid,rear,after,delay_s:Number(delay.value),loading:Number(load.value),changes:experiments.sequences[$("sequence").value]}
}

// Draw stopped cases on the same time and force axes. Leave the unobserved
// suffix blank. Diamonds are solver extrema, not maxima of the 50 Hz plot.
function forceHistory(report,data,run,num,seek){
  const signals=document.createElement("div")
  signals.className="signals"
  const marks=[]
  const duration=run.input.duration_s
  const peak=Math.max(1,...data.cases.flatMap(v=>[v.peak.draft_N,v.peak.buff_N]))
  const label=document.createElement("p")
  label.textContent="Largest force anywhere in the train · 0–"+num(duration)+" s · ±"+num(peak/1000,1)+" kN"
  const legend=document.createElement("small")
  legend.textContent="Tension above · compression below · 20 ms samples · diamonds mark full-step peaks. Click to seek the selected train."
  report.append(label,signals,legend)
  for(const v of data.cases){
    const name=document.createElement("span"),box=document.createElement("div")
    name.textContent=v.name
    const canvas=document.createElement("canvas"),mark=document.createElement("i")
    marks.push(mark)
    const w=canvas.width=1600,h=canvas.height=176
    const c=canvas.getContext("2d")
    const x=t=>w*t/duration,y=f=>h/2-(h/2-10)*f/peak
    canvas.setAttribute("aria-label",v.name+" tension and compression history")
    const end=x(v.last_sample_s)
    c.fillStyle="#243039"
    c.fillRect(0,h/2-1,end,2)
    for(let t=2;t<duration;t+=2)c.fillRect(x(t),0,2,h)
    for(const [k,sign,col,color] of [["draft",1,3,"#68dec3"],["buff",-1,4,"#ff9d68"]]){
      c.beginPath()
      c.moveTo(0,h/2)
      for(const row of v.history)c.lineTo(x(row[0]),y(sign*row[col]))
      c.lineTo(end,h/2)
      c.fillStyle=color
      c.fill()
      const t=v.peak[k+"_s"]
      if(t==null)continue
      const diamond=document.createElement("b")
      diamond.style.left=100*t/duration+"%"
      diamond.style.top=100*y(sign*v.peak[k+"_N"])/h+"%"
      box.append(diamond)
    }
    canvas.onclick=e=>{
      const r=canvas.getBoundingClientRect(),t=duration*(e.clientX-r.left)/r.width
      if(t>=0&&t<=run.last_sample_s&&t<=v.last_sample_s)seek(Math.round(t/run.frame_period_s))
    }
    box.append(canvas,mark)
    signals.append(name,box)
  }
  return seconds=>marks.forEach(m=>{m.style.left=100*seconds/duration+"%"})
}

function powerPanel(run,simulate,{table,num,seek,unit,invalidate}){
  const {order,frames,engine,input}=run
  const locos=order.filter(b=>b.unit!==null),cars=order.filter(b=>b.unit===null)
  const controls=$("unitKeys"),strip=$("consist"),plot=$("powerTrace")
  const n=frames.length-1,colors=palette
  $("groupCaption").textContent=locos.length+" units · "+cars.length+" cars · "+num(run.mass_kg/1000)+" t"
  $("loadSpan").textContent=locos.filter(l=>l.group==="head").length+" leading · "+
    num(cars[0].load*100,1)+"% → "+num(cars.at(-1).load*100,1)+"% car load"
  controls.replaceChildren()
  strip.replaceChildren()
  const buttons=[]
  order.forEach((b,i)=>{
    const pick=document.createElement("button")
    pick.style.flexGrow=b.length
    if(b.unit!==null){
      const j=b.unit
      const label="Unit "+(j+1)+" · "+b.group+" · vehicle "+(i+1)
      pick.title=label
      pick.setAttribute("aria-label",label)
      pick.textContent=order.length<30?j+1:""
      pick.className="unit"
      const key=document.createElement("button")
      key.textContent="U"+(j+1)+" · "+b.group
      key.style.color=colors[j]
      key.setAttribute("aria-label",label+" truck")
      key.onclick=pick.onclick=()=>{
        $("showUnit").value=j
        $("showUnit").onchange()
        $("inspectTruck").click()
      }
      controls.append(key)
      buttons.push(pick)
    }else{
      pick.style.setProperty("--cargo",100*b.load+"%")
      pick.title="Car "+(b.car+1)+" · "+num(b.kg/1000,1)+" t · inspect link "+i
      pick.setAttribute("aria-label",pick.title)
      pick.onclick=()=>{
        $("drawLink").value=i-1
        $("inspectLink").click()
      }
    }
    strip.append(pick)
  })
  const image=document.createElement("canvas")
  const w=image.width=plot.width,h=image.height=plot.height
  const c=image.getContext("2d"),ctx=plot.getContext("2d")
  const x=i=>8+(w-16)*i/Math.max(n,1)
  const limit=1000*Math.max(engine.continuous_kn,engine.brake_kn)
  const y=v=>96-v/limit*82
  const ticks=$("powerTicks")
  ticks.replaceChildren()
  for(let q=0;q<=4;q++){
    const tick=document.createElement("span")
    tick.textContent=num(q*run.last_sample_s/4,2)+" s"
    ticks.append(tick)
  }
  c.strokeStyle="#52636b"
  c.lineWidth=2
  c.beginPath()
  c.moveTo(0,y(0))
  c.lineTo(w,y(0))
  c.stroke()
  for(let j=0;j<locos.length;j++){
    for(const command of [true,false]){
      c.lineWidth=command?2:4
      c.setLineDash(command?[12,10]:[])
      c.strokeStyle=colors[j]
      c.beginPath()
      frames.forEach((f,i)=>{
        const a=f.units[j],k=a.command
        const v=command?k*1000*(k<0?engine.brake_kn:engine.continuous_kn):a.rail_N
        c.lineTo(x(i),y(v))
      })
      c.stroke()
    }
  }
  plot.onclick=e=>{
    const b=plot.getBoundingClientRect()
    seek(Math.min(n,Math.max(0,Math.round(n*((e.clientX-b.left)*w/b.width-8)/(w-16)))))
  }
  const peak=run.coupling.peak
  for(const [id,kind] of [["findDraft","draft"],["findBuff","buff"]]){
    const link=peak[kind+"_link"],t=peak[kind+"_s"]
    $(id).disabled=link==null
    $(id).onclick=()=>{
      $("drawLink").value=link-1
      seek(Math.min(n,Math.round(t/run.frame_period_s)))
      $("inspectLink").click()
    }
  }
  const report=$("placement")
  report.replaceChildren()
  const compare=$("comparePower"),delayTest=$("delayTest")
  let cursor
  compare.hidden=!input.power.mid&&!input.power.rear
  delayTest.hidden=compare.hidden||input.power.delay_s===4
  delayTest.onclick=()=>{
    $("powerDelay").value="4"
    $("powerDelay").onchange()
    compare.click()
  }
  compare.disabled=false
  compare.onclick=()=>{
    const data=run.placement_comparison??=formation.comparison(run,simulate)
    invalidate()
    const label=document.createElement("strong")
    label.textContent=data.matched?"Matched "+num(input.duration_s)+" s trials":"Different durations · no full-window comparison"
    label.textContent+=" · "+num(input.power.delay_s,2)+" s remote delay"
    const row=c=>[c.name,num(c.peak.draft_N/1000,1),num(c.peak.buff_N/1000,1),
      num(c.speed_mps,2),num(c.drive_J/1e6,1),num(c.brake_J/1e6,1)]
    report.replaceChildren(label,table([["Placement","Draft kN","Buff kN","Head m/s","Drive MJ","Brake MJ"],...data.cases.map(row)]))
    if(run.air){
      const note=document.createElement("p")
      note.textContent="Brake MJ covers electric braking. Separate air work in MJ · "+
        data.cases.map(c=>c.name+" "+num(c.air_brake_J/1e6,3)).join(" / ")
      report.append(note)
    }
    const d=data.selected_minus_head
    if(d){
      const signed=(x,n)=>(x>0?"+":"")+num(x,n)
      const detail=document.createElement("p")
      detail.className="difference"
      detail.textContent="Selected vs all at head · tension "+signed(d.draft_N/1000,1)+" kN · compression "+
        signed(d.buff_N/1000,1)+" kN · head speed "+signed(d.speed_mps,3)+" m/s · electric brake work "+signed(d.brake_J/1e6,2)+" MJ"
      report.append(detail)
    }
    for(const c of data.cases)if(c.reason){
      const text=document.createElement("p")
      text.textContent=c.name+" · "+c.reason+" at "+num(c.integrated_s,4)+" s. Final readings at "+num(c.last_sample_s,2)+" s."
      report.append(text)
    }
    cursor=forceHistory(report,data,run,num,seek)
    cursor(frames[Number($("timeStep").value)].seconds)
    const p=document.createElement("p")
    p.className="note"
    p.textContent="Selected peaks · Link "+(peak.draft_link??"—")+" at "+num(peak.draft_s,5)+" s draft, link "+
      (peak.buff_link??"—")+" at "+num(peak.buff_s,5)+" s buff. Saved with the trial."
    report.append(p)
    compare.disabled=true
  }
  return i=>{
    const j=unit(),f=frames[i],u=f.units[j]
    cursor?.(f.seconds)
    buttons.forEach((b,k)=>b.classList.toggle("picked",k===j))
    $("groupNow").textContent="U"+(j+1)+" · "+locos[j].group+" · "+num(100*u.command,1)+"% requested · "+
      num(u.rail_N/1000,1)+" kN rail · "+num(u.speed_mps,3)+" m/s"
    ctx.drawImage(image,0,0)
    ctx.fillStyle="#fff"
    ctx.fillRect(x(i),0,3,h)
  }
}

// One row per connection. The symmetric scale is constant throughout the run.
function drawbars(trial,num,seek){
  const canvas=$("gearPlot"),pick=$("drawLink"),{frames,coupling:g}=trial
  const n=g.masses_kg.length-1
  const previous=pick.value===""?trial.order.findIndex(b=>b.unit===null)-1:Number(pick.value)
  pick.replaceChildren(...Array.from({length:n},(_,j)=>new Option((j+1)+" ↔ "+(j+2),j)))
  pick.value=Math.min(previous,n-1)
  const image=document.createElement("canvas")
  const w=image.width=canvas.width,h=image.height=canvas.height
  const c=image.getContext("2d"),plot=canvas.getContext("2d")
  const end=frames.length-1,step=(h-48)/n,x=i=>i*(w-2)/Math.max(1,end)
  const scale=Math.max(g.peak.buff_N,g.peak.draft_N,1)
  c.fillStyle="#15232b"
  c.fillRect(0,0,w,h)
  frames.forEach((f,i)=>{
    f.vehicles.force_N.forEach((v,j)=>{
      c.globalAlpha=Math.sqrt(Math.min(1,Math.abs(v)/scale))
      c.fillStyle=v<0?"#ff914c":"#41debd"
      const y=Math.round(j*step)
      c.fillRect(Math.round(x(i)),y,Math.round(x(i+1))-Math.round(x(i)),Math.round((j+1)*step)-y)
    })
  })
  c.globalAlpha=1
  c.fillStyle="#dae4eb"
  c.font="32px system-ui"
  for(let i=0;i<=4;i++){
    c.textAlign=i===4?"right":i?"center":"left"
    c.fillText(num(trial.last_sample_s*i/4,2)+" s",i*(w-12)/4+6,h-10)
  }
  function show(i){
    const j=Number(pick.value),f=frames[i],v=f.vehicles
    plot.drawImage(image,0,0)
    plot.strokeStyle="#ffffffad"
    plot.lineWidth=2
    plot.strokeRect(1,j*step+1,w-2,step-2)
    plot.fillStyle="#fff"
    plot.fillRect(x(i),0,3,h-48)
    $("gearNow").textContent=num(v.force_N[j]/1000,1)+" kN · "+num(v.stroke_m[j]*1000,2)+
      " mm stroke · Vehicles "+(j+1)+" / "+(j+2)+" at "+num(v.speed_mps[j],3)+" / "+
      num(v.speed_mps[j+1],3)+" m/s"
    $("gearRange").textContent="Head / rear · "+num(f.speed_mps,3)+" / "+num(v.speed_mps[n],3)+
      " m/s. Trial peaks · "+num(g.peak.draft_N/1000,1)+" kN draft and "+num(g.peak.buff_N/1000,1)+
      " kN buff. Gear energy · "+num(f.gear_stored_J/1000,2)+" kJ stored, "+
      num(f.gear_loss_J/1000,2)+" kJ dissipated. Assumed gear, unvalidated forces."
  }
  pick.onchange=()=>seek(Number($("timeStep").value))
  canvas.onclick=e=>{
    const b=canvas.getBoundingClientRect()
    pick.value=Math.min(n-1,Math.floor((e.clientY-b.top)*h/b.height/step))
    seek(Math.max(0,Math.min(end,Math.round((e.clientX-b.left)/b.width*end))))
  }
  return show
}

function fieldCheck(engine,{table,num,link}){
  const report=$("fieldReport")
  let url
  let generation=0
  function clear(){
    generation++
    if(url)URL.revokeObjectURL(url)
    url=null
    report.replaceChildren()
    $("fieldRun").hidden=$("fieldRun").disabled=false
  }
  $("individualCars").addEventListener("change",clear)
  function run(){
    const seq=++generation,coupled=$("individualCars").checked
    $("fieldRun").disabled=true
    report.textContent="Integrating 30 wheelsets over both slope cases…"
    requestAnimationFrame(()=>requestAnimationFrame(()=>{
      try{
        if(seq!==generation)return
        const result=axles.challenge(engine,coupled)
        const row=(name,r)=>[name,num(r.position_rmse_m,2),num(r.position_max_m,2),num(r.final_error_mph,2)]
        const data=table([["Profile","RMSE · m","Max · m","End error · mph"],
          ...result.scores.map(r=>row(num(100*r.grade,2)+"%",r)),row("Constant speed",result.constant_speed)])
        const summary=document.createElement("p")
        const baseline=result.constant_speed
        const faster=result.scores.filter(r=>Math.abs(r.final_error_mph)<Math.abs(baseline.final_error_mph)).length
        const closer=result.scores.filter(r=>r.position_rmse_m<baseline.position_rmse_m).length
        summary.textContent="Model minus reported, over all five locations after entry. Recorded speed fell from 28 to 27 mph. Compared with constant speed, "+faster+" of 2 cases improve the final speed estimate and "+closer+" of 2 improve position RMSE."
        const caveat=document.createElement("p")
        caveat.className="note"
        caveat.textContent="The report gives hundredths of a mile and whole seconds. We extended each local slope to the entire train, started from free roll and used simultaneous brake commands proportional to handle position. The reported tonnage equals the nominal gross car total. This model adds five locomotives. Curve drag, the actual grade history and individual wheel speeds are unknown. No inference about derailment or safety."
        url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:"application/json"}))
        const save=link("Download comparisons",url)
        save.download="r16e0102-comparison.json"
        report.replaceChildren(coupled?"Individual motion · 12 mm centered slack, nominal scale. No force measurements.":"Rigid train.",summary,data,caveat,link("TSB R16E0102 · Table 3",result.source.url+"#page=14"),save)
        $("fieldRun").hidden=true
      }catch(e){
        report.textContent=e.message
        $("fieldRun").disabled=false
      }
    }))
  }
  $("fieldRun").onclick=run
  $("seeRecord").onclick=()=>{
    $("fieldCheck").open=true
    $("fieldCheck").scrollIntoView({block:"center"})
    if(!$("fieldRun").disabled)run()
  }
  return clear
}

export function dynamometer(engine,{table,metrics,num,link,seek,reset,context,adopt}){
  const disposeField=fieldCheck(engine,{table,num,link})
  const rail=railInput(reset)
  let ride,observations
  let trial,plot,gearChart,dispatch,brakes,tread,drive,replay,url,comparison,reading=0
  const saved=trialPanel(context,{table,num,seek,adopt,invalidate,
    measurements:()=>({observations,comparison}),
    recheck:record=>{
      const result=experiments.sensors(trial,record,replay)
      reading++
      $("readSensors").value=""
      showComparison(record,result)
      saved.showReadings()
      invalidate()
    }})
  const unit=()=>Number($("showUnit").value)
  const input=$("timeStep")
  const shape=axles.geometry(engine)
  const [lo,hi]=shape.landmark_range_m
  const overrides={}
  const inputs=[]
  for(const [key,label,unit,scale,step] of [
    ["truck_centers_m","Truck centers","m",1,.01],
    ["drive_lag_s","Drive response","s",1,.01],
    ["wheelset_kg_m2","Wheelset inertia","kg·m²",1,10],
    ["brake_power_W","Brake ceiling","MW",1e6,.05]
  ]){
    const range=document.createElement("input"),out=document.createElement("output")
    const [a,b]=axles.adjustable[key]??[lo,hi]
    const nominal=(axles.design[key]??shape.truck_centers_m)/scale
    // The native slider must not round the original photo estimate.
    Object.assign(range,{type:"range",id:key,min:a/scale,max:b/scale,
      step:key==="truck_centers_m"?"any":step})
    const box=document.createElement("label")
    box.append(out,label,range)
    $("assumptions").append(box)
    function read(){
      out.textContent=num(range.valueAsNumber,3)+" "+unit
    }
    const restore=values=>{
      if(values&&Object.hasOwn(values,key)){
        overrides[key]=values[key]
        range.value=values[key]/scale
      }else{
        delete overrides[key]
        range.value=nominal
      }
      read()
    }
    restore()
    inputs.push(restore)
    range.oninput=read
    range.onchange=()=>{
      overrides[key]=Math.min(b,Math.max(a,range.valueAsNumber*scale))
      reset()
    }
  }
  const resetAssumptions=values=>inputs.forEach(restore=>restore(values))
  $("nominal").onclick=()=>{resetAssumptions();reset()}
  $("measured").append(link("TSB",engine.pulling_source)," gives a "+num(engine.truck_base_m,3)+
    " m truck wheelbase. "+num(engine.wheel_m,4)+" m wheels and 83∶20 gearing come from ",
    link("a secondary sheet",engine.envelope_source),". Centers estimated at "+num(shape.truck_centers_m,2)+
    " m using four journals on ",link("CN 3048",shape.photo.url),
    ". Moving each mark by ±3 px gives "+num(lo,2)+"–"+num(hi,2)+
    " m. The fifth journal differs by "+num(Math.abs(shape.held_out_residual_px),2)+
    " px. Equal pitch and symmetric overhang assumed.")
  function clear(){
    trial=null
    saved.cancel()
    gearChart=dispatch=brakes=tread=drive=replay=null
    ride=null
    rail.cancel()
    clearRide()
    clearDrive()
    clearWheels()
    clearAir()
    $("delayTest").onclick=null
    $("placement").replaceChildren()
    $("comparePower").onclick=$("powerTrace").onclick=$("findDraft").onclick=$("findBuff").onclick=null
    $("consist").replaceChildren()
    $("unitKeys").replaceChildren()
    $("drawLink").onchange=$("gearPlot").onclick=null
    $("drawLens").hidden=true
    reading++
    $("readSensors").value=""
    $("residuals").replaceChildren()
    comparison=observations=null
    invalidate()
  }
  function invalidate(){
    if(url)URL.revokeObjectURL(url)
    url=null
    $("saveTrace").removeAttribute("href")
  }
  $("saveTrace").onclick=()=>{
    if(!trial)return
    // Even a camera or timeline change is part of the saved inspection.
    invalidate()
    url=URL.createObjectURL(new Blob([JSON.stringify({...trial,comparison,...(observations?{observations}:{}),
      ...saved.fields()})],{type:"application/json"}))
    $("saveTrace").href=url
  }
  $("readSensors").onchange=async e=>{
    const seq=++reading,file=e.target.files[0]
    comparison=observations=null
    saved.showReadings()
    invalidate()
    $("residuals").replaceChildren()
    if(!file)return
    try{
      if(file.size>16000000)throw RangeError("Observation file exceeds 16 MB")
      const contents=await file.text()
      if(seq!==reading)return
      const record=experiments.parse(contents)
      showComparison(record,experiments.sensors(trial,record,replay))
      saved.showReadings()
    }catch(e){
      if(seq===reading)$("residuals").textContent="Comparison refused. "+e.message
    }
  }
  function showComparison(record,result){
    observations=record
    comparison=result
    const {unit_id,count,axle,unit,car,link:coupler,residuals}=result
    const pressure=record.schema==="frr.pressure-observations/v1"
    const wheel=record.schema==="frr.wheel-observations/v1"
    const digits=pressure||wheel?3:5
    let label
    if(["frr.ride-observations/v1","frr.crosslevel-observations/v1"].includes(record.schema))
      label="axle "+axle+" · "+count+" paired windows. Duration weighted, model minus observation."
    else if(record.schema==="frr.drive-observations/v1")
      label="unit "+unit+" · axle "+axle+" · "+count+" paired samples. Locked uses measured wheel speed."
    else if(wheel)
      label="car "+car+" · axle "+axle+" · "+count+" samples. Model minus observation. Pure rolling RMSE "+
        num(result.rolling_rmse_rad_s,3)+" rad/s using measured car speed."
    else if(pressure)label=count+" readings · model minus gauge in psi. Fixed holds initial pressure."
    else label=count+(coupler?" force windows · duration weighted":" samples")+" · model minus recorded."
    const heading=[pressure?"Gauge":"Channel","Bias","RMSE","Max |error|"]
    if(pressure)heading.push("Fixed RMSE")
    $("residuals").replaceChildren(unit_id+" · "+label+" Unverified input.",table([heading,...residuals.map(r=>
      [r.name,num(r.bias,digits),num(r.rmse,digits),num(r.max_abs,digits),...(pressure?[num(r.initial_rmse,3)]:[])])]))
  }
  input.oninput=()=>seek(Number(input.value))
  $("wheelPlot").onclick=e=>{
    const box=e.currentTarget.getBoundingClientRect()
    const x=(1600*(e.clientX-box.left)/box.width-103)/(1600-136)
    seek(Math.round(Math.max(0,Math.min(1,x))*Number(input.max)))
  }
  $("showUnit").onchange=()=>{
    plot=chart(trial,unit())
    seek(Number(input.value))
  }
  for(const id of ["friction","lowRail","effortStep","slipControl","individualCars","rideEnabled","dipSide","patchSide","unilateral",
    "railK","railC","rideLength","rideDepth","rideDamping","driveEnabled","clearance","shaft","shaftDamping","airEnabled",
    "resolveWheels","wheelInertia","airDrop","airCut","airRelease","freePlay","stiffness","midUnits","rearUnits","afterCar",
    "powerDelay","sequence","loading"])$(id).onchange=reset

  function run(route,m,p,origin,prepared){
    const previous=unit()
    clear()
    if(prepared){
      resetAssumptions(prepared.run.input.overrides)
      rail.load(prepared.run.input.ride?.record)
    }
    const base=physics.evaluate(route,engine,m,p)
    const mu=Number($("friction").value)
    const options={mu,overrides:{...overrides},patch_mu:$("lowRail").value==="none"?mu:Number($("lowRail").value),
      command:Number($("effortStep").value),control:$("slipControl").checked}
    if($("lowRail").value==="none")options.patch_length_m=0
    const coupled=$("individualCars").checked
    $("powerInputs").hidden=$("formation").hidden=$("gearInputs").hidden=$("gearPanel").hidden=$("drawLens").hidden=!coupled
    if(coupled)options.power=powerSettings(p)
    if(coupled&&$("rideEnabled").checked)options.ride=rail.settings()
    if(options.ride?.side||options.ride?.record?.schema==="frr.rail-pair/v1")options.patch_side=$("patchSide").value
    $("rideSetup").hidden=$("ridePanel").hidden=$("rideLens").hidden=!options.ride
    if(!options.ride&&$("lens").value==="ride")$("lens").value="cab"
    if(coupled&&$("driveEnabled").checked)options.drive={clearance_mm:Number($("clearance").value),
      stiffness_Nm_rad:1e6*Number($("shaft").value),damping_Nms_rad:1000*Number($("shaftDamping").value)}
    $("driveSetup").hidden=$("meshLens").hidden=$("driveLens").hidden=$("drivePanel").hidden=!options.drive
    if(!options.drive&&["motor","mesh"].includes($("lens").value))$("lens").value="cab"
    const air=airSettings(coupled,p.cars)
    if(air)options.air=air
    if(air&&$("resolveWheels").checked)options.freight={inertia_kg_m2:Number($("wheelInertia").value)}
    $("inertiaRow").hidden=!options.freight
    if(!options.freight&&$("lens").value==="tread")$("lens").value="cab"
    if(coupled)options.coupling={slack_m:Number($("freePlay").value)/1000,
      stiffness_factor:Number($("stiffness").value)}
    else if($("lens").value==="draw")$("lens").value="cab"
    replay=observe=>axles.simulate(route,base,engine,m,p,origin,options,observe)
    trial=prepared?.run??replay()
    if(prepared&&experiments.mismatch(experiments.recipe(trial),{
      train:p,car:m.id,input:{...axles.defaults,...options},reverse:route.reverse,
      origin_m:origin,requested_origin_m:trial.requested_origin_m}))throw Error("Replay controls lost precision")
    const rerun=(input,audit)=>axles.simulate(route,base,engine,m,p,origin,input,audit)
    if(trial.ride)ride=ridePanel(trial,rerun,replay,{num,unit,seek,invalidate,opening:prepared?.view.gap})
    if(trial.drive)drive=drivePanel(trial,rerun,replay,{num,unit,seek,invalidate})
    if(air)brakes=brakePanel(trial,rerun,
      {num,link,table,seek,invalidate})
    if(coupled){
      if(trial.freight)tread=wheelPanel(trial,rerun,{num,table,seek,invalidate})
      gearChart=drawbars(trial,num,seek)
      dispatch=powerPanel(trial,power=>axles.simulate(route,base,engine,m,p,origin,{...options,power}),
        {table,num,seek,unit,invalidate})
    }
    const other=trial.paired_trial??=experiments.paired(rerun({...options,control:!options.control}))
    const [on,off]=options.control?[trial,other]:[other,trial]
    const line=document.createElement("strong")
    line.textContent=(trial.reason?trial.reason+" at "+num(trial.integrated_s,3)+" s. ":"")+"Peak powered slip · "+num(trial.peak_slip_mps,3)+" m/s"
    $("sensitivity").replaceChildren(line,"Control on / off · "+num(on.peak_slip_mps,3)+" / "+
      num(off.peak_slip_mps,3)+" m/s. "+(!on.reason&&!off.reason&&on.last_sample_s===off.last_sample_s?
      "End speed · "+num(on.end_speed_mps??on.frames.at(-1).speed_mps,2)+" / "+
      num(off.end_speed_mps??off.frames.at(-1).speed_mps,2)+" m/s.":
      "Full comparison unavailable."))
    $("showUnit").replaceChildren(...Array.from({length:p.engines},(_,i)=>new Option("Unit "+(i+1),i)))
    $("showUnit").value=Math.min(previous,p.engines-1)
    input.max=trial.frames.length-1
    plot=chart(trial,unit())
    if(prepared?.observations)showComparison(prepared.observations,prepared.comparison)
    return trial
  }
  function comparisons(){
    for(const [key,id] of [["placement","comparePower"],["air","contrastAir"],["wheel","uniformTest"],
      ["drive","driveMatch"],["ride","rideMatch"]])if(trial[key+"_comparison"])$(id).click()
  }

  function show(i,detail){
    input.value=i
    saved.show(i)
    const f=trial.frames[i]
    plot(i)
    gearChart?.(i)
    dispatch?.(i)
    brakes?.(i)
    tread?.(i)
    redraw(i,detail)
    $("traceTime").textContent=(detail?"Train · 50 Hz · ":"")+num(f.seconds,2)+" / "+num(trial.last_sample_s,2)+" s · "+
      num(f.station_m-trial.origin_m,2)+" m traveled"
    $("velocity").textContent=num(f.speed_mps/.44704,2)+" mph"
    $("effort").textContent=num(f.force_N/1000,1)+" kN · "+num(f.seconds,2)+" s"
    $("motionReadout").dataset.state=f.force_N<0?"brake":"drive"
    const rows=f.axles.slice(unit()*6,unit()*6+6)
    const slip=Math.max(...rows.map(w=>Math.abs(w.slip_mps)))
    metrics([["Total wheel power",num(f.axles.reduce((n,w)=>n+w.axle_Nm*w.omega_rad_s,0)/1000)+" kW"],
      ["Head acceleration",f.acceleration_mps2===null?"—":num(f.acceleration_mps2,3)+" m/s²"],
      ["Unit slip · absolute",num(slip,3)+" m/s"],["Axle contact heat",num(f.heat_J/1000,2)+" kJ"]])
    const t=table([["Axle","μ","Load kN","Rail kN","Motor rpm","Slip m/s","Heat kJ"],
      ...rows.map((w,j)=>[String(j+1),w.mu===null?"—":num(w.mu,3),num(w.normal_N/1000,1),num(w.contact_N/1000,1),
        num(w.motor_rpm),num(w.slip_mps,3),num(w.heat_J/1000,2)])])
    rows.forEach((_,j)=>{t.rows[j+1].cells[0].style.color=palette[j]})
    $("wheelTable").replaceChildren(t)
    $("account").textContent=(trial.reason?trial.reason+" · trial truncated. ":"")+
      "FrankenSim two-region contact · 0.25 ms steps. "+(trial.drive?"Motor":"Wheel")+" work "+num((f.drive_J-f.brake_J)/1e6,3)+
      " MJ"+(trial.drive?" · Shafts "+num(f.drive_stored_J,1)+" J stored, "+num(f.drive_loss_J,1)+" J dissipated":"")+" · Contact storage "+num(f.stored_J+(f.freight_stored_J??0),1)+" J · Patch renewal "+num((f.renewal_J+(f.freight_renewal_J??0))/1000,2)+
      " kJ"+(f.separation_J!==undefined?" · Released shear "+num(f.separation_J,3)+" J":"")+
      (f.air?" · Air brake work "+num(f.air_brake_J/1e6,3)+" MJ":"")+" · Numerical loss "+num((f.numerical_J+(f.freight_numerical_J??0))/1000,2)+" kJ · Energy residual "+f.residual_J.toExponential(2)+" J"
    return f
  }
  function redraw(i,detail){
    drive?.(i,detail?.drive?detail:null)
    ride?.(i,detail?.state?detail:null)
  }
  return {run,ready:()=>saved.refresh(trial),comparisons,show,clear,resetAssumptions,disposeField,redraw,synthetic:rail.synthetic}
}
