// BDX-0093. One selected freight axle across the air panel, the
// 50 Hz clock, the material diagram and the rendered truck.
import wheels from "./freight_wheels.js"
const $=id=>document.getElementById(id)
export const wheelIndex=()=>4*Number($("airCar").value)+Number($("wheelPick").value)
export function clearWheels(){
  $("wheelPanel").hidden=$("wheelLens").hidden=true
  $("wheelComparison").replaceChildren()
  $("wheelCar").onchange=$("wheelPick").onchange=$("uniformTest").onclick=$("slidePlot").onclick=null
  for(const k of ["Entry","Lock","Restart","Peak"])$("wheel"+k).onclick=null
}
function dial(w,angle,num){
  const c=$("sectorPlot").getContext("2d")
  c.clearRect(0,0,440,440)
  c.save()
  c.translate(220,212)
  const bins=w.sector_contact_J,peak=Math.max(...bins)
  const arc=Math.PI*2/bins.length
  c.lineWidth=7
  c.strokeStyle="#51666e"
  c.beginPath()
  c.arc(0,0,136,0,Math.PI*2)
  c.stroke()
  for(let i=0;i<bins.length;i++){
    const a=Math.PI/2+angle-arc*i
    const v=peak?bins[i]/peak:0
    c.save()
    c.rotate(a)
    c.fillStyle=v>.25?"#ffad61":v>0?"#68d5ca":"#3c515c"
    c.fillRect(143,-4,6+46*v,8)
    if(i===0){
      c.fillStyle="#ffc342"
      c.fillRect(105,-7,29,14)
    }
    c.restore()
  }
  c.fillStyle="#eaf6fb"
  c.font="600 36px system-ui"
  c.textAlign="center"
  c.fillText(num(w.contact_J/1000,2)+" kJ",0,-2)
  c.font="23px system-ui"
  c.fillStyle="#b4c7cf"
  c.fillText("rail loss",0,34)
  c.fillStyle="#f9f6e7"
  c.beginPath()
  c.moveTo(-13,215);c.lineTo(0,196);c.lineTo(13,215);c.fill()
  c.restore()
}

function graph(run,j,w,i,num){
  const canvas=$("slidePlot"),c=canvas.getContext("2d")
  const {frames,last_sample_s:end,freight:{radius_m:r}}=run
  const x=n=>86+1050*n/Math.max(1,frames.length-1)
  const car=f=>f.vehicles.speed_mps[w.slot],rim=f=>r*f.freight.omega_rad_s[j]
  const max=Math.max(2,2*Math.ceil(Math.max(...frames.map(f=>Math.max(car(f),rim(f))))/2))
  const y=v=>260-229*v/max
  c.fillStyle="#091318"
  c.fillRect(0,0,1200,320)
  for(const [n,f] of frames.entries()){
    const lock=f.freight.omega_rad_s[j]===0
    if(!lock&&(w.entry_s===null||f.seconds<w.entry_s||w.exit_s!==null&&f.seconds>=w.exit_s))continue
    c.fillStyle=lock?"#612e2b":"#183957"
    c.fillRect(x(n),12,x(n+1)-x(n)+.5,248)
  }
  c.font="26px system-ui"
  c.fillStyle="#bdd0dc"
  c.textAlign="right"
  for(const v of [0,max/2,max]){
    c.fillText(num(v),70,y(v)+9)
    c.fillStyle="#b2def62e"
    c.fillRect(86,y(v),1050,2)
    c.fillStyle="#bdd0dc"
  }
  c.textAlign="center"
  for(let k=0;k<5;k++)c.fillText(num(end*k/4,2)+"s",x(k*(frames.length-1)/4),303)
  for(const [channel,color] of [[car,"#75dcca"],[rim,"#ffca76"]]){
    c.beginPath()
    c.strokeStyle=color
    c.lineWidth=channel===car?10:5
    frames.forEach((f,n)=>c.lineTo(x(n),y(channel(f))))
    c.stroke()
    c.fillStyle=color
    c.beginPath()
    c.arc(x(i),y(channel(frames[i])),9,0,Math.PI*2)
    c.fill()
  }
  c.fillStyle="white"
  c.fillRect(x(i)-1.5,12,3,255)
}

