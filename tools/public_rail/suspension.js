// BDX-0095. SI tangent-plane perturbations about the loaded equilibrium.
// All rates and mass partitions are hypothetical, per pair of rail seats.
const {WheelSupports}=require("./unilateral.js")
const design=Object.freeze({
  wheelset_kg:2200,truck_kg:10000,truck_gyration_m:1.55,deck_gyration_m:6,
  secondary_N_m:10e6,secondary_Ns_m:320000,primary_N_m:4e6,primary_Ns_m:50000,
  rail_N_m:125e6,rail_Ns_m:120000
})
const reference={revision:"3a6c13fcd1b31f35d2f444b438afc06511c7da7d",
  model:"fs-time/galpha.rs · rho_inf=1 · linear midpoint velocity reduction"}
// BDX-0097. Local +Z is right when looking toward the pilot. Rates in
// design are per pair. These assumed arms go to the spring centerlines.
const rollDesign=Object.freeze({secondary_arm_m:1,primary_arm_m:1.042,
  deck_gyration_m:1.35,truck_gyration_m:1.1,wheelset_gyration_m:.76})
const paired=record=>record?.schema==="frr.rail-pair/v1"
function channel(record,key){
  return {...record,schema:"frr.rail-profile/v1",
    rows:record.rows.map(r=>({station_m:r?.station_m,offset_mm:r?.[key]}))}
}
function validate(record){
  const {schema,source,profile_id,datum,positive,rows}=record??{}
  if(paired(record)){
    if(record.facing!=="pilot"||!Array.isArray(rows)||rows.length>10000)
      throw Error("Use left and right looking toward the pilot")
    for(const key of ["left_mm","right_mm"])validate(channel(record,key))
    return record
  }
  if(schema!=="frr.rail-profile/v1"||datum!=="initial_pilot"||positive!=="up"||
    ![source,profile_id].every(v=>typeof v==="string"&&v.trim()&&v.length<=300)||
    !Array.isArray(rows)||rows.length<3||rows.length>10000)
    throw Error("Expected identified rail offsets, initial_pilot datum and positive up")
  let last
  for(const row of rows){
    const {station_m:x,offset_mm:y}=row??{}
    if(!Number.isFinite(x)||x<0||x>5000||!Number.isFinite(y)||Math.abs(y)>15||
      (last&&(x-last.station_m<.049999999999||Math.abs(y-last.offset_mm)>80*(x-last.station_m))))
      throw RangeError("Check ordered offsets, 50 mm spacing, 15 mm amplitude and 8% slope")
    last=row
  }
  if(rows[0].offset_mm!==0||last.offset_mm!==0)throw RangeError("Offsets must start and end at zero")
  return record
}
function profile(input){
  if(!input||typeof input!=="object"||Array.isArray(input)||
    Object.keys(input).some(k=>!["record","length_m","depth_mm","damping","side","unilateral","rail_k_factor","rail_c_factor"].includes(k)))
    throw Error("Invalid suspension inputs")
  for(const factor of [input.rail_k_factor,input.rail_c_factor]){
    if(factor!==undefined&&(![.5,1,2].includes(factor)||(!paired(input.record)&&input.side===undefined)))
      throw Error("Choose a two-rail stiffness or damping factor of 0.5, 1 or 2")
  }
  if(input.unilateral!==undefined&&(typeof input.unilateral!=="boolean"||
    (input.unilateral&&!paired(input.record)&&input.side===undefined)))
    throw Error("Wheel separation requires two rail channels")
  const {record,damping=1,depth_mm=5,length_m=1.8}=input
  if(![damping,depth_mm,length_m].every(Number.isFinite)||damping<.5||damping>2||
    Math.abs(depth_mm)>10||length_m<.6||length_m>6)throw RangeError("Check suspension limits")
  if(record!==undefined){
    if(input.depth_mm!==undefined||input.length_m!==undefined||input.side!==undefined)throw Error("Select one rail profile")
    const {rows}=validate(record)
    if(paired(record)){
      const left=profile({record:channel(record,"left_mm")})
      const right=profile({record:channel(record,"right_mm")})
      return {...left,damping,side:"pair",at:x=>(right.at(x)+left.at(x))/2,
        difference:x=>(right.at(x)-left.at(x))/2}
    }
    return {damping,start_m:rows[0].station_m,end_m:rows.at(-1).station_m,
      description:"Local input · linearly interpolated · zero outside · unverified",
      at(x){
        if(x<=rows[0].station_m||x>=rows.at(-1).station_m)return 0
        let l=0,h=rows.length-1
        while(h-l>1){
          const m=(h+l)>>1
          if(x<rows[m].station_m)h=m
          else l=m
        }
        const a=rows[l],b=rows[h]
        return .001*(a.offset_mm+(x-a.station_m)/(b.station_m-a.station_m)*(b.offset_mm-a.offset_mm))
      }}
  }
  if(input.side!==undefined){
    if(!["left","right","mean"].includes(input.side))throw RangeError("Choose left, right or mean")
    const sign=input.side==="mean"?0:input.side==="right"?1:-1
    const half=profile({damping,length_m,depth_mm:depth_mm/2})
    return {...half,depth_mm,side:input.side,difference:x=>sign*half.at(x)}
  }
  return {damping,start_m:18,end_m:18+length_m,depth_mm,length_m,
    description:"Hypothetical raised-cosine dip · positive depth down",
    at:x=>x<=18||x>=18+length_m?0:-.001*depth_mm*Math.sin(Math.PI*(x-18)/length_m)**2}
}

