// Weight-only comparison against the archived manufacturer records. This
// experiment has no authority to assign a car or change the event stream.
const oneKg=100000000n,lb=45359237n
const ceil=(a,b)=>(a+b-1n)/b
function requireValue(ok){
  if(!ok)throw Error("Incomplete or inconsistent whole-car record")
}
function record(model){
  const {dimensions:d,source,published}=model
  requireValue(source?.accepted&&/^[a-f0-9]{64}$/.test(source.sha256)&&
    ["Length, Over Couplers","Length, Over Pulling Faces"].includes(d?.length_basis)&&
    !!published[d.length_basis]&&Math.abs(model.size.length*1000-d.length_mm)<=.500001)
  const limit=["Load Limit","Capacity/Load Limit","Load Limit/Capacity"].filter(k=>Object.hasOwn(published,k))
  requireValue(limit.length>0&&[d.length_mm,d.light_lb,d.limit_lb,d.gross_lb].every(x=>Number.isSafeInteger(x)&&x>0))
  const pounds=(key,n)=>requireValue(/^[1-9]\d{0,2}(?:,\d{3})* lbs\.?$/.test(published[key])&&
    Number.parseInt(published[key].replaceAll(",",""),10)===n)
  pounds("Light Weight",d.light_lb)
  pounds("Gross Rail Load",d.gross_lb)
  for(const key of limit)pounds(key,d.limit_lb)
  requireValue(d.light_lb+d.limit_lb===d.gross_lb)
  const capacity=BigInt(d.limit_lb)*lb/oneKg
  requireValue(capacity>0n)
  return {model,capacity,light:BigInt(d.light_lb)*lb,length:BigInt(d.length_mm)}
}

// The initial and post-pickup rosters can differ. Preserve the selected
// locomotive block, mass difference from empties, and assigned speed.
function assignment(consist,emptyKg,speed){
  const freight=consist.cars.filter(c=>!c.locomotive)
  const locos=consist.cars.filter(c=>c.locomotive)
  const count=BigInt(freight.length)
  const engines=locos.reduce((n,c)=>n+BigInt(c.length),0n)
  const poweredKg=locos.reduce((n,c)=>n+c.mass,0n)
  requireValue(count>0n&&engines>0n&&speed>0n&&emptyKg>0n&&
    freight.every(c=>c.type==="empty"?c.mass===emptyKg:c.type==="loaded"&&c.mass>emptyKg))
  const mass=consist.mass,payload=mass-poweredKg-emptyKg*count,length=BigInt(consist.distance)
  requireValue(mass===poweredKg+freight.reduce((n,c)=>n+c.mass,0n)&&
    length===engines+freight.reduce((n,c)=>n+BigInt(c.length),0n))
  return {engines,poweredKg,emptyKg,mass,payload,count,length,speed,ms:ceil(length*1000n,speed)}
}

function compare(base,car,byMass){
  const {engines,poweredKg,payload,speed}=base
  // One kilogram is the smallest allocation. A remainder goes on distinct
  // cars. Never round the per-car limit up or round tare before summing.
  const minimum=payload?ceil(payload,car.capacity):null
  const count=byMass&&minimum?minimum:base.count
  const smallest=payload/count,largest=ceil(payload,count)
  const slack=count*car.capacity-payload
  const length=engines+car.length*count
  const ms=ceil(1000n*length,speed)
  const mass=slack<0n?null:poweredKg+payload+(count*car.light+oneKg/2n)/oneKg
  return {minimum,count,smallest,largest,slack,length,ms,mass,dt:ms-base.ms}
}

module.exports={record,assignment,compare}
