// BDX-0095. SI tangent-plane perturbations about the loaded equilibrium.
// All rates and mass partitions are hypothetical, per pair of rail seats.
const design=Object.freeze({
  wheelset_kg:2200,truck_kg:10000,truck_gyration_m:1.55,deck_gyration_m:6,
  secondary_N_m:10e6,secondary_Ns_m:320000,primary_N_m:4e6,primary_Ns_m:50000,
  rail_N_m:125e6,rail_Ns_m:120000
})
const reference={revision:"3a6c13fcd1b31f35d2f444b438afc06511c7da7d",
  model:"fs-time/galpha.rs · rho_inf=1 · linear midpoint velocity reduction"}
function validate(record){
  const {schema,source,profile_id,datum,positive,rows}=record??{}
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
    Object.keys(input).some(k=>!["record","length_m","depth_mm","damping"].includes(k)))
    throw Error("Invalid suspension inputs")
  const {record,damping=1,depth_mm=5,length_m=1.8}=input
  if(![damping,depth_mm,length_m].every(Number.isFinite)||damping<.5||damping>2||
    Math.abs(depth_mm)>10||length_m<.6||length_m>6)throw RangeError("Check suspension limits")
  if(record!==undefined){
    if(input.depth_mm!==undefined||input.length_m!==undefined)throw Error("Select one rail profile")
    const {rows}=validate(record)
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
  return {damping,start_m:18,end_m:18+length_m,depth_mm,length_m,
    description:"Hypothetical raised-cosine dip · positive depth down",
    at:x=>x<=18||x>=18+length_m?0:-.001*depth_mm*Math.sin(Math.PI*(x-18)/length_m)**2}
}

