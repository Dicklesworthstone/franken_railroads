// BDX-0094. Never infer axle peaks or impact times from the playback clock.
import model from "./drivetrain.js"
const $=id=>document.getElementById(id)
const ratio=model.teeth.bull/model.teeth.pinion
const gold="#ffbd57",mint="#76e6c7",blue="#99bcff"

function plot(rows,index,gap){
  const canvas=$("drivePlot"),w=canvas.clientWidth,h=canvas.clientHeight
  if(!w||!h)return
  const dpr=Math.min(2,devicePixelRatio)
  canvas.width=w*dpr
  canvas.height=h*dpr
  const c=canvas.getContext("2d")
  c.scale(dpr,dpr)
  c.fillStyle="#0a1115"
  c.fillRect(0,0,w,h)
  c.font="12px system-ui"
  const x=i=>8+(w-16)*i/Math.max(1,rows.length-1)
  let peak=1,twist=Math.max(.0001,gap)
  for(const a of rows){
    peak=Math.max(peak,Math.abs(a.locked_Nm??0),Math.abs(a.axle_Nm),Math.abs(a.drive.motor_Nm*ratio))
    twist=Math.max(twist,Math.abs(a.drive.relative_rad))
  }
  function label(text,x,y,color){
    c.fillStyle=color
    c.fillText(text,x,y)
  }
  function line(value,y,scale,color){
    c.strokeStyle=color
    c.lineWidth=1.65
    c.beginPath()
    rows.forEach((row,i)=>c.lineTo(x(i),y-value(row)*scale))
    c.stroke()
  }
  const fixed=v=>v.toFixed(2)
  label("Axle  ±"+fixed(peak/1000)+" kN·m",8,15,gold)
  label("Motor × 4.15",153,15,blue)
  if(rows[0].locked_Nm!=null){
    c.setLineDash([5,4])
    line(w=>w.locked_Nm,56,34/peak,"#f99992")
    c.setLineDash([])
  }
  label("Travel  ±"+fixed(twist*1000)+" mrad",8,111,mint)
  label("Free play",153,111,"#bec7ce")
  c.fillStyle="#64798851"
  c.fillRect(8,142-25*gap/twist,w-16,50*gap/twist)
  for(const y of [56,142])c.fillRect(8,y,w-16,1)
  line(w=>w.drive.motor_Nm*ratio,56,34/peak,blue)
  line(w=>w.axle_Nm,56,34/peak,gold)
  line(w=>w.drive.relative_rad,142,25/twist,mint)
  for(let i=0;i<=4;i++){
    if(w<450&&i%2)continue
    const v=rows[Math.round(i*(rows.length-1)/4)]
    const t=v.seconds.toFixed(3)+" s"
    label(t,8+(w-16-c.measureText(t).width)*i/4,182,"#a2b3bb")
  }
  c.fillStyle="#f7f3dc"
  c.fillRect(x(index),19,1,149)
  for(const [y,color] of [[56-34*rows[index].axle_Nm/peak,gold],
    [142-25*rows[index].drive.relative_rad/twist,mint]]){
    c.fillStyle=color
    c.beginPath()
    c.arc(x(index),y,3.7,0,Math.PI*2)
    c.fill()
  }
}

