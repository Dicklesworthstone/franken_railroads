// BDX-0088. Longitudinal, fixed tangent frame. SI except labeled inputs.
// Geometry and effective properties belong to a composite configuration.
const {work,forces,pound}=require("./traction.js")
const reference=require("./contact.json")
const {Drive,state}=require("./drivetrain.js")
const {Suspension}=require("./suspension.js")
const {Chain}=require("./coupling.js")
const {AirLine}=require("./brakes.js")
const {FreightWheels}=require("./freight_wheels.js")
const {arrange,edition}=require("./formation.js")

// CN 3048. Pixel X of five visible journal centres, rear to front, on
// the original 4288 x 2848 image. The forwardmost journal is obscured.
// Equal axle pitch and straight, coplanar trucks are hypotheses. Fit a
// perspective line through 0,2,p,p+1 pitches. Hold out journal 1.
const photo={
  url:"https://commons.wikimedia.org/wiki/File:Brampton_ON_CN-3048_GE-ET44AC_2022-02-16.jpg",
  sha256:"c6b91259af1f0d4fee92dcfd0f6b9a7aa47325d90b07ce3f461b161c7a4455e7",
  x_px:[1890,1961,2039,2575,2716],perturbation_px:3
}
function rectify([a,held,b,c,d]){
  if(!(a<held&&held<b&&b<c&&c<d))throw RangeError("Bad journal order")
  const excess=(b-a)*(d-c)/((c-b)*(d-a))
  const p=(1+Math.sqrt(9+8/excess))/2
  const t=(p*(b-a)/2-(c-a))/(p*(c-b))
  return {p,residual_px:a+(b-a)*(.5+t)/(1+t)-held}
}
function geometry(engine){
  const {truck_base_m:base,wheel_m:diameter,gauge_m:gauge,pulling_m:length}=engine
  const fit=rectify(photo.x_px),spacing=fit.p*base/2
  const extremes=Array.from({length:32},(_,mask)=>rectify(photo.x_px.map((x,i)=>
    x+(mask&(1<<i)?1:-1)*photo.perturbation_px)).p*base/2)
  if(![base,diameter,gauge,length].every(x=>Number.isFinite(x)&&x>0)||
    !(base>2*diameter&&spacing>base+diameter&&spacing+base+diameter<length))
    throw RangeError("Inconsistent locomotive geometry")
  return {truck_centers_m:spacing,pitch_m:base/2,radius_m:diameter/2,gauge_m:gauge,
    // Index 0 is the leading wheelset, positive offsets point back from the pilot.
    offsets_m:[-1,1].flatMap(t=>[-1,0,1].map(i=>(length+t*spacing+i*base)/2)),
    interpretation:"Photo estimate assuming equal pitches and symmetric end overhang",
    photo,held_out_residual_px:fit.residual_px,landmark_range_m:[Math.min(...extremes),Math.max(...extremes)]}
}

const {hard,limits}=reference
if(!(0<hard&&hard<1&&limits[0]>0&&limits[1]>1&&
    Math.abs((1-hard)*limits[0]+hard*limits[1]-1)<1e-10))
  throw Error("Invalid FrankenSim reduction")
const clip=(x,r)=>Math.max(-r,Math.min(r,x))

// Longitudinal specialization of fs-tribo. The wheel drives with positive
// rim overspeed. The reference uses the opposite, surface-relative velocity.
// a and b are recoverable displacements in m. k is the combined stiffness
// of two symmetric contacts on a wheelset, cap = mu times total axle load.
function contact(a,b,dx,k,cap){
  const u=clip(a+dx,limits[0]*cap/k),v=clip(b+dx,limits[1]*cap/k)
  const f=k*(1-hard)*u,g=k*hard*v
  return {a:u,b:v,force:f+g,stored:.5*(f*u+g*v),
    heat:f*(a+dx-u)+g*(b+dx-v),
    numerical:.5*k*((1-hard)*(u-a)**2+hard*(v-b)**2)}
}

