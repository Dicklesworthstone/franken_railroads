// Rendering consumes two independent native exports. The comparison advances
// through all keys at the displayed clock, the active sheet can stop on any key.
import line from "./sheet_line.js"
import sheet from "./sheet.js"
import {priced,stages} from "./sheet_labor_panel.js"
import {stockPanel} from "./sheet_stock_panel.js"
import {shiftPanel} from "./sheet_shift_panel.js"

const {clock}=sheet
const {prepare,project,atTime,occupation}=line
const tint={East:"#91efd2",West:"#ffc36b",Work:"#c9a4ff"}
const number=n=>n.toLocaleString("en-US")
const metres=mm=>number(mm/1000n)+(mm%1000n?"."+String(mm%1000n).padStart(3,"0"):"")+" m"
const km=mm=>number(mm/1000000n)+"."+String(mm/1000n%1000n).padStart(3,"0")+" km"
const stock=ml=>number(ml)+" mL"
const onTrack=s=>!s?"Free":s.work?"Work "+s.work:s.dir+(s.rear?" rear":" head")
const attr=(el,key,value)=>el.setAttribute(key,value)
function location(train){
  if(train.finished)return "Rear clear"
  if(train.terminal)return "Drawing clear"
  if(train.head)return "Head on "+train.head.unit
  if(train.boundary)return (train.halt?"Waiting at ":"At ")+train.boundary.from+" → "+train.boundary.to
  return "Before entry"
}
function crewStatus(c){
  if(!c)return ""
  return " · "+(c.open?stages[c.open.activity]:c.release?"Released":"Assigned")
}

