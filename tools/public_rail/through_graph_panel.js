// A conventional time–station diagram. Lettered paths belong to the
// selected day. The dashed reference has no click target or event cursor.
import graph from "./through_graph.js"
import time from "./through_timeline.js"
import spec from "./through_scenarios.js"
import {minute} from "./work_book.js"
import {el,option,button,text,clock,hm,duration,press,pair} from "./through_dialog.js"
const mint="#8ff3d2",gold="#ffce77",steel="#84b6d2",ref="#edbcff"
const between=(n,lo,hi)=>Math.max(lo,Math.min(hi,n))
const inside=(view,t)=>t>=view.start&&t<=view.end
function diagram(svg,day,other,selected,view){
  const plot=el("Stringline"),width=Math.floor(plot.getBoundingClientRect().width)
  if(width<=120)return
  const tiny=width<540,pad=8,first=tiny?74:98,across=width-first-pad
  const top=27,rows=day.layout.ordered,low=top+(tiny?26:32)*(rows.length-1),height=low+17
  const span=view.end-view.start,scale=across/span,x=t=>first+(t-view.start)*scale
  const {start,end}=graph.bounds(day,other,selected,view)
  const y=i=>top+(i-start)*(low-top)/(end-start)
  plot.dataset.stations=(end-start+1)
  plot.setAttribute("viewBox","0 0 "+width+" "+height)
  plot.setAttribute("height",height)
  plot.replaceChildren()
  const paper=svg(plot,"g",{"font-size":tiny?10:12,"font-family":"ui-monospace,monospace",fill:"#bfd1d9"})
  const line=(x1,y1,x2,y2,stroke,w=1,opts={})=>svg(paper,"line",{x1,y1,x2,y2,stroke,"stroke-width":w,...opts})
  const gap=[.25,.5,1,2,5,10,15,30,60,120,240].map(m=>m*minute).find(g=>g*scale>=(tiny?52:67))??240*minute
  for(let at=Math.ceil(view.start/gap)*gap;at<=view.end;at+=gap){
    const u=x(at)
    line(u,top,u,low,"#2e444f")
    if(u<=width-24)svg(paper,"text",{x:u,y:15,"text-anchor":"middle"},gap<minute?clock(at).slice(0,8):hm(at))
  }
  for(const [i,p] of rows.entries()){
    if(i<start||i>end)continue
    const station=spec.yardNames.includes(p.name)
    line(first,y(i),width-pad,y(i),station?"#46616a":"#293e47",1,
      station?{}:{"stroke-dasharray":"3 3"})
    svg(paper,"text",{x:first-7,y:y(i)+4,"text-anchor":"end",fill:station?"#edf9fb":"#9cb1bf"},p.name)
  }
  const project=t=>between(x(t),first,width-pad)
  const work=day.work
  if(work&&work.until>view.start&&work.from<view.end){
    const left=project(work.from),w=project(work.until)-left
    svg(paper,"rect",{x:left,y:top,width:w,height:low-top,fill:"#c299ec",opacity:.15})
    line(left,top,left,low,"#ca9aed",1.5)
    line(left+w,top,left+w,low,"#ca9aed",1.5)
  }
  function selectedPaths(run){return selected?[run.paths[selected-1]]:run.rides}
  function dwell(run,reference){
    if(selected)return
    for(const s of run.stops){
      const a=project(s.from),b=project(s.to)
      if(a===b||s.station<start||s.station>end)continue
      const at=y(s.station)+(reference?3:0)
      line(a,at,b,at,reference?ref:s.pending?"#ffa48c":mint,reference?1.5:2,
        {"stroke-dasharray":reference?"5 4":"2 3"})
    }
    const t=run.car.arrival
    if(t!==null&&inside(view,t)&&run.station>=start&&run.station<=end){
      svg(paper,"circle",{cx:x(t),cy:y(run.station),r:reference?5:4,fill:reference?"none":mint,
        stroke:reference?ref:"#0b191f","stroke-width":1.6})
    }
  }
  const active=selectedPaths(day)
  const locations=[]
  function path(run,p,kind){
    const knots=graph.clip(run.layout,p,view)
    if(!knots.length)return
    const faint=kind==="background",dash=kind==="other"
    const hue=dash?ref:faint?steel:mint
    const group=svg(paper,"g",dash?{"data-reference":p.id}:{"data-trace":p.id,opacity:faint?.68:1})
    const xy=(k,end)=>x(k.at).toFixed(2)+","+y(k[end]).toFixed(2)
    const front=knots.map(k=>xy(k,"head")).join(" ")
    const back=knots.map(k=>xy(k,"rear"))
    if(!dash){
      svg(group,"polygon",{points:front+" "+back.toReversed().join(" "),fill:hue,opacity:.24})
      svg(group,"polyline",{points:back.join(" "),fill:"none",stroke:hue,
        "stroke-width":faint?.8:1.2,opacity:.65})
    }
    svg(group,"polyline",{points:front,fill:"none",stroke:hue,"stroke-width":dash?1.6:faint?1.45:2.7,
      "stroke-dasharray":dash?"5 4":"none","stroke-linejoin":"round"})
    if(dash)return
    for(const wait of p.waits){
      const a=project(wait.at),b=project(wait.until)
      if(b>a)line(a,y(wait.point),b,y(wait.point),gold,3.5)
    }
    if(!tiny||!faint){
      // The small plate follows a long segment. Hide overlapping plates,
      // never move their traces or change an observed departure time.
      for(const q of [.53,.24,.78,.4,.65]){
        const tick=knots[0].at+Math.round((knots.at(-1).at-knots[0].at)*q)
        const a=x(tick),b=y(graph.mark(run.layout,p.route,tick).head)
        const w=p.name.length*7+8
        if(a-w/2<first||a+w/2>width-pad||locations.some(l=>Math.abs(b-l.b)<18&&Math.abs(a-l.a)<(w+l.w)/2+3))continue
        locations.push({a,b,w,hue,p})
        break
      }
    }
    svg(group,"title",{},p.name+" · "+clock(p.route.t.go)+" – "+clock(p.route.t.tail))
  }
  if(other){
    dwell(other,true)
    for(const p of selectedPaths(other))path(other,p,"other")
  }
  dwell(day,false)
  for(const p of active)path(day,p,"active")
  for(const p of day.paths)if(!active.includes(p))path(day,p,"background")
  // Keep the labels above the gold horizontal lines for stopped trains.
  for(const {a,b,w,hue,p} of locations){
    const tag=svg(paper,"g",{"data-plate":p.id,cursor:"pointer"})
    svg(tag,"rect",{x:a-w/2,y:b-8,width:w,height:16,fill:"#10222c",rx:3,stroke:hue,"stroke-width":.8})
    svg(tag,"text",{x:a,y:b+3.7,fill:hue,"text-anchor":"middle","font-size":11},p.name)
  }
  // Move only the time rule and actual train dots during playback.
  const hand=svg(paper,"g",{"pointer-events":"none"})
  svg(hand,"line",{x1:0,y1:top-4,x2:0,y2:low+3,stroke:gold,"stroke-width":1.4})
  svg(hand,"path",{d:"M -4 "+(top-6)+" h 8 l -4 6 Z",fill:gold})
  const points=day.paths.map(p=>svg(hand,"circle",{cx:0,cy:0,fill:active.includes(p)?mint:steel,r:4,
    stroke:"#13242f","stroke-width":1.5,"data-running":p.id}))
  return {
    width,hit:px=>between(Math.round(view.start+(px-first)/scale),view.start,view.end),
    move(at){
      hand.setAttribute("transform","translate("+x(at)+" 0)")
      for(const [i,p] of day.paths.entries()){
        const t=p.route.t,dot=points[i]
        const running=at>=t.go&&at<t.tail
        dot.setAttribute("visibility",running?"visible":"hidden")
        if(running)dot.setAttribute("cy",y(graph.mark(day.layout,p.route,at).head))
      }
    }
  }
}
export function graphPanel(api,svg,seek){
  const svgBox=el("Stringline"),train=el("GraphTrain"),span=el("GraphSpan")
  let day,reference,view,at,selected=0,compare=false,drawing,was
  const origin=run=>run.work?"With work":"No work"
  function redraw(){
    if(!day||!view)return
    drawing=diagram(svg,day,compare?reference:null,selected,view)
    drawing?.move(at)
    text("GraphExtent",clock(view.start).slice(0,8)+" – "+clock(view.end).slice(0,8))
  }
  function fit(){
    view=graph.windowFor(day,selected,at,span.value)
    redraw()
  }
  function paint(t){
    at=t
    if(!inside(view,t)){
      if(span.value==="train")span.value="20"
      fit()
    }else drawing?.move(t)
    const active=day.paths.filter(p=>t>=p.route.t.go&&t<p.route.t.tail).map(p=>{
      const k=graph.mark(day.layout,p.route,t)
      return p.name+" "+k.state+" · "+k.units.map(v=>"§"+v).join(" ")
    }).join("    /    ")||"No train moving or holding a section"
    if(was!==active)text("GraphLive",active)
    was=active
  }
  function tools(){
    const nav=el("GraphLinks"),m=day.layout.meet
    nav.replaceChildren()
    const link=(label,t,spanWidth)=>{
      const b=button(label,()=>{
        if(spanWidth)span.value=spanWidth
        else if(span.value==="train")span.value="20"
        at=t
        fit()
        seek(t)
      })
      b.title=clock(t)
      nav.append(b)
      return b
    }
    const route=day.paths[selected-1]
    el("GraphFit").disabled=!route
    if(route){
      const {t,s}=route.route
      link("Depart",t.go)
      for(const w of route.waits)link("Wait for §"+w.next,w.at,"20")
      link("Rear clear",t.tail)
      nav.append(button("Inspect "+route.name,()=>api.inspect(t.id)))
      text("GraphTrip",spec.yardNames[s.from]+" → "+spec.yardNames[s.to]+" · "+clock(t.go)+" – "+clock(t.tail))
    }else{
      for(const p of day.rides)link(p.name+" departs",p.route.t.go)
      if(day.car.arrival!==null)link("Arrives",day.car.arrival)
      else link("Still held",spec.horizon)
      const status=run=>run.car.arrival===null?"no arrival":clock(run.car.arrival)
      text("GraphTrip","Car "+day.car.id+" · "+day.rides.map(r=>r.name).join(" → ")+" · "+status(day)+
        (compare&&reference?" · "+origin(reference).toLowerCase()+" "+status(reference):""))
    }
    const links=el("GraphMeet")
    links.replaceChildren(pair("East §"+m.a.join(" + §")+" · West §"+m.b,m.overlap?
      duration(m.overlap)+" both in loop":"No simultaneous use"))
    const moments=el("GraphMoments")
    moments.replaceChildren()
    function jump(label,t){
      const b=link(label,t,"2")
      moments.append(b)
    }
    if(m.overlap)jump("Both in loop",m.start)
    jump("West moves on",m.westMoves)
    jump("West clears",m.westClears)
    text("GraphOther",reference?"Overlay "+origin(reference).toLowerCase():"Other day unavailable")
    el("GraphOther").disabled=!reference
    press(el("GraphOther"),compare&&!!reference)
  }
  function select(){
    selected=Number(train.value)
    if(span.value==="train")span.value="0"
    tools()
    fit()
    seek(at)
  }
  el("GraphOther").onclick=()=>{
    compare=!compare
    tools()
    redraw()
    seek(at)
  }
  train.onchange=select
  span.onchange=()=>{
    if(span.value==="train")at=day.paths[selected-1].route.t.go
    fit()
    seek(at)
  }
  el("GraphCenter").onclick=()=>{fit();seek(at)}
  svgBox.onclick=e=>{
    const rect=svgBox.getBoundingClientRect()
    if(!drawing||!rect.width)return
    const key=e.target.closest("[data-trace]")?.dataset.trace??e.target.closest("[data-plate]")?.dataset.plate
    if(key)train.value=key
    const t=drawing.hit((e.clientX-rect.left)*drawing.width/rect.width)
    if(key&&selected!==Number(key)){
      selected=Number(key)
      if(span.value==="train")span.value="20"
      tools()
      redraw()
    }
    seek(t)
  }
  function show(analysis,plan,focus,t,retain){
    at=t
    day=graph.project(plan,focus)
    const other=analysis.control.arm
    reference=other.state?graph.project(time.build(other),focus):null
    if(!retain){selected=0;span.value="0";compare=false}
    if(!reference)compare=false
    option("GraphTrain",[[0,"Car "+focus+" · all legs"],...day.paths.map(p=>[p.id,p.name+" → "+spec.yardNames[p.route.s.to]])])
    train.value=selected
    tools()
    fit()
  }
  const size=new ResizeObserver(redraw)
  size.observe(svgBox)
  return {show,paint,clear(){day=reference=drawing=view=undefined},dispose(){size.disconnect()}}
}