// Solve each wheel's angular momentum simultaneously with the body.
// At the interval midpoint dx = free slip - beta * contact force.
// This is monotone, piecewise linear with four breakpoints. The derivative
// returned here includes wheel inertia for the scalar body velocity solve.
function reaction(w,mid,dt,beta,k){
  const free=dt*(w.free-mid)
  let x=free
  // With two rails sum both tangent stiffnesses before applying the one
  // angular inertia. Each patch keeps its own return map and memory.
  const count=w.pair?2:1
  for(let i=0;i<12;i++){
    let force=0,slope=0
    for(let j=0;j<count;j++){
      const p=w.pair?w.pair[j]:w,a=p.oldA+x,b=p.oldB+x
      force+=k/count*((1-hard)*clip(a,p.lo)+hard*clip(b,p.hi))
      slope+=k/count*((Math.abs(a)<p.lo?1-hard:0)+(Math.abs(b)<p.hi?hard:0))
    }
    const error=x+beta*force-free
    if(Math.abs(error)<1e-14){
      w.dx=x
      w.f=force
      return dt*slope/(1+beta*slope)
    }
    x-=error/(1+beta*slope)
  }
  throw Error("Unresolved contact impulse")
}

function preparePatch(p,k,retain){
  const cap=p.normal*p.mu
  p.lo=limits[0]*cap/k
  p.hi=limits[1]*cap/k
  p.oldA=p.a*retain
  p.oldB=p.b*retain
  p.release=p.stored*(1-retain**2)
}
function commitPatch(p,dx,k,ledger){
  if(p.normal===0){
    // The sheared material leaves when support vanishes. Record its
    // remaining energy once, separately from rolling renewal and heat.
    ledger.separation_J+=p.stored
    p.a=p.b=p.stored=0
    return 0
  }
  const step=contact(p.oldA,p.oldB,dx,k,p.mu*p.normal)
  ledger.renewal_J+=p.release
  ledger.heat_J+=step.heat
  ledger.numerical_J+=step.numerical
  p.heat+=step.heat
  if(p.gap>0){
    // With a coarse step and weak damping, the compressed portion can
    // carry impulse even though the endpoint is already clear.
    ledger.separation_J+=step.stored
    p.a=p.b=p.stored=0
  }else{
    ledger.stored_J+=step.stored
    p.a=step.a
    p.b=step.b
    p.stored=step.stored
  }
  return step.force
}
function wheelPair(w){
  if(!w.pair)return
  const sample=p=>({normal_N:p.normal,contact_N:p.f,heat_J:p.heat,mu:p.mu,
    ...(p.gap===undefined?{}:{gap_m:p.gap,compression_m:p.compression,stored_J:p.stored})})
  return {left:sample(w.pair[0]),right:sample(w.pair[1])}
}

// Unmeasured hypotheses. Inertia is reflected to the wheel axle. The gear
// tooth ratio and wheel diameter are from the secondary configuration only.
const design={gear:83/20,wheelset_kg_m2:540,rotor_kg_m2:14,drive_lag_s:.35,
  release_s:.045,slip_target_mps:.12,cg_height_m:1.9,drawbar_height_m:.9,
  brake_fade_mps:4,brake_power_W:3000000,patch_length_m:.016,patch_N_m:3e8}
const defaults={command:1,mu:.34,patch_mu:.09,patch_start_m:18,patch_length_m:26,
  control:true,duration_s:12,dt_s:.00025}
// Bounds for what-if studies, not measured parameter intervals.
const adjustable={drive_lag_s:[.1,1],wheelset_kg_m2:[300,900],brake_power_W:[1500000,4000000]}

function index(rows,x){
  let a=0,b=rows.length
  while(b-a>1){
    const m=(a+b)>>1
    if(rows[m][0]<=x)a=m
    else b=m
  }
  return a
}

// Free roll is the initial condition. Use the same distributed resistance
// intervals as the corridor model. Stop at the domain boundary, never apply
// a hidden holding force to force completion of a maneuver.
function simulate(route,base,engine,model,p,origin,options={},audit){
  return integrate(route,base,engine,model,p,origin,options,audit)
}