function draw(plot,plan,svg){
  plot.replaceChildren()
  const graph=plan.map
  const w=Math.max(242,Math.floor(plot.parentElement.clientWidth)-12),h=140
  attr(plot,"viewBox","0 0 "+w+" "+h)
  const step=(w-28)/(graph?.columns||1)
  if(!graph||step<24){
    plot.style.display="none"
    return null
  }
  plot.style.display="block"
  plot.style.height=h+"px"
  const xy=p=>[14+p.rank*step,86+p.lane*49]
  const defs=svg(plot,"defs",{})
  for(const [name,color] of Object.entries(tint)){
    const pattern=svg(defs,"pattern",{id:"track"+name,width:8,height:8,patternUnits:"userSpaceOnUse",patternTransform:"rotate(35)"})
    svg(pattern,"rect",{width:8,height:8,fill:"#25313a"})
    svg(pattern,"rect",{width:4,height:8,fill:color})
  }
  const base=svg(plot,"g",{}),passage=svg(plot,"g",{"pointer-events":"none"})
  const junctions=svg(plot,"g",{"pointer-events":"none"}),markers=svg(plot,"g",{"pointer-events":"none"})
  const links=new Map(),dots=new Map()
  for(const link of graph.links.values()){
    const {unit,start,end,traffic}=link
    const [x1,y1]=xy(start),[x2,y2]=xy(end),x=(x1+x2)/2
    const rise=traffic===1
    const d=rise?"M"+x1+" "+y1+" L"+(x1+(start.lane?0:(x2-x1)*.34))+" 37 H"+
      (x2-(end.lane?0:(x2-x1)*.34))+" L"+x2+" "+y2:"M"+x1+" "+y1+" L"+x2+" "+y2
    const g=svg(base,"g",{"data-unit":unit})
    const title=svg(g,"title",{})
    svg(g,"path",{d,fill:"none",stroke:"transparent","stroke-width":32})
    const path=svg(g,"path",{d,fill:"none",stroke:"#364d5a","stroke-width":9,"stroke-linejoin":"round"})
    svg(g,"path",{d,fill:"none",stroke:"#0c1921","stroke-width":2,"stroke-linejoin":"round"})
    const len=path.getTotalLength()
    const y=rise?14:116
    const box=svg(g,"rect",{class:"sectionNumber",x:x-12,y:y-11,width:24,height:22,rx:5,fill:"#152630",stroke:"#425965"})
    const label=svg(g,"text",{x,y:y+4,fill:"#c5d4df","text-anchor":"middle"},unit)
    const mark=svg(passage,"path",{d,fill:"none","stroke-width":12,"stroke-linejoin":"round",opacity:.97})
    links.set(unit,{g,title,path,box,label,mark,len})
  }
  for(const n of graph.nodes.values()){
    const [x,y]=xy(n)
    const g=svg(junctions,"g",{transform:"translate("+x+" "+y+")"})
    svg(g,"circle",{cx:0,cy:0,r:3,fill:"#b1c0c9",stroke:"#10222b","stroke-width":1})
    dots.set(n.id,svg(g,"path",{d:"M0 -7 V-14 M-5 -19 0 -24 5 -19 0 -14 Z",fill:"#142730",stroke:"#fff","stroke-width":1.7}))
  }
  const place=(block,west,offset)=>{
    const {path,len}=links.get(block.unit)
    const part=Number(offset)/Number(block.length)
    return path.getPointAtLength((west?1-part:part)*len)
  }
  function drawTrain(t,other){
    const west=t.dir==="West",color=tint[t.dir]
    const last=t.blocks.at(-1)
    if(last&&!t.terminal){
      const p=place(last,west,last.offset)
      if(other)svg(markers,"circle",{cx:p.x,cy:p.y,r:9,fill:"none",stroke:color,"stroke-dasharray":"4 3","stroke-width":2})
      else svg(markers,"path",{d:"M-6 -7 L8 0 -6 7 Z",fill:color,stroke:"#09151c","stroke-width":1.2,
        transform:"translate("+p.x+" "+p.y+") scale("+(west?-1:1)+" 1)","data-head":t.dir})
    }
    if(other)return
    for(const block of t.blocks){
      const item=links.get(block.unit)
      const a=Number(block.back)/Number(block.length),b=Number(block.offset)/Number(block.length)
      const x=(west?1-b:a)*item.len,body=(b-a)*item.len
      attr(item.mark,"stroke",color)
      attr(item.mark,"stroke-dasharray",[0,x,body,item.len+1].join(" "))
      attr(item.mark,"visibility",body>0?"visible":"hidden")
    }
    const rear=t.blocks[0]
    if(rear&&rear.back>0n){
      const p=place(rear,west,rear.back)
      svg(markers,"rect",{x:p.x-2.5,y:p.y-6,width:5,height:12,fill:"#fff",stroke:"#12232b","data-rear":t.dir})
    }
  }
  return (view,other,chosen)=>{
    markers.replaceChildren()
    for(const [unit,item] of links){
      const s=view.frame.tracks.get(unit)
      const color=tint[s?.dir??"Work"]
      attr(item.path,"stroke",!s?"#405664":s.work?"url(#trackWork)":s.rear?"url(#track"+s.dir+")":color)
      attr(item.path,"opacity",s&&!s.work&&!s.rear ? .48 : 1)
      attr(item.mark,"visibility","hidden")
      attr(item.g,"data-state",onTrack(s))
      attr(item.box,"fill",s?color:"#142730")
      attr(item.box,"stroke",chosen===unit?"white":s?color:"#425965")
      attr(item.box,"stroke-width",chosen===unit?2.5:1)
      attr(item.label,"fill",s?"#101a20":"#cedde5")
      item.title.textContent="Section "+unit+" · "+onTrack(s)+" · "+metres(plan.sections.get(unit).length)
    }
    const locks=new Set(view.trains.flatMap(t=>t.locks))
    for(const [id,dot] of dots)attr(dot,"visibility",locks.has(id)?"visible":"hidden")
    for(const train of view.trains)drawTrain(train,false)
    if(other)for(const train of other.trains)drawTrain(train,true)
  }
}