const vector=()=>new Float64Array(12)
// q = [body y, pitch, front y, pitch, rear y, pitch, six wheel y].
// +x toward pilot, +y up, positive pitch raises the nose. Each link has
// extension Bq - y where y is zero except for moving rail foundations.
function assembly(mass,geom,options,dt,d,roll=false){
  const deck=mass-2*d.truck_kg-6*d.wheelset_kg
  if(!(deck>0))throw RangeError("Invalid suspension mass")
  const g=rollDesign,arm=(geom.gauge_m+.074)/2
  const M=roll?[deck*g.deck_gyration_m**2]:[deck,deck*d.deck_gyration_m**2]
  for(let i=0;i<2;i++){
    if(roll)M.push(d.truck_kg*g.truck_gyration_m**2)
    else M.push(d.truck_kg,d.truck_kg*d.truck_gyration_m**2)
  }
  for(let i=0;i<6;i++)M.push(roll?d.wheelset_kg*g.wheelset_gyration_m**2:d.wheelset_kg)
  const links=[],L=M.map((m,i)=>{const row=vector();row[i]=m;return row})
  function link(type,B,axle=-1){
    // In the unilateral model the two contacts are solved together
    // after factorization. Do not include a second, bilateral support.
    if(type==="rail"&&options.unilateral)return
    const k=d[type+"_N_m"],c=d[type+"_Ns_m"]*(type==="rail"?1:options.damping)
    links.push({k,c,B,axle})
    for(const [i,x] of B)for(const [j,y] of B)L[i][j]+=x*y*(dt*c/2+dt*dt*k/4)
  }
  for(let j=0;j<2;j++){
    if(roll){
      // For a symmetric pair the difference of the two contact forces
      // is conjugate to half the height difference. One angle per body.
      link("secondary",[[0,g.secondary_arm_m],[1+j,-g.secondary_arm_m]])
      for(let a=3*j;a<3*j+3;a++){
        link("primary",[[1+j,g.primary_arm_m],[3+a,-g.primary_arm_m]])
        link("rail",[[3+a,arm]],a)
      }
      continue
    }
    const t=2+2*j
    link("secondary",[[0,1],[1,(.5-j)*geom.truck_centers_m],[t,-1]])
    for(let i=0;i<3;i++){
      const a=3*j+i
      link("primary",[[t,1],[t+1,(1-i)*geom.pitch_m],[6+a,-1]])
      link("rail",[[6+a,1]],a)
    }
  }
  // Cholesky of M + h C/2 + h² K/4 shared by all powered units.
  for(let i=0;i<M.length;i++)for(let j=0;j<=i;j++){
    let v=L[i][j]
    for(let k=0;k<j;k++)v-=L[i][k]*L[j][k]
    L[i][j]=i===j?Math.sqrt(v):v/L[j][j]
  }
  return {M,links,L,geom,options,dt,arm,roll}
}
function state(u){
  const axles=Array.from({length:6},()=>({min_N:null,max_N:null,entry_s:null,exit_s:null}))
  const stats={unit:u.i+1,slot:u.slot+1,axles,base_J:0,pitch_J:0,loss_J:0,energy_J:0,
    peak_residual_J:0,residual_J:0,rms_mps2:null,peak_mps2:0}
  return {u,stats,q:vector(),v:vector(),mid:vector(),rail:vector(),next:vector(),normal:vector(),
    extensions:[],accel:0,sumSq:0,station:0}
}
// Both blocks use the same midpoint impulse and work quadrature. Stage
// every unit before committing either block or advancing the shaft.
function solve(system,a){
  const {M,links,dt:h,roll,options}=system
  const {v,q,mid,rail,next,extensions}=a
  for(let i=0;i<M.length;i++)mid[i]=M[i]*v[i]
  if(!roll)mid[1]+=h*.5*a.moment
  let n=0
  for(const {k,c,B,axle:j} of links){
    let e=j>=0?-rail[j]:0
    for(const [i,b] of B)e+=q[i]*b
    extensions[n++]=e
    const dy=j>=0?next[j]-rail[j]:0
    const impulse=.5*(h*k*(e-dy*.5)-c*dy)
    for(const [i,b] of B)mid[i]-=b*impulse
  }
  backsolve(system,mid)
  if(!options.unilateral)return balance(system,a)
}
function backsolve({M,L},mid){
  for(let i=0;i<M.length;i++){
    for(let j=0;j<i;j++)mid[i]-=L[i][j]*mid[j]
    mid[i]/=L[i][i]
  }
  for(let i=M.length-1;i>=0;i--){
    for(let j=i+1;j<M.length;j++)mid[i]-=L[j][i]*mid[j]
    mid[i]/=L[i][i]
  }
}
function balance({links,dt:h,roll},a){
  const {u,mid,rail,next,normal,extensions}=a
  a.loss=0
  a.work=0
  a.elastic=0
  let n=0
  for(const {k,c,B,axle:j} of links){
    const dy=j>=0?next[j]-rail[j]:0
    let rate=-dy/h
    for(const [i,b] of B)rate+=mid[i]*b
    const e=extensions[n++]
    a.loss+=h*c*rate**2
    a.elastic+=.5*k*(e+h*rate)**2
    if(j>=0){
      const delta=-k*(e+.5*h*rate)-c*rate
      normal[j]=roll?delta:u.normal/6+delta
      if(!Number.isFinite(normal[j]))throw RangeError("Invalid support load")
      if(!roll&&normal[j]<=0)return "Loss of support at unit "+(u.i+1)+" axle "+(j+1)
      a.work+=delta*dy
    }
  }
}
function advanceBlock({M,dt:h,roll},a){
  const {q,v,mid,stats:s}=a
  s.energy_J=a.elastic
  for(let i=0;i<M.length;i++){
    q[i]+=h*mid[i]
    v[i]=2*mid[i]-v[i]
    s.energy_J+=.5*M[i]*v[i]**2
  }
  s.loss_J+=a.loss
  if(!roll)s.pitch_J+=a.moment*h*mid[1]
  s.base_J+=a.work
  s.residual_J=s.base_J+s.pitch_J-s.energy_J-s.loss_J
  s.peak_residual_J=Math.max(s.peak_residual_J,Math.abs(s.residual_J))
  a.rail.set(a.next)
}
function extrema(r,N,time){
  if(r.min_N===null||N<r.min_N){r.min_N=N;r.min_s=time}
  if(r.max_N===null||N>r.max_N){r.max_N=N;r.max_s=time}
}
class Suspension{
  constructor(units,mass,geom,input,dt){
    const options=profile(input)
    if(input.unilateral)options.unilateral=true
    const rates={...design,rail_N_m:design.rail_N_m*(input.rail_k_factor??1),
      rail_Ns_m:design.rail_Ns_m*(input.rail_c_factor??1)}
    this.system=assembly(mass,geom,options,dt,rates)
    this.units=units.map(state)
    const {at,difference,...shape}=options
    this.report={reference,design:rates,shape,units:this.units.map(x=>x.stats),calibration:null,
      convention:"Up and nose-up positive. Perturbations in SI. Rail inputs at predicted station. Loads and accelerations are preceding-step means. Separate vertical work."}
    if(difference){
      this.roll=assembly(mass,geom,options,dt,rates,true)
      this.report.roll={...rollDesign,rail_arm_m:this.roll.arm,
        convention:"Facing pilot. Positive roll raises right. Crosslevel is right minus left. Roll work separate from heave and pitch."}
      if(options.unilateral){
        this.report.unilateral={stiffness_N_m:rates.rail_N_m/2,damping_Ns_m:rates.rail_Ns_m/2,
          convention:"Compression only. Mean load over preceding step. Endpoint clearance. Crossings interpolated within accepted steps. Return impulse covers the first closing step only.",
          zero_force_steps:0,open_steps:0,reload_s:.005,events:[]}
        this.report.roll.convention="Facing pilot. Positive roll raises right. Crosslevel is right minus left. Combined vertical work in each unit's support report."
      }
      for(const a of this.units){
        const r=a.roll=state(a.u)
        a.stats.roll=r.stats={base_J:0,pitch_J:0,energy_J:0,loss_J:0,residual_J:0,
          peak_residual_J:0,peak_deck_rad:0,peak_wheel_rad:0}
        for(const axle of a.stats.axles){
          axle.left={min_N:null,max_N:null}
          axle.right={min_N:null,max_N:null}
        }
        if(options.unilateral)a.support=new WheelSupports(a,this.system,this.roll,this.report.unilateral,backsolve)
      }
    }
  }
  prepare(){
    const {options,geom,dt:h}=this.system
    for(const a of this.units){
      const {u,roll}=a
      a.station=u.body.distance+h*u.body.v-u.offset
      a.moment=u.transfer*geom.truck_centers_m
      for(let i=0;i<6;i++){
        const x=a.station-geom.offsets_m[i]
        a.next[i]=options.at(x)
        if(roll)roll.next[i]=options.difference(x)
      }
      const stop=solve(this.system,a)
      if(stop)return stop
      if(!roll)continue
      solve(this.roll,roll)
      if(a.support){
        a.support.solve()
        balance(this.system,a)
        balance(this.roll,roll)
        a.support.work()
        continue
      }
      for(let j=0;j<6;j++){
        const N=a.normal[j],D=roll.normal[j]
        if(N<=Math.abs(D)){
          const side=D>0?"left":"right"
          this.report.refused={unit:u.i+1,axle:j+1,side,axle_N:N,wheel_N:(N-Math.abs(D))/2,
            station_m:a.station-geom.offsets_m[j]}
          return "Loss of "+side+" wheel support at unit "+(u.i+1)+" axle "+(j+1)
        }
      }
    }
    return null
  }
  advance(step){
    const {geom,options,dt:h}=this.system
    for(const a of this.units){
      const {v,mid,stats:s,roll}=a
      a.accel=2*(mid[0]-v[0])/h
      a.sumSq+=a.accel**2
      s.rms_mps2=Math.sqrt(a.sumSq/step)
      s.peak_mps2=Math.max(s.peak_mps2,Math.abs(a.accel))
      advanceBlock(this.system,a)
      if(roll){
        advanceBlock(this.roll,roll)
        a.support?.advance(step)
        s.roll.peak_deck_rad=Math.max(s.roll.peak_deck_rad,Math.abs(roll.q[0]))
      }
      for(let j=0;j<6;j++){
        const r=s.axles[j],N=a.normal[j],x=a.station-geom.offsets_m[j]
        if(x>=options.start_m)r.entry_s??=step*h
        if(x>=options.end_m)r.exit_s??=step*h
        extrema(r,N,step*h)
        if(roll){
          const D=roll.normal[j]
          extrema(r.left,a.support?.force[2*j]??(N-D)/2,step*h)
          extrema(r.right,a.support?.force[2*j+1]??(N+D)/2,step*h)
          s.roll.peak_wheel_rad=Math.max(s.roll.peak_wheel_rad,Math.abs(roll.q[3+j]))
        }
      }
    }
  }
  snapshot(i){
    const {q,rail,accel,roll}=this.units[i]
    return {deck_m:q[0],pitch_rad:q[1],acceleration_mps2:accel,
      roll:roll?{deck_rad:roll.q[0],truck_rad:[roll.q[1],roll.q[2]],
        wheel_rad:Array.from(roll.q.subarray(3,9)),crosslevel_m:Array.from(roll.rail.subarray(0,6),d=>2*d)}:undefined,
      truck_m:[q[2],q[4]],truck_rad:[q[3],q[5]],wheel_m:Array.from(q.subarray(6)),rail_m:Array.from(rail.subarray(0,6))}
  }
}