function integrate(route,base,engine,model,p,origin,options,audit,formation){
  const input={...defaults,...options}
  const {command,mu,patch_mu,patch_start_m,patch_length_m,control,duration_s,dt_s:dt}=input
  const geom=geometry(engine),r=geom.radius_m
  const assumptions={...design}
  for(const [key,value] of Object.entries(input.overrides??{})){
    const bounds=key==="truck_centers_m"?geom.landmark_range_m:adjustable[key]
    if(!Array.isArray(bounds)||!Number.isFinite(value)||value<bounds[0]||value>bounds[1])
      throw RangeError("Invalid assumption "+key)
    if(key==="truck_centers_m"){
      geom.photo_estimate_m=geom.truck_centers_m
      geom.offsets_m=geom.offsets_m.map((x,i)=>x+(i<3?-1:1)*(value-geom.truck_centers_m)/2)
      geom.truck_centers_m=value
      geom.interpretation="User-specified spacing, symmetric overhang and equal axle pitch"
    }else assumptions[key]=value
  }
  const {mass,length}=work(engine,model,{...p,grade:0})
  if(![command,mu,patch_mu,patch_start_m,patch_length_m,duration_s,origin].every(Number.isFinite)||
    Math.abs(command)>1||Math.min(mu,patch_mu)<=0||Math.max(mu,patch_mu)>.6||
    patch_length_m<0||patch_start_m<0||typeof control!=="boolean"||
    !(duration_s>=1&&duration_s<=(formation?46:30)&&Number.isInteger(duration_s))||
    ![.001,.0005,.00025,.000125].includes(dt)||origin<length||origin>=route.end||
    base.start!==length||base.at(origin).mass!==mass)throw RangeError("Invalid axle experiment")
  const {gear,wheelset_kg_m2,rotor_kg_m2,drive_lag_s,release_s,slip_target_mps,
    cg_height_m,drawbar_height_m,brake_fade_mps,brake_power_W}=assumptions
  const locked=input.locked_drive===true
  if(locked&&(!input.coupling||input.drive!=null||formation))throw RangeError("Invalid locked reference")
  const reflected=wheelset_kg_m2+rotor_kg_m2*gear**2
  const inertia=input.drive==null?reflected:wheelset_kg_m2
  const beta=.5*dt**2*r*r/inertia,k=2*design.patch_N_m
  const motorLimit=engine.continuous_kn*1000*r/6,brakeLimit=engine.brake_kn*1000*r/6
  const power=engine.kw*1000/6,locoMass=engine.nominal_lb*pound
  if(![power,motorLimit,brakeLimit,locoMass].every(x=>Number.isFinite(x)&&x>0))
    throw RangeError("Incomplete locomotive limits")
  let v=p.mph*.44704,s=origin,accel=0,force=0,steps=0,peakSlip=0
  const {order,units,target}=arrange(engine,model,p,input,formation)
  const chain=input.coupling==null?null:new Chain(input.coupling,units,order,p,mass,origin,route.grades)
  if(input.air!=null&&(!chain||formation))throw RangeError("Service brakes require individual motion and a design trial")
  const air=input.air==null?null:new AirLine(order,input.air,dt)
  const freight=input.freight==null?null:new FreightWheels(order,chain,air,model,input,design,reaction,contact)
  const wheels=units.flatMap(unit=>geom.offsets_m.map((offset,axle)=>({
    unit,axle,offset:unit.offset+offset,omega:v/r,angle:0,
    a:0,b:0,stored:0,heat:0,f:0,torque:0
  })))
  if(input.drive!=null&&(!chain||formation))throw RangeError("Drive requires individual motion and a design trial")
  if(input.ride!=null&&(!chain||formation))throw RangeError("Suspension requires individual motion and a design trial")
  const ride=input.ride==null?null:new Suspension(units,locoMass,geom,input.ride,dt)
  if(input.patch_side!==undefined&&(!ride?.roll||!["both","left","right"].includes(input.patch_side)))
    throw RangeError("Patch side requires two-rail suspension")
  if(ride?.roll)for(const w of wheels)w.pair=[-1,1].map(sign=>({sign,a:0,b:0,stored:0,heat:0,f:0}))
  const drive=input.drive==null?null:new Drive(input.drive,wheels,assumptions,dt,reaction,r,beta,k)
  const ledger={drive_J:0,brake_J:0,external_J:0,heat_J:0,numerical_J:0,
    renewal_J:0,stored_J:0,kinetic_change_J:0,residual_J:0}
  if(chain)Object.assign(ledger,{gear_stored_J:0,gear_loss_J:0})
  if(drive)Object.assign(ledger,{drive_stored_J:0,drive_loss_J:0})
  if(ride?.report.unilateral)ledger.separation_J=0
  if(air)ledger.air_brake_J=0
  if(freight)Object.assign(ledger,{freight_heat_J:0,freight_numerical_J:0,freight_stored_J:0,freight_renewal_J:0})
  function kinetic(speed){
    return (chain?chain.kinetic():.5*mass*speed**2)+wheels.reduce((e,w)=>e+.5*inertia*w.omega**2+
      (drive?.J??0)*(w.drive?.u??0)**2*.5,0)+(freight?.kinetic()??0)
  }
  const initial=kinetic(v),frames=[],stride=Math.round(.02/dt)
  function sample(){
    frames.push({seconds:steps*dt,station_m:s,speed_mps:v,force_N:force,
      acceleration_mps2:steps?accel:null,axles:wheels.map(w=>({
        angle_rad:w.angle,omega_rad_s:w.omega,motor_rpm:(w.drive?.u??w.omega)*gear*30/Math.PI,
        drive:drive?state(w):undefined,pair:wheelPair(w),
        axle_Nm:locked?(w.shaft??0):w.torque,normal_N:w.normal,contact_N:w.f,mu:w.mu,
        slip_mps:w.omega*r-(w.unit.body?.v??v),heat_J:w.heat
      })),...ledger,vehicles:chain?.sample(),air:air?.sample(steps*dt),freight:freight?.sample(),
      ride:ride?.units.map((a,i)=>ride.snapshot(i)),
      units:units.map(u=>({command:u.command,rail_N:u.pull,speed_mps:u.body?.v??v,
        draw_N:u.body?.draw??null}))})
  }
  function prepare(initial=false){
    freight?.prepare(origin,route.grades,index)
    for(const u of units){
      const x=(u.body?origin+u.body.distance:s)-u.offset-engine.pulling_m/2
      u.command=target(u,steps)
      const grade=route.grades[index(route.grades,x)][1]
      const load=forces(locoMass,grade,p.rolling)
      u.normal=locoMass*9.80665/Math.hypot(1,grade)
      // Previous-interval quasi-static pitch moment around the CG. The
      // rearward force transmitted through couplers acts at drawbar height.
      const draw=u.body?.draw??(u.pull-load.gravity-load.resistance-locoMass*accel)
      u.transfer=(u.pull*cg_height_m-draw*(cg_height_m-drawbar_height_m))/geom.truck_centers_m
    }
    if(ride&&!initial){
      const stop=ride.prepare()
      if(stop)return stop
    }
    // Dynamic loads already include the delayed traction moment.
    for(const w of wheels){
      w.normal=ride?(initial?w.unit.normal/6:ride.units[w.unit.i].normal[w.axle]):
        (w.unit.normal/2+(w.axle<3?-1:1)*w.unit.transfer)/3
      const support=ride?.units[w.unit.i].support
      if(!(w.normal>0)&&!(support&&w.normal===0))throw RangeError("Unloaded truck")
      const relative=(w.unit.body?.distance??(s-origin))-w.offset
      const speed=w.unit.body?.v??v
      w.mu=relative>=patch_start_m&&relative<patch_start_m+patch_length_m?patch_mu:mu
      let cap=w.normal*w.mu
      // Rolling continually replaces material in a patch. Its exit energy
      // is tracked separately. No claim that all of it becomes heat.
      const retain=Math.exp(-speed*dt/design.patch_length_m)
      if(w.pair){
        const diff=initial?0:ride.units[w.unit.i].roll.normal[w.axle]
        cap=0
        for(const p of w.pair){
          if(support){
            const j=2*w.axle+(p.sign>0?1:0)
            const x=initial?w.normal/(2*support.report.stiffness_N_m):support.next[j]
            p.normal=initial?w.normal/2:support.force[j]
            p.gap=Math.max(0,-x)
            p.compression=Math.max(0,x)
          }else p.normal=(w.normal+p.sign*diff)/2
          p.mu=input.patch_side===(p.sign>0?"left":"right")?mu:w.mu
          cap+=p.normal*p.mu
          preparePatch(p,k/2,p.normal===0?0:retain)
        }
        w.mu=w.normal===0?null:cap/w.normal
      }else preparePatch(w,k,retain)
      const rim=w.omega*r
      const command=w.unit.command
      const braking=command<0
      const target=command*(braking?brakeLimit*Math.min(1,Math.max(0,rim/brake_fade_mps)):motorLimit)
      const over=control?Math.max(0,Math.sign(command)*(rim-speed)-slip_target_mps):0
      const requested=target/(1+over*12)
      const lag=over>0?release_s:drive_lag_s
      const before=w.drive?.command??w.torque
      const motor=before+(requested-before)*(-Math.expm1(-dt/lag))
      if(drive||locked){
        // Bound the electric effort by its actual sign during reversals.
        const d=w.drive??w
        d.watts=motor<0?brake_power_W/6:power
        const fade=Math.max(0,(w.drive?.u??w.omega)*r/brake_fade_mps)
        d.request=motor<0?Math.max(motor,-brakeLimit*Math.min(1,fade)):Math.min(motor,motorLimit)
        w.candidate=w.torque
        continue
      }
      // Reserve sufficient shaft speed for even the largest opposing contact
      // impulse. Limit on actual wheel speed, including during gross slide.
      const maxOmega=Math.abs(w.omega)+dt*(Math.abs(motor)+cap*r)/inertia
      const bound=braking?Math.min(brake_power_W/6/maxOmega,
        brakeLimit*Math.max(0,rim/brake_fade_mps)):power/maxOmega
      w.candidate=clip(motor,bound)
      w.free=r*(w.omega+dt*w.candidate/(2*inertia))
    }
  }

  function coupledContact(){
    freight?.solve()
    force=0
    for(const w of wheels){
      const body=w.unit.body
      if(drive)drive.solve(w,body.mid)
      else if(locked){
        let M=w.request
        for(let i=0;;i++){
          w.free=r*(w.omega+dt*M/(2*inertia))
          reaction(w,body.mid,dt,beta,k)
          const next=w.omega+dt*(M-r*w.f)/inertia
          const limit=w.watts/Math.max(Math.abs(w.omega),Math.abs(next),1e-9)
          const t=clip(w.request,limit)
          if(Math.abs(t-M)<1e-8)break
          if(i>=31)throw Error("Unresolved locked drive")
          M=t
        }
        w.candidate=M
      }else reaction(w,body.mid,dt,beta,k)
      body.net+=w.f
      force+=w.f
    }
  }
  function rigid(drag){
    let mid=v
    for(let j=0;;j++){
      force=0
      let stiffness=0
      for(const w of wheels){
        stiffness+=reaction(w,mid,dt,beta,k)
        force+=w.f
      }
      accel=(force-drag)/mass
      const diff=mid-v-.5*dt*accel
      if(Math.abs(diff)<2e-14)break
      if(j===7)throw Error("Unresolved train impulse")
      mid-=diff/(1+.5*dt*stiffness/mass)
    }
    return mid
  }
  let reason=null
  for(let n=0;n<Math.round(duration_s/dt);n++){
    if(ride&&!n){
      prepare(true)
      sample()
    }
    reason=prepare()??null
    if(reason)break
    if(!ride&&!n)sample()
    const drag=chain?null:base.loads[index(base.loads,s)][1]
    let mid
    if(chain){
      reason=chain.solve(dt,coupledContact)
      if(reason)break
      if(freight?.wheels.some(w=>w.next<0)){
        reason="End of forward freight wheel motion"
        break
      }
      accel=chain.bodies[0].accel
      mid=chain.bodies[0].mid
    }else mid=rigid(drag)
    const next=v+dt*accel,ds=mid*dt
    if(next<=0||s+ds>route.end){
      reason=next<=0?"End of forward motion":"End of track"
      break
    }
    ride?.advance(steps+1)
    for(const u of units)u.pull=0
    if(chain)chain.advance(dt,ledger,(steps+1)*dt)
    else ledger.external_J+=drag*ds
    if(air){
      air.advance((steps+1)*dt,chain.bodies,ledger,!!freight)
      if(!freight)for(const a of air.cars)chain.bodies[a.slot].air_N=a.force
    }
    if(freight){
      ledger.freight_stored_J=0
      freight.advance(ledger,(steps+1)*dt)
    }
    if(drive)ledger.drive_stored_J=0
    ledger.stored_J=0
    for(const w of wheels){
      w.unit.pull+=w.f
      w.torque=w.candidate
      const domega=(w.torque-r*w.f)*dt/inertia
      // In the locked control the shaft transmits what remains after
      // accelerating the reflected rotor. Electric torque drives both.
      if(locked)w.shaft=w.torque-rotor_kg_m2*gear**2*domega/dt
      const turn=(w.omega+.5*domega)*dt
      w.angle+=turn
      w.omega+=domega
      const energy=drive?drive.advance(w,ledger,(steps+1)*dt):w.torque*turn
      ledger.drive_J+=Math.max(energy,0)
      ledger.brake_J+=Math.max(-energy,0)
      if(w.pair){
        for(const p of w.pair)p.f=commitPatch(p,w.dx,k/2,ledger)
        w.heat=w.pair[0].heat+w.pair[1].heat
        w.stored=w.pair[0].stored+w.pair[1].stored
      }else commitPatch(w,w.dx,k,ledger)
      peakSlip=Math.max(peakSlip,Math.abs(w.omega*r-(w.unit.body?.v??next)))
    }
    s+=ds
    v=next
    steps++
    ledger.kinetic_change_J=kinetic(v)-initial
    ledger.residual_J=ledger.drive_J-ledger.brake_J-ledger.external_J-ledger.kinetic_change_J-
      ledger.heat_J-ledger.numerical_J-ledger.renewal_J-ledger.stored_J
    if(chain)ledger.residual_J-=ledger.gear_stored_J+ledger.gear_loss_J
    if(drive)ledger.residual_J-=ledger.drive_stored_J+ledger.drive_loss_J
    if(ride?.report.unilateral)ledger.residual_J-=ledger.separation_J
    if(air)ledger.residual_J-=ledger.air_brake_J
    if(freight)ledger.residual_J-=ledger.freight_heat_J+ledger.freight_numerical_J+
      ledger.freight_stored_J+ledger.freight_renewal_J
    if(!Number.isFinite(ledger.residual_J))throw RangeError("Nonfinite axle state")
    if(audit)audit({wheels,wheelPair,units,force,accel,drag,mass,v,ledger,inertia,r,dt,chain,freight,ride})
    if(steps%stride===0)sample()
  }
  if(!steps)throw RangeError(reason)
  // The last accepted step need not land on the 50 Hz clock.
  if(ride?.report.unilateral)ride.report.unilateral.released_shear_J=ledger.separation_J
  // On an early stop the last trial has uncommitted contact loads.
  // Publish only fully sampled states, flag the shorter time window.
  return {schema:"frr.axle-experiment/v1",scope:ride?"uncalibrated vertical and longitudinal experiment":"uncalibrated longitudinal experiment",
    edition,order,calibrated_unit:null,measured_grade:null,contact_model:reference.model,
    frankensim_revision:reference.revision,contact_limits:limits,hard_fraction:hard,
    assumptions,input,geometry:geom,engine,car:model.id,car_source:model.source.url,
    dimensions:model.dimensions,car_length_m:model.size.length,train:p,origin_m:origin,
    mass_kg:mass,reflected_kg_m2:reflected,drive:drive?.report,ride:ride?.report,reverse:route.reverse,steps,reason,peak_slip_mps:peakSlip,
    integrated_s:steps*dt,last_sample_s:frames.at(-1).seconds,
    grade_sections_m:route.grades,arcs:route.arcs.filter(a=>a.end>origin-length&&a.start<s),
    coupling:chain&&{...chain.gear,peak:chain.peak,masses_kg:chain.bodies.map(b=>b.kg),
      convention:"Head first. Signed mean link forces over preceding step, positive draft. Distance since entry. Signed stroke excludes free play."},
    air:air?.report(!!freight),freight:freight?.report(),frame_period_s:stride*dt,frames}
}

