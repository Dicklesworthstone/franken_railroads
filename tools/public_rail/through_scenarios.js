// The workbook is an observer of a Rust haulage replay. Generate a separate
// owner-service scenario on the same infrastructure and compare the incoming
// movements. Nothing here supplies a car's actual readiness or arrival.
const {minute,seeds,normal,sites,starts:cadence,program,expect}=require("./work_book.js")
const freight=require("../../fixtures/shortline/retimed-freight.json")
const equipment=require("../../fixtures/shortline/replay-equipment.json")
const staff=require("../../fixtures/shortline/replay-crews.json")
const {rates}=require("../../fixtures/shortline/replay-fuel.json")
const zero=430*minute // 07:10 on day 0 of the runner's synthetic UTC clock.
const tick=min=>zero+min*minute
const horizon=tick(390)
const starts=[...cadence,21,22,26].sort((a,b)=>a-b)
const schema="frr.through-freight/v1"
const groups=[
  {name:"east",from:1,to:2,base:58,first:7,ids:[1,2,3,4,5,6,7,8,18,19]},
  {name:"west",from:2,to:1,base:72,first:6,ids:[9,10,11,12,13,14,15,16,17]}
]
const yardNames=["","West yard","East yard","Junction","Loader","Mill"]
const cars=groups.flatMap(g=>g.ids)
const trains=Array.from({length:11},(_,i)=>i+1)
const variants=Array.from({length:16},(_,i)=>i)
const title=id=>id<3?(id===1?"East":"West"):id<9?
  (id%2?"E":"W")+Math.floor((id-1)/2):"M"+(id-8)
