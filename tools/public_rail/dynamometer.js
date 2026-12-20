// BDX-0088. Render accepted solver states only. The playback clock has
// no influence on integration and changing an input invalidates comparisons.
import axles from "./axles.js"
import physics from "./pass_run.js"

const palette=["#f7b74e","#e89181","#e5d3a5","#75dcc2","#8cc1fb","#ad9afb"]
const $=id=>document.getElementById(id)

function chart(trial,unit){
  const canvas=$("wheelPlot")
  const buffer=document.createElement("canvas")
  const w=buffer.width=canvas.width,h=buffer.height=canvas.height
  const c=buffer.getContext("2d")
  const x=i=>i/(trial.frames.length-1)*(w-136)+103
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

function fieldCheck(engine,{table,num,link}){
  const report=$("fieldReport")
  let url
  function run(){
    $("fieldRun").disabled=true
    report.textContent="Integrating 30 wheelsets over both slope cases…"
    requestAnimationFrame(()=>requestAnimationFrame(()=>{
      try{
        const result=axles.challenge(engine)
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
        report.replaceChildren(summary,data,caveat,link("TSB R16E0102 · Table 3",result.source.url+"#page=14"),save)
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
  return ()=>{if(url)URL.revokeObjectURL(url)}
}

export function dynamometer(engine,{table,metrics,num,link,seek,reset}){
  const disposeField=fieldCheck(engine,{table,num,link})
  let trial,plot,url,comparison,reading=0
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
    const restore=()=>{
      delete overrides[key]
      range.value=nominal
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
  $("nominal").onclick=()=>{inputs.forEach(restore=>restore());reset()}
  $("measured").append(link("TSB",engine.pulling_source)," gives a "+num(engine.truck_base_m,3)+
    " m truck wheelbase. "+num(engine.wheel_m,4)+" m wheels and 83∶20 gearing come from ",
    link("a secondary sheet",engine.envelope_source),". Centers estimated at "+num(shape.truck_centers_m,2)+
    " m using four journals on ",link("CN 3048",shape.photo.url),
    ". Moving each mark by ±3 px gives "+num(lo,2)+"–"+num(hi,2)+
    " m. The fifth journal differs by "+num(Math.abs(shape.held_out_residual_px),2)+
    " px. Equal pitch and symmetric overhang assumed.")
  function clear(){
    trial=null
    reading++
    $("readSensors").value=""
    $("residuals").replaceChildren()
    comparison=null
    invalidate()
  }
  function invalidate(){
    if(url)URL.revokeObjectURL(url)
    url=null
    $("saveTrace").removeAttribute("href")
  }
  $("saveTrace").onclick=()=>{
    if(!trial)return
    if(!url)url=URL.createObjectURL(new Blob([JSON.stringify({...trial,comparison})],{type:"application/json"}))
    $("saveTrace").href=url
  }
  $("readSensors").onchange=async e=>{
    const seq=++reading,file=e.target.files[0]
    comparison=null
    invalidate()
    $("residuals").replaceChildren()
    if(!file)return
    try{
      if(file.size>16000000)throw RangeError("Observation file exceeds 16 MB")
      const contents=await file.text()
      if(seq!==reading)return
      comparison=axles.compare(trial,JSON.parse(contents))
      $("residuals").replaceChildren(comparison.unit_id+" · "+comparison.count+
        " samples · model minus recorded. Unverified input.",
        table([["Channel","Bias","RMSE","Max |error|"],...comparison.residuals.map(r=>
          [r.name,num(r.bias,5),num(r.rmse,5),num(r.max_abs,5)])]))
    }catch(e){$("residuals").textContent="Comparison refused. "+e.message}
  }
  input.oninput=()=>seek(Number(input.value))
  $("wheelPlot").onclick=e=>{
    const box=e.currentTarget.getBoundingClientRect()
    const x=(1600*(e.clientX-box.left)/box.width-103)/(1600-136)
    seek(Math.round(Math.max(0,Math.min(1,x))*Number(input.max)))
  }
  $("showUnit").onchange=()=>{
    plot=chart(trial,unit())
    show(Number(input.value))
  }
  for(const id of ["friction","lowRail","effortStep","slipControl"])$(id).onchange=reset

  function run(route,m,p,origin){
    const previous=unit()
    clear()
    const base=physics.evaluate(route,engine,m,p)
    const mu=Number($("friction").value)
    const options={mu,overrides:{...overrides},patch_mu:$("lowRail").value==="none"?mu:Number($("lowRail").value),
      command:Number($("effortStep").value),control:$("slipControl").checked}
    trial=axles.simulate(route,base,engine,m,p,origin,options)
    const other=axles.simulate(route,base,engine,m,p,origin,{...options,control:!options.control})
    trial.paired_trial={control:other.input.control,peak_slip_mps:other.peak_slip_mps,
      end_speed_mps:other.frames.at(-1).speed_mps,last_sample_s:other.last_sample_s,reason:other.reason}
    const [on,off]=options.control?[trial,other]:[other,trial]
    const line=document.createElement("strong")
    line.textContent="Peak slip · "+num(trial.peak_slip_mps,3)+" m/s"
    $("sensitivity").replaceChildren(line,"Control on / off · "+num(on.peak_slip_mps,3)+" / "+
      num(off.peak_slip_mps,3)+" m/s. "+(on.last_sample_s===off.last_sample_s?
      "End speed · "+num(on.frames.at(-1).speed_mps,2)+" / "+num(off.frames.at(-1).speed_mps,2)+" m/s.":
      "Different trial durations."))
    $("showUnit").replaceChildren(...Array.from({length:p.engines},(_,i)=>new Option("Unit "+(i+1),i)))
    $("showUnit").value=Math.min(previous,p.engines-1)
    input.max=trial.frames.length-1
    plot=chart(trial,unit())
    return trial
  }

  function show(i){
    input.value=i
    const f=trial.frames[i]
    plot(i)
    $("traceTime").textContent=num(f.seconds,2)+" / "+num(trial.last_sample_s,2)+" s · "+
      num(f.station_m-trial.origin_m,2)+" m traveled"
    $("velocity").textContent=num(f.speed_mps/.44704,2)+" mph"
    $("effort").textContent=num(f.force_N/1000,1)+" kN · "+num(f.seconds,2)+" s"
    $("motionReadout").dataset.state=f.force_N<0?"brake":"drive"
    const rows=f.axles.slice(unit()*6,unit()*6+6)
    const slip=Math.max(...rows.map(w=>Math.abs(w.slip_mps)))
    metrics([["Wheel power",num(f.axles.reduce((n,w)=>n+w.axle_Nm*w.omega_rad_s,0)/1000)+" kW"],
      ["Acceleration",f.acceleration_mps2===null?"—":num(f.acceleration_mps2,3)+" m/s²"],
      ["Unit slip · absolute",num(slip,3)+" m/s"],["Friction heat",num(f.heat_J/1000,2)+" kJ"]])
    const t=table([["Axle","μ","Load kN","Rail kN","Motor rpm","Slip m/s","Heat kJ"],
      ...rows.map((w,j)=>[String(j+1),num(w.mu,2),num(w.normal_N/1000,1),num(w.contact_N/1000,1),
        num(w.motor_rpm),num(w.slip_mps,3),num(w.heat_J/1000,2)])])
    rows.forEach((_,j)=>{t.rows[j+1].cells[0].style.color=palette[j]})
    $("wheelTable").replaceChildren(t)
    $("account").textContent=(trial.reason?trial.reason+" · trial truncated. ":"")+
      "FrankenSim two-region contact · 0.25 ms steps. Wheel work "+num((f.drive_J-f.brake_J)/1e6,3)+
      " MJ · Elastic storage "+num(f.stored_J,1)+" J · Patch renewal "+num(f.renewal_J/1000,2)+
      " kJ · Numerical loss "+num(f.numerical_J/1000,2)+" kJ · Energy residual "+f.residual_J.toExponential(2)+" J"
    return f
  }
  return {run,show,clear,disposeField}
}