export function linePanel($,{node,svg,duration,caption,seek,redraw,engine,models}){
  const equipment=stockPanel($,{engine,models,node,svg,seek,stop,seekClock,watch})
  const shifts=shiftPanel($,{node,duration,seek,stop})
  const plot=$("lineMap"),section=$("lineSection"),speed=$("lineSpeed")
  const slider=$("lineSeek"),toggle=$("linePlay"),sync=$("lineSync")
  let plan,pair,name,drawMap,view,chosen,limit,request=0,previous=0,rest=0
  const compact=ms=>{
    const min=ms/60000n,s=ms/1000n%60n
    return min?min+"m "+s+"s":s+"s"
  }
  function controls(){
    toggle.textContent=request?"Pause":view.t===plan.end&&view.frame.index===plan.model.events.length?"Replay":"Play"
    attr(toggle,"aria-pressed",!!request)
  }
  function stop(){
    if(request)cancelAnimationFrame(request)
    request=0
    limit=null
    if(view)controls()
  }
  function seekClock(t){
    const i=line.indexAt(plan.model.events,t)
    seek(i,t)
  }
  function step(now){
    if(document.hidden||!$("sheet").open||$("linePanel").hidden){stop();return}
    const amount=Math.min(250,Math.max(0,now-previous))*Number(speed.value)+rest
    const span=Math.floor(amount)
    previous=now
    rest=amount-span
    const next=view.t+BigInt(span)
    if(limit&&next>=plan.model.events[limit-1].t){
      // Stop on this rear-clear key even if another train enters on the
      // same millisecond. A free-running clock would include both keys.
      seek(limit)
      stop()
      return
    }
    if(next>=plan.end){
      seekClock(plan.end)
      stop()
      return
    }
    if(span)seekClock(next)
    request=requestAnimationFrame(step)
  }
  function play(){
    previous=performance.now()
    rest=0
    request=requestAnimationFrame(step)
    controls()
  }
  function watch(post){
    stop()
    speed.value="1"
    limit=post.clear
    seekClock(post.leave-2000n)
    play()
  }
  toggle.onclick=()=>{
    if(request){stop();return}
    if(view.t===plan.end||!view.frame.index)seekClock(plan.start)
    play()
  }
  document.addEventListener("visibilitychange",()=>{if(document.hidden)stop()})
  slider.oninput=()=>{
    stop()
    seekClock(plan.start+BigInt(slider.value)*(plan.end-plan.start)/BigInt(slider.max))
  }
  function show(board){
    stop()
    const inspecting=board==="stock"&&!$("showStock").hidden
    const onDuty=board==="shift"&&!$("showShift").hidden
    $("linePanel").hidden=!board
    $("lineDispatch").hidden=inspecting||onDuty
    $("stockPanel").hidden=!inspecting
    $("shiftPanel").hidden=!onDuty
    $("lineTwin").hidden=inspecting||onDuty||!pair
    $("sheetTimer").hidden=!!board
    attr($("showLine"),"aria-pressed",!!board&&!inspecting&&!onDuty)
    attr($("showChart"),"aria-pressed",!board)
    attr($("showStock"),"aria-pressed",inspecting)
    attr($("showShift"),"aria-pressed",onDuty)
    redraw()
  }
  $("showLine").onclick=()=>show(true)
  $("showChart").onclick=()=>show(false)
  $("showStock").onclick=()=>show("stock")
  $("showShift").onclick=()=>show("shift")
  $("lineEnd").onclick=()=>seek(plan.model.events.length)

  const walk=$("sheetWalk"),menu=$("walkStep")
  let stops=[],stepIndex=-1
  function explainStep(){
    const s=stops[stepIndex]
    menu.value=String(stepIndex)
    $("walkBack").disabled=stepIndex<=0
    $("walkRepeat").disabled=!s
    $("walkNext").textContent=!s?"Start":stepIndex===stops.length-1?"Restart":"Next"
    $("walkCount").textContent=stops.length+" stops"
    const target=s&&(s.time??plan.model.events[s.i-1]?.t??plan.start)
    const away=s&&view&&(view.frame.index!==s.i||view.t!==target)
    $("walkAt").textContent=!s?"":(away?"Guide paused · ":"")+s.title+" · #"+s.i+" · "+
      (s.i?clock(s.time??plan.model.events[s.i-1].t):"Before run")
    $("walkExplain").textContent=away?"Explore the replay or choose Revisit to return to this stop.":s?.explanation??
      "Follow the shift one stop at a time. Explore between stops, then use Revisit to return to the recorded moment."
  }
  function visit(i){
    const s=stops[i]
    if(!s)return
    stop()
    stepIndex=i
    seek(s.i,s.time)
    if(s.unit)inspect(s.unit)
    $("lineWait").open=!!s.wait
    if(s.lens)equipment.focus(s)
    show(s.lens?"stock":!s.chart)
    if(s.component){
      const picker=$("sheetComponent")
      picker.value=s.component
      picker.dispatchEvent(new Event("change"))
    }
    explainStep()
  }
  menu.onchange=()=>visit(Number(menu.value))
  $("walkNext").onclick=()=>visit((stepIndex+1)%stops.length)
  $("walkBack").onclick=()=>visit(stepIndex-1)
  $("walkRepeat").onclick=()=>visit(stepIndex)

  function inspect(unit){
    chosen=unit
    section.value=String(chosen)
    const list=$("lineEvents")
    list.replaceChildren()
    const events=plan.sections.get(unit).events
    const short={enter:"in",head_exit:"head out",rear_clear:"clear"}
    const name=e=>{
      const a=e.action,m=short[a.kind]
      return m?plan.model.trains.get(a.train).dir+" "+m:caption(plan.model,e)
    }
    const moves=events.filter(e=>e.action.unit)
    if(moves.length<=6)for(const e of moves){
      const b=node("button",name(e))
      b.dataset.jump=e.i
      b.title=clock(e.t)+" · "+caption(plan.model,e)
      b.onclick=()=>seek(e.i)
      list.append(b)
    }
    const rest=events.filter(e=>!e.action.unit||moves.length>6)
    if(rest.length){
      const picker=node("select","")
      attr(picker,"aria-label","Other section events")
      picker.append(new Option(moves.length>6?"Section events":"Work & meter",""))
      for(const e of rest)picker.append(new Option(e.i+" · "+clock(e.t)+" · "+name(e),String(e.i)))
      picker.onchange=()=>{if(picker.value)seek(Number(picker.value))}
      list.append(picker)
    }
    list.hidden=!events.length
  }
  section.onchange=()=>{inspect(Number(section.value));paint()}
  plot.onclick=e=>{
    const target=e.target.closest("[data-unit]")
    if(target){inspect(Number(target.dataset.unit));paint()}
  }
  sync.onchange=()=>paint()
  $("lineWait").ontoggle=()=>{if(view)explainWait()}

  function explainWait(){
    const root=$("lineWait"),items=line.waits(plan,view)
    const longest=(a,b)=>a&&a.dt>=b.dt?a:b
    const chosenWait=items.filter(d=>d.unit===chosen).reduce(longest,null)??items.reduce(longest,null)
    root.hidden=!chosenWait
    if(!chosenWait)return
    const w=chosenWait
    const button=$("lineWatch")
    button.hidden=$("showStock").hidden
    button.onclick=()=>{
      equipment.trackside(w.dir,w.unit)
      show("stock")
      equipment.playPassage()
      $("stockWatch").focus()
      $("stockPosts").scrollIntoView({block:"start"})
    }
    $("lineWaitTitle").textContent=w.dir+" at "+w.unit+" → "+w.next+" · "+
      (w.entry?duration(w.dt)+" waiting":"At boundary · "+duration(w.dt)+" elapsed")
    if(!root.open)return
    $("lineWaitText").textContent="Next section "+w.next+" during this wait · "+duration(w.occupied)+
      " occupied · "+duration(w.work)+" under work · "+duration(w.free)+" free"
    const rows=$("lineWaitRows"),strip=$("lineWaitStrip")
    const focused=rows.contains(document.activeElement)?document.activeElement.dataset.jump:null
    rows.replaceChildren()
    strip.replaceChildren()
    strip.hidden=w.dt===0n
    const row=(name,color)=>{
      const line=node("div",""),text=node("span",name)
      if(color){
        const i=node("i","")
        i.style.background=color
        text.prepend(i)
      }
      line.append(text)
      rows.append(line)
      return line
    }
    const key=(line,i,label)=>{
      if(!i)return
      const b=node("button",label+" #"+i)
      b.dataset.jump=i
      b.title=caption(plan.model,plan.model.events[i-1])+" · "+clock(plan.model.events[i-1].t)
      attr(b,"aria-pressed",view.frame.index===i)
      b.onclick=()=>seek(i)
      line.append(b)
    }
    const limits=row(clock(w.start)+" → "+clock(w.end))
    key(limits,w.exit,"Head out")
    key(limits,w.entry,"Next entry")
    for(const r of w.intervals){
      const bar=node("div","")
      bar.style.flexGrow=String(Number(r.b-r.a))
      bar.style.background=tint[r.owner]??"#4a6371"
      strip.append(bar)
      const item=row((r.owner??"Free")+" · "+duration(r.b-r.a),bar.style.background)
      key(item,r.from,r.owner==="Work"?"Grant":"Entry")
      key(item,r.to,r.owner==="Work"?"Release":"Clear")
    }
    if(w.clear)key(row(w.dir+" rear clear · "+clock(plan.model.events[w.clear-1].t)),w.clear,"Clear")
    $("lineWaitTail").textContent=w.rear===null?"":"The rear held "+w.unit+" for "+duration(w.rear)+
      " after the head entered "+w.next+(w.clear?".":" so far.")
    if(focused){
      const button=[...rows.querySelectorAll("button")].find(b=>b.dataset.jump===focused)
      ;(button??$("lineWaitTitle")).focus({preventScroll:true})
    }
  }

  function prepareRun(model,twin,otherName,unit,bundled,tourAvailable=bundled){
    stop()
    view=null
    plan=prepare(model)
    pair=twin?prepare(twin):null
    name=otherName
    $("showStock").hidden=!bundled
    $("showShift").hidden=!model.duties
    shifts.prepare(plan)
    equipment.prepare(bundled?plan:null)
    walk.hidden=!tourAvailable
    stops=tourAvailable?equipment.tour():[]
    stepIndex=-1
    const intro=new Option("Choose a stop","-1")
    intro.disabled=true
    menu.replaceChildren(intro)
    for(const [i,s] of stops.entries())menu.append(new Option((i+1)+" · "+s.title,String(i)))
    explainStep()
    if(!bundled&&!$("stockPanel").hidden||!model.duties&&!$("shiftPanel").hidden)show(true)
    $("lineTwin").hidden=!pair||$("lineDispatch").hidden
    $("lineEnd").textContent=model.source.pending?"Last commit":model.duties&&model.source.crew_pay?"Final pay":"Finish"
    $("lineEnd").disabled=!model.events.length
    slider.disabled=toggle.disabled=speed.disabled=plan.start===plan.end
    const options=document.createDocumentFragment()
    for(const n of [...plan.sections.keys()].sort((a,b)=>a-b)){
      const d=plan.sections.get(n)
      options.append(new Option("Section "+n+" · "+metres(d.length),String(n)))
    }
    section.replaceChildren(options)
    inspect(unit??model.source.trains[0].route[0])
  }

  function updateCards(other){
    const {frame,trains}=view
    const paid=frame.crew
    for(const [j,train] of trains.entries()){
      const el=$("line"+train.dir)
      const dt=train.waiting,crew=paid?.trains[j]
      const moving=train.head?metres(plan.trains[j].speed)+"/s":""
      const state=location(train)
      const amount=plan.model.source.fuel_enabled?" · "+stock(train.fuel):""
      el.replaceChildren(node("b",train.dir+" · "+state),
        node("small",[km(train.distance),moving].filter(Boolean).join(" · ").replaceAll(" m/","\u00a0m/")),
        node("small","Travel "+compact(train.rolling)+" · Wait "+compact(dt)),
        node("small",(amount+crewStatus(crew)).slice(3)))
    }
    const compare=$("lineCompare")
    compare.hidden=!other
    compare.replaceChildren()
    $("lineGhost").hidden=!other
    if(!other)return
    const {frame:f}=other
    const cents=f.crew?" · "+priced(f.crew.total):""
    const fuel=pair.model.source.fuel_enabled?" · "+stock(f.stock.consumed):""
    const end=view.t>pair.end?(pair.model.source.pending?" · paused":" · finished"):""
    const position=f.row&&view.t>pair.end?" through "+clock(f.t):f.row?" at this clock":" before first event"
    compare.append(node("b",name+position+" · #"+f.index+end+fuel+cents))
    const labels=[]
    for(const [i,train] of other.trains.entries()){
      labels.push(train.dir+" · "+location(train)+" · "+km(train.distance)+crewStatus(f.crew?.trains[i]))
    }
    compare.append(node("small",labels.join("   /   ")))
  }

  function paint(){
    if(!view||$("linePanel").hidden)return
    const {frame,t}=view
    $("lineNow").textContent=frame.row?clock(t):"Before run"
    const dt=plan.end-plan.start
    slider.value=dt?String((t-plan.start)*BigInt(slider.max)/dt):"0"
    attr(slider,"aria-valuetext",$("lineNow").textContent+" · event "+frame.index)
    controls()
    if(!$("stockPanel").hidden){equipment.paint(view);return}
    if(!$("shiftPanel").hidden){shifts.paint(view);return}
    const other=pair&&sync.checked&&frame.row?atTime(pair,t):null
    const {held,tracks}=frame
    const names=held.map(p=>"Work "+p.id+" · "+(p.finished?"clearing":p.started?"under way":"granted")+
      (p.overrun?" · overrun":"")+" · "+p.units.length+" held")
    if(!names.length){
      const locked=view.trains.flatMap(t=>t.locks).length
      names.push(tracks.size+" of "+plan.sections.size+" sections occupied · "+locked+" turnout"+(locked===1?"":"s")+" held")
    }
    if(!drawMap)names.push("Use the section list for this route")
    $("lineNotice").textContent=names.join("  /  ")
    drawMap?.(view,other&&pair.model.source.pending&&view.t>pair.end?null:other,chosen)
    updateCards(other)
    explainWait()
    const stats=occupation(plan,view,chosen)
    const {head,rear,protection,state,open}=stats
    const since=open?" · held "+duration(t-open.since):""
    $("lineState").textContent=onTrack(state)+since+" · "+stats.cleared+" cleared"
    const items=["Head "+duration(head),"Rear only "+duration(rear),"Work "+duration(protection)]
    if(plan.model.source.fuel_enabled)items.push(stock(stats.fuel)+" metered")
    $("lineUse").textContent=items.join(" · ")
    for(const b of $("lineEvents").children){
      if(b.dataset.jump)attr(b,"aria-pressed",Number(b.dataset.jump)===frame.index)
      else b.value=[...b.options].some(o=>o.value===String(frame.index))?String(frame.index):""
    }
  }
  function render(index,t){
    const previous=view
    view=project(plan,index,t)
    const s=stops[stepIndex]
    if(s&&(previous?.frame.index===s.i||index===s.i)){
      const anchor=s.time??plan.model.events[s.i-1]?.t??plan.start
      if(previous?.t===anchor||view.t===anchor)explainStep()
    }
    paint()
  }
  function resize(){
    if(!$("linePanel").hidden){
      if(!$("lineDispatch").hidden)drawMap=draw(plot,plan,svg)
      paint()
    }
  }
  function close(){
    stop()
    equipment.dispose()
  }
  function showArrival(trainId,carId){
    if(trainId)equipment.focusVehicle(trainId,carId)
    show(carId===undefined?true:"stock")
  }
  return {prepareRun,render,resize,stop,show,close,showArrival}
}
