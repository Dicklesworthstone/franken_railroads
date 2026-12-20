// BDX-0092. Draw only sampled states. Selection and the comparison
// share the main trial's time axis, even when the integration stops early.
import air from "./brakes.js"
const $=id=>document.getElementById(id)
const channels=[["pipe_Pa","Pipe","#8dbdff"],["aux_Pa","Reservoir","#67d5bc"],
  ["cylinder_Pa","Cylinder","#ffc46c"]]
const gauge=p=>(p-air.design.atmosphere_Pa)/air.psi

export function airSettings(coupled,count){
  const enabled=coupled&&$("airEnabled").checked
  $("airInputs").hidden=!coupled
  $("airSetup").hidden=!enabled
  if(!enabled){
    if($("lens").value==="brake")$("lens").value="cab"
    return
  }
  const cut=$("airCut"),old=Number(cut.value)
  cut.replaceChildren(new Option("None",0),...Array.from({length:count},(_,j)=>new Option("Car "+(j+1),j+1)))
  cut.value=old<=count?old:0
  return {drop_psi:Number($("airDrop").value),cutout:Number(cut.value),release:$("airRelease").checked}
}

export function clearAir(){
  $("airPanel").hidden=$("brakeLens").hidden=true
  $("airHeat").onclick=$("airPressure").onclick=$("airCar").onchange=null
  $("findContact").onclick=$("contrastAir").onclick=null
  $("airComparison").replaceChildren()
}

function heatMap(frames,count){
  const canvas=$("airHeat"),c=canvas.getContext("2d")
  const w=canvas.width,h=canvas.height
  const peak=Math.max(1000,...frames.map(f=>Math.max(...f.air.brake_N)))
  const scale=Math.ceil(peak/5000)*5000
  $("airScale").textContent="0 – "+scale/1000+" kN per car"+(frames[0].freight?" · shoe capacity":"")
  const colors=Array.from({length:257},(_,i)=>{
    const a=i<128?[25,45,64]:[36,137,133],b=i<128?[36,137,133]:[248,210,117]
    return "rgb("+a.map((x,j)=>Math.round(x+(b[j]-x)*(i<128?i:i-128)/128)).join(",")+")"
  })
  for(const [i,f] of frames.entries()){
    const x=Math.round((i-.5)*w/Math.max(1,frames.length-1))
    for(let j=0;j<count;j++){
      c.fillStyle=colors[Math.round(256*f.air.brake_N[j]/scale)]
      c.fillRect(x,Math.round(j*h/count),Math.ceil(w/Math.max(1,frames.length-1)),Math.ceil(h/count))
    }
  }
  c.fillStyle="#07151c70"
  if(count<=36)for(let j=1;j<count;j++)c.fillRect(0,Math.round(j*h/count),w,1)
  c.fillStyle="#ffffff30"
  for(let j=1;j<4;j++)c.fillRect(j*w/4,0,2,h)
}

function pressure(frames,j){
  const canvas=$("airPressure"),c=canvas.getContext("2d")
  const w=canvas.width,h=canvas.height
  c.clearRect(0,0,w,h)
  c.fillStyle="#263944"
  for(let i=1;i<4;i++)c.fillRect(i*w/4,0,2,h)
  for(let i=0;i<=4;i++)c.fillRect(0,h-8-i*50,w,1)
  for(const [key,,color] of channels){
    c.lineWidth=4
    c.strokeStyle=color
    c.beginPath()
    for(const [i,f] of frames.entries()){
      c.lineTo(w*i/Math.max(1,frames.length-1),h-8-2*gauge(f.air[key][j]))
    }
    c.stroke()
  }
}

