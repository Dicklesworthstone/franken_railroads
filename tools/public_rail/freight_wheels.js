// BDX-0093. Four effective wheelsets per car. Both wheels on a rigid
// axle have the same speed. The radius and pitch also drive iron.js.
const {limits}=require("./contact.json")
const radius=.459,pitch=1.83,turn=2*Math.PI,sectors=72
const clip=(v,b)=>Math.min(b,Math.max(-b,v))

// Free angular update with Coulomb shoe torque, then check the boundary
// at zero speed. The reaction function solves the same implicit midpoint
// equation as for a powered axle. At arrest solve for the required shoe
// impulse at that boundary, including rail torque. No clipped energy.
function impulse(w,mid,dt,I,beta,k,reaction,contact){
  reaction(w,mid,dt,beta,k)
  w.next=w.omega-dt*(w.capacity+radius*w.f)/I
  w.torque=w.capacity
  if(w.next>=0)return
  const dx=dt*(radius*w.omega/2-mid)
  const f=contact(w.oldA,w.oldB,dx,k,w.cap).force
  const hold=I*w.omega/dt-radius*f
  if(hold>w.capacity+1e-6)throw RangeError("Inconsistent shoe impulse")
  // Near standstill an intermediate body iterate can reverse an unloaded
  // wheel. Leave the free trial intact until all vehicle speeds converge.
  // Never supply extra holding torque or add energy through a moving shoe.
  if(hold < -w.capacity || (hold<0&&w.omega>0))return
  w.dx=dx
  w.f=f
  w.torque=clip(hold,w.capacity)
  w.next=0
}