export function wheelPanel(run,simulate,{num,seek,invalidate,table}){
  const {axles,radius_m:r,centers_m,centers_estimated,inertia_kg_m2}=run.freight
  $("wheelPanel").hidden=false
  $("wheelHypotheses").textContent="Assumed radius "+r+" m, wheelset inertia "+inertia_kg_m2+
    " kg m² and 1.83 m axle spacing. Truck centers "+num(centers_m,3)+" m "+
    (centers_estimated?"estimated from length.":"from the catalog.")+
    " First lock and restart use solver time. Controls jump to the next available 20 ms frame."
  $("wheelCar").replaceChildren(...Array.from($("airCar").options,o=>o.cloneNode(true)))
  $("wheelCar").onchange=()=>{
    $("airCar").value=$("wheelCar").value
    $("airCar").onchange()
  }
  $("wheelPick").onchange=()=>seek(Number($("timeStep").value))
  $("slidePlot").onclick=e=>{
    const b=e.currentTarget.getBoundingClientRect()
    const u=((e.clientX-b.left)*1200/b.width-86)/1050
    seek(Math.round(Math.max(0,Math.min(u,1))*(run.frames.length-1)))
  }
  $("uniformTest").onclick=()=>{
    const data=run.wheel_comparison??=wheels.contrast(run,simulate)
    invalidate()
    const {selected:a,uniform:b,difference:d}=data
    const label=document.createElement("strong")
    label.textContent=d?"Matched "+num(a.last_sample_s)+" s trials · all freight axles":
      "Incomplete comparison · "+(a.reason||b.reason||"Different windows")
    const rows=[["","Uniform","Selected","Change"]]
    for(const [key,name,scale] of [["last_sample_s","Sample s",1],["locked_count","Locked axles",1],
      ["max_locked_s","Max lock s",1],["max_locked_m","Max locked m",1],["max_slip_path_m","Max slip m",1],["peak_slip_mps","Peak slip m/s",1],
      ["shoe_J","Shoe MJ",1e6],["contact_J","Rail kJ",1000],["lead_mps","Head m/s",1],
      ["draft_N","Draft kN",1000],["buff_N","Buff kN",1000]]){
      const v=d?.[key]
      rows.push([name,num(b[key]/scale,3),num(a[key]/scale,3),v==null?"—":(v>0?"+":"")+num(v/scale,3)])
    }
    $("wheelComparison").replaceChildren(label,table(rows))
  }
  let current=-1
  return i=>{
    const j=wheelIndex(),w=axles[j],f=run.frames[i],a=f.freight
    if(j!==current){
      current=j
      $("wheelCar").value=w.car
      const time=v=>v===null?"—":num(v,5)+" s"
      $("wheelTimes").textContent="First lock "+time(w.lock_s)+" · restart "+time(w.restart_s)+
        " · locked travel "+num(w.locked_m,2)+" m · slip path "+num(w.slip_path_m,2)+" m · peak slip "+num(w.peak_slip_mps,3)+" m/s"
      for(const [name,t] of [["Entry",w.entry_s],["Lock",w.lock_s],["Restart",w.restart_s],["Peak",w.peak_s]]){
        const button=$("wheel"+name)
        button.disabled=t===null||t>run.last_sample_s
        button.onclick=()=>seek(Math.ceil(t/run.frame_period_s-1e-10))
      }
      const peak=Math.max(...w.sector_contact_J)
      $("sectorInfo").textContent="Entire trial · "+(w.contact_J?
        "Largest 5° sector "+num(peak,1)+" J ("+num(100*peak/w.contact_J,1)+"% of this axle’s rail loss).":
        "No rail sliding loss for this axle.")+" Gold marks the initial contact point. Triangle marks the rail."
    }
    const omega=a.omega_rad_s[j],v=f.vehicles.speed_mps[w.slot]
    $("wheelNow").dataset.lock=omega===0?"yes":"no"
    $("wheelNow").textContent=(omega===0?"Locked":"Rotating")+" · car "+num(v,3)+" m/s · rim "+
      num(omega*r,3)+" m/s · "+num(omega*30/Math.PI,1)+" rpm"
    $("wheelScale").textContent="μ "+num(a.mu[j],3)+" · rail "+num(a.rail_N[j]/1000,2)+
      " kN · shoe "+num(a.shoe_Nm[j])+" / "+num(a.capacity_Nm[j])+" N·m"
    $("wheelWork").textContent="To cursor · shoe "+num(a.shoe_J[j]/1000,2)+" kJ · rail "+num(a.contact_J[j]/1000,2)+" kJ"
    dial(w,a.angle_rad[j],num)
    graph(run,j,w,i,num)
  }
}
