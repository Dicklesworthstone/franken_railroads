// The chart is a projection of kernel commits. It shares no clock,
// vehicles, coordinates or solver state with the 3D Mojave experiments.
import sheet from "./sheet.js"
import examples from "../../fixtures/shortline/train-sheet-example.json"
import executed from "../../fixtures/shortline/crew-sheet-example.json"
import {laborPanel,stages as dutyNames,crewExplanation} from "./sheet_labor_panel.js"
import {linePanel} from "./sheet_line_panel.js"
import compare from "./sheet_compare.js"
import {comparePanel} from "./sheet_compare_panel.js"
import {workPanel} from "./work_panel.js"

const {validate,parse,clock,longestTail,at}=sheet
const palette={East:"#8cdec7",West:"#ffc36b",Work:"#c8afff"}
const workNames={proposed:"Proposed",granted:"Granted",work_started:"Work starts",work_completed:"Work ends",overrun:"Overrun",released:"Released"}
const phases=["","Infrastructure","Release","Movement","Grant","Yard","Crew","","Observe"]
const group=n=>n.toLocaleString("en-US")
const seconds=ms=>(ms/1000n)+"."+String(ms%1000n).padStart(3,"0")+" s"
function duration(ms){
  const min=ms/60000n,rest=ms%60000n
  return min?min+" min"+(rest?" "+seconds(rest):""):seconds(ms)
}
function node(tag,text){
  const el=document.createElement(tag)
  el.textContent=text
  return el
}
function svg(parent,name,attributes,text){
  const el=document.createElementNS("http://www.w3.org/2000/svg",name)
  for(const [k,v] of Object.entries(attributes))el.setAttribute(k,v)
  if(text!=null)el.textContent=text
  parent.append(el)
  return el
}
function caption(model,{action:a}){
  const d=model.trains.get(a.train)?.dir
  switch(a.kind){
    case "crew":return d+" · "+dutyNames[a.stage]
    case "switch":return d+" · consist change"
    case "work":return "Work "+a.id+" · "+workNames[a.stage]
    case "supply":return "Fuel delivery"
    case "meter":return "Fuel meter"
    case "refuel":return "Tank transfer"
    case "enter":return d+" enters section "+a.unit
    case "head_exit":return d+" head leaves section "+a.unit
    case "rear_clear":return d+" rear clears section "+a.unit
  }
}
function explain(model,row){
  if(!row)return "The trains have assigned routes. No event has committed yet."
  const {action:a,fuel}=row
  if(a.kind==="crew")return crewExplanation(a)
  if(a.kind==="work"){
    const n=a.units.length,scope=n===1?"section "+a.units[0]:n+" sections"
    return {
      proposed:"The proposal covers "+scope+". The grant is a separate event.",
      granted:"The crew holds "+scope+". No train can enter those sections during protection.",
      work_started:"Setup is complete. The crew has begun work on "+scope+".",
      overrun:"The requested window has ended. The crew still holds "+scope+" until the release commits.",
      work_completed:"The job is finished. The crew still holds "+scope+" through clearance.",
      released:"The crew has returned "+scope+". Train entry needs its own commit, even at the same tick."
    }[a.stage]
  }
  if(a.kind==="switch")return [a.pick_up.length?"Picked up "+a.pick_up.join(", "):"",
    a.set_out.length?"Set out "+a.set_out.join(", "):""].filter(Boolean).join(". ")+". The train card shows the departure consist."
  if(a.kind==="supply")return "Pad "+fuel[0].pad+" received "+group(BigInt(fuel[0].millilitres))+" mL of fuel."
  if(a.kind==="refuel")return "Pad "+fuel[0].pad+" sent "+group(BigInt(fuel[0].millilitres))+" mL to locomotive "+fuel[0].locomotive+"."
  const debit=fuel.length?" "+group(fuel.reduce((n,f)=>n+BigInt(f.millilitres),0n))+" mL used"+
    (fuel.length===1?" by locomotive "+fuel[0].locomotive+".":" across "+fuel.length+" locomotive intervals."):""
  if(a.kind==="meter")return debit?"Meter reading."+debit:"No active traversal. The meter still committed. This model omits idling."
  const r=model.trains.get(a.train),span=r.spans[a.step]
  if(a.kind==="rear_clear")return "The section is free. The rear held it for "+duration(row.t-model.events[span.exit-1].t)+" after the head left."
  if(a.kind==="head_exit"){
    const next=r.spans[a.step+1]
    const wait=next?model.events[next.enter-1].t-row.t:0n
    const hold=span.clear?"The recorded rear hold lasted "+duration(model.events[span.clear-1].t-row.t)+".":
      "This trace ends before the rear clears."
    return "The rear still holds section "+a.unit+". "+(wait?"The head waited "+duration(wait)+
      " before entering "+next.unit+". ":"")+hold+debit
  }
  const prior=r.spans[a.step-1]
  const delay=prior?row.t-model.events[prior.exit-1].t:0n
  return "The head has entered a "+group(Number(model.units.get(a.unit).length_mm)/1000)+" m section."+
    (delay?" The wait since the prior head exit was "+duration(delay)+".":"")
}

