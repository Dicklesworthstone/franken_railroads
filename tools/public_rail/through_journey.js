// One persistent car identity across the planner, terminal tasks, native
// switches and running consists. Final outcomes are separate from the clock.
import spec from "./through_scenarios.js"
import pricing from "./through_plan.js"
import replay from "./through_timeline.js"
import {margin} from "./through_margin.js"
import {el,text,node,button,press,pair,clock,hm,duration,color,route,outcome,amount} from "./through_dialog.js"

const {title,yardNames}=spec
function other(c){
  if(!c)return "No result"
  return c.arrival===null?"No arrival":clock(c.arrival)+" · "+outcome(c).toLowerCase()
}
function after(c){
  return c.arrival===null?"Overdue by "+duration(spec.horizon-c.due)+" at "+hm(spec.horizon):
    c.arrival===c.due?"Exactly on time":duration(c.arrival-c.due)+(c.arrival>c.due?" late":" early")
}
function story(event,plan,api,id){
  const {miss:m,train,revision}=event
  const name=title(train),close=plan.table[train-1].cut
  const body=node("div",null,"tfStory")
  const b=button(name+" missed · "+(close===m.ready?"same tick":duration(m.ready-close)+" past cutoff"),
    ()=>api.clock(close),"tfMiss")
  const why=node("p","")
  if(m.replace)why.textContent="Booked "+route(m.replace)+" at "+clock(m.at)+"."
  else if(m.blocked.owners.length)why.textContent=title(m.blocked.train)+
    " had no free space at "+clock(m.at)+". Its places belonged to"
  else why.textContent="No later departure at the time of the report."
  const when=node("div",null,"tfActions")
  when.append(button("Ready "+clock(m.ready),()=>api.clock(m.ready)),
    button("Report +8 min",()=>api.clock(m.at)))
  body.dataset.revision=revision
  body.append(b,when,why)
  if(m.blocked?.owners.length){
    const owners=node("div",null,"tfActions")
    for(const holder of m.blocked.owners){
      const owner=button("Car "+holder,()=>api.car(holder,m.at))
      owner.dataset.owner=holder
      owners.append(owner)
    }
    body.append(owners)
  }
  if(m.blocked){
    body.append(node("p","Car "+id+" remains with custodian 1. The old booking is still on file."))
  }
  return body
}
function metric(a,b,style){
  const row=node("div")
  row.append(node("span",a),node("strong",b,style))
  return row
}
function summary(c){
  const x=c.arm.state
  el("Summary").replaceChildren(metric("Day result · 19 cars",c.onTime+" on time","tfGood"),
    metric("Arrived late",c.late,"tfLate"),metric("No arrival",c.missing,c.missing?"tfBad":""),
    metric("Misses / rebooked",c.misses+" / "+c.rebooked),metric("Head fuel",(x.fuel/1000).toFixed(3)+" L"),
    metric("Estimated total",c.total===null?"Incomplete":amount(c.total)))
}
export function journey(api){
  let focus,events,plan,previous,wasLate
  const carKeys=new Map(),connections=margin(api)
  for(const [i,g] of spec.groups.entries()){
    const row=node("div",null,"tfSet")
    row.append(node("span",i?"Empties":"Loads"))
    for(const id of g.ids){
      const key=button("",()=>api.car(id))
      key.dataset.car=id
      row.append(key)
      carKeys.set(id,key)
    }
    el("Cars").append(row)
  }
  function compare(analysis,c){
    const panel=el("Alternative"),entry=analysis.result.arm.entry
    const find=x=>x?.arm.state?.journeys.find(row=>row.id===c.id)
    panel.replaceChildren(pair(entry.start===null?"With work · same plan":"No work · same plan",other(find(analysis.control))))
    if(entry.mask!==0)panel.append(pair(entry.start===null?"No work · standard":"Same job · standard",other(find(analysis.standard))))
    const best=analysis.here
    if(best&&best.mask!==entry.mask){
      const alt=find(analysis.current(best))
      const b=button("Try P"+best.mask+" here · "+other(alt),()=>api.update({mask:best.mask}),"tfTry")
      b.title="Apply the highest-ranked eligible plan at this start"
      panel.append(b)
    }
  }
  function account(card){
    const {c}=card,misses=c.attempts.filter(a=>a.miss)
    const list=el("Why")
    list.replaceChildren()
    if(misses.length){
      list.append(node("div","Connection review · "+misses.length+" missed","kicker"))
      for(const a of misses)list.append(story(a,plan,api,c.id))
    }else{
      const where=c.visits[0],cut=plan.table[c.attempts[0].train-1].cut
      list.append(node("strong","All booked transfers made","tfGood"),
        node("p","First handling finished "+duration(cut-where.done)+" before close."))
    }
    const v=c.visits[0],r=plan.routes[v.train-1]
    const total=v.start-r.t.tail
    const at=button(yardNames[r.s.to]+" · "+duration(total)+" in queue",()=>api.stop(r.s.to,v.start))
    at.title="See the team start work on this car"
    list.append(at)
  }
  function show(analysis,next,id){
    focus=id
    plan=next
    const card=plan.cards.get(id),{c}=card,arrival=c.arrival
    summary(analysis.result)
    for(const j of plan.state.journeys){
      const b=carKeys.get(j.id),tag=j.arrival===null?"×":j.arrival>j.due?"+":"✓"
      b.className=color(j)
      b.replaceChildren(node("b",j.id),node("span",tag))
      b.title="Car "+j.id+" · "+outcome(j)
      b.setAttribute("aria-label",b.title)
      press(b,j.id===id)
    }
    const top=el("CarHead")
    const line=node("div",null,"tfLine")
    line.append(node("h3","Car "+id+" · "+(pricing.loaded(id)?"Load":"Empty")),
      node("strong",outcome(c),color(c)))
    top.replaceChildren(line,pair(yardNames[replay.requestsDestination(c)]+" due "+hm(c.due),
      arrival===null?"Pending at "+hm(spec.horizon):clock(arrival),color(c)),node("small",after(c)))
    connections(analysis.result.arm,id)
    account(card)
    compare(analysis,c)
    const approach=route(c.booked),ran=route(c.visits.map(v=>v.train))
    text("CarTitle","Car "+id+" · shipment "+(100+id)+" · promise "+(200+id))
    el("Itinerary").replaceChildren(pair("First booking",approach),pair("Actually carried",ran))
    for(const [i,v] of c.visits.entries()){
      const r=plan.routes[v.train-1],stage=node("div",null,"tfLeg")
      const a=node("div",null,"tfLine")
      a.append(button(title(v.train)+" → "+yardNames[r.s.to],()=>api.inspect(v.train)),
        button("Watch arrival in 3D",()=>api.track(v.train,id)))
      const info="Queue "+duration(v.start-r.t.tail)+" · team "+(v.server+1)+
        " for "+duration(v.done-v.start)+(i===c.visits.length-1&&arrival!==null?" · destination job":"")
      stage.append(a,node("span",info))
      el("Itinerary").append(stage)
    }
    events=card.events.map(e=>{
      const b=button(null,()=>api.clock(e.at))
      b.dataset.at=e.at
      b.dataset.event=e.k
      b.append(node("time",clock(e.at)),node("strong",e.what),node("span",e.note))
      return b
    })
    el("Events").replaceChildren(...events)
    previous=null
  }
  function paint(frame){
    const live=frame.cars.find(j=>j.id===focus)
    const {stage,train,yard,visit,booked,next,last,overdue}=live
    if(last===previous&&overdue===wasLate)return
    previous=last
    wasLate=overdue
    for(const b of events)press(b,Number(b.dataset.at)===last.at)
    const label=train&&stage==="On train"?title(train):yardNames[yard]
    const place=pair(label,stage+(overdue?" · overdue":""),overdue?"tfBad":"")
    const body=el("Position")
    body.replaceChildren(place,pair("Booking",route(booked)))
    if(visit&&stage==="Handling")body.append(pair("Team "+(visit.server+1)+" to finish",clock(visit.done)))
    const active=node("div",null,"tfActions")
    for(const e of [last,next])if(e){
      const tag=e===last?"Last":"Next"
      active.append(button(tag+" · "+clock(e.at)+" "+e.what,()=>api.clock(e.at)))
    }
    body.append(active)
  }
  return {show,paint}
}