// Time zero is the command edge, not the first convenient observation.
// No offset fitting, extrapolation, rescaling, or substitution for missing sensors.
function compare(run,record){
  const {frames,train}=run,count=train.engines*6
  if(record?.schema!=="frr.axle-observations/v1"||
    ![record.unit_id,record.source].every(x=>typeof x==="string"&&x.trim())||
    record.time_zero!=="command"||!Array.isArray(record.rows)||record.rows.length<2)
    throw Error("Expected identified command-aligned observation series")
  const names=["speed_mps",...Array.from({length:count},(_,i)=>"axle_"+(i+1)+"_rad_s")]
  let last=-1,j=0
  const errors=record.rows.map(row=>{
    const t=row?.seconds
    if(!Number.isFinite(t)||t<=last||t<0||t>frames.at(-1).seconds||
      !Number.isFinite(row.speed_mps)||row.speed_mps<0||!Array.isArray(row.omega_rad_s)||
      row.omega_rad_s.length!==count||!row.omega_rad_s.every(Number.isFinite))
      throw RangeError("Check timing, SI values and axle count")
    last=t
    while(frames[j+1].seconds<t)j++
    const a=frames[j],b=frames[j+1],f=(t-a.seconds)/(b.seconds-a.seconds)
    const values=x=>[x.speed_mps,...x.axles.map(w=>w.omega_rad_s)]
    const end=values(b),observed=[row.speed_mps,...row.omega_rad_s]
    return values(a).map((x,i)=>x+f*(end[i]-x)-observed[i])
  })
  const residuals=names.map((name,i)=>{
    let sum=0,sq=0,peak=0
    for(const e of errors){
      sum+=e[i]
      sq+=e[i]**2
      peak=Math.max(peak,Math.abs(e[i]))
    }
    if(!Number.isFinite(sq))throw RangeError("Nonfinite residual")
    return {name,bias:sum/errors.length,rmse:Math.sqrt(sq/errors.length),max_abs:peak}
  })
  return {unit_id:record.unit_id,source:record.source,count:errors.length,first_s:record.rows[0].seconds,
    last_s:last,residuals,convention:"model minus observation",independent_validation:null}
}

