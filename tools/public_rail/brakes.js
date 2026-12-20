// BDX-0092. Conventional head-end service application. Pressures in the
// solver are absolute. Store gas inventory as mass * RT, in Pa m³.
const psi=6894.757293168
const atm=101325,charged=atm+90*psi,rt=287.05*293.15,c=Math.sqrt(rt)
const diameter=.032,area=Math.PI*diameter**2/4,darcy=.023
const tank=.030,dead=.005,piston=.05,travel=.1,spring=4*psi
const swept=piston*travel,full=dead+swept,compliance=swept/spring
const intercept=dead+atm*compliance
const rigging=8,efficiency=.85,shoe=.30,adhesion=.12
const design={atmosphere_Pa:atm,initial_pipe_Pa:charged,RT_m2_s2:rt,diameter_m:diameter,
  darcy,auxiliary_m3:tank,cylinder_dead_m3:dead,piston_m2:piston,travel_m:travel,
  takeup_Pa:spring,rigging,efficiency,shoe,adhesion,
  apply_difference_Pa:1.5*psi,release_difference_Pa:1.75*psi,arrival_drop_Pa:psi,
  reduction_Pa_s:4*psi,request_s:1,feed_s:.65,vent_s:1.5,recharge_s:18}

function gauge(inventory){
  // Solve (atmosphere+y)*(dead volume + piston area*stroke(y)) = mRT.
  if(inventory>=(atm+spring)*full)return inventory/full-atm
  const d=inventory-atm*dead
  return 2*d/(intercept+Math.sqrt(intercept**2+4*compliance*d))
}