// Insert branches from the reversed westbound route before the next common
// section. Vertical spacing encodes resource order only, never physical miles.
function rows(model){
  const [east,west]=model.source.trains
  const order=[],pending=[],common=new Set(east.route)
  const extra=new Map()
  for(const n of west.route.toReversed()){
    if(common.has(n)){extra.set(n,pending.splice(0));continue}
    pending.push(n)
  }
  for(const n of east.route)order.push(...(extra.get(n)??[]),n)
  return [...new Set([...order,...pending])]
}
function drawChart(plot,model){
  const lanes=rows(model),w=Math.max(220,Math.round(plot.getBoundingClientRect().width)),phone=w<490
  const x0=phone?29:45,x1=w-(phone?50:82),top=32,rh=phone?40:36,crewHeight=model.duties?66:0
  const h=top+crewHeight+lanes.length*rh+5
  const {events,work}=model
  const start=events[0]?.t??0n,end=events.at(-1)?.t??start
  const span=end-start||1n
  const position=t=>x0+Number(t-start)/Number(span)*(x1-x0)
  const x=i=>position(i?events[i-1].t:start)
  const index=new Map(lanes.map((n,i)=>[n,i])),labels=[]
  const y=n=>top+crewHeight+rh*index.get(n)
  plot.replaceChildren()
  plot.setAttribute("viewBox",[0,0,w,h].join(" "))
  plot.style.height=h+"px"
  const defs=svg(plot,"defs",{})
  for(const [name,fill] of Object.entries(palette)){
    const pattern=svg(defs,"pattern",{id:"hold"+name,width:6,height:6,patternUnits:"userSpaceOnUse",patternTransform:"rotate(35)"})
    svg(pattern,"rect",{width:6,height:6,fill,opacity:.2})
    svg(pattern,"rect",{width:2,height:6,fill})
  }
  const label=(parent,x,y,text,fill="#a2b7c3",anchor="start",size=12)=>
    svg(parent,"text",{x,y,fill,"font-size":size,"font-weight":560,"text-anchor":anchor},text)
  for(const [j,n] of lanes.entries()){
    svg(plot,"rect",{class:"lane",x:0,y:y(n),width:w,height:rh-1,rx:3,fill:j%2?"#192831":"#1b2c36"})
    label(plot,x0-9,y(n)+rh/2+4,n,"#d4e4e9","end",13)
    labels.push(label(plot,w-3,y(n)+rh/2+4,"","#a0b0bc","end",phone?10:12))
  }
  const steps=phone?3:Math.max(3,Math.min(7,Math.floor((x1-x0)/96)))
  const raw=Number(span)/steps
  const unit=raw>=60000?60000:raw>=1000?1000:1
  const size=10**Math.floor(Math.log10(raw/unit))
  const spacing=BigInt(Math.max(1,Math.round(unit*size*[1,2,5,10].find(n=>n*size*unit>=raw))))
  const first=start<=0n?start/spacing*spacing:(start+spacing-1n)/spacing*spacing
  for(let t=first;t<=end;t+=spacing){
    const xx=position(t)
    svg(plot,"path",{d:"M"+xx+" 24 V"+(h-5),stroke:"#42545f","stroke-dasharray":"2 4"})
    const text=label(plot,xx,17,(t/BigInt(unit))+(unit===60000?" min":unit===1000?" s":" ms"),"#a8bdc9","middle",11)
    const half=text.getComputedTextLength()/2
    text.setAttribute("x",Math.max(half+1,Math.min(w-38-half,xx)))
  }
  label(plot,w-3,17,"Now","#b6c6d1","end",11)
  const crewLabels=[]
  if(model.duties)for(const [j,r] of [...model.trains.values()].entries()){
    const y=top+30*j
    label(plot,x0-8,y+16,phone?r.dir[0]:r.dir,palette[r.dir],"end",12)
    crewLabels.push(label(plot,w-3,y+16,"","#c7d8dd","end",phone?10:12))
    const colors=["#b8abef","#6cbbcc","#f6bd68","#94d5a1"]
    for(const [i,e] of r.duty.steps.entries()){
      const stage=e.action.stage,release=stage==="released",next=r.duty.steps[i+1]
      const g=svg(plot,"g",{"data-event":e.i,"data-duty":stage})
      svg(g,"title",{},caption(model,e)+" · "+clock(e.t))
      const width=Math.max(1,x(next?.i??events.length)-x(e.i))
      if(release)svg(g,"path",{d:"M"+x(e.i)+" "+y+" v24",stroke:"#fff","stroke-width":3})
      else {
        const color=colors[Object.keys(dutyNames).indexOf(stage)]
        svg(g,"rect",{x:x(e.i),y,width,height:23,rx:2,fill:color,"fill-opacity":next?1:.45,stroke:"#11232c"})
        if(width>83)label(g,x(e.i)+width/2,y+16,dutyNames[stage],"#13232a","middle",11)
      }
    }
    for(const e of r.duty.checks)if(e.action.stage==="audit"){
      const g=svg(plot,"g",{"data-event":e.i,"data-duty":"audit"})
      svg(g,"title",{},caption(model,e)+" · "+clock(e.t))
      svg(g,"path",{d:"M"+x(e.i)+" "+y+" l7 9 -7 9 -7 -9 Z",fill:"#ff8968",stroke:"#11232c"})
      label(g,x(e.i),y+13,"!","#13232a","middle",11)
    }
  }
  function band(n,from,until,dir,striped=false){
    if(!index.has(n))return
    const color=palette[dir],work=dir==="Work",width=Math.max(1,x(until||events.length)-x(from))
    const yy=y(n)+(work?4:7),height=rh-(work?9:15)
    const g=svg(plot,"g",{"data-event":from,"data-section":n,"data-band":work?"work":striped?"tail":"head"})
    svg(g,"title",{},caption(model,events[from-1])+" · "+clock(events[from-1].t))
    svg(g,"rect",{x:x(from),y:yy,width,height,rx:Math.min(3,width/3),fill:striped?"url(#hold"+dir+")":color,
      "fill-opacity":work ? .46 : 1,stroke:color,"stroke-width":.8})
    if(!until)svg(g,"path",{d:"M"+x(events.length)+" "+(yy-1)+" v"+(height+2),stroke:color,"stroke-width":3})
    if(width>17){
      const mark=work?"◆":striped?(width>65?"Rear":"R"):dir==="East"?(width>62?"East →":"→"):(width>62?"← West":"←")
      const mid=x(from)+width/2
      if(striped)svg(g,"rect",{x:mid-(width>65?19:7),y:yy+height/2-8,width:width>65?38:14,height:16,rx:3,fill:"#1b292f"})
      label(g,mid,yy+height/2+4,mark,work?"#e2d5ff":striped?color:"#102129","middle",11)
    }
  }
  for(const p of work)if(p.granted)for(const n of p.units)band(n,p.granted,p.released,"Work")
  for(const r of model.trains.values())for(const a of r.spans){
    band(a.unit,a.enter,a.exit,a.dir)
    if(a.exit)band(a.unit,a.exit,a.clear,a.dir,true)
  }
  const cursor=svg(plot,"g",{"pointer-events":"none"})
  svg(cursor,"path",{d:"M0 27 V"+(h-5),stroke:"#fff","stroke-width":1.6})
  svg(cursor,"path",{d:"M-5 22 h10 l-5 7 Z",fill:"#fff"})
  function paint(frame){
    cursor.setAttribute("transform","translate("+x(frame.index)+" 0)")
    cursor.setAttribute("visibility",frame.row?"visible":"hidden")
    for(const [j,el] of crewLabels.entries()){
      const t=frame.crew.trains[j]
      el.textContent=t.release?"Released":t.open?"On duty":"Assigned"
    }
    for(const [i,n] of lanes.entries()){
      const state=frame.tracks.get(n),el=labels[i]
      el.setAttribute("fill",state?palette[state.dir??"Work"]:"#899da8")
      el.textContent=!state?"Free":state.work?"Work":state.dir.slice(0,1)+(state.rear?" rear":" head")
    }
  }
  function pick(e){
    const hit=e.target.closest("[data-event]")
    if(hit)return Number(hit.dataset.event)
    if(!events.length)return 0
    const px=e.clientX-plot.getBoundingClientRect().left
    let candidate=0,distance=Infinity
    for(const r of events){
      const d=Math.abs(x(r.i)-px)
      if(d<distance){candidate=r.i;distance=d}
    }
    return candidate
  }
  return {paint,pick,lanes}
}