// TSB R16E0102 sections 1.1, 1.3, 1.5 Table 3 and 1.7. This deliberately
// tests transfer to another train. Keep both reported local grades, use
// all timed mileposts and end before the emergency application. The
// measured endpoint and intermediate locations never drive the solver.
function challenge(engine,coupled=false){
  const source={url:"https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf",
    train:"A45851-29",head:["3057","3066","3094"],tail:["3103","3045"],
    disabled:"3094",start:"19:52:36",date:"2016-10-29",reported_tons:14586,reported_ft:4652,
    // Elapsed seconds, mile, DB change or null, recorded mph or null
    events:[[0,96.06,4,28],[7,96.11,5,null],[20,96.22,4,null],
      [24,96.25,6,null],[27,96.27,null,null],[46,96.42,5,27]]}
  const hopper={id:"R16E0102 loaded sand hopper",source,
    size:{length:42*.3048},dimensions:{gross_lb:286000,limit_lb:232800,light_lb:53200}}
  const p={cars:102,engines:5,mph:source.events[0][3],load:1,rolling:.002,grade:0,efficiency:.33}
  const {length,mass}=work(engine,hopper,p)
  const ids=source.head.concat(source.tail)
  const changes=source.events.filter(e=>e[2]!=null)
  const formation={head:source.head.length,
    command:(i,t)=>ids[i]===source.disabled?0:-changes[index(changes,t)][2]/8}
  const options={duration_s:46,command:0,patch_length_m:0}
  if(coupled)options.coupling={}
  const scores=[-.0076,-.0084].map(grade=>{
    const load=forces(mass,grade,p.rolling)
    const base={start:length,loads:[[length,load.gravity+load.resistance]],at:()=>({mass})}
    const route={end:length+2000,grades:[[0,grade]],arcs:[],reverse:false}
    const result=integrate(route,base,engine,hopper,p,length,options,null,formation)
    if(result.last_sample_s!==46)throw Error("Incomplete observation window")
    const residuals=source.events.slice(1).map(([seconds,mile,,mph])=>{
      const f=result.frames[Math.round(seconds/result.frame_period_s)]
      const observed_m=(mile-source.events[0][1])*1609.344
      const modeled_m=f.station_m-length
      return {seconds,observed_m,modeled_m,error_m:modeled_m-observed_m,
        modeled_mph:f.speed_mps/.44704,error_mph:mph==null?null:f.speed_mps/.44704-mph}
    })
    return {grade,residuals,steps:result.steps,coupling:result.coupling,
      position_rmse_m:Math.sqrt(residuals.reduce((a,r)=>a+r.error_m**2,0)/residuals.length),
      position_max_m:Math.max(...residuals.map(r=>Math.abs(r.error_m))),
      final_error_mph:residuals.at(-1).error_mph,brake_J:result.frames.at(-1).brake_J,
      last_axle_torques_Nm:result.frames.at(-1).axles.map(a=>a.axle_Nm)}
  })
  const errors=scores[0].residuals.map(r=>r.seconds*p.mph*.44704-r.observed_m)
  const constant_speed={mph:p.mph,position_rmse_m:Math.hypot(...errors)/Math.sqrt(errors.length),
    position_max_m:Math.max(...errors.map(Math.abs)),final_error_mph:p.mph-source.events.at(-1)[3]}
  return {source,train:p,engine,hopper:hopper.dimensions,mass_kg:mass,length_m:length,constant_speed,
    assumptions:design,dt_s:defaults.dt_s,mu:defaults.mu,frankensim_revision:reference.revision,
    scope:"Uncalibrated transfer check. Local slope on entire "+(coupled?"coupled":"rigid")+" train, DB/8 command, zero initial torque, simultaneous response, no curve resistance or adhesion patch.",
    scores,axle_validation:null}
}

