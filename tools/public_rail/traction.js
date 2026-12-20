// SI calculation shared by the grade view and the bench. Steady speed only.
// A force envelope is a necessary condition, never dispatch or braking authority.
const g = 9.80665
const pound = 0.45359237
const btuIT = 1055.05585262

function forces(mass,grade,rolling){
  const normal=mass*g/Math.hypot(1,grade)
  return {gravity:normal*grade,resistance:normal*rolling}
}
function fuelEnergy(engine,efficiency){
  return engine.lhv_btu_per_gal*btuIT*efficiency
}

function work(engine, model, {cars, engines, load, grade, mph, efficiency, rolling}) {
  if (![cars,engines,load,grade,mph,efficiency,rolling].every(Number.isFinite) ||
      !Number.isInteger(cars) || cars<1 || cars>200 || !Number.isInteger(engines) ||
      engines<1 || engines>12 || load<0 || load>1 || Math.abs(grade)>0.1 ||
      mph<=0 || mph>100 || efficiency<=0 || efficiency>1 || rolling<0 || rolling>0.05) {
    throw RangeError("Outside experiment limits")
  }
  const {light_lb,limit_lb,gross_lb} = model.dimensions
  if (light_lb+limit_lb !== gross_lb || !(gross_lb>limit_lb && limit_lb>0)) throw Error("Contradictory mass")
  const payload = limit_lb*load*pound
  const mass = (light_lb*pound+payload)*cars + engine.nominal_lb*pound*engines
  const length = cars*model.size.length + engines*engine.pulling_m
  const {gravity,resistance}=forces(mass,grade,rolling)
  const speed = mph*0.44704
  const demand = gravity+resistance
  const available = 1000*engines*Math.min(engine.continuous_kn, engine.kw/speed)
  const kw = demand*speed/1000
  const brake = Math.max(-demand,0)
  const feasible = demand<=available && brake<=engine.brake_kn*1000*engines
  // No idle, cooling or accessory fuel model. No regenerative fuel credit.
  const gph = feasible && kw>0 ? kw*3600000/fuelEnergy(engine,efficiency) : null
  return {mass,length,payload,gravity,resistance,available,demand,kw,brake,feasible,
    gph, gallonsPerMile:gph===null?null:gph/mph,
    tankHours:gph===null?null:engines*engine.usable_gal/gph}
}

function pose(path, station) {
  if (!Number.isFinite(station) || station<0 || station>path.at(-1)[0]) throw RangeError("Outside route")
  let lo=0, hi=path.length-1
  while (hi-lo>1) {
    const i=(lo+hi)>>1
    if (path[i][0]<=station) lo=i
    else hi=i
  }
  const a=path[lo], b=path[hi], mix=(station-a[0])/(b[0]-a[0])
  return [1,3,2].map(i=>a[i]+mix*(b[i]-a[i]))
}
// Horizontal chainage differs from distance along the sloping rail.
function traverse(p,k,start,end,seconds) {
  if(!k.feasible || ![start,end,seconds].every(Number.isFinite) || seconds<0 || end<start)
    throw RangeError("Unavailable traversal")
  const horizontalSpeed=p.mph*.44704/Math.hypot(1,p.grade)
  const elapsed=Math.min(seconds,(end-start)/horizontalSpeed)
  return {station:Math.min(end,start+elapsed*horizontalSpeed), elapsed,
    gallons:k.gph===null?null:k.gph*elapsed/3600, complete:seconds>=(end-start)/horizontalSpeed}
}
module.exports={work,pose,traverse,forces,fuelEnergy,pound}