// Add seats at every measured knot or at 25 mm or finer intervals on
// the analytic dip. Retain the corridor vertices and the nominal grade.
function seats(path,origin,input){
  const shape=profile(input),lo=origin+shape.start_m,hi=origin+shape.end_m
  const n=Math.ceil((hi-lo)/.025)
  const added=input.record?input.record.rows.map(r=>origin+r.station_m):
    Array.from({length:n+1},(_,i)=>lo+(hi-lo)*i/n)
  const stations=new Set(path.map(p=>p[0]))
  for(const x of added)if(x<=path.at(-1)[0])stations.add(x)
  return {path:[...stations].sort((a,b)=>a-b).map(x=>[x]),rise:s=>shape.at(s-origin),
    difference:shape.difference?s=>shape.difference(s-origin):undefined}
}
function travel(state,j,pitch,sign=0){
  const t=Math.floor(j/3)
  const roll=state.roll
  return state.truck_m[t]+(1-j%3)*pitch*state.truck_rad[t]-state.wheel_m[j]+
    (roll?sign*rollDesign.primary_arm_m*(roll.truck_rad[t]-roll.wheel_rad[j]):0)
}
function event(axle,key){
  if(!axle.left||key==="entry_s")return axle
  return key==="min_s"?(axle.left.min_N<axle.right.min_N?axle.left:axle.right):
    (axle.left.max_N>axle.right.max_N?axle.left:axle.right)
}
function summary(run){
  const units=run.ride.units,axles=units.flatMap(u=>u.axles)
  const wheels=run.ride.roll?axles.flatMap(a=>[a.left,a.right]):axles
  const support=run.ride.unilateral
  return {reason:run.reason,integrated_s:run.integrated_s,peak_slip_mps:run.peak_slip_mps,
    min_N:Math.min(...wheels.map(a=>a.min_N)),max_N:Math.max(...wheels.map(a=>a.max_N)),
    ...(run.ride.roll?{loads:"individual wheels",peak_roll_rad:Math.max(...units.map(u=>u.roll.peak_wheel_rad)),
      roll_residual_J:Math.max(...units.map(u=>u.roll.peak_residual_J)),reached:axles.filter(a=>a.exit_s!=null).length,
      axles:axles.length}:{}),
    ...(support?{openings:support.events.length,returns:support.events.filter(e=>e.return_s!==null).length,
      missed_50Hz:support.events.filter(e=>!e.sampled_50Hz).length,
      peak_gap_m:support.events.reduce((peak,e)=>Math.max(peak,e.peak_gap_m),0),
      zero_force_steps:support.zero_force_steps,open_steps:support.open_steps,
      combined_peak_residual_J:Math.max(...units.map(u=>u.support.peak_residual_J))}:{}),
    lead_rms_mps2:units[0].rms_mps2,peak_residual_J:Math.max(...units.map(u=>u.peak_residual_J))}
}
function comparison(run,simulate){
  if(run.ride.unilateral){
    const active=summary(run)
    const control=simulate({...run.input,ride:{...run.input.ride,unilateral:false}})
    const bilateral={...summary(control),refused:control.ride.refused??null}
    const reason=active.reason||bilateral.reason||(!active.reached||!bilateral.reached?"No axle completed the input":null)
    const delta=reason?null:Object.fromEntries(
      ["min_N","max_N","peak_roll_rad","lead_rms_mps2","peak_slip_mps"].map(k=>[k,active[k]-bilateral[k]]))
    return {active,bilateral,reason,selected_minus_bilateral:delta}
  }
  if(run.ride.roll){
    const input=run.input.ride,{record}=input
    const control=record?{...input,record:{...record,rows:record.rows.map(({station_m,left_mm,right_mm})=>{
      const h=(left_mm+right_mm)/2
      return {station_m,left_mm:h,right_mm:h}
    })}}:{...input,side:"mean"}
    const active=summary(run),mean=summary(simulate({...run.input,ride:control}))
    const reason=active.reason||mean.reason||(!active.reached||!mean.reached?"No axle completed the input":null)
    const delta=reason?null:Object.fromEntries(
      ["min_N","max_N","peak_roll_rad","lead_rms_mps2","peak_slip_mps"].map(k=>[k,active[k]-mean[k]]))
    return {active,mean,reason,selected_minus_mean:delta}
  }
  const reference={...run.input,ride:{damping:run.ride.shape.damping,depth_mm:0}}
  const active=summary(run),flat=summary(simulate(reference))
  const delta=active.reason||flat.reason?null:Object.fromEntries(
    ["min_N","max_N","lead_rms_mps2","peak_slip_mps"].map(k=>[k,active[k]-flat[k]]))
  return {active,flat,selected_minus_flat:delta}
}
function windowAt(run,index,replay,time,reloadEvent){
  const unit=Math.floor(index/6),axle=index%6
  let reload
  if(reloadEvent){
    const {side,return_step,return_s,reload_Ns}=reloadEvent
    if(!run.ride.unilateral?.events.includes(reloadEvent)||!return_step||
      unit+1!==reloadEvent.unit||axle+1!==reloadEvent.axle)throw Error("Select a return on this wheelset")
    time=return_step*run.input.dt_s
    reload={side,return_step,return_s,end_s:return_s+run.ride.unilateral.reload_s,reload_Ns,samples:[]}
  }
  const min_s=time??event(run.ride.units[unit].axles[axle],"min_s").min_s,dt=run.input.dt_s
  if(!Number.isFinite(min_s)||min_s<dt||min_s>run.integrated_s)throw RangeError("Outside accepted history")
  const center=Math.round(min_s/dt),width=Math.round((reload ? .01 : .1)/dt),rows=[]
  let step=0
  replay(({wheels,ride,r,wheelPair})=>{
    if(Math.abs(++step-center)>width)return
    const w=wheels[index]
    if(reload){
      const pulse=ride.units[unit].support.reading[2*axle+(reload.side==="right"?1:0)]
      if(pulse?.return_step===reload.return_step)reload.samples.push(pulse)
    }
    rows.push({seconds:step*dt,normal_N:w.normal,contact_N:w.f,angle_rad:w.angle,pair:wheelPair(w),
      distance_m:w.unit.body.distance,slip_mps:w.omega*r-w.unit.body.v,state:ride.snapshot(unit)})
  })
  if(step!==run.steps||!rows.length)throw Error("Incomplete vertical replay")
  if(reload&&(!reload.samples.length||reload.reload_Ns!==null&&reload.samples.at(-1).total_Ns!==reload.reload_Ns))
    throw Error("Incomplete reload replay")
  return {unit:unit+1,axle:axle+1,dt_s:dt,center_s:center*dt,rows,...(reload?{reload}:{})}
}

