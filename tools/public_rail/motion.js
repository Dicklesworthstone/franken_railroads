// BDX-0086. A distance-domain experiment, not an operational brake model.
// Each interval has constant net resistance and constant applied wheel force.
// Squared speed is linear in distance. Speed is linear in moving time.
const {fuelEnergy}=require("./traction.js")

const maxStep=20
function mesh(base,stop){
  const rows=[]
  // Include a midpoint even on a very short rest-to-rest leg.
  const targets=stop?[base.start,stop.station_m,base.end]:[base.start,base.end]
  const extra=targets.slice(1).map((end,i)=>(targets[i]+end)/2)
  if(stop)extra.push(stop.station_m)
  for(let i=0;i<base.loads.length;i++){
    const [a,drag]=base.loads[i]
    const b=base.loads[i+1]?.[0]??base.end
    if(!(a<b&&Number.isFinite(drag)))throw Error("Invalid train resistance")
    const count=Math.ceil((b-a)/maxStep)
    const positions=new Set([a])
    for(let j=1;j<count;j++)positions.add(a+(b-a)*j/count)
    for(const s of extra)if(s>a&&s<b)positions.add(s)
    for(const s of [...positions].sort((x,y)=>x-y)){
      rows.push({s,drag,dwell:s===stop?.station_m?stop.dwell_s:0})
    }
  }
  rows.push({s:base.end,drag:0,dwell:0})
  return rows
}

// Pick the greatest attainable exit speed up to the backward bound.
// Use the faster end for the power test, so force never implies excess
// power within a step. On acceleration solve the monotone bound by bisection.
function reachable(w,limit,scale,drag,force,power){
  const high=Math.min(limit,w+scale*(Math.min(force,power/Math.sqrt(w))-drag))
  if(high<=w||high<=0)return high
  if((drag+(high-w)/scale)*Math.sqrt(high)<=power)return high
  let a=w,b=high
  for(let i=0;i<48;i++){
    const m=(a+b)/2
    if((drag+(m-w)/scale)*Math.sqrt(m)<=power)a=m
    else b=m
  }
  return a
}