function trainCard(el,r,current){
  const {head,tail,passed,finished}=current
  const title=node("div","")
  title.append(node("b",r.dir+" · "+r.cars+" cars"),node("strong",group(Number(r.gross_kg)/1000)+" t"))
  const units=finished?"Rear clear of route":!tail.length&&head==null?(passed?"Between sections":"Awaiting entry"):
    [head!=null?"Head on "+head:"",tail.length?"Rear on "+tail.join(", "):""].filter(Boolean).join(" · ")
  const power=r.power?.map(m=>m.locomotive+(m.powered?"":" off")).join(", ")
  el.replaceChildren(title,node("p",units),node("small",[
    group(Number(r.length_mm)/1000)+" m",
    power?"Loco "+power:"",r.crew?"Crew "+r.crew.engineer+" / "+r.crew.conductor:""
  ].filter(Boolean).join(" · ")))
}

function comparison(el,pair,model,local,crew,frame,reference){
  el.replaceChildren()
  if(reference){
    el.append(node("strong","Reference → active sheet"),
      node("span",reference.complete?"Select the final event to compare completed records.":
        "At least one export is paused. Only observed events are shown. Final differences are unavailable."))
    return
  }
  if(local){
    el.append(node("strong","Local export"),node("span",model.source.status==="paused"?
      "The trace ends at the last commit. Bands reaching the edge without a release remain open.":
      "The trace ends at the last commit. Paired examples use their own inputs."))
    return
  }
  const last=s=>s.events.findLast(e=>e.action.kind==="rear_clear").t
  const diff=last(pair.protected)-last(pair.control)
  const fuel=s=>s.totals.at(-1).consumed
  const before=fuel(pair.control),after=fuel(pair.protected)
  el.append(node("strong","Full runs · Work adds "+duration(diff)),
    node("span","Last rear clear · "+clock(last(pair.control))+" → "+clock(last(pair.protected))),
    node("span","Fuel used · "+(before===after?group(after)+" mL in each run":group(before)+" → "+group(after)+" mL")))
  if(model.duties)crew.compare(el,pair,frame)
}

