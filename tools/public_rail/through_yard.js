// A topology diagram, with distance interpolated only within a section.
// No latitude, longitude or real terminal layout is inferred from the card.
import spec from "./through_scenarios.js"
import {el,text,node,button,press,option,hm,clock,duration} from "./through_dialog.js"
const {yardNames,title}=spec
const point=(b,x,y)=>{
  b.style.left="calc(var(--gutter) + "+(x/100)+" * (100% - 2 * var(--gutter)))"
  b.style.top=y+"%"
}
function grid(plan){
  const main=plan.routes[0].path,points=new Map([[main[0].from,[7,50]]])
  for(const [i,p] of main.entries())points.set(p.to,[7+(i+1)*10.75,i===4?67:50])
  for(const [id,at] of [[3,[18,15]],[4,[68,85]],[5,[49,15]]])points.set(plan.nodes[id],at)
  return points
}
function buildMap(plan,focus,api,svg){
  const shape=el("Diagram"),points=grid(plan)
  shape.replaceChildren()
  shape.setAttribute("viewBox","0 0 1000 320")
  shape.setAttribute("preserveAspectRatio","none")
  const edges=new Map(),markers=[],stations=[]
  const legs=new Set(plan.cards.get(focus).c.visits.map(v=>v.train))
  for(const {t,path} of plan.routes)for(const p of path){
    const [x,y]=points.get(p.from),[a,b]=points.get(p.to)
    if(!edges.has(p.unit)){
      const edge=svg(shape,"g",{"data-unit":p.unit})
      const vector={x1:x*10,y1:y*3.2,x2:a*10,y2:b*3.2}
      for(const layer of ["bed","metal","center"])svg(edge,"line",{...vector,class:layer})
      svg(edge,"title",{},"Section "+p.unit+" · "+p.length/1000+" m")
      edges.set(p.unit,edge)
    }
    if(legs.has(t.id))edges.get(p.unit).classList.add("tfPath")
    if(plan.work?.units.includes(p.unit))edges.get(p.unit).classList.add("tfSite")
  }
  for(const [x,y] of points.values()){
    svg(shape,"circle",{cx:x*10,cy:y*3.2,r:5,fill:"#e2dcbe",stroke:"#233540","stroke-width":2})
  }
  el("Points").replaceChildren()
  for(let id=1;id<yardNames.length;id++){
    const go=button("",()=>api.stop(id))
    go.dataset.yard=id
    const line=node("span","")
    go.append(node("strong",yardNames[id]),line)
    point(go,...points.get(plan.nodes[id]))
    el("Points").append(go)
    stations.push({go,line,id})
  }
  el("Roll").replaceChildren()
  for(const r of plan.routes){
    const b=button(title(r.t.id),()=>api.inspect(r.t.id))
    b.hidden=true
    b.dataset.train=r.t.id
    b.title="Inspect "+title(r.t.id)
    b.classList.toggle("tfCarrier",legs.has(r.t.id))
    el("Roll").append(b)
    markers.push(b)
  }
  return frame=>{
    const {at,cars,runs}=frame,here=cars.find(c=>c.id===focus)
    const busy=new Set(),active=[]
    for(const [i,m] of runs.entries()){
      const marker=markers[i]
      marker.hidden=!m.active
      if(!m.active)continue
      const r=plan.routes[i],p=m.head??m.paused??r.path.at(-1)
      const t=(Math.min(m.advance,p.end)-p.start)/p.length
      const [x,y]=points.get(p.from),[a,b]=points.get(p.to)
      const px=x+(a-x)*t,py=y+(b-y)*t
      point(marker,px,py)
      const high=r.s.from===2||r.s.from===3
      marker.dataset.lane=py<31?"bottom":py>69||high?"top":"bottom"
      const atStation=plan.nodes.slice(1).some(key=>{
        const [sx,sy]=points.get(key)
        return Math.abs(sx-px)<16&&Math.abs(sy-py)<12
      })
      marker.classList.toggle("tfNear",atStation)
      marker.dataset.section=p.unit
      for(const l of m.blocks)busy.add(l.unit)
      active.push(title(i+1)+(m.paused?" waiting":!m.head?" drawing clear":" §"+p.unit))
    }
    for(const [id,edge] of edges){
      edge.classList.toggle("tfBusy",busy.has(id))
      edge.classList.toggle("tfHolding",!!frame.holding)
    }
    for(const {go,line,id} of stations){
      const count=cars.filter(c=>c.yard===id).length
      const label=count?count+(count===1?" car":" cars"):"–"
      if(line.textContent!==label)line.textContent=label
      go.classList.toggle("tfHere",here.yard===id)
    }
    const w=plan.work
    if(w){
      const name=at<w.from?"Starts "+hm(w.from):frame.holding?"Held to "+hm(w.until):"Returned "+hm(w.until)
      const unit=w.units.length===1?"§"+w.units[0]:"All sections"
      text("Live",unit+" · "+name)
    }else text("Live","No work · uninterrupted track access")
    text("Occupied",active.join(" · ")||"No train running")
  }
}
function queue(plan,yard,api,focus){
  const policy=spec.policy(plan.entry.mask)
  const servers=[0,policy.crews,policy.crews,policy.junction,2,1][yard]
  const jobs=plan.state.journeys.flatMap(c=>c.visits.flatMap(v=>{
    const {s,t}=plan.routes[v.train-1]
    return s.to===yard?[{id:c.id,v,t}]:[]
  })).sort((a,b)=>a.v.sequence-b.v.sequence)
  const crew=Array.from({length:servers},(_,i)=>{
    const row=node("div",null,"tfTeam"),label=node("span","Team "+(i+1))
    const track=node("div"),fill=node("div"),action=button("")
    track.append(fill)
    row.append(label,track,action)
    return {row,fill,action}
  })
  el("Crews").replaceChildren(...crew.map(c=>c.row))
  const outgoing=plan.routes.filter(r=>r.s.from===yard)
  const spaces=outgoing.map(({t,s})=>{
    const line=node("div",null,"tfSpace")
    const train=button(title(t.id),()=>api.inspect(t.id))
    const details=node("span"),booked=node("div",null,"tfActions")
    line.append(train,details,booked)
    return {t,s,line,booked,details}
  })
  el("Spaces").replaceChildren(...spaces.map(s=>s.line))
  if(!spaces.length)el("Spaces").append(node("span","End of the itinerary. Arrival is timed at rear clearance."))
  const waiting=el("Queue")
  let stamp
  return frame=>{
    const {at}=frame
    for(const [i,server] of crew.entries()){
      const work=jobs.find(j=>j.v.server===i&&j.v.start<=at&&at<j.v.done)
      const next=jobs.find(j=>j.v.server===i&&at<j.v.start)
      const {fill,action}=server
      const f=work?(at-work.v.start)/(work.v.done-work.v.start):0
      fill.style.width=f*100+"%"
      const j=work??next
      const label=work?"Car "+j.id+" · "+duration(j.v.done-at):
        next?"Next · "+j.id+" at "+hm(j.v.start):"Free"
      if(action.textContent!==label)action.textContent=label
      if(action.dataset.token!==String(j?.v.sequence)){
        action.dataset.token=String(j?.v.sequence)
        action.disabled=!j
        action.onclick=j?()=>api.car(j.id,j.v.start):null
      }
    }
    const line=jobs.filter(j=>j.t.tail<=at&&at<j.v.start)
    const done=jobs.filter(j=>j.v.done<=at).length
    const key=[...line.map(j=>j.id),done,...spaces.map(({t,s})=>
      [at>=s.cut,at>=t.go,frame.reserved[t.id-1]].join("/"))].join(":")
    if(key===stamp)return
    stamp=key
    text("TeamCount",done+" of "+jobs.length+" jobs finished")
    waiting.replaceChildren(node("span",line.length?line.length+" waiting":"Queue clear"))
    for(const j of line){
      const b=button(j.id,()=>api.car(j.id,j.v.start))
      b.title="Car "+j.id+" starts at "+clock(j.v.start)
      press(b,focus===j.id)
      waiting.append(b)
    }
    for(const {t,s,booked,details} of spaces){
      const owners=frame.reserved[t.id-1],gone=at>=t.go
      const ids=gone?t.consist.filter(c=>c<=19):owners
      details.textContent=(gone?"Carried ":at<s.cut?"Booked ":"Closed ")+ids.length+"/"+s.slots+
        (gone?" · left "+hm(t.go):" · cutoff "+hm(s.cut))
      booked.replaceChildren(...ids.map(id=>{
        const b=button(id,()=>api.car(id,gone?t.go:s.cut))
        b.title="Car "+id+(gone?" · carried":" · reserved")
        press(b,id===focus)
        return b
      }))
    }
  }
}
export function yard(api,svg){
  option("Station",yardNames.slice(1).map((s,i)=>[i+1,s]))
  el("Station").onchange=()=>api.stop(Number(el("Station").value))
  let diagram,terminal
  return {
    show(plan,id){diagram=buildMap(plan,id,api,svg)},
    stop(plan,id,yard){
      el("Station").value=yard
      terminal=queue(plan,yard,api,id)
    },
    paint(mode,frame){
      const done=frame.delivered.length
      text("Count",done+" arrived by "+hm(frame.at))
      if(mode==="map")diagram(frame)
      if(mode==="yard")terminal(frame)
    }
  }
}