// A load cell often reports averages over windows which do not align with
// video frames. Accumulate signed impulse from every accepted solver step.
// The sample is constant in each step. Never extrapolate beyond a stop.
function compareForce(run,record,replay){
  if(!run.coupling||record?.schema!=="frr.coupler-observations/v1"||
    ![record.unit_id,record.source].every(v=>typeof v==="string"&&v.trim())||
    record.time_zero!=="command"||record.positive!=="draft"||
    record.cars!==run.train.cars||record.engines!==run.train.engines||
    !Number.isSafeInteger(record.link)||record.link<1||record.link>=record.cars+record.engines||
    !Array.isArray(record.rows)||record.rows.length<2)
    throw Error("Check coupled mode, source, consist, link, timing and sign")
  let previous=0
  const slots=run.order.flatMap((b,i)=>b.unit===null?[]:[i+1])
  if(slots.at(-1)>slots.length||record.powered_slots!=null){
    if(!Array.isArray(record.powered_slots)||record.powered_slots.length!==slots.length||
      slots.some((n,i)=>record.powered_slots[i]!==n))throw RangeError("Check one-based powered_slots in train order")
  }
  const rows=record.rows.map(row=>{
    const {start_s:a,end_s:b,mean_force_N:observed_N}=row??{}
    if(![a,b,observed_N].every(Number.isFinite)||a<previous||b>run.integrated_s||
      b-a<run.input.dt_s-1e-14)throw RangeError("Check ordered, disjoint force windows and units")
    previous=b
    return {start_s:a,end_s:b,observed_N,impulse_Ns:0}
  })
  let step=0,i=0
  replay(({chain,dt})=>{
    const left=step*dt,right=++step*dt
    while(i<rows.length&&rows[i].start_s<right){
      const row=rows[i]
      const overlap=Math.min(right,row.end_s)-Math.max(left,row.start_s)
      row.impulse_Ns+=chain.links[record.link-1].force*overlap
      if(right<row.end_s)break
      i++
    }
  })
  if(step!==run.steps||i!==rows.length)throw Error("Incomplete force replay")
  let duration=0,sum=0,sq=0,peak=0
  for(const row of rows){
    const width=row.end_s-row.start_s
    row.modeled_N=row.impulse_Ns/width
    const e=row.error_N=row.modeled_N-row.observed_N
    duration+=width
    sum+=width*e
    sq+=width*e**2
    peak=Math.max(peak,Math.abs(e))
  }
  if(!Number.isFinite(sq/duration))throw RangeError("Nonfinite force residual")
  return {unit_id:record.unit_id,source:record.source,link:record.link,count:rows.length,
    duration_s:duration,rows,convention:"Draft positive, model minus observation, duration weighted",
    residuals:[{name:"Link "+record.link+" · N",bias:sum/duration,rmse:Math.sqrt(sq/duration),max_abs:peak}],
    independent_validation:null}
}

module.exports={geometry,simulate,compare,compareForce,contact,design,defaults,adjustable,rectify,challenge}