// Compare paired mean vertical acceleration and axle load over the
// instrument's actual exposure windows. No shifting or scale fitting.
function compareRide(run,record,replay){
  const {unit,axle,unit_id,source,rows,profile_id}=record
  const id=run.input.ride?.record?.profile_id
  const split=record.schema==="frr.crosslevel-observations/v1"
  if(split&&(!run.ride?.roll||record.facing!=="pilot"))
    throw Error("Match two rails looking toward the pilot")
  if(!run.ride||!id||profile_id!==id||record.time_zero!=="command"||record.positive!=="up"||
    (!split&&record.schema!=="frr.ride-observations/v1")||![source,unit_id].every(v=>typeof v==="string"&&v.trim())||
    !Number.isInteger(unit)||!Number.isInteger(axle)||unit<1||unit>run.train.engines||axle<1||axle>6||
    run.ride.units[unit-1].slot!==record.slot||!Array.isArray(rows)||rows.length<2||rows.length>10000)
    throw Error("Match the local profile, unit, slot, axle, time and sign")
  let end=0
  const bins=rows.map(row=>{
    const {start_s:a,end_s:b,normal_N,deck_mps2}=row??{}
    const {left_N,right_N}=row??{}
    const valid=split?[left_N,right_N].every(x=>Number.isFinite(x)&&(run.ride.unilateral?x>=0:x>0)):
      Number.isFinite(normal_N)&&normal_N>0&&Number.isFinite(deck_mps2)
    if(![a,b].every(Number.isFinite)||!valid||a<end||
        b-a<run.input.dt_s-1e-14||b>run.integrated_s)
      throw RangeError("Check paired load windows against accepted time")
    end=b
    if(split)return {start_s:a,end_s:b,left_N,right_N,modeled_left_N:0,modeled_right_N:0}
    return {start_s:a,end_s:b,normal_N,deck_mps2,modeled_N:0,modeled_mps2:0}
  })
  let step=0,i=0
  replay(({ride,dt})=>{
    const left=step*dt,right=++step*dt,u=ride.units[unit-1]
    while(i<bins.length&&bins[i].start_s<right){
      const b=bins[i],weight=(Math.min(right,b.end_s)-Math.max(left,b.start_s))/(b.end_s-b.start_s)
      if(split){
        const N=u.normal[axle-1],D=u.roll.normal[axle-1]
        b.modeled_left_N+=weight*(u.support?.force[2*axle-2]??(N-D)/2)
        b.modeled_right_N+=weight*(u.support?.force[2*axle-1]??(N+D)/2)
      }else{
        b.modeled_N+=weight*u.normal[axle-1]
        b.modeled_mps2+=weight*u.accel
      }
      if(right<b.end_s)break
      i++
    }
  })
  if(step!==run.steps||i!==bins.length)throw Error("Incomplete suspension replay")
  function errors(name,difference){
    let duration=0,sum=0,sq=0,peak=0
    for(const row of bins){
      const span=row.end_s-row.start_s,e=difference(row)
      duration+=span
      sum+=span*e
      sq+=span*e*e
      peak=Math.max(peak,Math.abs(e))
    }
    if(!Number.isFinite(sq/duration))throw RangeError("Invalid suspension residual")
    return {name,bias:sum/duration,rmse:Math.sqrt(sq/duration),max_abs:peak}
  }
  if(split)return {unit_id,source,profile_id,unit,slot:record.slot,axle,count:bins.length,rows:bins,
    convention:"Model minus observation, duration weighted. Looking toward pilot. Difference is right minus left.",
    residuals:[errors("Left · N",r=>r.modeled_left_N-r.left_N),errors("Right · N",r=>r.modeled_right_N-r.right_N),
      errors("Difference · N",r=>r.modeled_right_N-r.modeled_left_N-(r.right_N-r.left_N))],independent_validation:null}
  return {unit_id,source,profile_id,unit,slot:record.slot,axle,count:bins.length,rows:bins,
    convention:"Model minus observation, duration weighted. Deck center perturbation, paired wheel load.",
    residuals:[errors("Axle · N",r=>r.modeled_N-r.normal_N),
      errors("Deck · m/s²",r=>r.modeled_mps2-r.deck_mps2)],independent_validation:null}
}
module.exports={Suspension,profile,seats,validate,design,travel,event,comparison,windowAt,compareRide}
