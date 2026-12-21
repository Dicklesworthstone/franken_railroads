// BDX-0095. A solver window and the train timeline have distinct clocks.
import suspension from "./suspension.js"
const $=id=>document.getElementById(id)
const gold="#ffbf61",mint="#75e5c1",sky="#a4caff",white="#eceee9"

export function railInput(reset){
  let record,message="",ticket=0
  function refresh(){
    $("dipSide").disabled=$("rideDepth").disabled=$("rideLength").disabled=!!record
    const pair=record?record.schema==="frr.rail-pair/v1":$("dipSide").value!=="both"
    $("patchSideRow").hidden=!pair
    $("rideReset").disabled=!record&&!message
    $("rideSource").textContent=message+(record?
      "Local · "+record.profile_id+" · "+record.source+" · unverified":
      "Dip starts 18 m ahead. Negative depth raises the rail. Load frr.rail-profile/v1 or frr.rail-pair/v1.")+
      (pair?" Left and right face the pilot. Roll and loads are hypothetical.":"")
  }
  function synthetic(){
    ticket++
    record=undefined
    message=""
    $("rideFile").value=""
    refresh()
  }
  $("rideReset").onclick=()=>{synthetic();reset()}
  $("rideFile").onchange=async e=>{
    const file=e.target.files[0],job=++ticket
    if(!file)return
    let next
    try{
      if(file.size>2000000)throw Error("Profile exceeds 2 MB")
      const raw=await file.text()
      if(ticket!==job)return
      next=suspension.validate(JSON.parse(raw))
      message=""
    }catch(err){
      if(ticket!==job)return
      message="Profile refused. "+err.message+". "
      $("rideFile").value=""
    }
    record=next
    refresh()
    reset()
  }
  return {synthetic,settings(){
    refresh()
    const side=$("dipSide").value
    return {damping:Number($("rideDamping").value),...(record?{record}:
      {depth_mm:Number($("rideDepth").value),length_m:Number($("rideLength").value),
        ...(side==="both"?{}:{side})})}
  },cancel(){ticket++}}
}

function graph(rows,i,j,pitch){
  const canvas=$("ridePlot"),w=canvas.clientWidth,h=canvas.clientHeight
  if(!w||!h)return
  const scale=Math.min(2,devicePixelRatio)
  canvas.width=w*scale
  canvas.height=h*scale
  const c=canvas.getContext("2d")
  c.scale(scale,scale)
  c.fillStyle="#091216"
  c.fillRect(0,0,w,h)
  c.font="12px system-ui"
  const x=t=>9+(w-18)*t/Math.max(1,rows.length-1)
  const label=(s,u,v,color)=>{c.fillStyle=color;c.fillText(s,u,v)}
  let lo=Infinity,hi=0,range=.0001
  const pair=!!rows[0].pair
  const rail=r=>r.state.rail_m[j],wheel=r=>r.state.wheel_m[j],stroke=r=>suspension.travel(r.state,j,pitch)
  const left=r=>rail(r)-r.state.roll.crosslevel_m[j]/2,right=r=>rail(r)+r.state.roll.crosslevel_m[j]/2
  for(const r of rows){
    if(pair){
      lo=Math.min(lo,r.pair.left.normal_N,r.pair.right.normal_N)
      hi=Math.max(hi,r.pair.left.normal_N,r.pair.right.normal_N)
      range=Math.max(range,Math.abs(left(r)),Math.abs(right(r)))
      continue
    }
    lo=Math.min(lo,r.normal_N)
    hi=Math.max(hi,r.normal_N)
    range=Math.max(range,Math.abs(rail(r)),Math.abs(wheel(r)),Math.abs(stroke(r)))
  }
  const mid=(lo+hi)/2
  function line(f,center,m,color){
    c.strokeStyle=color
    c.lineWidth=1.6
    c.beginPath()
    rows.forEach((r,t)=>c.lineTo(x(t),center-m*f(r)))
    c.stroke()
  }
  c.fillStyle="#28414b"
  for(const y of [23,58,93,120,153,186])c.fillRect(9,y,w-18,1)
  const span=(lo/1000).toFixed(1)+" – "+(hi/1000).toFixed(1)+" kN"
  if(pair){
    label("Left",9,16,mint)
    label("Right",45,16,gold)
    label(span,91,16,white)
    label("Rail heights   ±"+(range*1000).toFixed(2)+" mm",9,111,white)
    for(const [side,color,height] of [["left",mint,left],["right",gold,right]]){
      line(r=>r.pair[side].normal_N-mid,58,70/Math.max(1,hi-lo),color)
      line(height,153,33/range,color)
      c.setLineDash([5,3])
    }
    c.setLineDash([])
  }else{
    label("Axle load   "+span,9,16,gold)
    line(r=>r.normal_N-mid,58,70/Math.max(1,hi-lo),gold)
    label("Rail",9,111,sky)
    label("Wheel",46,111,mint)
    label("Travel   ±"+(range*1000).toFixed(2)+" mm",101,111,white)
    c.setLineDash([4,3])
    line(rail,153,33/range,sky)
    c.setLineDash([])
    line(wheel,153,33/range,mint)
    line(stroke,153,33/range,white)
  }
  for(let k=0;k<=4;k++){
    if(w<425&&k%2)continue
    const t=rows[Math.round(k*(rows.length-1)/4)].seconds.toFixed(3)+" s"
    label(t,9+(w-18-c.measureText(t).width)*k/4,203,"#a6bac5")
  }
  c.fillStyle=white
  c.fillRect(x(i),20,1,76)
  c.fillRect(x(i),117,1,72)
}
export function clearRide(){
  $("ridePanel").hidden=$("rideStep").hidden=$("rideLens").hidden=true
  $("ridePick").onchange=$("rideUnit").onchange=$("rideStep").oninput=null
  for(const key of ["Entry","Min","Max","Match","Plot","Wide"])$("ride"+key).onclick=null
  $("rideDelta").textContent=""
}

