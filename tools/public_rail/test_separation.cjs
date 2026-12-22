// BDX-0098. Only the two input documents come from the offline viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {edition}=require("./formation.js")
const {simulate}=require("./axles.js")
const {orient,evaluate}=require("./pass_run.js")
const {Suspension,compareRide,comparison,windowAt,profile}=require("./suspension.js")
const {supportForce}=require("./unilateral.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const read=id=>JSON.parse(html.split('id="'+id+'">')[1].split("</script>")[0])
const {engine,models}=read("payload")
const car=models.find(x=>x.id==="28600-gallon-crude-oil-tank-car")
const corridor=read("relief").route
const route=orient(corridor,false)
const train={engines:1,cars:6,load:.35,mph:45,rolling:.002,efficiency:.33}
const origin=60889
const power={mid:0,rear:0,after:0,delay_s:0,loading:0,changes:[]}
const options={command:1,coupling:{},drive:{},patch_side:"left",power,
  ride:{length_m:.6,depth_mm:10,side:"right",unilateral:true}}
function run(input=options,p=train,audit,path=route){
  return simulate(path,evaluate(path,engine,car,p),engine,car,p,origin,input,audit)
}

function close(x,y,tol=1e-7){
  if(!Number.isFinite(x)||!Number.isFinite(y)||Math.abs(x-y)>tol)
    assert.fail(x+" vs "+y+" ± "+tol)
}
const k=62.5e6,c=60000,h=.00025
// Integrate the linear ramp over the portion which actually touches.
// This is independent of the secant implementation in the stepper.
function meanForce(x,y){
  if(Math.max(x,y)<=0)return 0
  const fraction=Math.min(x,y)>=0?1:Math.max(x,y)/Math.abs(y-x)
  return fraction*Math.max(0,k*(Math.max(0,x)+Math.max(0,y))/2+c*(y-x)/h)
}
function mechanics(){
  let passages=0
  for(const x of [-.004,-.0003,0,.0004,.003])for(const y of [-.003,-.0001,0,.0004,.003]){
    const f=supportForce(x,y,k,c,h)
    close(f,meanForce(x,y))
    const dU=.5*k*(Math.max(0,y)**2-Math.max(0,x)**2)
    assert.ok(f>=0&&f*(y-x)>=dU-1e-10,"Support added energy at "+x+" → "+y)
    if(x*y<0)passages++
  }
  assert.equal(passages,8)
  const a=run({...options,duration_s:1}),geom=a.geometry,m=a.coupling.masses_kg[0]
  const u={i:0,slot:0,body:{distance:0,v:20},normal:m*9.80665,transfer:0,offset:0}
  const ride=new Suspension([u],m,geom,options.ride,h),v=ride.units[0],r=v.roll
  const P=u.normal/12,arm=(geom.gauge_m+.074)/2,heave=[0,2,4,6,7,8,9,10,11]
  const blocks=[[v,ride.system],[r,ride.roll]]
  const {force,compression}=v.support
  const heights=Array(12).fill(0),depth=Array(12).fill(P/k)
  assert.equal(ride.system.M.length+ride.roll.M.length,21)
  let rail=0,preload=0,projection=0,pitch=0,loss=0,damping=0,energy=0,stored=0,peak=0
  for(let step=1;step<=9000;step++){
    if(step>4600){
      u.normal=m*9.80665/Math.hypot(1,.04)
      u.transfer=8000*Math.sin(.003*step)
    }
    const old=blocks.map(([b])=>({v:b.v.slice(),q:b.q.slice()}))
    assert.equal(ride.prepare(),null)
    ride.advance(step)
    u.body.distance=step*h*u.body.v
    if(step<4000){
      for(const f of force)close(f,P)
      for(const [b] of blocks)for(const q of b.q)close(q,0,1e-13)
      assert.equal(ride.report.unilateral.events.length,0)
    }
    energy=stored=0
    let vertical=-u.normal,torque=0
    for(let i=0;i<12;i++){
      const j=i>>1,side=i%2?1:-1,x=u.body.distance-geom.offsets_m[j]
      const height=side>0&&x>18&&x<18.6?-.01*Math.sin(Math.PI*(x-18)/.6)**2:0
      const y=P/k+height-v.q[6+j]-side*arm*r.q[3+j],f=force[i]
      close(compression[i],y,1e-12)
      close(f,meanForce(depth[i],y),1e-5)
      vertical+=f
      torque+=side*arm*f
      rail+=f*(height-heights[i])
      preload-=P*(v.q[6+j]-old[0].q[6+j])
      const change=.5*k*(Math.max(0,y)**2-Math.max(0,depth[i])**2)
      const dissipated=f*(y-depth[i])-change
      assert.ok(dissipated>=-1e-9,"Active contact at "+step+" wheel "+i)
      damping+=dissipated
      stored+=.5*k*(Math.max(0,y)**2-(P/k)**2)
      heights[i]=height
      depth[i]=y
    }
    let impulse=0
    for(const i of heave){
      impulse+=ride.system.M[i]*(v.v[i]-old[0].v[i])
      projection+=ride.system.M[i]*(9.80665-u.normal/m)*(v.q[i]-old[0].q[i])
    }
    close(impulse,h*vertical,1e-8)
    close(ride.roll.M.reduce((t,m,i)=>t+m*(r.v[i]-old[1].v[i]),0),h*torque,1e-8)
    pitch+=u.transfer*geom.truck_centers_m*(v.q[1]-old[0].q[1])
    for(const [index,[b,{M,links}]] of blocks.entries()){
      energy+=M.reduce((sum,m,i)=>sum+.5*m*b.v[i]**2,0)
      for(const {B,k,c,axle} of links){
        assert.equal(axle,-1,"Bilateral rail still present")
        const e=B.reduce((q,[i,w])=>q+w*b.q[i],0)
        const rate=B.reduce((q,[i,w])=>q+w*(b.v[i]+old[index].v[i])/2,0)
        energy+=.5*k*e**2
        loss+=h*c*rate**2
      }
    }
    peak=Math.max(peak,Math.abs(rail+preload+projection+pitch-energy-stored-loss-damping))
  }
  const s=v.stats.support
  close(rail,s.rail_work_J)
  close(preload,s.preload_work_J)
  close(projection,s.gravity_change_work_J)
  close(damping,s.damping_J)
  close(stored,s.spring_change_J)
  close(pitch,v.stats.pitch_J)
  close(loss,v.stats.loss_J+r.stats.loss_J)
  close(energy,v.stats.energy_J+r.stats.energy_J)
  assert.ok(peak<1e-6&&s.peak_residual_J<1e-6&&s.peak_force_error_N<=1e-7)
  assert.ok(damping>1000&&Math.abs(projection)>.01&&Math.abs(pitch)>1&&loss>1000)
  assert.equal(ride.report.unilateral.events.length,12)
  console.log("mechanics · 25 contact ramps, 9,000 heave and roll impulses, independent work in J",
    {rail,preload,projection,pitch,energy,stored,loss,damping,peak})
}

function coupled(){
  const opt={...options,duration_s:3},n=opt.duration_s/h
  const lastOmega=[],old=Array.from({length:12},()=>({heat:0,stored:0}))
  const distance=new Float64Array(n+1),wheelsAt=Array.from({length:6},()=>({
    compression:new Float64Array(n+1),load:new Float64Array(n+1)}))
  let peak=0,step=0,zero=0,open=0,release=0,restarts=0
  const a=run(opt,train,({wheels,r,inertia,dt,ledger})=>{
    step++
    distance[step]=wheels[0].unit.body.distance
    for(const [j,w] of wheels.entries()){
      const [left,right]=w.pair
      close(w.normal,left.normal+right.normal)
      close(w.f,left.f+right.f)
      if(step>1)close(inertia*(w.omega-lastOmega[j]),dt*(w.torque-w.f*r),1e-8)
      lastOmega[j]=w.omega
      wheelsAt[j].compression[step]=right.compression-right.gap
      wheelsAt[j].load[step]=right.normal
      for(const [b,p] of w.pair.entries()){
        const before=old[2*j+b]
        assert.ok(p.normal>=0&&p.compression>=0&&p.gap>=0&&p.compression*p.gap===0)
        assert.ok(Math.abs(p.f)<=p.mu*p.normal+1e-7)
        if(p.gap>0){
          open++
          assert.equal(p.normal,0)
          assert.equal(b,1)
        }
        if(!p.normal){
          zero++
          assert.ok(p.f===0&&p.a===0&&p.b===0&&p.stored===0&&p.heat===before.heat,
            "Stale shear, traction or heat at "+step+" axle "+j)
          release+=before.stored
        }else if(before.air){
          restarts++
          assert.ok(p.oldA===0&&p.oldB===0)
        }
        before.heat=p.heat
        before.stored=p.stored
        before.air=!p.normal
      }
    }
    close(ledger.separation_J,release,1e-10)
    peak=Math.max(peak,Math.abs(ledger.residual_J))
  })
  const u=a.ride.unilateral
  assert.equal(a.reason,null)
  assert.equal(a.steps,n)
  assert.equal(u.events.length,12)
  assert.equal(u.zero_force_steps,zero)
  assert.equal(u.open_steps,open)
  assert.ok(zero>open&&open>500&&restarts>=12&&release>0&&peak<.001)
  close(u.released_shear_J,release)
  let missed=0,endpoints=0
  for(const [i,e] of u.events.entries()){
    assert.deepEqual([e.unit,e.slot,e.axle,e.side],[1,1,1+(i>>1),"right"])
    const {compression:q,load}=wheelsAt[e.axle-1]
    const l=e.open_step,r=e.return_step
    assert.ok(q[l-1]>=0&&q[l]<0&&q[r-1]<0&&q[r]>=0)
    const crossing=t=>h*(t-q[t]/(q[t]-q[t-1]))
    close(e.open_s,crossing(l),1e-12)
    close(e.return_s,crossing(r),1e-12)
    close(e.duration_s,e.return_s-e.open_s,1e-12)
    close(e.closing_mps,(q[r]-q[r-1])/h)
    close(e.return_step_Ns,h*load[r],1e-10)
    assert.ok(q.slice(l,r).every(x=>x<0))
    close(e.peak_gap_m,-Math.min(...q.slice(l,r)),1e-12)
    close(e.peak_gap_m,-q[Math.round(e.peak_s/h)],1e-12)
    endpoints+=r-l
    const sampled=a.frames.some(f=>f.seconds>=l*h&&f.seconds<r*h&&f.axles[e.axle-1].pair.right.gap_m>0)
    assert.equal(e.sampled_50Hz,sampled)
    if(!sampled)missed++
    // First closing bin already contains only the contacting impulse.
    // At 4 kHz 20 whole bins plus a fractional tail cover the 5 ms.
    const full=load.slice(r,r+20).reduce((s,f)=>s+f*h,0)
    close(e.reload_Ns,full+load[r+20]*(e.return_s-h*(r-1)),1e-7)
  }
  assert.equal(endpoints,open)
  assert.equal(missed,1)
  const [first]=u.events
  assert.ok(first.open_s>.998&&first.open_s<1&&first.return_s>1&&first.return_s<1.007)
  const mirror=run({...opt,patch_side:"right",ride:{...opt.ride,side:"left"}})
  assert.equal(mirror.ride.unilateral.events.length,u.events.length)
  for(const [i,e] of mirror.ride.unilateral.events.entries()){
    assert.equal(e.side,"left")
    for(const field of ["open_s","return_s","peak_gap_m","closing_mps","reload_Ns"])
      close(e[field],u.events[i][field])
  }
  close(a.peak_slip_mps,mirror.peak_slip_mps)
  const truncate=at=>{
    const end=origin+(distance[at-1]+distance[at])/2
    const b=run(opt,train,null,{...route,end})
    assert.equal(b.reason,"End of track")
    assert.equal(b.steps,at-1)
    return b.ride.unilateral.events
  }
  assert.deepEqual(truncate(first.open_step),[])
  const [unfinished]=truncate(first.return_step)
  for(const field of ["return_s","return_step","duration_s","closing_mps","return_step_Ns","reload_Ns"])
    assert.equal(unfinished[field],null)
  const [short]=truncate(first.return_step+3)
  close(short.return_s,first.return_s)
  assert.equal(short.reload_Ns,null)
  assert.throws(()=>windowAt(a,1,()=>{},null,first),/this wheelset/)
  const zoom=windowAt(a,0,cb=>run(opt,train,cb),null,first)
  assert.equal(zoom.rows.length,81)
  assert.equal(zoom.reload.samples.length,21)
  close(zoom.reload.samples[0].step_Ns,first.return_step_Ns)
  close(zoom.reload.samples.at(-1).through_s,first.return_s+.005,1e-12)
  let impulse=0
  for(const [i,s] of zoom.reload.samples.entries()){
    assert.equal(s.step,first.return_step+i)
    close(s.mean_N,wheelsAt[0].load[s.step])
    impulse+=s.mean_N*(i<20?h:first.return_s-(first.return_step-1)*h)
    close(s.total_Ns,impulse)
  }
  close(impulse,first.reload_Ns)
  const cut=first.return_step+3
  const partial=cb=>run(opt,train,cb,{...route,end:origin+(distance[cut-1]+distance[cut])/2})
  const stopped=partial()
  const pulse=windowAt(stopped,0,partial,null,stopped.ride.unilateral.events[0]).reload
  assert.equal(pulse.reload_Ns,null)
  assert.deepEqual(pulse.samples,zoom.reload.samples.slice(0,3))
  const pair=comparison(a,x=>run(x))
  assert.equal(pair.selected_minus_bilateral,null)
  assert.match(pair.reason,/right wheel support/)
  assert.ok(pair.bilateral.refused.axle_N>150000&&pair.bilateral.refused.wheel_N<0)
  close(pair.bilateral.integrated_s,.9975)
  const p={...train,mph:30}
  let compression=Infinity
  const b=run(opt,p,({wheels})=>{
    for(const w of wheels)for(const q of w.pair)if(!q.normal)compression=Math.min(compression,q.compression)
  })
  assert.equal(b.ride.unilateral.events.length,0)
  assert.ok(b.ride.unilateral.zero_force_steps>0&&compression>0&&Number.isFinite(compression))
  close(comparison(b,x=>run(x,p)).bilateral.integrated_s,1.6725)
  const gentle={...train,mph:18}
  const small=run({...opt,ride:{...opt.ride,depth_mm:5,length_m:1.2}},gentle)
  const d=comparison(small,x=>run(x,gentle)).selected_minus_bilateral
  close(d.min_N,0,1e-4)
  close(d.max_N,0,1e-4)
  close(d.peak_slip_mps,0)
  console.log("coupled · 6 shafts, 12 independent patches, mirror and three truncated returns",
    {steps:step,zero,open,release,restarts,peak,missed,compression})
  return a
}

function refinement(base){
  const rows=[.001,.0005,.00025,.000125].map(dt_s=>{
    const a=dt_s===h?base:run({...options,dt_s,duration_s:3})
    const {events,released_shear_J}=a.ride.unilateral
    assert.equal(events.length,12)
    assert.equal(events.filter(e=>e.return_s!=null&&e.reload_Ns!=null).length,12)
    assert.equal(events.filter(e=>!e.sampled_50Hz).length,1)
    return {dt_s,events,released_shear_J,peak_gap_m:Math.max(...events.map(e=>e.peak_gap_m)),
      max_N:Math.max(...a.ride.units[0].axles.flatMap(a=>[a.left.max_N,a.right.max_N]))}
  })
  const ref=rows.at(-1)
  for(const [key,bound] of [["open_s",2e-5],["return_s",3e-5],["peak_gap_m",1e-5],["closing_mps",.06],["reload_Ns",1]]){
    const diffs=rows.slice(0,-1).map(({events})=>Math.max(...events.map((e,i)=>{
      const other=ref.events[i]
      assert.deepEqual([e.axle,e.side],[other.axle,other.side])
      return Math.abs(e[key]-other[key])
    })))
    assert.ok(diffs[2]<bound&&diffs[2]<diffs[1]&&diffs[1]<diffs[0],key+" "+diffs)
    console.log("refinement · max difference from 8 kHz over 12 events",key,diffs)
  }
  close(rows[2].max_N,ref.max_N,300)
  console.log("refinement · peak load, gap and shear released",rows.map(({events,...other})=>other))
  return rows
}

function distributed(){
  const opt={...options,power:{...power,rear:1}},p={...train,engines:2}
  const replay=cb=>run(opt,p,cb),a=replay()
  assert.equal(a.reason,null)
  const {events}=a.ride.unilateral
  assert.equal(events.length,24)
  for(const [i,unit] of a.ride.units.entries()){
    const local=events.filter(e=>e.unit===i+1)
    assert.equal(local.length,12)
    assert.ok(local.every(e=>e.slot===(i?8:1)&&e.reload_Ns>0))
    assert.ok(unit.support.peak_residual_J<1e-6)
  }
  const rear=events[12]
  assert.ok(rear.open_s>7&&events[11].return_s<2)
  const zoom=windowAt(a,6,replay,null,rear)
  assert.equal(zoom.unit,2)
  close(zoom.reload.reload_Ns,rear.reload_Ns)
  close(zoom.rows[40].pair.right.normal_N*h,rear.return_step_Ns)
  console.log("distributed · 24 openings and returns, six cars between units, rear-slot reload at",rear.return_s)
}

function rates(){
  for(const bad of [{rail_k_factor:0},{rail_c_factor:null},{rail_k_factor:"2"},{rail_c_factor:3}])
    assert.throws(()=>profile({...options.ride,...bad}),/stiffness or damping/)
  assert.throws(()=>profile({rail_k_factor:1}),/two-rail/)
  const ride={...options.ride,rail_k_factor:2,rail_c_factor:.5}
  let partial=0,peak=0
  const a=run({...options,dt_s:.001,duration_s:3,ride},train,({wheels,ledger})=>{
    for(const w of wheels)for(const p of w.pair)if(p.gap>0){
      assert.ok(!p.a&&!p.b&&!p.stored,"Shear retained into a gap")
      if(p.normal>0)partial++
    }
    peak=Math.max(peak,Math.abs(ledger.residual_J))
  })
  assert.ok(partial>0&&peak<.001)
  close(a.ride.unilateral.stiffness_N_m,2*k)
  close(a.ride.unilateral.damping_Ns_m,c/2)
  close(a.frames[0].axles[0].pair.right.compression_m,a.ride.units[0].support.preload_N/(2*k),1e-12)
  const control=comparison(a,input=>{
    const b=run(input)
    assert.equal(b.ride.unilateral,undefined)
    close(b.ride.design.rail_N_m,4*k)
    close(b.ride.design.rail_Ns_m,c)
    return b
  })
  assert.ok(control.bilateral.refused)
  console.log("rates · same control rates, initial preload, positive mean on opening step, released shear",
    {partial,peak})
}

// Hold the 10 mm × 0.6 m input fixed. At each of two speeds vary the
// two unmeasured support rates independently. Keep the 8 kHz result
// even if an event disappears. Do not match events by nearest time.
function sensitivity(){
  const trials=[]
  for(const mph of [30,45])for(const rail_k_factor of [.5,1,2])for(const rail_c_factor of [.5,1,2]){
    const ride={...options.ride,rail_k_factor,rail_c_factor},p={...train,mph}
    const samples=[.00025,.000125].map(dt_s=>{
      const a=run({...options,ride,dt_s,duration_s:3},p)
      const {active,bilateral}=comparison(a,x=>run(x,p))
      assert.equal(active.reason,null)
      assert.equal(active.reached,6)
      assert.ok(active.combined_peak_residual_J<1e-6)
      return {dt_s,active,bilateral,events:a.ride.unilateral.events}
    })
    trials.push({mph,rail_k_factor,rail_c_factor,samples})
    console.log("support",mph,rail_k_factor,rail_c_factor,...samples.map(({active:t})=>
      [t.openings,t.returns,t.missed_50Hz,t.peak_gap_m*1000,t.max_N/1000]))
  }
  assert.equal(trials.length,18)
  for(const i of [0,1]){
    const cases=trials.map(t=>t.samples[i].active)
    assert.ok(cases[3].openings>0&&cases[4].openings===0&&cases[4].zero_force_steps>0)
    assert.ok(cases[11].openings===0&&cases[13].openings===12&&cases[15].openings>12)
    assert.ok(cases[13].peak_gap_m>cases[14].peak_gap_m)
  }
  for(const {samples} of trials){
    const [a,b]=samples.map(s=>s.active)
    assert.deepEqual([a.openings,a.returns,a.missed_50Hz],[b.openings,b.returns,b.missed_50Hz])
    close(a.peak_gap_m,b.peak_gap_m,5e-6)
    close(a.max_N,b.max_N,600)
  }
  return trials
}

const record={schema:"frr.rail-pair/v1",profile_id:"notch",source:"Synthetic symmetric notch",
  datum:"initial_pilot",facing:"pilot",positive:"up",rows:[
    {station_m:18,left_mm:0,right_mm:0},{station_m:18.25,left_mm:-15,right_mm:-15},
    {station_m:18.5,left_mm:0,right_mm:0}]}
// Each right profile sees the next profile on its left, wrapping at four.
// The last pair briefly reloads the left wheel while the right is clear.
const sequences=[
  [0,-15,0,-15,0,-15,0,-15,0],
  [0,-15,0,15,0,-15,0,15,0],
  [0,0,-15,0,0,-15,0,0,0],
  [0,-5,-13,-3,-13,0,11,6,0]
].map((shape,j,all)=>({...record,profile_id:"sequence-"+(j+1),source:"Synthetic opposing notches",
  rows:shape.map((right_mm,i)=>({station_m:18+i*.2,left_mm:all[(j+1)%all.length][i],right_mm}))}))

function reopening(){
  // 4 profiles × 3 rate pairs × 2 resolutions. Audit both the complete
  // and censored pulses directly from the individual accepted reactions.
  let runs=0,returns=0,overlap=0,partial=0,missed=0,peak_J=0
  for(const record of sequences)for(const [rail_k_factor,rail_c_factor] of [[1,1],[2,.5],[.5,2]]){
    for(const dt_s of [.00025,.000125]){
      const ride={unilateral:true,record,rail_k_factor,rail_c_factor}
      const replay=cb=>run({...options,dt_s,duration_s:3,ride},train,cb)
      const force=Array.from({length:12},()=>new Float64Array(1+3/dt_s))
      let step=0
      const a=replay(({wheels,ledger})=>{
        step++
        for(const [i,w] of wheels.entries())for(const [j,p] of w.pair.entries()){
          assert.ok(Number.isFinite(p.normal)&&p.normal>=0)
          if(p.gap>0)assert.ok(!p.stored&&!p.a&&!p.b)
          if(!p.normal)assert.equal(p.f,0)
          force[2*i+j][step]=p.normal
        }
        assert.ok(Math.abs(ledger.residual_J)<.001)
      })
      assert.equal(a.reason,null)
      assert.equal(step,3/dt_s)
      runs++
      peak_J=Math.max(peak_J,a.ride.units[0].support.peak_residual_J)
      const events=a.ride.unilateral.events
      for(const [i,loads] of force.entries()){
        const axle=1+(i>>1),side=i%2?"right":"left"
        const local=events.filter(e=>e.axle===axle&&e.side===side)
        for(const [n,e] of local.entries()){
          const next=local[n+1]
          assert.ok(e.return_s>e.open_s)
          returns++
          if(!e.sampled_50Hz)missed++
          if(i%2&&events.some(b=>b.axle===axle&&b.side==="left"&&b.open_s<e.return_s&&b.return_s>e.open_s))
            overlap++
          const end=e.return_s+.005,stop=next?.open_s??Infinity
          let impulse=0
          for(let t=e.return_step;(t-1)*dt_s<Math.min(end,stop);t++){
            const lo=Math.max((t-1)*dt_s,e.return_s),hi=Math.min(t*dt_s,stop)
            // A return exactly on a sample boundary can have no contact
            // duration in this bin. It must then carry no impulse either.
            if(hi===lo){
              assert.equal(loads[t],0)
              continue
            }
            assert.ok(hi>lo,"Reversed contact interval at step "+t)
            impulse+=loads[t]*dt_s*(Math.min(end,hi)-lo)/(hi-lo)
          }
          if(stop>=end){
            close(e.reload_Ns,impulse)
            continue
          }
          partial++
          assert.equal(e.reload_Ns,null)
          const pulse=windowAt(a,i>>1,replay,null,e).reload
          assert.equal(pulse.reload_Ns,null)
          assert.equal(pulse.side,side)
          assert.equal(pulse.samples.at(-1).step,next.open_step)
          close(pulse.samples.at(-1).through_s,stop,1e-12)
          close(pulse.samples.at(-1).total_Ns,impulse)
        }
      }
    }
  }
  console.log("reopening · right gaps overlapping left, interrupted reloads, missed gaps, residual",
    {runs,returns,overlap,partial,missed,peak_J})
  assert.deepEqual([runs,returns,overlap,partial,missed],[24,1158,434,8,331])
  assert.ok(peak_J<1e-6)
  save("reopening-profile.json",JSON.stringify(sequences[3],null,2))
}

const observations={schema:"frr.crosslevel-observations/v1",profile_id:"notch",unit_id:"fixture",
  source:"Synthetic window means",time_zero:"command",positive:"up",facing:"pilot",unit:1,slot:1,axle:1,
  rows:[{start_s:.990125,end_s:.993375,left_N:0,right_N:35000},
    {start_s:.997125,end_s:1.003375,left_N:0,right_N:0},
    {start_s:1.006125,end_s:1.007375,left_N:90000,right_N:72000}]}

function records(){
  const opts={...options,duration_s:3,ride:{record,unilateral:true}}
  const replay=cb=>run(opts,train,cb),loads=[]
  const a=replay(({wheels})=>loads.push(wheels[0].pair.map(p=>p.normal)))
  const unloaded=a.frames.flatMap(f=>f.axles.filter(w=>w.normal_N===0))
  assert.equal(unloaded.length,20)
  for(const w of unloaded){
    assert.equal(w.mu,null)
    assert.ok(w.contact_N===0&&w.pair.left.stored_J===0&&w.pair.right.stored_J===0)
  }
  const residual=compareRide(a,observations,replay)
  assert.equal(residual.independent_validation,null)
  assert.equal(residual.count,3)
  const stats=[[0,0,0],[0,0,0],[0,0,0]]
  let total=0
  for(const [i,row] of observations.rows.entries()){
    const bin=residual.rows[i],first=Math.round(row.start_s*8000),end=Math.round(row.end_s*8000)
    const errors=[]
    total+=end-first
    for(const [j,side] of ["left","right"].entries()){
      let sum=0
      for(let t=first;t<end;t++)sum+=loads[t>>1][j]
      close(bin["modeled_"+side+"_N"],sum/(end-first),1e-5)
      assert.equal(bin[side+"_N"],row[side+"_N"])
      errors.push(sum/(end-first)-row[side+"_N"])
    }
    errors.push(errors[1]-errors[0])
    errors.forEach((e,j)=>{
      stats[j][0]+=e*(end-first)
      stats[j][1]+=e*e*(end-first)
      stats[j][2]=Math.max(stats[j][2],Math.abs(e))
    })
  }
  for(const [j,[sum,square,peak]] of stats.entries()){
    close(residual.residuals[j].bias,sum/total,1e-5)
    close(residual.residuals[j].rmse,Math.sqrt(square/total),1e-5)
    close(residual.residuals[j].max_abs,peak,1e-5)
  }
  for(const side of ["left","right"])assert.equal(residual.rows[1]["modeled_"+side+"_N"],0)
  assert.ok(residual.rows[2].modeled_right_N>0)
  for(const change of [{unit:2},{slot:2},{axle:7},{facing:"rear"},{profile_id:"wrong"},
      {positive:"down"},{time_zero:"other"},...[{start_s:.992},{end_s:4},{left_N:-.01},{right_N:-1},
        {left_N:NaN},{right_N:null},{right_N:"0"}].map(x=>({rows:observations.rows.map((r,i)=>i===1?{...r,...x}:r)}))])
    assert.throws(()=>compareRide(a,{...observations,...change},replay))
  assert.throws(()=>compareRide(a,observations,()=>{}),/Incomplete/)
  const bilateral=run({...opts,ride:{record}})
  const early={...observations,rows:observations.rows.slice(0,2).map((r,i)=>({...r,start_s:.5+i/10,end_s:.52+i/10}))}
  assert.throws(()=>compareRide(bilateral,early,replay),/paired load windows/)
  for(const input of [{unilateral:1,side:"right"},{unilateral:true},{unilateral:true,record:{...record,facing:"tail"}},
    {unilateral:true,record:{...record,schema:"frr.rail-profile/v1"}}])assert.throws(()=>profile(input))
  console.log("records · both wheels unloaded, half-step integration, 3 signed residuals, zero and malformed inputs",
    {unloaded:unloaded.length,rows:residual.rows})
}

function save(name,data){
  if(process.env.FRR_SHOTS)fs.writeFileSync(join(process.env.FRR_SHOTS,name),data,{flag:"wx"})
}
function sweep(refinement){
  // 18 preset pairs, 12 powered wheels × 48,000 steps per complete
  // member. Retain incomplete controls and returns in the denominator.
  const pairs=[]
  for(const mph of [18,30,45])for(const length_m of [.6,1.2])for(const depth_mm of [5,8,10]){
    const p={...train,mph},opts={...options,ride:{...options.ride,length_m,depth_mm}}
    const a=run(opts,p),match=comparison(a,x=>run(x,p))
    const {events,released_shear_J}=a.ride.unilateral
    const {active,bilateral,selected_minus_bilateral:delta}=match
    assert.ok(active.combined_peak_residual_J<1e-6)
    assert.equal(!!delta,!active.reason&&!bilateral.reason&&!!active.reached&&!!bilateral.reached)
    if(!active.reason)assert.ok(a.steps===48000&&active.reached===6)
    if(!bilateral.reason)assert.ok(bilateral.integrated_s===12&&bilateral.reached===6)
    for(const e of events){
      assert.ok(e.peak_s>=e.open_s&&e.peak_s<=a.integrated_s)
      if(e.return_s!=null)assert.ok(e.peak_s<=e.return_s&&e.return_s<=a.integrated_s)
      else assert.equal(e.reload_Ns,null)
    }
    pairs.push({mph,length_m,depth_mm,...match,events,released_shear_J})
    console.log("sweep",mph,length_m,depth_mm,active.openings,active.returns,active.missed_50Hz,
      active.zero_force_steps,active.peak_gap_m*1000,active.max_N/1000,active.combined_peak_residual_J,
      active.reason??"complete",bilateral.reason?bilateral.integrated_s:"complete")
  }
  const events=pairs.flatMap(p=>p.events),trials=pairs.map(p=>p.active)
  const results={pairs:pairs.length,complete:trials.filter(t=>!t.reason).length,
    matched:pairs.filter(t=>t.selected_minus_bilateral).length,
    separating:trials.filter(t=>t.openings).length,zero_only:trials.filter(t=>t.zero_force_steps&&!t.openings).length,
    openings:events.length,returns:events.filter(e=>e.return_s!=null).length,
    interrupted:events.filter(e=>e.return_s==null).length,complete_reload:events.filter(e=>e.reload_Ns!=null).length,
    missed:events.filter(e=>!e.sampled_50Hz).length,peak_gap_m:Math.max(...trials.map(t=>t.peak_gap_m)),
    max_N:Math.max(...trials.map(t=>t.max_N)),residual_J:Math.max(...trials.map(t=>t.combined_peak_residual_J)),
    zero_force_steps:trials.reduce((n,a)=>n+a.zero_force_steps,0),open_steps:trials.reduce((n,a)=>n+a.open_steps,0)}
  assert.equal(results.pairs,18)
  assert.deepEqual([results.complete,results.matched,results.separating,results.zero_only],[18,14,3,1])
  assert.deepEqual([results.openings,results.returns,results.interrupted,results.complete_reload,results.missed],
    [30,30,0,30,10])
  assert.deepEqual([results.zero_force_steps,results.open_steps],[1321,1202])
  assert.equal(results.openings,results.returns+results.interrupted)
  console.log("sweep totals",results)
  const report={schema:"frr.wheel-separation-sweep/v1",edition,train,options,origin,
    profile_sha256:{dem:corridor.dem_sha256,layer:corridor.layer_sha256},
    convention:"Hypothetical right dips, left low grip. Paired trials at 4 kHz for 12 s. Refinement and support sensitivity for 3 s. SI except mph and depth_mm.",
    results,pairs,refinement,sensitivity:sensitivity()}
  if(process.env.FRR_SWEEP_COMPARE){
    assert.deepEqual(report,JSON.parse(fs.readFileSync(process.env.FRR_SWEEP_COMPARE,"utf8")))
    console.log("All 18 pairs, 18 rate combinations at two resolutions, events and refinements agree across editions")
  }
  save("separation-sweep.json",JSON.stringify(report,null,2))
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1440,height:1000},offline:true}),errors=[]
    page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    page.setDefaultTimeout(90000)
    const el=id=>page.locator("#"+id),canvas=page.locator("#stage canvas")
    async function ready(){
      await page.waitForFunction(()=>["true","failed"].includes(document.querySelector("#stage canvas")?.dataset.ready))
      assert.deepEqual(errors,[])
      assert.equal(await canvas.getAttribute("data-ready"),"true")
      assert.equal(await canvas.getAttribute("data-poses"),"FrankenThreeD Wasm")
    }
    async function download(filename){
      const event=page.waitForEvent("download")
      await el("saveTrace").click()
      const stream=await(await event).createReadStream(),chunks=[]
      for await(const part of stream)chunks.push(part)
      const bytes=Buffer.concat(chunks)
      if(filename)save(filename,bytes)
      return JSON.parse(bytes)
    }
    const upload=(id,obj)=>el(id).setInputFiles({name:"local.json",mimeType:"application/json",
      buffer:Buffer.from(JSON.stringify(obj))})
    const says=(id,s)=>page.waitForFunction(([key,s])=>document.getElementById(key).textContent.includes(s),[id,s])
    const current=pathToFileURL(file).href,launch=process.env.FRR_LAUNCH
    await page.goto(launch?pathToFileURL(launch).href:current+"#distributed")
    await page.waitForURL(current+"#distributed")
    await ready()
    assert.equal(await el("edition").textContent(),edition)
    await el("demoSeparation").click()
    await ready()
    assert.ok(await el("unilateral").isChecked())
    assert.match(await el("gapCount").textContent(),/12 openings · 12 returns · 1 missed at 50 Hz · 658/)
    assert.match(await el("gapSummary").textContent(),/0.998565 s.*1.548 mm.*1.006408 s.*7.843 ms.*1,307.39 N·s/)
    assert.match(await el("rightLoad").textContent(),/0 kN\s+Gap 1.548 mm/)
    assert.match(await el("metrics").textContent(),/1.5478 mmRight gap.*0 kNRight traction/)
    assert.equal(await el("rideStep").inputValue(),"400")
    await page.evaluate(()=>window.scrollTo(0,0))
    save("separation.png",await page.screenshot())
    const peakImage=await canvas.screenshot()
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/withheld.*right wheel support.*12 s, continuous 0.9975 s/)
    save("separation-history.png",await el("ridePanel").screenshot())
    const a=await download("separation.json"),ref=run()
    assert.equal(a.edition,edition)
    assert.equal(a.build_id,await el("edition").getAttribute("data-build"))
    assert.equal(a.ride.calibration,null)
    assert.equal(a.ride_comparison.selected_minus_bilateral,null)
    assert.ok(a.ride_comparison.bilateral.refused.wheel_N<0)
    assert.equal(a.ride.unilateral.events.length,12)
    for(const [i,e] of a.ride.unilateral.events.entries()){
      const f=ref.ride.unilateral.events[i]
      for(const key of ["unit","slot","axle","side","open_step","return_step","sampled_50Hz"])
        assert.equal(e[key],f[key])
      for(const key of ["open_s","return_s","peak_gap_m","peak_s","closing_mps","duration_s","return_step_Ns","reload_Ns"])
        close(e[key],f[key],1e-6)
    }
    const first=a.ride.unilateral.events[0]
    const expected=windowAt(ref,0,cb=>run(options,train,cb),first.peak_s)
    assert.equal(a.ride_window.rows.length,801)
    close(a.ride_window.cursor_s,first.peak_s)
    for(const [i,row] of a.ride_window.rows.entries()){
      const other=expected.rows[i]
      close(row.seconds,other.seconds)
      for(const side of ["left","right"])for(const key of ["gap_m","compression_m","stored_J","normal_N","contact_N","heat_J"])
        close(row.pair[side][key],other.pair[side][key],key.endsWith("_m")?1e-10:1e-5)
    }
    await el("rideStep").fill("401")
    await ready()
    close((await download()).ride_window.cursor_s,first.peak_s+h)
    await el("gapOpen").click()
    await ready()
    const opened=(await download()).ride_window
    close(opened.cursor_s,first.open_step*h)
    assert.ok(opened.rows[399].pair.right.gap_m===0&&opened.rows[400].pair.right.gap_m>0)
    await el("gapReturn").click()
    await ready()
    const returned=(await download()).ride_window
    close(returned.cursor_s,first.return_step*h)
    assert.ok(returned.rows[399].pair.right.gap_m>0&&returned.rows[400].pair.right.gap_m===0)
    close(returned.rows[400].pair.right.normal_N*h,first.return_step_Ns)
    assert.ok(!peakImage.equals(await canvas.screenshot()))
    save("return.png",await canvas.screenshot())
    await el("gapReload").click()
    await ready()
    assert.equal(await el("rideStep").inputValue(),"40")
    assert.equal(await el("rideStep").getAttribute("max"),"80")
    const zoom=(await download()).ride_window
    assert.equal(zoom.rows.length,81)
    assert.equal(zoom.reload.samples.length,21)
    close(zoom.reload.samples[0].total_Ns,first.return_step_Ns)
    close(zoom.reload.samples.at(-1).total_Ns,first.reload_Ns)
    await el("rideStep").fill("60")
    await ready()
    assert.match(await el("rideNow").textContent(),/through 5 ms · 1,307.39 N·s/)
    save("reload.png",await el("ridePanel").screenshot())
    const saved=await download("reload.json")
    close(saved.ride_window.cursor_s,first.return_step*h+.005)
    assert.deepEqual(saved.ride_window.reload,zoom.reload)
    await el("gapPick").selectOption("1")
    await ready()
    assert.equal(await el("rideStep").getAttribute("max"),"800")
    assert.match(await el("gapSummary").textContent(),/6.788 mm/)
    assert.match(await el("rideNow").textContent(),/1.032 s.*gap 6.788 mm/)
    await el("gapLargest").click()
    await ready()
    assert.equal(await el("ridePick").inputValue(),"2")
    assert.match(await el("rightLoad").textContent(),/Gap 6.856 mm/)
    assert.equal(await el("gapPick").inputValue(),"1")
    await el("rideStep").fill("283")
    await ready()
    assert.equal(await el("gapPick").inputValue(),"0")
    await el("gapMissed").click()
    await ready()
    assert.equal(await el("ridePick").inputValue(),"6")
    assert.match(await el("gapSummary").textContent(),/missed at 50 Hz/)
    const missed=(await download()).ride_window
    assert.equal(missed.axle,6)
    close(missed.cursor_s,1.9165)
    await page.setViewportSize({width:390,height:900})
    await ready()
    await el("stage").evaluate(e=>e.scrollIntoView({block:"center"}))
    for(const id of ["leftLoad","rightLoad","gapPeak","gapReturn"])assert.ok(await el(id).isVisible())
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390)
    save("missed-phone.png",await page.screenshot())
    save("missed-history.png",await el("ridePanel").screenshot())
    await el("sectionView").selectOption("right")
    await ready()
    assert.ok(await el("railLoads").isHidden())
    close((await download()).ride_window.cursor_s,missed.cursor_s)
    await el("rideWide").click()
    assert.equal((await download()).ride_window,undefined)
    await page.setViewportSize({width:1440,height:1000})
    await el("sectionView").selectOption("pair")
    await el("mph").fill("30")
    await ready()
    assert.match(await el("gapCount").textContent(),/0 openings.*10 zero-load/)
    for(const id of ["gapPick","gapOpen","gapPeak","gapReturn","gapReload","gapLargest","gapMissed"])
      assert.ok(await el(id).isDisabled())
    assert.equal((await download()).ride_comparison,undefined)
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/withheld.*1.6725 s/)
    await el("railC").selectOption(".5")
    await ready()
    assert.match(await el("gapCount").textContent(),/6 openings · 6 returns/)
    assert.match(await el("rateNote").textContent(),/62.5 MN\/m · 30 kN·s\/m/)
    const half=await download()
    assert.equal(half.ride_comparison,undefined)
    assert.equal(half.ride.unilateral.damping_Ns_m,30000)
    await el("railK").selectOption("2")
    assert.equal((await download()).ride.unilateral.stiffness_N_m,125000000)
    await el("railK").selectOption("1")
    await el("railC").selectOption("1")
    await el("rideDepth").selectOption("5")
    await el("rideMatch").click()
    assert.match(await el("rideDelta").textContent(),/vs continuous/)
    assert.ok((await download()).ride_comparison.selected_minus_bilateral)
    await el("demoSeparation").click()
    await ready()
    await upload("rideFile",record)
    await says("rideSource",record.profile_id)
    await ready()
    await upload("readSensors",observations)
    await says("residuals","3 paired windows")
    const local=await download()
    assert.deepEqual(local.input.ride.record,record)
    assert.equal(local.comparison.rows[1].modeled_right_N,0)
    close(local.comparison.rows[2].modeled_left_N,178483.9633558,1e-5)
    await upload("readSensors",{...observations,rows:observations.rows.map(r=>({...r,right_N:-1}))})
    await says("residuals","refused")
    assert.equal((await download()).comparison,null)
    await upload("rideFile",sequences[3])
    await says("rideSource",sequences[3].profile_id)
    await ready()
    await el("gapPick").selectOption("1")
    await el("gapReload").click()
    await ready()
    assert.match(await el("gapSummary").textContent(),/1.032315 s.*reload incomplete/)
    await el("rideStep").fill("60")
    await ready()
    assert.match(await el("rideNow").textContent(),/through 1.22 ms · 38.9 N·s/)
    const interrupted=await download("reopening.json")
    const pulse=interrupted.ride_window.reload
    assert.deepEqual(interrupted.input.ride.record,sequences[3])
    assert.equal(pulse.side,"left")
    assert.equal(pulse.reload_Ns,null)
    assert.equal(pulse.samples.length,6)
    close(pulse.samples.at(-1).through_s,1.033535889758415)
    save("reopening.png",await el("ridePanel").screenshot())
    await el("unilateral").uncheck()
    await ready()
    assert.ok(await el("gapPanel").isHidden())
    const off=await download()
    assert.equal(off.ride.unilateral,undefined)
    assert.equal(off.ride_window,undefined)
    assert.equal(off.comparison,null)
    assert.equal(await el("residuals").textContent(),"")
    await el("demoTwist").click()
    await el("rideMin").click()
    await ready()
    assert.match(await el("rightLoad").textContent(),/91.88 kN/)
    assert.equal(await el("rideMatch").textContent(),"Compare mean rail")
    await el("demoRide").click()
    await ready()
    assert.ok(await el("unilateralRow").isHidden())
    await page.goto("about:blank")
    await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
    await page.goto(current+"#separation")
    await ready()
    assert.equal(await canvas.getAttribute("data-backend"),"exact-webgl")
    assert.match(await el("rightLoad").textContent(),/Gap 1.548 mm/)
    assert.deepEqual(errors,[])
    console.log("browser · 12 openings, 801 samples × 2 wheels, 81-step reload, missed gap at 390px, rates, control, sensors, WebGL",current)
  }finally{await b.close()}
}

if(require.main===module&&process.argv.includes("--browser"))
  browser().catch(e=>{console.error(e);process.exitCode=1})
else if(require.main===module){
  mechanics()
  const rows=refinement(coupled())
  distributed()
  rates()
  records()
  if(process.argv.includes("--sweep")){
    sweep(rows)
    reopening()
  }
}