class AirLine{
  constructor(order,options,dt){
    const {drop_psi=15,release=false,cutout=0,cell_m=2}=options
    const length=order.at(-1).offset+order.at(-1).length
    const count=Math.ceil(length/cell_m),dx=length/count
    if(typeof options!=="object"||Array.isArray(options)||!Number.isFinite(drop_psi)||
      drop_psi<0||drop_psi>15||typeof release!=="boolean"||!Number.isSafeInteger(cutout)||
      cutout<0||![1,2].includes(cell_m)||!(length>0&&length<10000)||!(dt>0&&dt*c/dx<.7))
      throw RangeError("Invalid service brake setup or acoustic time step")
    this.command={drop_psi,release_s:release?7:null,cutout}
    this.p=new Float64Array(count).fill(charged)
    this.q=new Float64Array(count+1)
    this.dt=dt
    this.dx=dx
    this.volume=area*dx
    this.feed=-Math.expm1(-dt/design.feed_s)
    this.vent=-Math.expm1(-dt/design.vent_s)
    this.charge=-Math.expm1(-dt/design.recharge_s)
    this.cars=[]
    for(const [slot,b] of order.entries()){
      if(b.unit!==null)continue
      const at=b.offset+b.length/2
      this.cars.push({slot,at,j:Math.floor(at/dx),kg:b.kg,aux:charged,u:atm*dead,
        cylinder:atm,mode:b.car+1===cutout?"isolated":"release",force:0,stroke:0,
        drop_s:null,contact_s:null,work:0})
    }
    if(!this.cars.length||cutout>this.cars.length)throw RangeError("Invalid isolated car")
    this.supplied=0
    this.exhaust=0
    this.initial=this.inventory()
  }
  inventory(){
    let total=0
    for(const p of this.p)total+=p*this.volume
    for(const a of this.cars)total+=a.aux*tank+a.u
    return total
  }
  target(t){
    const {drop_psi,release_s}=this.command
    const ramp=design.reduction_Pa_s
    return charged-(release_s!==null&&t>=release_s?
      Math.max(0,drop_psi*psi-ramp*(t-release_s)):
      Math.min(drop_psi*psi,ramp*Math.max(0,t-design.request_s)))
  }
  advance(t,bodies,ledger,viaWheels=false){
    const {dt,dx,p,q,volume}=this
    // Staggered acoustic momentum with semi-implicit Darcy loss. Only
    // the head exchanges mass with the exterior. The tail face stays shut.
    const gain=dt*area/dx,friction=dt*darcy*rt/(diameter*area)
    q[0]=area/c*(this.target(t-dt/2)-p[0])
    const transfer=dt*rt*q[0]
    this.supplied+=Math.max(0,transfer)
    this.exhaust+=Math.max(0,-transfer)
    for(let j=1;j<p.length;j++){
      q[j]=(q[j]+gain*(p[j-1]-p[j]))/(1+friction*Math.abs(q[j])/(p[j-1]+p[j]))
    }
    const scale=dt*rt/volume
    for(let j=0;j<p.length;j++){
      p[j]+=scale*(q[j]-q[j+1])
      if(!(p[j]>atm&&p[j]<2*charged))throw RangeError("Brake pipe pressure outside model")
    }
    for(const a of this.cars){
      // The preceding interval used its left-edge cylinder force.
      const work=viaWheels?0:a.force*dt*bodies[a.slot].mid
      a.work+=work
      ledger.air_brake_J+=work
      const pipe=p[a.j]
      if(a.drop_s===null&&charged-pipe>=design.arrival_drop_Pa)a.drop_s=t
      if(a.mode==="isolated")continue
      const delta=a.aux-pipe
      if(delta>=design.apply_difference_Pa)a.mode="apply"
      else if(-delta>=design.release_difference_Pa)a.mode="release"
      else if(a.mode==="apply"&&delta<=0)a.mode="lap"
      if(a.mode==="apply"){
        // Limit the feed to equalization even with a stationary piston.
        const du=Math.min(delta*tank*this.feed,
          Math.max(0,a.aux-a.cylinder)*dead*tank/(dead+tank))
        a.aux-=du/tank
        a.u+=du
      }else if(a.mode==="release"){
        const out=(a.u-atm*dead)*this.vent
        this.exhaust+=out
        a.u-=out
        const du=Math.max(0,-delta)*tank*Math.min(this.charge,volume/(tank+volume))
        p[a.j]-=du/volume
        a.aux+=du/tank
      }
      const y=gauge(a.u)
      if(!(y>=0&&y<=charged-atm&&a.aux>=atm&&a.aux<2*charged))
        throw RangeError("Brake valve pressure outside model")
      a.cylinder=atm+y
      a.stroke=travel*Math.min(1,y/spring)
      const demand=Math.max(0,y-spring)*piston*rigging*efficiency*shoe
      a.force=viaWheels?demand:Math.min(adhesion*a.kg*9.80665,demand)
      if(a.contact_s===null&&a.force>0)a.contact_s=t
    }
  }
  sample(t){
    const {cars,p}=this
    const held=this.inventory()
    return {request_Pa:this.target(t),head_Pa:p[0],tail_Pa:p.at(-1),
      pipe_Pa:cars.map(a=>p[a.j]),aux_Pa:cars.map(a=>a.aux),cylinder_Pa:cars.map(a=>a.cylinder),
      mode:cars.map(a=>a.mode),stroke_m:cars.map(a=>a.stroke),brake_N:cars.map(a=>a.force),
      work_J:cars.map(a=>a.work),air_kg:held/rt,supplied_kg:this.supplied/rt,vented_kg:this.exhaust/rt,
      residual_kg:(held-this.initial-this.supplied+this.exhaust)/rt}
  }
  report(viaWheels=false){
    return {design,command:this.command,cells:this.p.length,dx_m:this.dx,cfl:c*this.dt/this.dx,
      initial_kg:this.initial/rt,calibration:null,benchmark:benchmark(),
      convention:"Absolute Pa. Freight arrays ordered front to back. First 1 psi pipe drop and first positive shoe force in seconds from trial start. Instantaneous force acts over the next step. Cutout one-based, 0 means none.",
      scope:viaWheels?"Hypothetical isothermal pipe, sealed tail, single head request. brake_N is total tangential shoe capacity, before rail contact. The direct adhesion cap is inactive. No leakage, locomotive cylinders, temperature or emergency model.":
        "Hypothetical isothermal pipe, sealed tail, single head request, no leakage. Effective valves and shoe forces. No locomotive air cylinders, wheel slide, temperature or emergency model.",
      taps:this.cars.map(({slot,at,j,drop_s,contact_s})=>({slot,station_from_head_m:at,cell:j,drop_s,contact_s}))}
  }
}

