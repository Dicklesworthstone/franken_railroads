// BDX-0094. Separate motor and axle inertia, one torsional coordinate.
// Positive motor travel drives the axle forward. External gears therefore
// rotate in opposite directions in the cutaway. All loads below are SI.
const {effort}=require("./coupling.js")
const {source,revision}=require("./gear_reference.json")
const teeth={bull:83,pinion:20,module_m:.008,pressure_deg:20}
const pitch=teeth.module_m*teeth.bull/2
const ratio=teeth.bull/teeth.pinion
const rpm=ratio*30/Math.PI

class Drive{
  constructor(options,wheels,design,dt,reaction,r,beta,k){
    const {clearance_mm=.6,stiffness_Nm_rad=12e6,damping_Nms_rad=24000}=options
    if(typeof options!=="object"||Array.isArray(options)||design.gear!==ratio||
      ![clearance_mm,stiffness_Nm_rad,damping_Nms_rad].every(Number.isFinite)||
      clearance_mm<0||clearance_mm>1.2||stiffness_Nm_rad<4e6||stiffness_Nm_rad>24e6||
      damping_Nms_rad<0||damping_Nms_rad>40000)throw RangeError("Invalid drive assumptions")
    const half_gap_rad=clearance_mm*.0005/pitch
    const J=design.rotor_kg_m2*ratio**2,I=design.wheelset_kg_m2
    Object.assign(this,{dt,reaction,r,beta,k,J,I})
    // Same fs-time potential secant and loading dashpot as draft gear.
    // Here the generalized displacement is radians and effort is Nm.
    this.law={half_gap_m:half_gap_rad,stiffness_N_m:stiffness_Nm_rad,damping_Ns_m:damping_Nms_rad}
    this.report={source,revision,teeth,clearance_mm,half_gap_rad,stiffness_Nm_rad,damping_Nms_rad,
      axle_kg_m2:I,reflected_rotor_kg_m2:J,calibration:null,
      convention:"Forward positive. Motor torque before gearing. Axle torque is step mean. Centered gap, massless pinion, elastic shaft. All drive properties assumed except secondary tooth counts.",
      axles:wheels.map((w,i)=>{
        const stats={slot:w.unit.slot+1,axle:i%6+1,peak_abs_Nm:0,peak_s:0,
          min_Nm:0,max_Nm:0,peak_delta_rpm:0,free_steps:0,first_change_s:null,flank_changes:0}
        w.drive={stats,u:w.omega,phi:0,x:0,command:0,out:{stored:0,stroke:0},loss:0,side:0}
        return stats
      })}
  }
  // Iterate transmitted torque and the endpoint power cap together with
  // rail reaction at the current body midpoint. Never commit a trial iterate.
  solve(w,mid){
    const {dt,r,J,I}=this,d=w.drive
    let T=w.candidate,M=d.request
    for(let it=0;it<32;it++){
      w.free=r*(w.omega+.5*dt*T/I)
      this.reaction(w,mid,dt,this.beta,this.k)
      const omega=w.omega+dt*(T-r*w.f)/I
      const next=d.u+dt*(M-T)/J
      const cap=d.watts/Math.max(Math.abs(d.u),Math.abs(next),1e-9)
      const limited=Math.sign(d.request)*Math.min(Math.abs(d.request),cap)
      const dx=.5*dt*(d.u-w.omega+next-omega)
      const t=effort(this.law,d.x,dx,dt,d.out).mean
      if(Math.max(Math.abs(t-T),Math.abs(limited-M))<1e-8){
        w.candidate=T
        d.M=M
        d.next=next
        d.dx=dx
        return
      }
      T=t
      M=limited
    }
    throw Error("Unresolved geared contact")
  }
  advance(w,ledger,seconds){
    const d=w.drive,s=d.stats,t=w.torque
    const turn=.5*this.dt*(d.u+d.next)
    d.command=d.M
    d.u=d.next
    d.phi+=turn
    d.x+=d.dx
    d.loss+=d.out.loss
    ledger.drive_loss_J+=d.out.loss
    ledger.drive_stored_J+=d.out.stored
    const side=Math.sign(d.out.stroke)
    if(!side)s.free_steps++
    else{
      if(d.side&&side!==d.side){
        s.flank_changes++
        s.first_change_s??=seconds
      }
      d.side=side
    }
    if(Math.abs(t)>s.peak_abs_Nm){
      s.peak_abs_Nm=Math.abs(t)
      s.peak_s=seconds
    }
    s.min_Nm=Math.min(s.min_Nm,t)
    s.max_Nm=Math.max(s.max_Nm,t)
    s.peak_delta_rpm=Math.max(s.peak_delta_rpm,Math.abs(d.u-w.omega)*rpm)
    return d.M*turn
  }
}
function state(w){
  const d=w.drive
  return {rotor_rad:d.phi*ratio,pinion_rad:(d.phi-d.out.stroke)*ratio,
    motor_Nm:d.command/ratio,twist_rad:d.out.stroke,relative_rad:d.x,
    delta_rpm:(d.u-w.omega)*rpm,stored_J:d.out.stored,loss_J:d.loss}
}

