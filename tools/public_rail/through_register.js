import spec from "./through_scenarios.js"
import record from "./through_book.js"
import work from "./work_book.js"
import {el,text,node,button,press,pair,table,clock,hm,duration,amount,whole} from "./through_dialog.js"

const {title,yardNames,engine}=spec
const freight=t=>t.consist.filter(id=>id<=19)
function conflict(r,api){
  const {t,s}=r,body=el("Holds")
  body.replaceChildren(pair("Requested departure",clock(s.depart)))
  if(t.power)body.append(pair("Engine "+engine(t.id)+" turnaround",duration(t.power)))
  if(t.crew)body.append(pair("Crew wait",duration(t.crew)))
  if(!t.traffic)body.append(node("p","No hold for another movement or track protection."))
  else{
    body.append(pair("Conflict delay",duration(t.traffic)))
    for(const {use,other,shift,next} of r.proof){
      const who=other.who?title(other.who):"Track crew"
      const line=node("div",null,"tfConflict")
      const why="At a "+clock(t.go+shift)+" start, "+title(t.id)+" would need "+use.what+
        " at "+clock(use.start+shift)+". "+who+" holds it from "+clock(other.start)+
        " to "+clock(other.end)+". Delay the start "+duration(next-shift)+"."
      // The proposed interval is counterfactual. Jump only to the recorded
      // resource owner or actual work event, never move this train early.
      line.append(node("span",why),button("See "+who,()=>api.clock(other.start)))
      if(other.who)line.append(button("Inspect "+who,()=>api.inspect(other.who)))
      body.append(line)
    }
    body.append(node("p","Conflicts reconstructed from section lengths, train lengths, turnout use and rear clearance. "+
      "These explain the recorded delay. The proposed starts are hypothetical.","tfHint"))
  }
  body.append(pair("Actual departure",clock(t.go)))
}
function locomotive(plan,r){
  const {t,s}=r,id=engine(t.id)
  const trips=plan.routes.filter(k=>engine(k.t.id)===id)
  const used=q=>q.path.reduce((n,p)=>n+p.ml,0)
  const before=2000000-trips.filter(q=>q.t.go<t.go).reduce((sum,q)=>sum+used(q),0)
  const line=node("div")
  line.append(pair("Locomotive "+id,trips.map(q=>title(q.t.id)).join(" → ")),
    pair("Power free at "+yardNames[s.to],clock(t.tail+10*work.minute)),
    pair("Head meter",whole(used(r))+" mL"),
    pair("Tank before → after",whole(before)+" → "+whole(before-used(r))+" mL"))
  return line
}
function crew(t){
  const line=node("div"),cost=record.wages(t)
  line.append(pair("Engineer "+t.people[0]+" · conductor "+t.people[1],amount(cost[0]+cost[1])+" est."),
    pair("Called → report",hm(t.report-work.hour)+" → "+hm(t.report)),
    pair("Operating",duration(t.tail-t.go)),pair("Released",clock(t.release)))
  return line
}
function service(r){
  const {t,s}=r,line=node("div")
  line.append(pair("Length",r.length/1000+" m"),pair("Speed",t.speed/1000+" m/s"),
    pair("Route",whole(r.distance/1000)+" m"),pair("Slot limit",s.slots+" study cars"))
  return line
}
function manifest(plan,r,api){
  const {t,s}=r
  const booked=record.capacityAt(plan.state,s.cut)[t.id-1],carried=freight(t)
  const list=el("Manifest")
  list.replaceChildren()
  for(const [label,ids,at] of [["Reserved at cutoff",booked,s.cut],["Actually carried",carried,t.go]]){
    const line=node("div",null,"tfActions")
    line.append(node("span",label+" · "+ids.length))
    for(const id of ids){
      const b=button("Car "+id,()=>api.car(id,at))
      if(!carried.includes(id))b.className="tfLate"
      line.append(b)
    }
    list.append(line)
  }
  const note=t.id>2?"Also carried car "+t.consist[0]+", outside the 19 study cars.":
    t.id===1?"Cars 18 and 19 were added in the origin switch.":"These empties are due at the loader."
  list.append(node("p",note,"tfHint"))
}
function trace(r,api){
  const lines=r.path.map((p,i)=>{
    const time=t=>button(clock(t),()=>api.clock(t))
    const gap=i?p.enter-r.path[i-1].exit:0
    return ["§"+p.unit,whole(p.length/1000),time(p.enter),time(p.exit),time(p.clear),duration(gap),whole(p.ml)]
  })
  el("Sections").replaceChildren(table(["Section","m","Head in","Head out","Rear out","Dwell before","mL"],lines),
    node("p","Select a time to return to the route. Rear crossings between section ends use the consist length and speed.","tfHint"))
}
export function register(plan,selected,api){
  const rows=plan.routes.map(({t,s})=>{
    const go=button(title(t.id),()=>api.inspect(t.id))
    press(go,t.id===selected)
    go.dataset.register=t.id
    const early=t.tail<s.arrive
    const diff=t.tail===s.arrive?"On schedule":duration(s.arrive-t.tail)+(early?" early":" late")
    return [go,yardNames[s.from],yardNames[s.to],hm(s.cut),hm(s.depart),clock(t.go),hm(s.arrive),
      clock(t.tail),node("span",diff,early?"tfGood":"tfLate"),freight(t).length+"/"+s.slots]
  })
  el("Schedule").replaceChildren(table(["Train","From","To","Close","Plan dep.","Departed",
    "Plan arr.","Rear clear","Difference","Cars"],rows))
  const r=plan.routes[selected-1],{s,t}=r
  text("RouteName",title(selected)+" · "+yardNames[s.from]+" → "+yardNames[s.to])
  el("TrainActions").replaceChildren(button("Watch departure",()=>api.clock(t.go)),
    button("See yard",()=>api.stop(s.to,t.tail)),button("Watch arrival in 3D",()=>api.track(selected),"tfPrimary"))
  el("Resources").replaceChildren(service(r),locomotive(plan,r),crew(t))
  manifest(plan,r,api)
  conflict(r,api)
  trace(r,api)
}