class FreightWheels{
  constructor(order,chain,air,model,input,design,reaction,contact){
    const config=input.freight
    const I=config.inertia_kg_m2??220
    const centers=model.size.centers??model.size.length*.74
    if(!chain||typeof config!=="object"||Array.isArray(config)||
       !Number.isFinite(I)||I<100||I>500||!Number.isFinite(centers)||
       centers<=pitch||centers+pitch>model.size.length)
      throw RangeError("Invalid freight wheel assumptions or car geometry")
    this.dt=input.dt_s
    this.input=input
    this.I=I
    this.k=2*design.patch_N_m
    this.patch=design.patch_length_m
    this.beta=.5*(radius*this.dt)**2/I
    this.reaction=reaction
    this.contact=contact
    this.centers=centers
    this.estimated=model.size.centers==null
    this.wheels=[]
    for(const [slot,{unit,car,offset,length}] of order.entries()){
      if(unit!==null)continue
      const body=chain.bodies[slot]
      for(let axle=0;axle<4;axle++){
        const back=offset+length/2+(axle<2?-1:1)*centers/2+(axle%2?1:-1)*pitch/2
        this.wheels.push({body,valve:air?.cars[car],slot,car,axle,back,
          angle:0,omega:body.v/radius,f:0,torque:0,capacity:0,a:0,b:0,stored:0,loss:0,
          brake:0,travel:0,slip:0,peak:0,peakAt:0,locked:0,slide:0,first:null,restart:null,
          entry:null,exit:null,bins:new Float64Array(sectors)})
      }
    }
  }
  kinetic(){
    let e=0
    for(const w of this.wheels)e+=.5*this.I*w.omega**2
    return e
  }
  prepare(origin,grades,index){
    const {mu,patch_mu,patch_start_m:start,patch_length_m:length}=this.input
    const {dt,I,k}=this
    for(const w of this.wheels){
      const b=w.body,x=b.distance-w.back
      w.inPatch=x>=start&&x<start+length
      w.mu=w.inPatch?patch_mu:mu
      const grade=grades[index(grades,origin+x)][1]
      w.normal=b.kg*9.80665/(4*Math.hypot(1,grade))
      w.cap=w.mu*w.normal
      w.lo=limits[0]*w.cap/k
      w.hi=limits[1]*w.cap/k
      // The rail moves through the patch at the vehicle speed even if
      // rotation ceases. Renew the contact from the rail side.
      const retain=Math.exp(-b.v*dt/this.patch)
      w.oldA=w.a*retain
      w.oldB=w.b*retain
      w.release=w.stored*(1-retain**2)
      w.capacity=(w.valve?.force??0)*radius/4
      w.free=radius*(w.omega-dt*w.capacity/(2*I))
    }
  }
  solve(){
    const {dt,I,beta,k,reaction,contact}=this
    for(const w of this.wheels){
      impulse(w,w.body.mid,dt,I,beta,k,reaction,contact)
      w.body.net+=w.f
    }
  }
  advance(ledger,seconds){
    for(const w of this.wheels){
      const step=this.contact(w.oldA,w.oldB,w.dx,this.k,w.cap)
      const rotation=.5*(w.omega+w.next)*this.dt
      const work=rotation*w.torque
      if(w.valve){
        w.valve.work+=work
        ledger.air_brake_J+=work
      }
      w.brake+=work
      w.travel+=w.body.mid*this.dt
      w.slip+=Math.abs(w.dx)
      w.loss+=step.heat
      ledger.freight_heat_J+=step.heat
      ledger.freight_numerical_J+=step.numerical
      ledger.freight_renewal_J+=w.release
      ledger.freight_stored_J+=step.stored
      // Sector zero starts at the rail. Split a step's contact loss
      // between neighboring material locations, respecting the seam.
      const pos=(w.angle+.5*rotation)%turn*sectors/turn
      const a=Math.floor(pos),u=pos-a
      w.bins[a%sectors]+=step.heat*(1-u)
      w.bins[(a+1)%sectors]+=step.heat*u
      if(w.inPatch&&w.entry===null)w.entry=seconds-this.dt
      if(!w.inPatch&&w.entry!==null&&w.exit===null)w.exit=seconds-this.dt
      if(w.next===0&&w.first===null)w.first=seconds
      if(w.omega===0&&w.next>0&&w.restart===null)w.restart=seconds
      // Count only complete stationary intervals, excluding arrival and
      // departure steps. A stopped wheel carries torque but does no work.
      if(w.omega===0&&w.next===0){
        w.locked+=this.dt
        w.slide+=w.body.mid*this.dt
      }
      w.angle+=rotation
      w.omega=w.next
      w.a=step.a
      w.b=step.b
      w.stored=step.stored
      const slip=Math.abs(radius*w.omega-w.body.v)
      if(slip>w.peak){w.peak=slip;w.peakAt=seconds}
    }
  }
  sample(){
    const wheels=this.wheels
    return {omega_rad_s:wheels.map(w=>w.omega),angle_rad:wheels.map(w=>w.angle),
      rail_N:wheels.map(w=>w.f),normal_N:wheels.map(w=>w.normal),mu:wheels.map(w=>w.mu),
      shoe_Nm:wheels.map(w=>w.torque),capacity_Nm:wheels.map(w=>w.capacity),
      shoe_J:wheels.map(w=>w.brake),contact_J:wheels.map(w=>w.loss),
      slip_path_m:wheels.map(w=>w.slip),locked_m:wheels.map(w=>w.slide)}
  }
  report(){
    return {radius_m:radius,truck_pitch_m:pitch,centers_m:this.centers,centers_estimated:this.estimated,
      inertia_kg_m2:this.I,sector_count:sectors,validation:null,
      assumption:"Four identical rigid wheelsets. Equal static load shares and brake torque limits. No left/right or suspension dynamics. No temperature, wear or damage prediction.",
      convention:"Front first, zero-based freight, axle and vehicle indices. Positive forward spin. Shoe torque opposes forward rotation. Rail force acts on the body. Forces from the last accepted step. Locked time and travel count full stationary intervals. Contact sectors cover the full integrated trial starting at the initial rail contact.",
      axles:this.wheels.map(w=>({car:w.car,axle:w.axle,slot:w.slot,offset_m:w.back,
        entry_s:w.entry,exit_s:w.exit,lock_s:w.first,restart_s:w.restart,locked_s:w.locked,locked_m:w.slide,
        travel_m:w.travel,rim_travel_m:w.angle*radius,slip_path_m:w.slip,
        peak_slip_mps:w.peak,peak_s:w.peakAt,sector_contact_J:Array.from(w.bins),
        contact_J:w.loss,shoe_J:w.brake}))}
  }
}

