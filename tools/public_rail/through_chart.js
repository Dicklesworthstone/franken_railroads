// Resource time charts. Every colored interval is half open and covers
// native work or movement on one day. Markers and plan lines never enter
// the occupancy set. The display window clips those intervals only at draw.
const {minute,expect}=require("./work_book.js")
const {tick,horizon,policy,title,yardNames,cars}=require("./through_scenarios.js")
const first=tick(-15)
const modes={
  sections:"Section use",
  trains:"Train duties",
  cars:"Car journeys",
  teams:"Yard teams"
}
const keys={
  movement:["On train","#89dbc6"],other:["Other train","#70a6d6"],work:["Protection","#d6a6ed"],
  duty:["On duty","#7f8eab"],wait:["Departure hold","#ffba76"],dwell:["Stop","#ffd071"],
  queue:["Queue","#f3c271"],job:["Handling","#b79ef4"],connection:["At terminal","#6da0c8"],
  held:["Held","#ffa28d"],origin:["At origin","#71899d"]
}
const labels={
  sections:["movement","other","work"],trains:["movement","duty","wait","dwell"],
  cars:["origin","movement","queue","job","connection","held"],teams:["job"]
}
function lane(id,name,full=name){
  return {id,name,full,spans:[],marks:[],scheduled:null}
}
function put(row,start,end,key,detail,data={}){
  expect(Number.isSafeInteger(start)&&Number.isSafeInteger(end)&&first<=start&&start<=end&&end<=horizon,
    "Outside chart period")
  if(end!==start)row.spans.push({start,end,key,detail,...data})
}
function mark(row,at,detail,type){
  expect(Number.isSafeInteger(at)&&at>=first&&at<=horizon,"Outside marker period")
  row.marks.push({at,detail,type})
}
function finish(rows){
  for(const row of rows){
    row.spans.sort((a,b)=>a.start-b.start)
    row.marks.sort((a,b)=>a.at-b.at)
    let until=first
    for(const s of row.spans){
      expect(s.start>=until,"Simultaneous claims on "+row.full)
      until=s.end
    }
    row.ticks=[...new Set([...row.spans.flatMap(s=>[s.start,s.end]),...row.marks.map(s=>s.at)])].sort((a,b)=>a-b)
  }
  return rows
}
function sections(plan,focus){
  // The main (including the two legs of the loop), then the siding and
  // the branches in first-use order. Preserve the native section numbers.
  const ids=new Set(plan.routes.flatMap(r=>r.path.map(p=>p.unit)))
  return [...ids].map(id=>{
    const row=lane(id,"§"+id,"Section "+id)
    for(const claim of plan.held.get("section/"+id)){
      const {start,end,who}=claim
      if(!who){
        put(row,start,end,"work","Track crew",{short:"Work"})
        continue
      }
      const r=plan.routes[who-1],carried=r.t.consist.includes(focus)
      put(row,start,end,carried?"movement":"other",title(who)+(carried?" with car "+focus:""),
        {train:who,short:title(who)})
    }
    return row
  })
}
function trains(plan){
  return plan.routes.map(({t,s,path})=>{
    const row=lane(t.id,title(t.id),title(t.id)+" · "+yardNames[s.from]+" → "+yardNames[s.to])
    const data={train:t.id}
    row.scheduled={start:s.depart,end:s.arrive}
    mark(row,s.cut,"Cutoff","cut")
    mark(row,s.depart,"Requested departure","plan")
    mark(row,s.arrive,"Planned arrival","plan")
    put(row,t.report,s.depart,"duty","Reported",data)
    put(row,s.depart,s.depart+t.power,"wait","Waiting for power",data)
    put(row,s.depart+t.power,s.depart+t.power+t.crew,"wait","Crew delay",data)
    put(row,s.depart+t.power+t.crew,t.go,"wait","Conflict hold",data)
    for(const [i,p] of path.entries()){
      if(i)put(row,path[i-1].exit,p.enter,"dwell","Stopped before §"+p.unit,data)
      put(row,p.enter,p.exit,"movement","Head in §"+p.unit,{...data,short:"§"+p.unit})
    }
    put(row,path.at(-1).exit,t.tail,"movement","Drawing clear",data)
    put(row,t.tail,t.release,"duty","After rear clearance",data)
    mark(row,t.tail,"Actual arrival","arrive")
    return row
  })
}
function teams(plan){
  const {crews,junction}=policy(plan.entry.mask)
  const rows=[0,crews,crews,junction,2,1].map((n,yard)=>Array.from({length:n},(_,i)=>
    lane(yard+"-"+i,yardNames[yard].split(" ")[0]+" "+(i+1),yardNames[yard]+" · team "+(i+1))))
  for(const c of plan.state.journeys)for(const v of c.visits){
    const yard=plan.table[v.train-1].to
    put(rows[yard][v.server],v.start,v.done,"job","Car "+c.id+" from "+title(v.train),
      {yard,car:c.id,train:v.train,short:String(c.id)})
  }
  return rows.flat()
}
// Account for every millisecond from first booking to customer arrival.
// Final unloading is a resource use on the teams chart, outside transit.
// For an undelivered car, bound the observation at the replay horizon.
function journey(plan,c){
  const row=lane(c.id,"Car "+c.id)
  const stop=c.arrival??horizon
  mark(row,c.due,"Original promise","due")
  if(c.arrival!==null)mark(row,c.arrival,"Customer arrival","arrive")
  const held=c.attempts.find(a=>a.miss?.blocked)?.miss.at
  expect((held===undefined)===(c.arrival!==null),"Missing end of car itinerary")
  for(const a of c.attempts){
    const s=plan.table[a.train-1]
    mark(row,s.cut,title(a.train)+(a.miss?" missed":" cutoff met"),a.miss?"miss":"cut")
    if(a.miss)mark(row,a.miss.at,a.miss.replace?"Rebooked":"No new reservation","report")
  }
  let at=first
  for(const [i,v] of c.visits.entries()){
    const {s,t}=plan.routes[v.train-1]
    expect(t.consist.includes(c.id),"Car absent from physical movement")
    put(row,at,t.go,i?"connection":"origin","At "+yardNames[s.from],{yard:s.from,car:c.id})
    put(row,t.go,t.tail,"movement",title(t.id)+" to "+yardNames[s.to],{train:t.id,short:title(t.id),car:c.id})
    if(t.tail===c.arrival){
      expect(i===c.visits.length-1,"Movement after customer arrival")
      at=t.tail
      break
    }
    const data={yard:s.to,car:c.id}
    put(row,t.tail,v.start,"queue","Queue at "+yardNames[s.to],data)
    put(row,v.start,v.done,"job",yardNames[s.to]+" · team "+(v.server+1),data)
    at=v.done
  }
  if(held!==undefined){
    const yard=plan.table[c.visits.at(-1).train-1].to
    put(row,at,held,"connection","Awaiting report at "+yardNames[yard],{yard,car:c.id})
    put(row,held,stop,"held","Held at "+yardNames[yard],{yard,car:c.id})
  }
  const totals={}
  let cursor=first
  for(const s of row.spans){
    expect(s.start===cursor,"Unaccounted time between legs")
    totals[s.key]=(totals[s.key]??0)+(s.end-s.start)
    cursor=s.end
  }
  expect(cursor===stop,"Car transit does not end at the observed boundary")
  row.transit={totals,arrived:c.arrival!==null,elapsed:stop-first}
  return row
}
function rows(plan,mode,focus){
  expect(cars.includes(focus),"Unknown focus car")
  switch(mode){
    case "sections":return finish(sections(plan,focus))
    case "trains":return finish(trains(plan))
    case "teams":return finish(teams(plan))
    case "cars":return finish(cars.map(id=>journey(plan,plan.cards.get(id).c)))
    default:throw Error("Unknown time chart")
  }
}
function instant(row,t){
  return row.spans.find(s=>s.start<=t&&t<s.end)
}
function zoom(t,minutes){
  expect(Number.isSafeInteger(t)&&first<=t&&t<=horizon&&[0,90,20,2].includes(minutes),"Invalid time chart range")
  const span=minutes?minutes*minute:horizon-first
  const start=Math.max(first,Math.min(horizon-span,t-span/2))
  return {start,end:start+span}
}
module.exports={first,modes,keys,labels,instant,zoom,rows,journey}
