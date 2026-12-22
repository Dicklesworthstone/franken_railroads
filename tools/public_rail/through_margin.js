import spec from "./through_scenarios.js"
import connection from "./through_connection.js"
import {el,node,pair,text,button,option,clock,duration,changes,route} from "./through_dialog.js"
const {title,yardNames}=spec
const names={close:"Cutoff",tail:"Incoming rear clear",waiting:"Queue",handling:"Handling",
  standardWait:"Remaining transfer minimum",reportWait:"Wait for revised booking"}
const gain=n=>duration(n)+(n>0?" gained":n<0?" lost":"")
const color=n=>n>0?"tfGood":n<0?"tfLate":""
const arrival=t=>t===null?"No arrival by 13:40":clock(t)
function account(item,caption,scale,api){
  const {incoming,outgoing,visit,tail,ready,close,margin,made,teams,waiting}=item
  const box=node("div",null,"tfBalance")
  box.append(node("div",caption,"kicker"),
    pair(title(incoming)+" → "+title(outgoing),made?"Made":"Missed",made?"tfGood":"tfBad"),
    pair("Cutoff",clock(close)),pair("Incoming rear clear",clock(tail)),
    pair("Queue",duration(waiting)),pair("Team "+(visit.server+1)+" handles car "+item.id,duration(item.handling)))
  for(const k of ["standardWait","reportWait"])if(item[k])box.append(pair(names[k],duration(item[k])))
  box.append(pair("Ready",clock(ready)),
    pair("At close",margin===0?"Same tick":duration(margin)+(margin>0?" left":" short"),color(margin)),
    pair("Customer arrival",arrival(item.arrival)))
  if(waiting===0)box.append(node("p","A team was free on arrival.","tfHint"))
  else{
    box.append(node("p","While car "+item.id+" waited, every team was busy."+
      (api?" Choose a car to see that part of the queue.":""),"tfHint"))
    for(const [i,lane] of teams.entries()){
      const line=node("div",null,"tfTeamLane")
      line.append(node("span","Team "+(i+1)))
      const strip=node("div",null,"tfRibbon")
      strip.setAttribute("aria-hidden","true")
      const jobs=node("div",null,"tfActions")
      for(const j of lane){
        const label="Car "+j.car+" · "+duration(j.last-j.first)
        const job=api?button(label,()=>api.stop(item.yard,j.first)):node("span",label)
        job.title=title(j.train)+" · "+clock(j.first)+" – "+clock(j.last)
        job.dataset.busy=j.car
        jobs.append(job)
        const block=node("span",(j.last-j.first)*12>scale?j.car:"")
        block.title=label
        block.style.width=(100*(j.last-j.first)/scale)+"%"
        strip.append(block)
      }
      line.append(strip,jobs)
      box.append(line)
    }
  }
  if(api){
    const steps=node("div",null,"tfActions")
    for(const [label,at] of [["Arrival",tail],["Handling",visit.start],["Ready",ready],["Cutoff",close]]){
      const jump=button(label,()=>api.stop(item.yard,at))
      jump.title=clock(at)
      jump.dataset.at=at
      steps.append(jump)
    }
    box.append(steps)
  }
  return box
}
function changeSummary(pairing,selected){
  const box=el("Gain")
  if(pairing.status!=="matched"){
    text("Gain","No matched margin on this train.")
    return
  }
  const {gain:delta,impact,alternative}=pairing
  const items=connection.components.filter(key=>impact[key])
  box.replaceChildren(node("strong","Change in time left at "+title(selected.outgoing)+" cutoff · "+
    (delta?gain(delta):"no change"),color(delta)))
  for(const k of items)box.append(pair(names[k],gain(impact[k]),color(impact[k])))
  if(!items.length)box.append(node("p","Both days give the same time for every part of this connection.","tfHint"))
  if(alternative.incoming!==selected.incoming){
    box.append(node("p","The incoming trains differ. Compare from their actual rear clearances.","tfHint"))
  }
}
export function margin(api){
  const leg=el("Connection"),reference=el("Reference")
  let arm,attempts,returnTo
  function show(){
    const current=attempts[Number(leg.value)],bit=Number(reference.value)
    const other=api.other(bit),check=connection.match(arm,other,current)
    const stamp=entry=>(entry.start===null?"No work":"With work")+" · P"+entry.mask
    const dest=el("Balance")
    const scale=Math.max(current.waiting,check.alternative?.waiting??0)
    text("StripKey",scale?"The full width is "+duration(scale)+" on both sides. Each segment counts only the part of another job inside this wait.":"")
    dest.replaceChildren(account(current,"Selected · "+stamp(arm.entry),scale,api))
    let alternative
    if(check.status==="matched")alternative=account(check.alternative,"Alternative · "+stamp(other.entry),scale)
    else{
      alternative=node("div",null,"tfBalance")
      alternative.append(node("div","Alternative · "+stamp(other.entry),"kicker"))
      if(check.status==="refused")alternative.append(node("p","No service result. The runner refused this day."))
      else{
        const c=check.car
        alternative.append(node("p","This car never tried to board "+title(current.outgoing)+" on that day."),
          pair("Actually carried",route(c.visits.map(v=>v.train))),pair("Customer arrival",arrival(c.arrival)))
      }
    }
    dest.append(alternative)
    changeSummary(check,current)
    text("SwitchDay","Replay "+stamp(other.entry))
    el("SwitchDay").onclick=()=>{
      returnTo=check.status==="matched"?{train:current.outgoing,bit}:null
      try{api.swap(bit)}finally{returnTo=null}
    }
  }
  leg.onchange=reference.onchange=show
  return (day,id)=>{
    arm=day
    attempts=connection.analyze(day,id).attempts
    text("TransferTitle","Car "+id+" · connection time")
    const {mask,start}=day.entry
    option("Connection",attempts.map((e,i)=>[i,yardNames[e.yard]+" → "+title(e.outgoing)+(e.made?" · made":" · missed")]))
    const missed=attempts.findLastIndex(e=>!e.made)
    const matched=attempts.findIndex(e=>e.outgoing===returnTo?.train)
    leg.value=String(matched>=0?matched:missed<0?attempts.length-1:missed)
    option("Reference",[[0,start===null?"With work · same plan":"No work · same plan"],
      ...changes.map((label,i)=>[1<<i,((mask&(1<<i))?"Remove ":"Add ")+label])])
    if(returnTo)reference.value=String(returnTo.bit)
    show()
  }
}