function channel(run,unit,axle){
  const i=(unit-1)*6+axle-1
  if(!run.drive||![unit,axle].every(Number.isSafeInteger)||axle<1||axle>6||
     !run.drive.axles[i])throw RangeError("Select a powered unit and axle")
  return i
}

// Compare across all accepted steps. A sampled peak can understate loading.
function contrast(run,rerun){
  if(!run.drive)throw Error("Enable geared drive")
  function reference(locked_drive){
    const peaks=run.drive.axles.map(()=>0)
    const trial=rerun({...run.input,drive:null,locked_drive},({wheels})=>{
      wheels.forEach((w,j)=>{peaks[j]=Math.max(peaks[j],Math.abs(locked_drive?w.shaft:w.torque))})
    })
    return summary(trial,peaks)
  }
  const rigid=reference(false),locked=reference(true)
  const matched=[run,rigid,locked].every(r=>!r.reason&&r.last_sample_s===run.input.duration_s)
  function summary(r,peak_Nm){
    const last=r.frames.at(-1)
    const sampled_Nm=peak_Nm.map((_,j)=>r.frames.reduce((p,f)=>Math.max(p,Math.abs(f.axles[j].axle_Nm)),0))
    return {peak_Nm,sampled_Nm,reason:r.reason,integrated_s:r.integrated_s,last_sample_s:r.last_sample_s,
      speed_mps:last.speed_mps,peak_slip_mps:r.peak_slip_mps,drive_J:last.drive_J,brake_J:last.brake_J}
  }
  const geared=summary(run,run.drive.axles.map(a=>a.peak_abs_Nm))
  return {matched,geared,rigid,locked,
    convention:"Rigid uses the existing lumped axle input. Locked uses matched electric limits and subtracts rotor acceleration for a shaft comparison.",
    delta_peak_Nm:matched?rigid.peak_Nm.map((x,i)=>geared.peak_Nm[i]-x):null,
    delta_shaft_Nm:matched?locked.peak_Nm.map((x,i)=>geared.peak_Nm[i]-x):null}
}

