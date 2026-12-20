// BDX-0085. Piecewise straight vertical alignment, point masses at vehicle
// centres. All public stations in this module are metres ALONG the rail.
const {work,forces,fuelEnergy,pound}=require("./traction.js")

function section(rows,s){
  let lo=0,hi=rows.length
  while(hi-lo>1){
    const i=(lo+hi)>>1
    if(rows[i][0]<=s)lo=i
    else hi=i
  }
  return lo
}

function orient(source,reverse){
  const knots=source.knots
  let distance=0
  const spans=[]
  for(let i=1;i<knots.length;i++){
    const [a,h]=knots[i-1], [b,k]=knots[i]
    const slope=(k-h)/(b-a)
    if(!(b>a && Number.isFinite(slope) && Math.abs(slope)<=source.grade_limit+1e-10))
      throw Error("Invalid alignment")
    const length=Math.hypot(b-a,k-h)
    spans.push([a,distance,slope,length])
    distance+=length
  }
  if(!spans.length||knots[0][0]!==0||knots.at(-1)[0]!==source.path.at(-1)[0])
    throw Error("Incomplete profile")
  function rail(x){
    const [a,start,slope]=spans[section(spans,x)]
    const s=x===knots.at(-1)[0]?distance:start+(x-a)*Math.hypot(1,slope)
    return reverse?distance-s:s
  }
  const order=rows=>reverse?rows.reverse():rows
  const path=order(source.path.map(([x,...rest])=>[rail(x),...rest]))
  const grades=order(spans.map(([x,start,g],i)=>[rail(reverse?knots[i+1][0]:x),reverse?-g:g]))
  const arcs=order(source.arcs.map((a,i)=>{
    const flipped=a.reverse!==reverse
    const [from,to]=flipped?[...a.source_nodes].reverse():a.source_nodes
    const left=rail(i===0?0:source.arcs[i-1].end_m),right=rail(a.end_m)
    return {id:a.id,from,to,start:Math.min(left,right),end:Math.max(left,right),
      tracks:a.tracks,page_sha256:a.page_sha256,source_miles:a.miles,reverse:flipped}
  }))
  return {path,grades,arcs,reverse,cross:source.cross.map(rail),end:distance}
}

function evaluate(route,engine,model,params){
  const p={...params,grade:0}
  const base=work(engine,model,p)
  const start=base.length, end=route.end
  if(!(start<end && start>0))throw RangeError("Whole train does not fit")
  const speed=p.mph*.44704
  const brakeLimit=engine.brake_kn*1000*p.engines
  const joules=fuelEnergy(engine,p.efficiency)
  const locoMass=engine.nominal_lb*pound
  const carMass=(base.mass-p.engines*locoMass)/p.cars
  const vehicles=[]
  let offset=0
  for(let i=0;i<p.engines+p.cars;i++){
    const loco=i<p.engines
    const length=loco?engine.pulling_m:model.size.length
    vehicles.push({offset:offset+length/2,mass:loco?locoMass:carMass})
    offset+=length
  }
  // Force changes only when one centre passes a grade break. Integrate
  // each interval exactly, never charging braking as negative diesel.
  const changes=new Set([start,end])
  for(const [s] of route.grades)for(const v of vehicles){
    const crossing=s+v.offset
    if(crossing>start&&crossing<end)changes.add(crossing)
  }
  const cuts=[...changes].sort((a,b)=>a-b)
  const intervals=[]
  let traction=0,braking=0,peak=0,peakBrake=0,failure=null
  for(let i=1;i<cuts.length;i++){
    const a=cuts[i-1],b=cuts[i],middle=(a+b)/2
    let gravity=0,resistance=0
    for(const v of vehicles){
      const grade=route.grades[section(route.grades,middle-v.offset)][1]
      const f=forces(v.mass,grade,p.rolling)
      gravity+=f.gravity
      resistance+=f.resistance
    }
    const demand=gravity+resistance,brake=Math.max(0,-demand)
    const kw=demand*speed/1000
    peak=Math.max(peak,demand)
    peakBrake=Math.max(peakBrake,brake)
    const feasible=demand<=base.available && brake<=brakeLimit
    if(!feasible&&!failure)failure={station_m:a,limit:brake>brakeLimit?"braking":"traction",
      demand_N:demand,available_N:brake>brakeLimit?brakeLimit:base.available}
    const gph=feasible&&kw>0?kw*3600000/joules:null
    intervals.push([a,{gravity,resistance,demand,brake,kw,feasible,gph,traction,braking}])
    traction+=Math.max(0,demand)*(b-a)
    braking+=brake*(b-a)
  }
  function at(s){
    if(!Number.isFinite(s)||s<start||s>end)throw RangeError("Outside whole-train route")
    const [a,f]=intervals[section(intervals,s)]
    return {...base,...f,gallonsPerMile:f.gph===null?null:f.gph/p.mph,
      tankHours:f.gph===null?null:p.engines*engine.usable_gal/f.gph,
      traction:f.traction+Math.max(0,f.demand)*(s-a),braking:f.braking+f.brake*(s-a),
      grade:route.grades[section(route.grades,s)][1],
      arc:route.arcs.find(r=>s<r.end)??route.arcs.at(-1)}
  }
  function advance(origin,seconds){
    if(failure||!Number.isFinite(seconds)||seconds<0)throw RangeError("Unavailable traversal")
    const initial=at(origin)
    const remaining=(end-origin)/speed,complete=seconds>=remaining
    const station=complete?end:Math.min(end,origin+seconds*speed)
    const now=at(station)
    const used=now.traction-initial.traction
    return {station,elapsed:Math.min(seconds,remaining),complete,
      gallons:used>0?used/joules:null,brake_kWh:(now.braking-initial.braking)/3600000}
  }
  const total=failure?null:{start_m:start,end_m:end,seconds:(end-start)/speed,
    traction_kWh:traction/3600000,brake_kWh:braking/3600000,
    traction_diesel_US_gal:traction>0?traction/joules:null,total_diesel_US_gal:null}
  // These are the exact stations where the net resistance can change.
  // A variable-speed run uses the same train without inheriting the
  // constant-speed power test or its work integral.
  const loads=intervals.map(([s,f])=>[s,f.demand])
  return {start,end,at,advance,total,failure,peak,peakBrake,brakeLimit,loads}
}
module.exports={orient,evaluate}
