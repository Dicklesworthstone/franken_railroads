// The day runs on a single integer clock. Trackside narrows the range to
// the real final approach and cannot play before the train reaches it.
import spec from "./through_scenarios.js"
import time from "./through_timeline.js"
import {journey} from "./through_journey.js"
import {yard} from "./through_yard.js"
import {chartPanel} from "./through_chart_panel.js"
import {graphPanel} from "./through_graph_panel.js"
import {profile} from "./through_profile.js"
import {limitScene,formation} from "./through_scene.js"
import {el,text,press,option,clock,hm} from "./through_dialog.js"

const {tick,horizon,title,yardNames}=spec
const modes={map:"Map",yard:"Yard",graph:"Graph",chart:"Chart",limit:"Limit"}
const vName=v=>(v.locomotive?"Engine ":Number(v.id)>19?"Other car ":"Car ")+v.id
const ordered=list=>Array.from(new Set(list)).sort((a,b)=>a-b)
export function playback(engine,api,svg){
  let plan,focus,mode,at,from,until,route,stock,scene,failed,axles,cues,carTimes
  let movement,prev,prevAt,dayRate=240,clipRate=1
  const board=yard(api,svg),card=journey(api),chart=chartPanel(api,svg,seek)
  const graph=graphPanel(api,svg,seek)
  const profileView=profile(svg,i=>{
    el("Vehicle").value=i
    seek(bumper())
  })
  let decision
  const timeBar=el("Time")
  const far=()=>mode==="limit"
  function stop(){
    if(movement!==undefined)cancelAnimationFrame(movement)
    movement=undefined
    text("Play","Play")
  }
  function dispose(){
    stop()
    const old=scene
    scene=null
    old?.dispose()
    failed=false
  }
  function bumper(){
    const v=stock.cars[Number(el("Vehicle").value)].vehicle
    return time.crossing(route,route.distance+v.offset+v.length/2)
  }
  function steps(){
    if(far())return cues
    if(mode==="chart"&&el("Step").value==="row")return chart.ticks()
    return el("Step").value==="car"?carTimes:plan.times
  }
  function cameraError(){
    failed=true
    stop()
    text("Post","3D unavailable. The clock and axle counts still work.")
    if(scene)scene.dispose()
    scene=null
  }
  function renderClip(){
    const p=time.passage(route,stock,at)
    profileView.paint(p)
    if(!failed){
      try{
        if(!scene){
          const next=limitScene(el("Stage"),engine,()=>{if(scene===next)cameraError()})
          scene=next
        }
        scene.paint(route,stock,p,Number(el("Vehicle").value),el("Lens").value)
        text("Post",title(route.t.id)+" → "+yardNames[route.s.to]+" · "+route.t.speed/1000+" m/s")
      }catch(e){
        cameraError()
        console.warn("Trackside unavailable",e)
      }
    }
    text("Crossing",p.vehicle?vName(p.vehicle)+" at post":p.nose<0?"Nose "+(-p.nose/1000)+" m out":"Rear clear")
    text("Axles",p.passed+"/"+p.axles+" axles past post")
    el("AxleBefore").disabled=at<=axles[0]
    el("AxleAfter").disabled=at>=axles.at(-1)
  }
  function paint(t){
    at=Math.min(until,Math.max(from,t))
    const frame=time.frame(plan,at)
    const timeline=steps()
    timeBar.value=at
    timeBar.setAttribute("aria-valuetext",clock(at))
    text("Clock",clock(at))
    text("TimeNote",far()?"Destination limit":frame.delivered.length+" arrived · "+frame.cars.filter(c=>c.overdue).length+" overdue")
    el("Previous").disabled=!timeline.length||at<=timeline[0]
    el("Next").disabled=!timeline.length||at>=timeline.at(-1)
    card.paint(frame)
    board.paint(mode,frame)
    if(far())renderClip()
    if(mode==="chart")chart.paint(at)
    if(mode==="graph")graph.paint(at)
  }
  function seek(t){
    stop()
    paint(t)
  }
  function advance(now){
    if(movement===undefined)return
    if(prev===undefined)prev=now
    const next=prevAt+Math.floor((now-prev)*Number(el("Rate").value))
    paint(next)
    if(at>=until||movement===undefined)stop()
    else movement=requestAnimationFrame(advance)
  }
  el("Play").onclick=()=>{
    if(movement!==undefined)return stop()
    if(at===until)paint(from)
    prev=undefined
    prevAt=at
    movement=requestAnimationFrame(advance)
    text("Play","Pause")
  }
  el("Rate").onchange=()=>{
    stop()
    if(far())clipRate=Number(el("Rate").value)
    else dayRate=Number(el("Rate").value)
  }
  timeBar.oninput=()=>seek(Number(timeBar.value))
  el("Step").onchange=()=>seek(at)
  el("Previous").onclick=()=>seek(time.step(steps(),at,-1))
  el("Next").onclick=()=>seek(time.step(steps(),at,1))
  el("Nose").onclick=()=>seek(time.endTime(route))
  el("RearClear").onclick=()=>seek(route.t.tail)
  el("AxleBefore").onclick=()=>seek(time.step(axles,at,-1))
  el("AxleAfter").onclick=()=>seek(time.step(axles,at,1))
  el("ResetView").onclick=()=>scene?.reset()
  el("Lens").onchange=()=>seek(at)
  el("Vehicle").onchange=()=>seek(bumper())
  el("Train").onchange=()=>track(Number(el("Train").value),focus)
  function range(target,lo,hi,t){
    if(mode==="limit"&&target!=="limit")dispose()
    const keepGraph=mode==="graph"
    if(keepGraph&&target!=="graph")graph.clear()
    mode=target
    for(const [k,v] of Object.entries(modes)){
      el(v).hidden=k!==mode
      press(el(v+"Mode"),k===mode)
    }
    text("LiveTitle",far()?"Terminal camera":mode==="map"?"Route schematic":
      mode==="graph"?"Train graph":mode==="chart"?"Time chart":"Terminal work")
    el("LaneStep").hidden=mode!=="chart"
    if(mode!=="chart"&&el("Step").value==="row")el("Step").value="car"
    if(mode==="chart")chart.show(decision,plan,focus,t)
    if(mode==="graph")graph.show(decision,plan,focus,t,keepGraph)
    from=lo
    until=hi
    timeBar.min=lo
    timeBar.max=hi
    const format=far()?clock:hm
    text("TimeFrom",format(lo))
    text("TimeTo",format(hi))
    const speeds=far()?[.1,.25,.5,1,2]:[1,30,120,240,600,1200]
    option("Rate",speeds.map(v=>[v,v+"×"]))
    el("Rate").value=far()?clipRate:dayRate
    el("Step").hidden=far()
    seek(t)
  }
  function map(t=at){
    range("map",tick(-15),horizon,t)
  }
  function terminal(id,t=at){
    board.stop(plan,focus,id)
    range("yard",tick(-15),horizon,t)
  }
  function track(train,id){
    route=plan.routes[train-1]
    stock=formation(route)
    option("Train",plan.routes.map(r=>[r.t.id,title(r.t.id)+" → "+yardNames[r.s.to]]))
    el("Train").value=train
    option("Vehicle",stock.cars.map(({vehicle:v},i)=>[i,vName(v)]))
    const selected=stock.cars.findIndex(({vehicle:v})=>Number(v.id)===id)
    el("Vehicle").value=Math.max(0,selected)
    const nose=time.endTime(route),lo=Math.max(route.path.at(-1).enter,nose-3000)
    const crossing=mm=>time.crossing(route,route.distance+mm)
    const vehicles=stock.cars.map(x=>x.vehicle)
    axles=vehicles.flatMap(v=>v.axles.map(d=>crossing(v.offset+d)))
    cues=ordered([lo,nose,route.t.tail,...vehicles.map(v=>crossing(v.offset))])
    profileView.load(stock,route,id,axles)
    range("limit",lo,route.t.tail,bumper())
  }
  el("MapMode").onclick=()=>map()
  el("ChartMode").onclick=()=>range("chart",tick(-15),horizon,at)
  el("GraphMode").onclick=()=>range("graph",tick(-15),horizon,at)
  el("YardMode").onclick=()=>{
    const live=time.carAt(plan,focus,at)
    terminal(live.yard??plan.table[live.train-1].to)
  }
  el("LimitMode").onclick=()=>{
    const {c}=plan.cards.get(focus)
    const v=c.visits.find(v=>plan.routes[v.train-1].t.tail>=at)??c.visits.at(-1)
    track(v.train,focus)
  }
  el("Margin").onclick=()=>{
    stop()
    el("Connection").focus({preventScroll:true})
    el("Transfers").scrollIntoView({block:"start"})
  }
  el("CarEvents").onclick=()=>{
    stop()
    el("Back").focus({preventScroll:true})
    el("Journey").scrollIntoView({block:"start"})
  }
  el("TransferBack").onclick=el("Back").onclick=()=>{
    el("Play").focus({preventScroll:true})
    el("Modes").scrollIntoView({block:"center"})
  }
  function show(a,next,id,cursor,retain=false){
    decision=a
    plan=next
    focus=id
    carTimes=ordered(plan.cards.get(focus).events.map(e=>e.at))
    board.show(plan,focus)
    card.show(a,plan,focus)
    const t=cursor??time.focalTime(plan,focus)
    if(retain&&mode==="chart")range("chart",tick(-15),horizon,t)
    else if(retain&&mode==="graph")range("graph",tick(-15),horizon,t)
    else if(retain&&mode==="yard")terminal(Number(el("Station").value),t)
    else{
      chart.clear()
      map(t)
    }
  }
  function jump(t){
    if(far()&&(t<from||t>until))map(t)
    else seek(t)
  }
  return {show,stop,dispose,jump,terminal,track,map,now:()=>at,close(){
    dispose()
    chart.dispose()
    graph.dispose()
    profileView.dispose()
  }}
}