// Retain only the requested portion of a deterministic replay. Include
// absolute shaft angles so the same cutaway can be scrubbed at solver rate.
function windowAt(run,unit,axle,center_s,replay,rerun){
  const j=channel(run,unit,axle),dt=run.input.dt_s
  if(!Number.isFinite(center_s)||center_s<0||center_s>run.integrated_s)throw RangeError("Outside drive history")
  const n=Math.round(center_s/dt),span=Math.round(.05/dt)
  let i=0
  const rows=[]
  if(n<=span)rows.push({seconds:0,...run.frames[0].axles[j]})
  replay(({wheels})=>{
    if(Math.abs(++i-n)>span)return
    const w=wheels[j]
    rows.push({seconds:i*dt,angle_rad:w.angle,omega_rad_s:w.omega,axle_Nm:w.torque,
      motor_rpm:w.drive.u*rpm,drive:state(w)})
  })
  if(i!==run.steps)throw Error("Incomplete drive replay")
  const result={unit,axle,center_s:n*dt,dt_s:dt,rows}
  if(rerun){
    const first=Math.round(rows[0].seconds/dt)
    let tick=0
    const reference=rerun({...run.input,drive:null,locked_drive:true},({wheels})=>{
      const row=rows[++tick-first]
      if(row)row.locked_Nm=wheels[j].shaft
    })
    if(!first)rows[0].locked_Nm=0
    const matched=!run.reason&&!reference.reason&&tick===run.steps&&reference.steps===tick
    if(!matched)for(const row of rows)delete row.locked_Nm
    result.locked={matched,reason:reference.reason,integrated_s:reference.integrated_s,
      max_abs_difference_Nm:matched?rows.reduce((m,r)=>Math.max(m,Math.abs(r.axle_Nm-r.locked_Nm)),0):null}
  }
  return result
}

function compareDrive(run,record,replay){
  const slots=run.order.flatMap((b,i)=>b.unit===null?[]:[i+1])
  if(record?.schema!=="frr.drive-observations/v1"||record.time_zero!=="command"||
    ![record.unit_id,record.source].every(x=>typeof x==="string"&&x.trim())||
    record.cars!==run.train.cars||!Array.isArray(record.powered_slots)||
    slots.length!==record.powered_slots.length||slots.some((s,i)=>s!==record.powered_slots[i])||
    !Array.isArray(record.rows)||record.rows.length<2)
    throw Error("Check source, command timing, cars, powered slots and paired tachometers")
  const {unit,axle,unit_id,source}=record,j=channel(run,unit,axle)
  let last=-1
  const rows=record.rows.map(row=>{
    const {seconds,wheel_rad_s,motor_rpm}=row??{}
    if(![seconds,wheel_rad_s,motor_rpm].every(Number.isFinite)||seconds<=last||seconds<0||seconds>run.integrated_s)
      throw RangeError("Check increasing times, wheel_rad_s and motor_rpm")
    last=seconds
    return {seconds,wheel_rad_s,motor_rpm}
  })
  let i=0,step=0,old=run.frames[0].axles[j].omega_rad_s,oldMotor=old*rpm
  replay(({wheels,dt})=>{
    const w=wheels[j],right=++step*dt
    while(i<rows.length&&rows[i].seconds<=right){
      const a=rows[i++],f=(a.seconds-(step-1)*dt)/dt
      a.wheel_error_rad_s=old+f*(w.omega-old)-a.wheel_rad_s
      a.motor_error_rpm=oldMotor+f*(w.drive.u*rpm-oldMotor)-a.motor_rpm
      a.locked_sensor_error_rpm=a.wheel_rad_s*rpm-a.motor_rpm
    }
    old=w.omega
    oldMotor=w.drive.u*rpm
  })
  if(step!==run.steps||i!==rows.length)throw Error("Incomplete drive replay")
  const residuals=["wheel_error_rad_s","motor_error_rpm","locked_sensor_error_rpm"].map(name=>{
    let sum=0,sq=0,max_abs=0
    for(const row of rows){
      sum+=row[name]
      sq+=row[name]**2
      max_abs=Math.max(max_abs,Math.abs(row[name]))
    }
    if(!Number.isFinite(sq))throw RangeError("Nonfinite tachometer residual")
    return {name,bias:sum/i,rmse:Math.sqrt(sq/i),max_abs}
  })
  return {unit,axle,unit_id,source,count:i,rows,residuals,independent_validation:null,
    convention:"Model minus observation. Locked baseline uses the measured wheel with fixed gearing."}
}
module.exports={Drive,state,teeth,rpm,contrast,windowAt,compareDrive}