function policy(mask){
  expect(variants.includes(mask),"Unknown freight plan")
  return {crews:1+(mask&1),hold:mask&2?12:0,junction:mask&4?2:1,extra:!!(mask&8)}
}
// Keep promises fixed even when a first train is retimed or a later train
// unexpectedly gets the freight. The incoming pickup really adds 18 and 19.
function demand(){
  return groups.flatMap((g,d)=>g.ids.map((car,i)=>({
    priority:0,release:{car,shipment:100+car,promise:200+car,origin:g.from,destination:d?4:5,ready_ms:tick(-22)},
    promised_delivery_ms:tick((d?108:148)+(i<g.first?0:55))
  })))
}
function services(mask){
  const {hold,extra}=policy(mask)
  const rows=[]
  function add(train,name,from,to,cut,depart,arrive,slots,inbound,standard){
    rows.push({train,name,from,to,cut:tick(cut),depart:tick(depart),arrive:tick(arrive),slots,
      inbound,standard:standard*minute,symbol:10+train})
  }
  for(const [d,g] of groups.entries()){
    add(1+d,g.name,g.from,g.to,-10,0,d?55:42,g.ids.length,[],0)
    for(const [i,gap] of [hold,55,125].entries()){
      const cut=g.base+gap,slots=i===0?g.first:i===2&&extra?(d?5:6):4
      add(3+d+2*i,g.name+"-"+(i+1),g.to,d?4:3,cut,cut+5,cut+28,slots,[g.name],2)
    }
  }
  for(const [i,cut] of [107,162,232].entries()){
    add(9+i,"mill-"+(i+1),3,5,cut,cut+5,cut+38,i===0?7:extra&&i===2?6:4,
      ["east-1","east-2","east-3"].slice(0,i+1),4)
  }
  return rows.sort((a,b)=>a.train-b.train)
}
function taskMs(terminal,id){
  switch(terminal){
    case 1:return 150000+7000*(id%4)
    case 2:return 180000+7000*(id%4)
    case 3:return 240000+11000*(id%3)
    case 4:return 360000
    case 5:return 600000
    default:throw Error("Unknown terminal")
  }
}
function engine(train){
  if(train>=9)return 301+train-9
  if(train<=4)return train%2?101:201
  return (train%2?200:100)+Math.floor(train/2)
}
function resources(rows){
  const employees=[],units=[],assignments=[],duties=[],calls=[]
  for(const {train,from} of rows){
    const locomotive=engine(train)
    if(!units.some(u=>u.id===locomotive)){
      units.push({id:locomotive,carrier:1,yard:from,available_ms:train>=9?tick(97+40*(train-9)):0,
        serviceable:true,mass_kg:180000,length_mm:22000})
    }
    duties.push({train,locomotives:1,powered:1,turnaround_ms:10*minute})
    assignments.push({train,units:[{locomotive,powered:true}]})
    for(const [i,spec] of staff.roster.employees.slice(0,2).entries()){
      const employee=100*train+i+1
      employees.push({...spec,employee,terminal:from,board_rank:employee})
    }
    calls.push({train,terms:train===2?staff.westbound:staff.eastbound})
  }
  const crew={version:staff.version,territory:staff.territory,jurisdiction:staff.jurisdiction,
    roster:{regimes:staff.roster.regimes,employees},calls,execute_duties:true,
    wait_for_crew:{retry_ms:minute,max_wait_ms:240*minute}}
  const power={units,duties,assignments,wait_for_power:true}
  const tanks=units.map(({id})=>({locomotive:id,capacity_ml:5000000,opening_ml:2000000}))
  return {crew,power,fuel:{rates,tanks,pads:[],supplies:[],refuels:[]},equipment}
}
function scenario(control,job,mask){
  const seed=control.model.source.seed
  expect(seeds.includes(seed),"Wrong operating day")
  const {crews,junction}=policy(mask),rows=services(mask)
  const incoming=structuredClone(freight)
  for(const {name} of groups)incoming[name].ready_ms+=zero
  for(const cut of incoming.switches)cut.at_ms+=zero
  const physical={card:"shortline-mini/v1",seed:Number(seed),freight:incoming,
    yards:["yard","interchange",{customer:1},{customer:2},{customer:3}]
      .map((terminal,i)=>({yard:i+1,terminal,servers:i<2?crews:i===2?junction:i===3?2:1})),
    bindings:[],jobs:[],onward:[],...resources(rows)}
  if(job){
    const {site,start,work}=job
    expect(Object.hasOwn(sites,site)&&starts.includes(start)&&normal.includes(work),"Unknown freight window")
    const workPlan=program(control,site,start,work)
    const {window}=workPlan.possessions[0]
    window.start+=zero
    window.end+=zero
    physical.possessions=workPlan.possessions
  }
  const timetable={plan:7,version:2,services:[],connections:[]},capacities=[]
  for(const {train,name,symbol,from,to,cut,depart,arrive,slots,inbound,standard} of rows){
    timetable.services.push({name,symbol,section:1,carrier:1,block:30+symbol,from,to,
      cutoff_ms:cut,depart_ms:depart,arrive_ms:arrive})
    capacities.push({service:name,cars:slots})
    for(const source of inbound)timetable.connections.push({inbound:source,outbound:name,standard_ms:standard})
    if(train<3)physical.bindings.push({train:name,movement:name,service_day:0})
    else{
      // A through car is already on each local, so a service still runs
      // when every study car misses it. Slots count only study bookings.
      incoming.cars.push({id:30+train,loaded:train<9,length_mm:21000})
      physical.onward.push({train,movement:name,service_day:0,cars:[30+train],locomotives:1,powered:1,
        locomotive_length_mm:22000,speed_limit_mm_s:16000,notch:8,rail:"dry",ruling_grade_ppm:0})
    }
    for(const car of groups[to===1||to===4?1:0].ids){
      physical.jobs.push({car,train:train<3?name:train,yard:to,duration_ms:taskMs(to,car)})
    }
  }
  const boardings=cars.map(car=>({car,leg:1,same_tick:"before_close",report_lag_ms:8*minute}))
  return {timetable,capacities,batches:[{at_ms:tick(-15),requests:demand()}],boardings,physical}
}
function nameOf(seed,job,mask){
  return [seed,job?[job.site,job.start,job.work].join("-"):"control","p"+mask].join("-")
}
function grid(){
  const tasks=[]
  for(const seed of seeds)for(const mask of variants)tasks.push({seed,job:null,mask})
  for(const site of Object.keys(sites))for(const start of starts)for(const work of normal)
    for(const seed of seeds)for(const mask of variants)tasks.push({seed,job:{site,start,work},mask})
  return tasks
}
module.exports={schema,zero,horizon,tick,starts,groups,cars,trains,yardNames,variants,title,policy,
  demand,services,taskMs,engine,scenario,nameOf,grid}