function matchCursor(old,next,i){
  if(old===next)return i
  const row=old?.events[i-1]
  if(!row)return 0
  const a=row.action
  if(a.kind==="work")return next.events.find(e=>e.action.kind==="enter")?.i??0
  return next.events.find(e=>e.action.kind===a.kind&&e.action.train===a.train&&e.action.stage===a.stage&&
    e.action.step===a.step&&(e.action.kind!=="meter"||e.t===row.t))?.i??0
}

export function trainSheet($,engine,models){
  const box=$("sheet"),plot=$("sheetPlot"),slider=$("sheetPosition"),select=$("sheetJump")
  const api={}
  let pair,model,chart,current=0,ticket=0,local=false,reference=null
  const crew=laborPanel($,{node,jump,duration})
  const line=linePanel($,{node,svg,duration,caption,seek,redraw,engine,models})
  // Planner pairs are backed by bundled cards. The fixed demonstration tour
  // is specific to the original two examples, including its stop captions.
  const contrast=comparePanel($,{node,duration})
  const text=(id,value)=>{$("sheet"+id).textContent=value}
  function jump(el,name,i){
    const b=node("button",name)
    b.dataset.jump=i
    b.onclick=()=>seek(i)
    el.append(b)
  }
  function details(frame){
    const {row,index,t}=frame,a=row?.action
    text("Clock",row?clock(t):"Before run")
    text("Phase",row?"Phase "+row.key.phase+" · "+phases[row.key.phase]:"Plan")
    text("Title",row?caption(model,row):"Before the first event")
    text("Text",explain(model,row))
    const k=row?.key
    text("Key",row?"Round "+k.round+" · "+k.target+" / "+k.oseq:"Use the arrow keys to step by commit.")
    const stages=$("sheetStages")
    // Keep the same button nodes focused when stepping within a single interval.
    const scope=a?.kind==="crew"?"crew"+a.train:a?.kind==="work"?"work"+a.id:a?.unit?a.train+"-"+a.step:""
    if(stages.dataset.scope!==scope){
      stages.dataset.scope=scope
      stages.replaceChildren()
      if(a?.unit){
        const span=model.trains.get(a.train).spans[a.step]
        for(const [stage,name] of [["enter","Entry"],["exit","Head out"],["clear","Rear clear"]]){
          if(span[stage])jump(stages,name,span[stage])
        }
      }else if(a?.kind==="crew"){
        const {checks}=model.trains.get(a.train).duty
        for(const e of checks)jump(stages,dutyNames[e.action.stage],e.i)
      }else if(a?.kind==="work"){
        const p=model.work.find(p=>p.id===a.id)
        for(const stage of Object.keys(workNames).filter(s=>p[s]).sort((l,r)=>p[l]-p[r]))jump(stages,workNames[stage],p[stage])
      }
      stages.hidden=!stages.childElementCount
    }
    for(const b of stages.children)b.setAttribute("aria-pressed",Number(b.dataset.jump)===index)
    for(const [j,r] of [...model.trains.values()].entries())trainCard($("sheet"+r.dir),r,frame.trains[j])
    const f=frame.stock
    text("Fuel",model.source.fuel_enabled?"Fuel through this event · mL\nDelivered "+group(f.acquired)+
      " · Transferred "+group(f.refuelled)+" · Used "+group(f.consumed):"No fuel meter in this run")
  }
  function seek(i,time){
    if(time===undefined)line.stop()
    const end=model.events.length
    if(time!==undefined&&current===i){
      line.render(i,time)
      return
    }
    current=Math.max(0,Math.min(end,i))
    const frame=at(model,current)
    slider.value=select.value=String(current)
    $("sheetPrev").disabled=!current
    $("sheetNext").disabled=current===end
    text("Count",current+" / "+end)
    slider.setAttribute("aria-valuetext",select.selectedOptions[0].textContent)
    if(!$("sheetTimer").hidden)chart.paint(frame)
    line.render(current,time)
    details(frame)
    crew.paint(model,frame)
    comparison($("sheetComparison"),pair,model,local,crew,frame,reference)
    contrast.paint(frame)
    for(const b of $("sheetJumps").children)b.setAttribute("aria-pressed",Number(b.dataset.jump)===current)
  }
  function redraw(){
    if(box.open&&model){
      if($("sheetTimer").hidden){line.resize();return}
      chart=drawChart(plot,model)
      chart.paint(at(model,current))
    }
  }
  function pairViews(custom,unit){
    reference=custom
    const other=custom?custom.left:local?null:model===pair.protected?pair.control:pair.protected
    const label=custom?"Reference":model===pair.protected?"No work":"With work"
    line.prepareRun(model,other,label,unit,!local,!local&&!custom&&!pair.window)
    contrast.set(model,custom??(local?null:compare.pairOf(pair.control,pair.protected)),!!custom)
  }
  function changeReference(next){
    ticket++
    text("Error","")
    pairViews(next,Number($("lineSection").value))
    if(next){
      $("lineSync").checked=true
      line.show(true)
    }else redraw()
    seek(current)
  }
  function load(m,fromFile=false,windowIndex){
    ticket++
    line.stop()
    const old=model,keep=!local&&!fromFile&&old&&!!old.duties===!!m.duties
    model=m
    local=fromFile
    const src=m.source,end=m.events.length
    const tail=longestTail(m)
    const start=windowIndex??(keep?matchCursor(old,m,current):local||old&&m.duties?end:tail?.exit??end)
    current=start
    text("Error","")
    $("sheetWork").setAttribute("aria-pressed",m===pair.protected)
    $("sheetBase").setAttribute("aria-pressed",m===pair.control)
    $("sheetTrack").setAttribute("aria-pressed",!local&&!m.duties)
    $("sheetCrew").setAttribute("aria-pressed",!local&&!!m.duties&&!pair.window)
    $("sheetCrew").textContent=pair.window?"Original crew meet":"Crew time & pay"
    $("sheetPlan").textContent=pair.window&&!pair.freight?"Back to work windows":"Work windows"
    $("sheetFreight").hidden=!pair.freight||local
    crew.prepare(m)
    pairViews(null,tail?.unit)
    $("sheetStages").removeAttribute("data-scope")
    const paused=src.pending?"Paused · "+src.pending+" pending · last commit "+(end?clock(m.events.at(-1).t):"none"):"Complete"
    const version=m.duties?"v2 · "+(src.crew_pay?"Rates "+src.crew_pay.digest.slice(0,12):"No rate card"):"v1 · Track only"
    const origin=fromFile?"Local file":pair.freight&&m===pair.control?
      "Through freight · no work · incoming sheet":pair.window??"Bundled pair"
    text("Status",origin+" · Synthetic "+(src.card.includes("mini")?"Shortline Mini":"Shortline")+" · Seed "+src.seed+" · "+
      src.operation+" · "+paused+" · "+end+" commits · "+version)
    $("sheetSave").title="Save the full active export as "+sheet.filename(m)
    slider.max=String(end)
    slider.disabled=!end
    const items=document.createDocumentFragment()
    items.append(new Option("Before the first event","0"))
    for(const e of m.events)items.append(new Option(e.i+" · "+clock(e.t)+" · "+caption(m,e),String(e.i)))
    select.replaceChildren(items)
    const jumps=$("sheetJumps")
    jumps.replaceChildren()
    const first=kind=>m.events.find(e=>e.action.kind===kind||e.action.kind==="work"&&e.action.stage===kind)?.i
    if(tail)jump(jumps,"Longest rear hold · "+duration(tail.dt),tail.exit)
    for(const [stage,name] of [["meter","Meter"],["overrun","Overrun"],["released","Release"],["enter","First entry"]]){
      const i=first(stage)
      if(i)jump(jumps,m.duties&&stage==="released"?"Work release":name,i)
    }
    if(end)jump(jumps,src.pending?"Last commit":"Finish",end)
    jumps.hidden=!jumps.childElementCount
    const lanes=rows(m)
    text("Provenance",[
      "Synthetic constant-speed replay from run-physical. The Shortline routes are independent of the Mojave 3D experiment. This view cannot issue movement authority.",
      "Rows show "+lanes.length+" traversed or planned sections out of "+m.units.size+". Distance is listed in the train cards and section events. Order along the route sets the vertical scale.",
      "Colors show the recorded history. The cursor uses exact integer milliseconds and commit order within each tick. The arrows step one commit. Home and End jump to the limits. A release can precede entry at the same time.",
      "The two cards show planned departure consists, assigned locomotives and crews. Fuel counts whole millilitres during powered head traversal only. Idling and yard work are excluded.",
      ...(m.duties?["Crew rows show committed work for the operating carrier "+src.trains[0].carrier+". A translucent final band is still open. Amounts come from the native ledger and exclude unreleased work. Checks refer to the selected pair at its own transitions.",
        "Crew card · "+src.crew_card_digest,"Rate card · "+(src.crew_pay?.digest??"None supplied")]:[]),
      local?"This file passed structural and sequence checks. Only the native program can verify the checkpoint and reproduce the trace.":
      "Paired examples use the same freight, equipment, crews, power pool and fuel card. Work changes the schedule. Switching examples follows the same movement when present.",
      "Dispatch uses the actual route endpoints. Hatched sections have work or a rear hold. A diamond marks the turnout from outgoing entry to incoming rear clearance. The arrow, white rear bar and distance estimate use constant speed. Position stops at each head exit until the next entry. Terminal staging is outside this network.",
      "Wait counts time between head exit and the next entry. Travel and wait exclude departure preparation and final draw-out. Section counters include the elapsed part of an open hold. Only the native events change duty totals and fuel.",
      "The comparison in Dispatch includes all events in the other run through the replay clock. A manual step can select an earlier phase at the same clock in this run. The summary below compares the recorded runs at completion.",
      local?"Local sheets carry no vehicle and tank cards. Rolling stock is available with the bundled examples.":
      "Rolling stock shows the consist at the selected event. It uses the bundled Shortline cards for car lengths, axle spacing, loads, restrictions, traction and fuel. The studio shells are illustrations.",
      "Input · "+src.input_digest,"Topology · "+src.topology_digest,"Trace · "+src.trace,"Checkpoint · "+src.checkpoint_digest
    ].join("\n"))
    if(!old||!fromFile&&!!old.duties!==!!m.duties)line.show(!!m.duties)
    else redraw()
    seek(start)
  }
  function open(){
    if(box.open)return
    api.onOpen?.()
    box.showModal()
    if(!pair){
      pair={protected:validate(executed.protected),control:validate(executed.control)}
      load(pair.protected)
    }else redraw()
    slider.focus({preventScroll:true})
  }
  $("sheetButton").onclick=open
  $("sheetClose").onclick=()=>box.close()
  function choose(source){
    const control=!local&&model===pair.control
    pair={protected:validate(source.protected),control:validate(source.control)}
    load(control?pair.control:pair.protected)
  }
  $("sheetTrack").onclick=()=>choose(examples)
  $("sheetCrew").onclick=()=>choose(executed)
  box.addEventListener("close",()=>{ticket++;line.close()})
  $("sheetBase").onclick=()=>load(pair.control)
  $("sheetWork").onclick=()=>load(pair.protected)
  $("sheetPrev").onclick=()=>seek(current-1)
  $("sheetNext").onclick=()=>seek(current+1)
  select.onchange=()=>seek(Number(select.value))
  slider.oninput=()=>seek(Number(slider.value))
  plot.onclick=e=>seek(chart.pick(e))
  box.addEventListener("keydown",e=>{
    if(e.altKey||e.metaKey||e.ctrlKey||e.target.tagName==="SELECT"||
      e.target.type==="range"&&e.target!==slider)return
    const next={ArrowLeft:current-1,ArrowRight:current+1,Home:0,End:model.events.length}[e.key]
    if(typeof next==="number"){e.preventDefault();seek(next)}
  })
  $("sheetOpen").onclick=()=>$("sheetFile").click()
  $("sheetPair").onclick=()=>$("sheetRefFile").click()
  $("sheetForget").onclick=()=>changeReference(null)
  $("sheetFile").onchange=e=>readFile(e,false)
  $("sheetRefFile").onchange=e=>readFile(e,true)
  async function readFile(e,asReference){
    line.stop()
    const f=e.target.files[0]
    if(!f)return
    e.target.value=""
    const job=++ticket
    try{
      if(f.size>sheet.byteLimit)throw Error("Sheet exceeds 8 MiB")
      const raw=await f.text()
      if(job!==ticket)return
      const parsed=parse(raw)
      if(asReference)changeReference(compare.pairOf(parsed,model))
      else{
        if(pair.window)pair={protected:validate(executed.protected),control:validate(executed.control)}
        load(parsed,true)
      }
    }catch(err){
      if(job===ticket)text("Error",(asReference?"Reference":"Sheet")+" refused. "+
        err.message.replace(/[.]?$/,".")+" The previous sheet remains open.")
    }
  }
  $("sheetSave").onclick=()=>{
    const a=node("a",""),src=model.source
    a.download=sheet.filename(model)
    a.href=URL.createObjectURL(new Blob([JSON.stringify(src)+"\n"],{type:"application/json"}))
    a.click()
    setTimeout(()=>URL.revokeObjectURL(a.href),30000)
  }
  new ResizeObserver(redraw).observe(plot.closest(".sheetChart"))
  const disposeWork=workPanel($,{node,svg,duration,caption,engine,
    prepare(){ticket++;line.stop();api.onOpen?.()},
    replay({run,control,site,work,start},i,carId,showControl=false,freight=false){
      ticket++
      if(!box.open)box.showModal()
      const time=clock(run.model.events[run.model.work[0].granted-1].t)
      const kind=freight?"Through freight · incoming sheet":
        start==="early"?"1 ms early":start==="exact"?"At clearance":"Work windows"
      pair={protected:run.model,control:control.model,freight,window:kind+" · "+site+
        " · grant "+time+" · "+work+" min job"}
      $("lineSync").checked=true
      const incoming=showControl?pair.control:pair.protected
      load(incoming,false,i)
      line.showArrival(incoming.events[i-1].action.train,carId)
      if(carId===undefined){
        box.scrollTop=0
        slider.focus({preventScroll:true})
      }else{
        $("stockFocus").focus({preventScroll:true})
        $("stockStage").scrollIntoView({block:"center"})
      }
    }})
  api.dispose=()=>{disposeWork();line.close()}
  if(location.hash==="#sheet")open()
  return api
}