export function clearDrive(){
  $("meshLens").hidden=$("driveLens").hidden=$("drivePanel").hidden=$("microStep").hidden=true
  $("drivePick").onchange=$("driveUnit").onchange=$("microStep").oninput=null
  for(const id of ["driveChange","drivePeak","driveResolve","driveWide","driveMatch","drivePlot"])$(id).onclick=null
  $("driveDelta").textContent=""
}
export function drivePanel(run,rerun,replay,{num,unit,seek,invalidate}){
  const {frames,drive}=run
  const micro=$("microStep"),pick=$("drivePick")
  $("driveUnit").replaceChildren(...Array.from({length:run.train.engines},(_,i)=>new Option(i+1,i)))
  let j=-1,wide,frame
  function step(i){
    const row=run.drive_window.rows[i]
    seek(Math.min(frames.length-1,Math.round(row.seconds/run.frame_period_s)),row)
  }
  function narrow(t){
    if(!["motor","mesh"].includes($("lens").value)){
      $("lens").value="motor"
      $("lens").onchange()
    }
    run.drive_window=model.windowAt(run,unit()+1,Number(pick.value),t,replay,rerun)
    invalidate()
    const {rows,center_s}=run.drive_window
    micro.max=rows.length-1
    step(rows.findIndex(r=>r.seconds===center_s))
  }
  $("driveUnit").onchange=()=>{
    $("showUnit").value=$("driveUnit").value
    $("showUnit").onchange()
  }
  pick.onchange=$("driveWide").onclick=()=>seek(frame)
  $("driveResolve").onclick=()=>narrow(frames[frame].seconds)
  $("driveChange").onclick=()=>narrow(drive.axles[j].first_change_s)
  $("drivePeak").onclick=()=>narrow(drive.axles[j].peak_s)
  $("driveMatch").onclick=()=>{
    run.drive_comparison??=model.contrast(run,rerun)
    invalidate()
    comparison()
  }
  micro.oninput=()=>step(Number(micro.value))
  $("drivePlot").onclick=e=>{
    const box=e.currentTarget.getBoundingClientRect()
    const x=Math.min(1,Math.max(0,(e.clientX-box.left-8)/(box.width-16)))
    if(micro.hidden)seek(Math.round(x*(frames.length-1)))
    else step(Math.round(x*Number(micro.max)))
  }
  function comparison(){
    const c=run.drive_comparison
    if(!c)return
    $("driveDelta").textContent=c.matched?
      "Matched shaft peaks · geared "+num(c.geared.peak_Nm[j],1)+" / locked "+num(c.locked.peak_Nm[j],1)+
      " N·m · Δ "+num(c.delta_shaft_Nm[j],1)+" N·m · exit Δ "+num(c.geared.speed_mps-c.locked.speed_mps,5)+
      " m/s. Original rigid input peak "+num(c.rigid.peak_Nm[j],1)+" N·m includes rotor acceleration.":
      "Incomplete run. Peak difference withheld. "+(c.geared.reason||c.rigid.reason||c.locked.reason)
  }
  return (i,detail)=>{
    frame=i
    const selected=unit()*6+Number(pick.value)-1
    if(j!==selected){
      j=selected
      $("driveUnit").value=unit()
      wide=frames.map(f=>({seconds:f.seconds,...f.axles[j]}))
      const s=drive.axles[j]
      const sampled=wide.reduce((a,b)=>Math.max(a,Math.abs(b.axle_Nm)),0)
      $("driveChange").disabled=s.first_change_s===null
      $("driveStats").textContent="Slot "+s.slot+" · "+s.flank_changes+" flank changes · peak "+
        num(s.peak_abs_Nm,1)+" N·m at "+num(s.peak_s,5)+" s · 50 Hz peak "+num(sampled,1)+
        " N·m · max speed offset "+num(s.peak_delta_rpm,2)+" rpm"+(run.reason?" · Truncated":"")
      comparison()
    }
    if(!detail&&run.drive_window){
      delete run.drive_window
      invalidate()
    }
    const rows=detail?run.drive_window.rows:wide
    const index=detail?rows.indexOf(detail):i
    if(detail){
      micro.max=rows.length-1
      micro.value=index
      if(run.drive_window.cursor_s!==detail.seconds){
        run.drive_window.cursor_s=detail.seconds
        invalidate()
      }
    }
    micro.hidden=$("driveWide").disabled=!detail
    $("driveMode").textContent=detail?"Solver · "+num(1/run.input.dt_s)+" Hz · replay 1/200×":"Replay · 50 Hz"
    const w=rows[index],d=w.drive
    const locked=run.drive_window?.locked
    $("driveNow").textContent=num(w.seconds,5)+" s · "+(d.twist_rad===0?"Free":d.twist_rad>0?"Drive flank":"Coast flank")+
      " · "+num(w.axle_Nm,1)+" N·m · "+num(d.twist_rad*1000,3)+" mrad twist · "+
      num(d.stored_J,3)+" J stored · "+num(d.loss_J,2)+" J dissipated"+
      (!locked?"":locked.matched?" · Locked shaft (pink dashes) "+num(w.locked_Nm,1)+
        " N·m · max |Δ| in window "+num(locked.max_abs_difference_Nm,1)+" N·m":" · Locked comparison incomplete")
    plot(rows,index,drive.half_gap_rad)
  }
}