function contrast(run,simulate){
  if(!run.freight)throw Error("Expected a freight wheel trial")
  const control=simulate({...run.input,patch_length_m:0})
  function summary(r){
    const wheels=r.freight.axles,f=r.frames.at(-1)
    return {reason:r.reason,last_sample_s:r.last_sample_s,integrated_s:r.integrated_s,
      locked_count:wheels.filter(w=>w.lock_s!==null).length,
      max_locked_s:Math.max(...wheels.map(w=>w.locked_s)),
      max_slip_path_m:Math.max(...wheels.map(w=>w.slip_path_m)),
      max_locked_m:Math.max(...wheels.map(w=>w.locked_m)),
      peak_slip_mps:Math.max(...wheels.map(w=>w.peak_slip_mps)),
      contact_J:f.freight_heat_J,shoe_J:f.air_brake_J??0,lead_mps:f.speed_mps,
      draft_N:r.coupling.peak.draft_N,buff_N:r.coupling.peak.buff_N}
  }
  const selected=summary(run),uniform=summary(control)
  const matched=[selected,uniform].every(r=>!r.reason&&r.last_sample_s===run.input.duration_s)
  return {selected,uniform,matched,scope:"Uniform removes the segment for all axles. Lock and peak statistics cover accepted steps. Energy and speed at last sampled frame.",
    difference:matched?Object.fromEntries(Object.keys(selected).slice(3).map(k=>[k,selected[k]-uniform[k]])):null}
}

// Independent ground speed and tachometer on one identified car. Keep the
// rolling null tied to measured ground speed, independent of the simulation.
function compareWheel(run,record){
  const {unit_id,source,cars,car,axle,powered_slots,rows}=record
  const slots=run.order.flatMap((b,i)=>b.unit===null?[]:[i+1])
  if(!run.freight||record.schema!=="frr.wheel-observations/v1"||
    ![unit_id,source].every(v=>typeof v==="string"&&v.trim())||
    record.time_zero!=="trial_start"||cars!==run.train.cars||
    !Number.isSafeInteger(car)||car<1||car>cars||
    !Number.isSafeInteger(axle)||axle<1||axle>4||
    !Array.isArray(powered_slots)||slots.length!==powered_slots.length||
    slots.some((v,i)=>powered_slots[i]!==v)||!Array.isArray(rows)||rows.length<2)
    throw RangeError("Check wheel trial, source, timing, car, axle and powered positions")
  const index=4*(car-1)+axle-1,slot=run.freight.axles[index].slot
  const frames=run.frames,r=run.freight.radius_m
  let before=-1,j=1,rolling=0
  const traces=[]
  const errors=[0,0,0].map(()=>({sum:0,sq:0,max:0}))
  for(const row of rows){
    const {seconds:t,speed_mps:v,omega_rad_s:w}=row??{}
    if(![t,v,w].every(Number.isFinite)||t<0||t<=before||t>run.last_sample_s||v<0||w<0)
      throw RangeError("Expected ordered, in-window time, car speed and wheel speed")
    while(frames[j].seconds<t)j++
    const a=frames[j-1],b=frames[j],u=(t-a.seconds)/(b.seconds-a.seconds)
    const speed=f=>f.vehicles.speed_mps[slot],omega=f=>f.freight.omega_rad_s[index]
    const dv=speed(a)*(1-u)+speed(b)*u-v,dw=omega(a)*(1-u)+omega(b)*u-w
    rolling+=(v/r-w)**2
    traces.push({seconds:t,speed_mps:v,omega_rad_s:w,rolling_rad_s:v/r,
      speed_error_mps:dv,omega_error_rad_s:dw,slip_error_mps:r*dw-dv})
    for(const [k,x] of [dv,dw,r*dw-dv].entries()){
      const e=errors[k]
      e.sum+=x
      e.sq+=x*x
      e.max=Math.max(e.max,Math.abs(x))
      if(!Number.isFinite(e.sq+rolling))throw RangeError("Nonfinite wheel residual")
    }
    before=t
  }
  const n=rows.length
  return {schema:record.schema,unit_id,source,car,axle,cars,powered_slots,count:n,
    time_zero:record.time_zero,first_s:rows[0].seconds,last_s:before,verified:false,traces,
    rolling_rmse_rad_s:Math.sqrt(rolling/n),
    residuals:errors.map((e,i)=>({name:["Car m/s","Wheel rad/s","Rim − car m/s"][i],
      bias:e.sum/n,rmse:Math.sqrt(e.sq/n),max_abs:e.max}))}
}
module.exports={FreightWheels,impulse,contrast,compareWheel,radius,pitch}