export function ridePanel(run,rerun,replay,{num,unit,seek,invalidate}){
  const {frames,ride}=run
  $("sectionView").hidden=!ride.roll
  $("rideMatch").textContent=ride.roll?"Compare mean rail":"Compare flat rail"
  $("ridePlot").setAttribute("aria-label",ride.roll?"Left and right wheel loads and rail heights":
    "Total vertical axle load, profile height, wheel heave and primary travel over time")
  const slider=$("rideStep"),pick=$("ridePick")
  $("rideUnit").replaceChildren(...ride.units.map((a,i)=>new Option(i+1,i)))
  let selected=-1,wide,frame
  function step(i){
    const r=run.ride_window.rows[i]
    seek(Math.min(frames.length-1,Math.round(r.seconds/run.frame_period_s)),r)
  }
  function inspect(key){
    const time=suspension.event(ride.units[unit()].axles[selected%6],key)[key]
    if(time===null)return
    if($("lens").value!=="ride")$("inspectRide").click()
    run.ride_window=suspension.windowAt(run,selected,replay,time)
    invalidate()
    const {rows,center_s}=run.ride_window
    slider.max=rows.length-1
    step(rows.findIndex(r=>r.seconds===center_s))
  }
  $("rideUnit").onchange=()=>{
    $("showUnit").value=$("rideUnit").value
    $("showUnit").onchange()
  }
  pick.onchange=$("rideWide").onclick=()=>seek(frame)
  $("rideMin").onclick=()=>inspect("min_s")
  $("rideMax").onclick=()=>inspect("max_s")
  $("rideEntry").onclick=()=>inspect("entry_s")
  slider.oninput=()=>step(Number(slider.value))
  $("rideMatch").onclick=()=>{
    const match=run.ride_comparison=suspension.comparison(run,rerun)
    invalidate()
    if(ride.roll){
      const {active,mean,selected_minus_mean:delta}=match
      $("rideDelta").textContent=delta?"All units · lightest wheel "+num(active.min_N/1000,2)+
        " vs mean "+num(mean.min_N/1000,2)+" kN · peak slip Δ "+num(delta.peak_slip_mps,5)+
        " m/s · "+active.reached+"/"+active.axles+" axles crossed the full input":
        "Comparison withheld. "+match.reason
      return
    }
    const {active,flat,selected_minus_flat:d}=match
    $("rideDelta").textContent=d?"All units · minimum load "+num(active.min_N/1000,2)+
      " vs flat "+num(flat.min_N/1000,2)+" kN · peak slip Δ "+num(d.peak_slip_mps,5)+
      " m/s · lead RMS Δ "+num(d.lead_rms_mps2,5)+" m/s²":"Comparison withheld. "+(active.reason||flat.reason)
  }
  $("ridePlot").onclick=e=>{
    const rect=e.currentTarget.getBoundingClientRect()
    const x=Math.min(1,Math.max(0,(e.clientX-rect.left-9)/(rect.width-18)))
    if(slider.hidden)seek(Math.round(x*(frames.length-1)))
    else step(Math.round(x*Number(slider.max)))
  }
  return (i,detail)=>{
    frame=i
    const j=Number(pick.value)-1,u=unit()
    if(selected!==u*6+j){
      selected=u*6+j
      const stats=ride.units[u],a=stats.axles[j]
      $("rideUnit").value=u
      wide=frames.map(f=>({seconds:f.seconds,state:f.ride[u],...f.axles[selected]}))
      $("rideEntry").disabled=a.entry_s===null
      if(ride.roll){
        const low=suspension.event(a,"min_s")
        $("rideStats").textContent="Slot "+stats.slot+" · "+(a.entry_s===null?"Profile not reached":
          "Lightest wheel on "+(low===a.right?"right":"left")+" · "+num(low.min_N/1000,2)+" kN at "+num(low.min_s,5)+" s")+
          " · peak body roll "+num(stats.roll.peak_deck_rad*1000,3)+" mrad · roll damping "+num(stats.roll.loss_J,1)+
          " J"+(run.reason?" · "+run.reason:"")
      }else $("rideStats").textContent="Slot "+stats.slot+" · "+(a.entry_s===null?"Profile not reached":"Entry "+num(a.entry_s,5)+" s")+
        " · minimum "+num(a.min_N/1000,2)+" kN at "+num(a.min_s,5)+" s · 50 Hz minimum "+
        num(Math.min(...wide.map(r=>r.normal_N))/1000,2)+" kN · deck RMS "+num(stats.rms_mps2,5)+
        " m/s² · vertical loss "+num(stats.loss_J,1)+" J"+(run.reason?" · "+run.reason:"")
    }
    if(!detail&&run.ride_window){
      delete run.ride_window
      invalidate()
    }
    const rows=detail?run.ride_window.rows:wide
    const n=detail?rows.indexOf(detail):i,r=rows[n]
    if(detail){
      slider.value=n
      if(run.ride_window.cursor_s!==r.seconds){
        run.ride_window.cursor_s=r.seconds
        invalidate()
      }
    }
    slider.hidden=$("rideWide").disabled=!detail
    $("rideMode").textContent=detail?"Solver · "+num(1/run.input.dt_s)+" Hz · 1/200×":"Train · 50 Hz"
    if(r.pair){
      const atSide=(side,sign)=>side+" "+num(r.pair[side].normal_N/1000,2)+" kN · "+
        num(suspension.travel(r.state,j,run.geometry.pitch_m,sign)*1000,2)+" mm"
      $("rideNow").textContent=num(r.seconds,5)+" s · Load and travel · "+atSide("left",-1)+" / "+atSide("right",1)+
        " · "+num(r.slip_mps,4)+" m/s slip"
    }else $("rideNow").textContent=num(r.seconds,5)+" s · "+num(r.normal_N/1000,2)+" kN vertical · "+
      num(r.contact_N/1000,2)+" kN traction · "+num(r.slip_mps,4)+" m/s slip · deck "+
      num(r.state.acceleration_mps2,4)+" m/s²"
    graph(rows,n,j,run.geometry.pitch_m)
  }
}