export function brakePanel(trial,simulate,{num,link,table,seek,invalidate}){
  const {frames,air:{taps,benchmark:b}}=trial,count=taps.length
  const pick=$("airCar"),previous=Number(pick.value)
  pick.replaceChildren(...taps.map((a,j)=>new Option("Car "+(j+1),j)))
  pick.value=Math.min(count-1,previous)
  $("airPanel").hidden=$("brakeLens").hidden=false
  $("airHeat").setAttribute("aria-label",(trial.freight?"Shoe capacity":"Brake force")+" by car and time")
  $("airEvidence").replaceChildren("The sealed equilibrium estimate for a 15 psi drop is "+
    num(b.sealed_equilibrium_psi,2)+" psi. A search excerpt of ",
    link("TSB R19C0015 · p. 67",b.source)," gives a 13-car mean of 21 psi and a theoretical 38 psi. "+
    "Our estimate exceeds the mean by "+num(b.error_vs_mean_psi,2)+
    " psi. One aggregate after staged reductions, no timing data. Archive access refused (403). Provisional, uncalibrated.")
  heatMap(frames,count)
  const keys=channels.map(([,,color])=>{
    const key=document.createElement("span")
    key.style.color=color
    return key
  })
  $("airKey").replaceChildren(...keys,"0 – 100 psi · gauge")
  $("airTicks").replaceChildren(...Array.from({length:5},(_,i)=>{
    const label=document.createElement("span")
    label.textContent=num(trial.last_sample_s*i/4,2)+" s"
    return label
  }))
  let selected=-1
  pick.onchange=()=>seek(Number($("timeStep").value))
  $("airHeat").onclick=$("airPressure").onclick=e=>{
    const {left,top,width,height}=e.currentTarget.getBoundingClientRect()
    const clamp=x=>Math.min(1,Math.max(0,x))
    if(e.currentTarget===$("airHeat"))pick.value=Math.min(count-1,Math.floor(count*clamp((e.clientY-top)/height)))
    seek(Math.round(clamp((e.clientX-left)/width)*(frames.length-1)))
  }
  $("findContact").onclick=()=>{
    const t=taps[Number(pick.value)].contact_s
    if(t!==null)seek(Math.min(frames.length-1,Math.ceil(t/trial.frame_period_s)))
  }
  $("contrastAir").onclick=()=>{
    const result=air.contrast(trial,simulate)
    trial.air_comparison=result
    invalidate()
    const {service:s,reference:r,difference:d}=result
    const report=$("airComparison")
    const title=document.createElement("strong")
    title.textContent=d?"Matched "+num(s.last_sample_s)+" s trials":
      "Full comparison unavailable · "+(s.reason||r.reason||"Different windows")
    const rows=[["","Air off","Service","Change"]]
    for(const [key,name,scale] of [["last_sample_s","Sample s",1],["lead_mps","Head m/s",1],["tail_mps","Rear m/s",1],
      ["lead_m","Travel m",1],["draft_N","Draft kN",1000],["buff_N","Buff kN",1000],
      ["dynamic_J","Electric MJ",1e6],["air_brake_J","Air MJ",1e6]]){
      const v=d?.[key]
      rows.push([name,num(r[key]/scale,3),num(s[key]/scale,3),v==null?"—":(v>0?"+":"")+num(v/scale,3)])
    }
    report.replaceChildren(title,table(rows))
  }
  return i=>{
    const f=frames[i],a=f.air,j=Number(pick.value),tap=taps[j]
    if(j!==selected){
      pressure(frames,j)
      $("airRow").style.top=100*j/count+"%"
      $("airRow").style.height=100/count+"%"
      // Row is positioned relative to the heat canvas only.
      const time=t=>t===null?"unreached":num(t,4)+" s"
      $("airTimes").textContent="Car "+(j+1)+" · position "+(tap.slot+1)+" · "+num(tap.station_from_head_m,1)+
        " m from head · 1 psi drop "+time(tap.drop_s)+" · first force "+time(tap.contact_s)+
        " · first / last car force "+time(taps[0].contact_s)+" / "+time(taps.at(-1).contact_s)
      $("findContact").disabled=tap.contact_s===null||tap.contact_s>trial.last_sample_s
      selected=j
    }
    $("airMarker").style.left="min(calc(100% - 1px), "+100*i/Math.max(1,frames.length-1)+"%)"
    $("airNow").textContent="Car "+(j+1)+" · "+a.mode[j]+" · "+num(1000*a.stroke_m[j],1)+
      " mm stroke · "+(f.freight?"shoe capacity ":"")+num(a.brake_N[j]/1000,2)+" kN · "+num(a.work_J[j]/1000,1)+" kJ"
    keys.forEach((el,k)=>{
      const [key,name]=channels[k]
      el.textContent=name+" "+num(gauge(a[key][j]),2)
    })
    $("airWork").textContent="All cars · "+num(f.air_brake_J/1e6,3)+" MJ · air balance "+a.residual_kg.toExponential(1)+" kg"
  }
}