function plan(base,engine,p,stop=null){
  const {start,end,brakeLimit}=base
  if(stop&&!(stop.station_m>start&&stop.station_m<end&&
      Number.isFinite(stop.dwell_s)&&stop.dwell_s>=0))throw RangeError("Invalid stop")
  const mass=base.at(start).mass, joules=fuelEnergy(engine,p.efficiency)
  const force=1000*p.engines*engine.continuous_kn, power=1000*p.engines*engine.kw
  const cap=p.mph*.44704
  if(![cap,force,power,brakeLimit,mass,joules].every(v=>Number.isFinite(v)&&v>0))
    throw RangeError("Invalid motion limits")
  const limits={step_max_m:maxStep,speed_cap_mps:cap,traction_N:force,power_W:power,
    assumed_brake_N:brakeLimit,brake_model:"hypothetical constant force down to rest"}
  const rows=mesh(base,stop)
  function refuse(row,limit){
    // Keep geography and the local load available for inspecting an
    // infeasible consist. Never leak the steady run's fuel or speed.
    return {start,end,limits,stop,brakeLimit,peak:null,peakBrake:null,trace:null,total:null,
      failure:{station_m:row.s,limit,resistance_N:row.drag},
      at(s){const k=base.at(s)
        return {...k,available:force,feasible:false,kw:null,speed:null,demand:null,brake:null,
          gph:null,gallonsPerMile:null,tankHours:null,traction:null,braking:null}},
      advance(){throw RangeError("Unavailable trajectory")}}
  }
  // A downhill may require braking in an earlier cell, even with no stop.
  rows.at(-1).bound=0
  for(let i=rows.length-2;i>=0;i--){
    const a=rows[i],b=rows[i+1]
    const bound=b.bound+2*(b.s-a.s)*(brakeLimit+a.drag)/mass
    if(bound<0)return refuse(a,"braking")
    a.bound=a.s===stop?.station_m?0:Math.min(cap*cap,bound)
  }
  let seconds=0,traction=0,braking=0,peak=0,peakBrake=0,w=0,top=0
  for(let i=0;i<rows.length;i++){
    const a=rows[i],b=rows[i+1]
    Object.assign(a,{time:seconds,v:Math.sqrt(w),traction,braking,force:0,accel:0})
    if(!b)break
    const dx=b.s-a.s,scale=2*dx/mass
    const next=reachable(w,b.bound,scale,a.drag,force,power)
    if(next<0||next+w===0)return refuse(a,"traction")
    const v=Math.sqrt(next)
    // At a binding limit subtraction of near-equal squared speeds may
    // round outwards. Keep reported force within the actual envelope.
    const available=Math.min(force,power/Math.max(a.v,v))
    a.accel=(next-w)/(2*dx)
    a.force=Math.max(-brakeLimit,Math.min(available,a.drag+mass*a.accel))
    peak=Math.max(peak,a.force)
    peakBrake=Math.max(peakBrake,-a.force)
    top=Math.max(top,v)
    traction+=Math.max(0,a.force)*dx
    braking+=Math.max(0,-a.force)*dx
    seconds+=a.dwell+2*dx/(a.v+v)
    w=next
  }
  function locate(field,x){
    let lo=0,hi=rows.length
    while(hi-lo>1){
      const i=(lo+hi)>>1
      if(rows[i][field]<=x)lo=i
      else hi=i
    }
    return rows[lo]
  }
  function reading(a,s,v,t){
    const k=base.at(s),dx=s-a.s
    const dwell=Math.max(0,a.time+a.dwell-t)
    const demand=dwell?0:a.force,kw=demand*v/1000
    const held=dwell>0||s===end
    const gph=kw>0?kw*3600000/joules:null
    return {...k,speed:v,clock:t,dwell,accel:dwell?0:a.accel,demand,kw,feasible:true,
      resistance:held?0:k.resistance,hold:held?k.gravity:null,
      available:v?Math.min(force,power/v):force,brake:Math.max(0,-demand),
      gph,gallonsPerMile:gph===null?null:gph*.44704/v,
      tankHours:gph===null?null:p.engines*engine.usable_gal/gph,
      traction:a.traction+Math.max(0,a.force)*dx,braking:a.braking+Math.max(0,-a.force)*dx}
  }
  function at(s){
    if(!Number.isFinite(s)||s<start||s>end)throw RangeError("Outside whole-train route")
    const a=locate("s",s),dx=s-a.s
    const v=Math.sqrt(Math.max(0,a.v*a.v+2*a.accel*dx))
    return reading(a,s,v,a.time+(dx?a.dwell+2*dx/(a.v+v):0))
  }
  function advance(origin,elapsed){
    if(!Number.isFinite(elapsed)||elapsed<0)throw RangeError("Invalid time")
    const initial=at(origin)
    const t=Math.min(seconds,initial.clock+elapsed)
    const a=locate("time",t),dt=Math.max(0,t-a.time-a.dwell)
    const v=Math.max(0,a.v+a.accel*dt)
    const station=Math.min(end,a.s+(v+a.v)*dt/2)
    const current=reading(a,station,v,t)
    const used=current.traction-initial.traction
    return {station,current,elapsed:t-initial.clock,complete:t===seconds,
      gallons:used>0?used/joules:null,brake_kWh:(current.braking-initial.braking)/3600000}
  }
  const total={start_m:start,end_m:end,seconds,moving_s:seconds-(stop?.dwell_s??0),
    peak_mps:top,traction_kWh:traction/3600000,brake_kWh:braking/3600000,
    traction_diesel_US_gal:traction>0?traction/joules:null,total_diesel_US_gal:null}
  // Each force applies from departure until arrival at the next row.
  const trace={columns:["station_m","arrival_s","speed_mps","dwell_s","force_N","resistance_N"],
    rows:rows.map(a=>[a.s,a.time,a.v,a.dwell,a.force,a.drag])}
  return {start,end,limits,stop,brakeLimit,peak,peakBrake,at,advance,total,trace,failure:null}
}

module.exports={plan}