const vector=()=>new Float64Array(12)
// q = [body y, pitch, front y, pitch, rear y, pitch, six wheel y].
// +x toward pilot, +y up, positive pitch raises the nose. Each link has
// extension Bq - y where y is zero except for moving rail foundations.
function assembly(mass,geom,options,dt){
  const d=design,deck=mass-2*d.truck_kg-6*d.wheelset_kg
  if(!(deck>0))throw RangeError("Invalid suspension mass")
  const M=[deck,deck*d.deck_gyration_m**2]
  for(let i=0;i<2;i++)M.push(d.truck_kg,d.truck_kg*d.truck_gyration_m**2)
  for(let i=0;i<6;i++)M.push(d.wheelset_kg)
  const links=[],L=M.map((m,i)=>{const row=vector();row[i]=m;return row})
  function link(type,B,axle=-1){
    const k=d[type+"_N_m"],c=d[type+"_Ns_m"]*(type==="rail"?1:options.damping)
    links.push({k,c,B,axle})
    for(const [i,x] of B)for(const [j,y] of B)L[i][j]+=x*y*(dt*c/2+dt*dt*k/4)
  }
  for(let j=0;j<2;j++){
    const t=2+2*j
    link("secondary",[[0,1],[1,(.5-j)*geom.truck_centers_m],[t,-1]])
    for(let i=0;i<3;i++){
      const a=3*j+i
      link("primary",[[t,1],[t+1,(1-i)*geom.pitch_m],[6+a,-1]])
      link("rail",[[6+a,1]],a)
    }
  }
  // Cholesky of M + h C/2 + h² K/4 shared by all powered units.
  for(let i=0;i<12;i++)for(let j=0;j<=i;j++){
    let v=L[i][j]
    for(let k=0;k<j;k++)v-=L[i][k]*L[j][k]
    L[i][j]=i===j?Math.sqrt(v):v/L[j][j]
  }
  return {M,links,L,geom,options,dt}
}
function state(u){
  const axles=Array.from({length:6},()=>({min_N:null,max_N:null,entry_s:null,exit_s:null}))
  const stats={unit:u.i+1,slot:u.slot+1,axles,base_J:0,pitch_J:0,loss_J:0,energy_J:0,
    peak_residual_J:0,residual_J:0,rms_mps2:null,peak_mps2:0}
  return {u,stats,q:vector(),v:vector(),mid:vector(),rail:vector(),next:vector(),normal:vector(),
    extensions:[],accel:0,sumSq:0,station:0}
}
class Suspension{
  constructor(units,mass,geom,input,dt){
    const options=profile(input)
    this.system=assembly(mass,geom,options,dt)
    this.units=units.map(state)
    const {at,...shape}=options
    this.report={reference,design,shape,units:this.units.map(x=>x.stats),calibration:null,
      convention:"Up and nose-up positive. Perturbations in SI. Rail inputs at predicted station. Loads and accelerations are preceding-step means. Separate vertical work."}
  }
  prepare(){
    const {M,L,links,options,geom,dt:h}=this.system
    for(const a of this.units){
      const {u,v,q,mid,rail,next,normal,extensions}=a
      a.station=u.body.distance+h*u.body.v-u.offset
      a.moment=u.transfer*geom.truck_centers_m
      for(let i=0;i<6;i++)next[i]=options.at(a.station-geom.offsets_m[i])
      for(let i=0;i<12;i++)mid[i]=M[i]*v[i]
      mid[1]+=h*.5*a.moment
      let n=0
      for(const {k,c,B,axle:j} of links){
        let e=j>=0?-rail[j]:0
        for(const [i,b] of B)e+=q[i]*b
        extensions[n++]=e
        const dy=j>=0?next[j]-rail[j]:0
        const impulse=.5*(h*k*(e-dy*.5)-c*dy)
        for(const [i,b] of B)mid[i]-=b*impulse
      }
      for(let i=0;i<12;i++){
        for(let j=0;j<i;j++)mid[i]-=L[i][j]*mid[j]
        mid[i]/=L[i][i]
      }
      for(let i=11;i>=0;i--){
        for(let j=i+1;j<12;j++)mid[i]-=L[j][i]*mid[j]
        mid[i]/=L[i][i]
      }
      a.loss=0
      a.work=0
      a.elastic=0
      n=0
      for(const {k,c,B,axle:j} of links){
        const dy=j>=0?next[j]-rail[j]:0
        let rate=-dy/h
        for(const [i,b] of B)rate+=mid[i]*b
        const e=extensions[n++]
        a.loss+=h*c*rate**2
        a.elastic+=.5*k*(e+h*rate)**2
        if(j>=0){
          const delta=-k*(e+.5*h*rate)-c*rate
          normal[j]=u.normal/6+delta
          if(!Number.isFinite(normal[j]))throw RangeError("Invalid support load")
          if(normal[j]<=0)return "Loss of support at unit "+(u.i+1)+" axle "+(j+1)
          a.work+=delta*dy
        }
      }
    }
    return null
  }
  advance(step){
    const {M,geom,options,dt:h}=this.system
    for(const a of this.units){
      const {q,v,mid,stats:s}=a
      a.accel=2*(mid[0]-v[0])/h
      a.sumSq+=a.accel**2
      s.rms_mps2=Math.sqrt(a.sumSq/step)
      s.peak_mps2=Math.max(s.peak_mps2,Math.abs(a.accel))
      s.energy_J=a.elastic
      for(let i=0;i<12;i++){
        q[i]+=h*mid[i]
        v[i]=2*mid[i]-v[i]
        s.energy_J+=.5*M[i]*v[i]**2
      }
      s.loss_J+=a.loss
      s.pitch_J+=a.moment*h*mid[1]
      s.base_J+=a.work
      s.residual_J=s.base_J+s.pitch_J-s.energy_J-s.loss_J
      s.peak_residual_J=Math.max(s.peak_residual_J,Math.abs(s.residual_J))
      a.rail.set(a.next)
      for(let j=0;j<6;j++){
        const r=s.axles[j],N=a.normal[j],x=a.station-geom.offsets_m[j]
        if(x>=options.start_m)r.entry_s??=step*h
        if(x>=options.end_m)r.exit_s??=step*h
        if(r.min_N===null||N<r.min_N){r.min_N=N;r.min_s=step*h}
        if(r.max_N===null||N>r.max_N){r.max_N=N;r.max_s=step*h}
      }
    }
  }
  snapshot(i){
    const {q,rail,accel}=this.units[i]
    return {deck_m:q[0],pitch_rad:q[1],acceleration_mps2:accel,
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
  return {path:[...stations].sort((a,b)=>a-b).map(x=>[x]),rise:s=>shape.at(s-origin)}
}
function travel(state,j,pitch){
  const t=Math.floor(j/3)
  return state.truck_m[t]+(1-j%3)*pitch*state.truck_rad[t]-state.wheel_m[j]
}
function summary(run){
  const units=run.ride.units,axles=units.flatMap(u=>u.axles)
  return {reason:run.reason,integrated_s:run.integrated_s,peak_slip_mps:run.peak_slip_mps,
    min_N:Math.min(...axles.map(a=>a.min_N)),max_N:Math.max(...axles.map(a=>a.max_N)),
    lead_rms_mps2:units[0].rms_mps2,peak_residual_J:Math.max(...units.map(u=>u.peak_residual_J))}
}
function comparison(run,simulate){
  const reference={...run.input,ride:{damping:run.ride.shape.damping,depth_mm:0}}
  const active=summary(run),flat=summary(simulate(reference))
  const delta=active.reason||flat.reason?null:Object.fromEntries(
    ["min_N","max_N","lead_rms_mps2","peak_slip_mps"].map(k=>[k,active[k]-flat[k]]))
  return {active,flat,selected_minus_flat:delta}
}
function windowAt(run,index,replay,time){
  const unit=Math.floor(index/6),axle=index%6
  const min_s=time??run.ride.units[unit].axles[axle].min_s,dt=run.input.dt_s
  if(!Number.isFinite(min_s)||min_s<dt||min_s>run.integrated_s)throw RangeError("Outside accepted history")
  const center=Math.round(min_s/dt),width=Math.round(.1/dt),rows=[]
  let step=0
  replay(({wheels,ride,r})=>{
    if(Math.abs(++step-center)>width)return
    const w=wheels[index]
    rows.push({seconds:step*dt,normal_N:w.normal,contact_N:w.f,angle_rad:w.angle,
      distance_m:w.unit.body.distance,slip_mps:w.omega*r-w.unit.body.v,state:ride.snapshot(unit)})
  })
  if(step!==run.steps||!rows.length)throw Error("Incomplete vertical replay")
  return {unit:unit+1,axle:axle+1,dt_s:dt,center_s:center*dt,rows}
}

// Compare paired mean vertical acceleration and axle load over the
// instrument's actual exposure windows. No shifting or scale fitting.
function compareRide(run,record,replay){
  const {unit,axle,unit_id,source,rows,profile_id}=record
  const id=run.input.ride?.record?.profile_id
  if(!run.ride||!id||profile_id!==id||record.time_zero!=="command"||record.positive!=="up"||
    record.schema!=="frr.ride-observations/v1"||![source,unit_id].every(v=>typeof v==="string"&&v.trim())||
    !Number.isInteger(unit)||!Number.isInteger(axle)||unit<1||unit>run.train.engines||axle<1||axle>6||
    run.ride.units[unit-1].slot!==record.slot||!Array.isArray(rows)||rows.length<2||rows.length>10000)
    throw Error("Match the local profile, unit, slot, axle, time and sign")
  let end=0
  const bins=rows.map(row=>{
    const {start_s:a,end_s:b,normal_N,deck_mps2}=row??{}
    if(![a,b,normal_N,deck_mps2].every(Number.isFinite)||normal_N<=0||a<end||
        b-a<run.input.dt_s-1e-14||b>run.integrated_s)
      throw RangeError("Check paired deck and load windows against accepted time")
    end=b
    return {start_s:a,end_s:b,normal_N,deck_mps2,modeled_N:0,modeled_mps2:0}
  })
  let step=0,i=0
  replay(({ride,dt})=>{
    const left=step*dt,right=++step*dt,u=ride.units[unit-1]
    while(i<bins.length&&bins[i].start_s<right){
      const b=bins[i],weight=(Math.min(right,b.end_s)-Math.max(left,b.start_s))/(b.end_s-b.start_s)
      b.modeled_N+=weight*u.normal[axle-1]
      b.modeled_mps2+=weight*u.accel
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
  return {unit_id,source,profile_id,unit,slot:record.slot,axle,count:bins.length,rows:bins,
    convention:"Model minus observation, duration weighted. Deck center perturbation, paired wheel load.",
    residuals:[errors("Axle · N",r=>r.modeled_N-r.normal_N),
      errors("Deck · m/s²",r=>r.modeled_mps2-r.deck_mps2)],independent_validation:null}
}
module.exports={Suspension,profile,seats,validate,design,travel,comparison,windowAt,compareRide}
