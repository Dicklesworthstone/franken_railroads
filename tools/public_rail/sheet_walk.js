// The tour is an index into an existing native sheet. It carries no
// alternative timetable or prices and is only offered for bundled examples.
const line=require("./sheet_line.js")
const stock=require("./sheet_stock.js")

function tour(plan,data){
  const {model,model:{events,duties}}=plan
  const at=i=>events[i-1]
  const first=(kind,stage)=>events.find(e=>e.action.kind===kind&&(stage===undefined||e.action.stage===stage))?.i
  const last=(kind,stage)=>events.findLast(e=>e.action.kind===kind&&(stage===undefined||e.action.stage===stage))?.i
  const head=(j)=>plan.trains[j].route[0].span.enter
  const finish=j=>plan.trains[j].route.at(-1).span.clear
  const group=n=>n.toLocaleString("en-US")
  const steps=[]
  function add(id,title,i,explanation,options={}){
    if(!Number.isInteger(i)||i<0||i>events.length)throw Error("Missing Shortline event for "+id)
    steps.push({id,title,i,explanation,...options})
  }
  if(duties){
    add("report","Two crews report",last("crew","other_mandatory_service"),
      "Four people have reported. Each pair has one open interval. Back up one event to find only the first pair on duty at this same time.")
  }
  const pickup=first("switch")
  const initial=data.services[0].changes[0].stock
  const east=data.services[0].final
  add("before","Before the pickup",pickup-1,
    "East has "+initial.cars.length+" vehicles including the locomotive. The departure card shows the longer planned train. Compare it with the actual strip below.",
    {lens:"whole"})
  add("pickup","The consist grows",pickup,
    "East picks up cars "+at(pickup).action.pick_up.join(" and ")+". The train gains "+group((east.mass-initial.mass)/1000n)+
    " t. Use Clearance to inspect a car against the tangent outline. Compare the payload with published car sizes below.",
    {lens:"vehicle",index:east.cars.length-1})
  const transfer=first("refuel"),bill=at(transfer).fuel[0]
  add("transfer","Fuel for a spare",transfer,
    "Pad "+bill.pad+" supplies "+group(BigInt(bill.millilitres))+" mL to L"+bill.locomotive+
    ". Check the shaded tanks below to see which locomotives will burn fuel. Step back one event to compare the balances.",
    {lens:"whole",detail:"Fuel"})
  if(model.work.length){
    add("overrun","A deadline passes",first("work","overrun"),
      "The requested deadline has passed. Maintenance still holds the line. Completion and clearance are separate events.")
    add("handoff","A track release",first("work","released"),
      "Protection has ended. Step forward once for each train entry. Both trains enter at the same clock time."+
      (duties?" Step twice more to close preparation and begin operating.":""))
  }
  const ready=duties?last("crew","operating"):Math.max(head(0),head(1))
  add("draw","Can East pull the load?",ready,
    "East is assigned "+(Number(plan.trains[0].speed)/1000).toFixed(3)+" m/s. Open the force curves below. Focus Test speed and press Right once. See how a single mm/s changes the sign of the reserve.",
    {lens:"truck",detail:"Lab"})
  const full=line.project(plan,events.length)
  const w=line.waits(plan,full).find(w=>w.dt>0n)
  if(!w)throw Error("Missing Shortline meet")
  const j=plan.trains.findIndex(t=>t.r.dir===w.dir)
  const post=stock.posts(data,plan,j).find(p=>p.exit===w.exit)
  const busy=w.intervals.find(r=>r.owner&&r.owner!=="Work")
  add("wait","Waiting for the meet",w.exit,
    w.dir+" has stopped at the end of "+w.unit+". Its rear holds the section. The adjacent track can be free even while this train waits.",
    {unit:w.unit})
  if(busy)add("opposing","The other train passes",busy.from,
    busy.owner+" now occupies section "+w.next+". The timetable keeps "+w.dir+" at the boundary. Inspect the section counters below.",
    {unit:w.next})
  add("turnout","Through the turnout",w.entry,
    w.dir+" starts moving through the turnout. Use Watch at 1× to see the whole train pass the post. The axle count estimates passage from distance and speed.",
    {lens:"passage",train:j,unit:w.unit})
  add("axles","Every axle is past",line.indexAt(events,post.axle),
    "The final wheelset has passed. The car extends beyond that wheelset. The track is still held. Choose Rear clear or step to the next commit.",
    {lens:"passage",train:j,unit:w.unit,time:post.axle})
  add("clear","The rear releases track",post.clear,
    "The kernel clears section "+w.unit+". The rear held it for another "+group(post.rear)+
    " ms after the head entered section "+w.next+". Open the wait details to separate occupation from idle track.",
    {unit:w.unit,wait:true})
  if(duties){
    const completed=Math.max(finish(0),finish(1))
    add("arrived","Both trains have cleared",completed,
      "The wheels are off the modeled line. Step once to finish the second operating interval. The employees still have to secure the train and hand it over.",
      {chart:true})
    add("partial","One crew is released",first("crew","released"),
      "Only the first pair has posted amounts. The second pair is still on duty. An incomplete total cannot be compared to the final cost.",
      {chart:true})
    add("cost","The cost of waiting",last("crew","released"),
      "Both crews are released. In the difference table below, compare Prep & wait with Operating. The same movement fuel can accompany different labor costs.",
      {component:"activity:other_mandatory_service"})
  }else{
    add("fuel","Fuel at the finish",events.length,
      "Compare the final balances with the other schedule. The model meters powered head travel. It omits idling and yard work.",
      {lens:"whole",detail:"Fuel"})
  }
  return steps.sort((a,b)=>a.i-b.i||(a.time!==undefined?1:0)-(b.time!==undefined?1:0))
}

module.exports={tour}
