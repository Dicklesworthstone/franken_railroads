// BDX-0091. One physical ordering for the dynamics, cameras and replay.
// Internal body, car and powered-unit indices start at zero. A locomotive
// keeps its unit number when moved through a block of freight.
const {pound}=require("./traction.js")
const edition="BDX-0092"
function arrange(engine,car,p,input,field){
  const {engines,cars,load}=p
  const {power,dt_s,command,duration_s}=input
  if(power!=null&&(!input.coupling||field||typeof power!=="object"||Array.isArray(power)))
    throw RangeError("Power placement requires individual motion")
  const {mid=0,rear=field?engines-field.head:0,after=0,delay_s=0,loading=0,
    changes=[]}=power??{}
  const head=engines-mid-rear
  if(![mid,rear,after].every(Number.isSafeInteger)||mid<0||rear<0||head<1||
    (mid?after<=0||after>=cars:after!==0)||![-1,0,1].includes(loading)||
    (cars===1&&loading!==0)||!Array.isArray(changes)||changes.length>32)
    throw RangeError("Invalid power or freight arrangement")
  function tick(seconds){
    const n=Math.round(seconds/dt_s)
    if(!Number.isFinite(seconds)||seconds<0||seconds>=duration_s||Math.abs(seconds-n*dt_s)>1e-12)
      throw RangeError("Command timing must fall on an integration step")
    return n
  }
  const delay=tick(delay_s)
  if(delay&&mid+rear===0)throw RangeError("No remote units for delay")
  const events=[[0,command]]
  for(const item of changes){
    if(!Array.isArray(item)||item.length!==2||!Number.isFinite(item[1])||Math.abs(item[1])>1)
      throw RangeError("Invalid command change")
    const step=tick(item[0])
    if(step<=events.at(-1)[0])throw RangeError("Unordered commands")
    events.push([step,item[1]])
  }
  const order=[],units=[]
  let offset=0
  function add(group,count){
    for(let j=0;j<count;j++){
      const unit=units.length,lag=group==="head"?0:delay
      const body={group,unit,offset,length:engine.pulling_m,kg:engine.nominal_lb*pound,
        command_edges:field?null:events.map(([n,target])=>[(n+lag)*dt_s,target])}
      units.push({i:unit,slot:order.length,offset,pull:0,lag,edge:-1})
      order.push(body)
      offset+=body.length
    }
  }
  add("head",head)
  for(let i=0;i<cars;i++){
    if(mid&&i===after)add("middle",mid)
    // A symmetric ramp changes the locations of mass, keeping the sum.
    const fraction=load+(loading?loading*Math.min(load,1-load)*(1-2*i/(cars-1)):0)
    const kg=(car.dimensions.light_lb+car.dimensions.limit_lb*fraction)*pound
    order.push({group:"freight",car:i,unit:null,offset,length:car.size.length,kg,load:fraction})
    offset+=car.size.length
  }
  add("rear",rear)
  function target(unit,step){
    if(field)return field.command(unit.i,step*dt_s)
    const n=step-unit.lag
    while(unit.edge+1<events.length&&events[unit.edge+1][0]<=n)unit.edge++
    return unit.edge<0?0:events[unit.edge][1]
  }
  return {order,units,target}
}

// Keep stopped cases visible but do not compare a short trial's maxima
// with a complete history. Use the last complete frame for speed and work.
function comparison(active,simulate){
  const {power}=active.input
  if(!power||!active.coupling)throw Error("Expected distributed power trial")
  const cases=[]
  function add(id,name,run){
    const f=run.frames.at(-1)
    cases.push({id,name,power:run.input.power,order:run.order,reason:run.reason,
      integrated_s:run.integrated_s,last_sample_s:run.last_sample_s,
      peak:run.coupling.peak,peak_slip_mps:run.peak_slip_mps,
      speed_mps:f.speed_mps,tail_mps:f.vehicles.speed_mps.at(-1),
      drive_J:f.drive_J,brake_J:f.brake_J,air_brake_J:f.air_brake_J,loss_J:f.gear_loss_J,residual_J:f.residual_J,
      history:run.frames.map(v=>[v.seconds,v.speed_mps,v.vehicles.speed_mps.at(-1),
        Math.max(0,...v.vehicles.force_N),-Math.min(0,...v.vehicles.force_N)])})
  }
  add("head","All at head",simulate({...power,mid:0,after:0,rear:0,delay_s:0}))
  if(power.delay_s)add("sync","In sync",simulate({...power,delay_s:0}))
  add("selected","Selected",active)
  const matched=cases.every(c=>!c.reason&&c.last_sample_s===active.input.duration_s)
  const last=cases.at(-1),head=cases[0]
  const difference=matched?{
    draft_N:last.peak.draft_N-head.peak.draft_N,buff_N:last.peak.buff_N-head.peak.buff_N,
    speed_mps:last.speed_mps-head.speed_mps,tail_mps:last.tail_mps-head.tail_mps,
    drive_J:last.drive_J-head.drive_J,brake_J:last.brake_J-head.brake_J
  }:null
  return {cases,matched,selected_minus_head:difference,
    columns:["seconds","lead_mps","tail_mps","sample_draft_N","sample_buff_N"],
    scope:"Design sensitivity only. All-head reference removes remote delay. Peaks cover all accepted steps. History samples are not peak envelopes."}
}

module.exports={arrange,comparison,edition}