// One published aggregate. A sealed final-state inventory check only.
// Do not invent intermediate steps, durations or individual measurements.
function benchmark(){
  const settled=gauge(atm*dead+15*psi*tank)/psi
  return {source:"https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R19C0015/eng/r19c0015.pdf#page=67",
    status:"HYPOTHESIS · search extract only, direct archive refused (403). Different hardware and unknown timing. No calibration.",
    step:6,cars:13,aggregates:1,initial_psi:90,total_drop_psi:15,mean_psi:21,
    theoretical_psi:38,sealed_equilibrium_psi:settled,error_vs_mean_psi:settled-21,
    error_vs_theory_psi:settled-38,timing_observations:0}
}
function contrast(active,simulate){
  if(!active.air)throw Error("Expected a service trial")
  const reference=simulate({...active.input,air:null})
  function summary(run){
    const f=run.frames.at(-1)
    return {reason:run.reason,integrated_s:run.integrated_s,last_sample_s:f.seconds,
      lead_mps:f.speed_mps,tail_mps:f.vehicles.speed_mps.at(-1),lead_m:f.station_m-run.origin_m,
      air_brake_J:f.air_brake_J??0,dynamic_J:f.brake_J,draft_N:run.coupling.peak.draft_N,
      buff_N:run.coupling.peak.buff_N}
  }
  const service=summary(active),coast=summary(reference)
  const matched=[service,coast].every(a=>!a.reason&&a.last_sample_s===active.input.duration_s)
  return {service,reference:coast,matched,
    scope:"Same trial with air disabled. Peaks over accepted steps. Distance, work and speeds at last sampled frame.",
    difference:matched?Object.fromEntries(["lead_mps","tail_mps","lead_m","draft_N","buff_N","dynamic_J","air_brake_J"]
      .map(k=>[k,service[k]-coast[k]])):null}
}
// Compare identified gauges at their own timestamps. Never offset clocks,
// shift car indices, fit parameters, or extrapolate a truncated run.
function comparePressure(run,record){
  const {frames,order,air}=run
  const {unit_id,source,powered_slots,sensors}=record
  const slots=order.flatMap((b,i)=>b.unit===null?[]:[i+1])
  if(!air||record.schema!=="frr.pressure-observations/v1"||
     ![unit_id,source].every(v=>typeof v==="string"&&v.trim())||
     record.time_zero!=="service_request"||record.cars!==air.taps.length||
     !Array.isArray(powered_slots)||powered_slots.length!==slots.length||
     slots.some((v,i)=>v!==powered_slots[i])||
     !Array.isArray(sensors)||!sensors.length||sensors.length>3*record.cars)
    throw RangeError("Check service trial, source, timing and vehicle order")
  const seen=new Set()
  let count=0
  const traces=sensors.map(({car,channel,rows})=>{
    const name="Car "+car+" "+channel
    if(!Number.isSafeInteger(car)||car<1||car>record.cars||seen.has(name)||
       !["pipe","aux","cylinder"].includes(channel)||!Array.isArray(rows)||rows.length<2)
      throw RangeError("Expected distinct car gauges with two or more readings each")
    seen.add(name)
    const pressure=f=>(f.air[channel+"_Pa"][car-1]-atm)/psi
    const baseline=pressure(frames[0])
    let last=-1,i=0,sum=0,squares=0,peak=0,fixed=0
    const samples=rows.map(({seconds,gauge_psi})=>{
      const t=seconds+design.request_s
      if(!Number.isFinite(seconds)||seconds<0||seconds<=last||t>run.last_sample_s||
         !Number.isFinite(gauge_psi)||gauge_psi<0||gauge_psi>200)
        throw RangeError("Check ordered timestamps after service request, sampled window and gauge psi")
      last=seconds
      while(frames[i+1].seconds<t)i++
      const a=frames[i],b=frames[i+1]
      const predicted=pressure(a)+(pressure(b)-pressure(a))*(t-a.seconds)/(b.seconds-a.seconds)
      const error=predicted-gauge_psi
      sum+=error
      squares+=error**2
      fixed+=(baseline-gauge_psi)**2
      peak=Math.max(peak,Math.abs(error))
      return {seconds,gauge_psi,model_psi:predicted,error_psi:error}
    })
    const n=rows.length
    count+=n
    return {car,channel,samples,stats:{name,bias:sum/n,rmse:Math.sqrt(squares/n),max_abs:peak,
      initial_rmse:Math.sqrt(fixed/n)}}
  })
  return {unit_id,source,count,traces,powered_slots,cars:record.cars,
    convention:"Seconds since service request. Model minus gauge in psi. Equal weight per observation. Baseline holds initial pressure. Unverified local data.",
    residuals:traces.map(t=>t.stats)}
}
module.exports={AirLine,design,psi,benchmark,contrast,comparePressure}
