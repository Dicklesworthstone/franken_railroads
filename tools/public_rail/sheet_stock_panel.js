// Equipment views use the exact same event cursor as the dispatch board.
// Only bundled runs have the companion cards needed to reconstruct a consist.
import stock from "./sheet_stock.js"
import walk from "./sheet_walk.js"
import {stockScene} from "./sheet_stock_scene.js"
import {catalogPanel} from "./sheet_catalog_panel.js"
import davis from "../../crates/frr-gen/cards/davis-sl1-v1.toml"
import effort from "../../crates/frr-gen/cards/tedb-sl1-v1.toml"

const number=n=>n.toLocaleString("en-US")
const metres=mm=>number(Number(mm)/1000)+" m"
const tons=kg=>number(Number(kg)/1000)+" t"
const speed=mm=>(mm/1000).toFixed(3)+" m/s"
const grade=ppm=>(ppm/10000).toFixed(2)+"%"
const kilonewtons=(n,den)=>Number(n)/Number(den)/1000000
const force=(n,den)=>Math.abs(kilonewtons(n,den))<1?
  (kilonewtons(n,den)*1000).toFixed(3)+" N":kilonewtons(n,den).toFixed(3)+" kN"
const typeName={locomotive:"Locomotive",loaded:"Loaded car",empty:"Empty car"}
const label=v=>typeName[v.type]+" "+v.id
const address=u=>typeof u==="number"?"§"+u:u
const where=t=>t.finished?"Rear clear":t.terminal?"Drawing clear":t.head?"Head on "+t.head.unit:
  t.boundary?"Boundary "+t.boundary.from+" → "+t.boundary.to:"Before entry"

// The force diagram uses a common scale for all settings on this consist.
// The measured crossing comes from integer comparisons, never the polyline.
function diagram(svg,plot,card,consist,setting,limit,probe,ceiling){
  plot.replaceChildren()
  const w=Math.max(260,Math.floor(plot.clientWidth)),h=186
  plot.setAttribute("viewBox","0 0 "+w+" "+h)
  const maximum=stock.balance(card,consist,{grade:40000,rail:"dry",notch:8},card.limit)
  const max=100*Math.ceil(Math.max(kilonewtons(maximum.slope+maximum.davis,maximum.den),
    Number(card.tedb.continuous_force_n*consist.powered)/1000)/100)
  const x=v=>36+(w-61)*v/card.limit,y=f=>h-26-(h-48)*f/max
  const mark=(x1,y1,x2,y2,stroke,dashes="")=>svg(plot,"line",{x1,y1,x2,y2,stroke,"stroke-dasharray":dashes})
  const text=(a,b,s,anchor)=>svg(plot,"text",{x:a,y:b,"text-anchor":anchor},s)
  text(4,12,"kN","start")
  for(const k of [0,.25,.5,.75,1]){
    const f=max*k
    mark(x(0),y(f),x(card.limit),y(f),"#39505d")
    text(30,y(f)+4,number(f),"end")
  }
  for(let i=0;i<=25;i+=5)text(x(i*1000),h-6,i,"middle")
  text(w-1,h-6,"m/s","end")
  const available=[],demand=[]
  const samples=new Set([probe,limit])
  for(let i=0;i<=160;i++)samples.add(Math.round(i*card.limit/160))
  if(ceiling!==null)samples.add(ceiling)
  for(const v of [...samples].sort((a,b)=>a-b)){
    const z=stock.balance(card,consist,setting,v)
    available.push(x(v)+","+y(kilonewtons(z.effort,z.den)))
    demand.push(x(v)+","+y(kilonewtons(z.slope+z.davis,z.den)))
  }
  mark(x(limit),y(max),x(limit),y(0),"#c8afff","5 3")
  mark(x(probe),y(max),x(probe),y(0),"white","3 2")
  const b=stock.balance(card,consist,setting,probe)
  for(const [points,stroke,amount] of [[available,"#8cdec7",b.effort],[demand,"#ffc36b",b.slope+b.davis]]){
    svg(plot,"polyline",{points:points.join(" "),stroke,"stroke-width":2.5,fill:"none"})
    svg(plot,"circle",{cx:x(probe),cy:y(kilonewtons(amount,b.den)),r:4,fill:stroke,stroke:"#152029"})
  }
  if(ceiling!==null&&ceiling<card.limit){
    const c=stock.balance(card,consist,setting,ceiling)
    svg(plot,"circle",{cx:x(ceiling),cy:y(kilonewtons(c.effort,c.den)),r:7,fill:"none",stroke:"#fff"})
  }
}

export function stockPanel($,{engine,models,node,svg,seek,stop,seekClock,watch}){
  const catalog=catalogPanel($,{models,svg,stop})
  const el=id=>$("stock"+id)
  const put=(id,text)=>{if(el(id).textContent!==text)el(id).textContent=text}
  const value=id=>Number(el(id).value)
  const shell=el("Shell"),envelope=el("Envelope"),stage=el("Stage")
  const select=el("Focus"),train=el("Train"),lens=el("Lens")
  let card,data,plan,view,state,scene,choice,active,listed,inventory,failed=false
  let graphWidth=0
  const selected=[0,0]
  const boundary=[null,null]
  let posts,axleMarks
  const chart=el("Graph")
  function restore(){
    const {settings}=state.service
    el("Notch").value=settings.notch
    el("Rail").value=settings.rail
    el("Grade").value=settings.grade
    el("Probe").max=card.limit
    el("Probe").value=plan.trains[choice.train].speed
    lab()
  }
  function lab(){
    if(!state)return
    const {service,stock:consist}=state
    const setting={notch:value("Notch"),rail:el("Rail").value,grade:value("Grade")}
    const probe=value("Probe")
    const constant=Object.keys(setting).every(k=>setting[k]===service.settings[k])
    const ceiling=stock.sustainable(card,consist,setting)
    const plain=constant&&consist===service.final
    const named=ceiling===null?"Insufficient starting force":speed(Math.min(ceiling,service.limit))+
      (ceiling>service.limit?" · service limit":" · force limit")
    put("Energy",(plain?"":"What if · ")+named)
    if(!el("Lab").open)return
    const planned=Number(plan.trains[choice.train].speed)
    put("Assignment","Replay · "+speed(planned)+" on "+grade(service.settings.grade)+" at notch "+
      service.settings.notch+" · "+service.settings.rail+" rail · limit "+speed(service.limit)+
      ". Test the current "+tons(consist.mass)+" consist below. Changes leave the replay untouched.")
    put("GradeValue",grade(setting.grade))
    put("SpeedValue",speed(probe)+" · "+(probe*.0036).toFixed(2)+" km/h")
    for(const [id,out] of [["Grade","GradeValue"],["Probe","SpeedValue"]]){
      el(id).setAttribute("aria-valuetext",el(out).textContent)
    }
    const b=stock.balance(card,consist,setting,probe)
    put("Effort",force(b.effort,b.den)+" available")
    put("Law",b.law+" · "+card.tedb[setting.rail+"_adhesion_permille"]+"‰ adhesion")
    put("MarginForce",force(b.net,b.den)+(b.net<0n?" deficit":" reserve"))
    el("MarginForce").style.color=b.net<0n?"#ffc36b":"#8cdec7"
    put("Drag",force(b.davis,b.den)+" Davis + "+force(b.slope,b.den)+" grade")
    const result=ceiling===null?"The chosen settings cannot start this load.":
      ceiling===card.limit?"The load can sustain the full card range through "+speed(ceiling)+".":
      "Last sustainable speed "+speed(ceiling)+". Another 1 mm/s puts demand above available force."
    put("ForceNote",result+(probe>service.limit?" Test speed exceeds the service limit.":"")+
      " Steady force balance only. No acceleration, braking or changes in adhesion along the route.")
    graphWidth=chart.clientWidth
    diagram(svg,chart,card,consist,setting,service.limit,probe,ceiling)
  }
  for(const id of ["Rail","Notch","Grade","Probe"])el(id).oninput=lab
  el("Restore").onclick=restore
  el("Lab").ontoggle=lab
  chart.onclick=e=>{
    const box=chart.getBoundingClientRect()
    el("Probe").value=Math.round(card.limit*(e.clientX-box.left-36)/(box.width-61))
    lab()
  }

  function roster(){
    const {stock:consist,motion}=state
    listed=consist
    put("Load",metres(consist.distance)+" · "+tons(consist.mass)+" · "+
      consist.cars.reduce((n,c)=>n+c.axles.length,0)+" axles")
    select.replaceChildren()
    const row=el("Cars")
    row.replaceChildren()
    row.style.direction=motion.dir==="West"?"ltr":"rtl"
    for(const [index,v] of consist.cars.entries()){
      select.append(new Option(label(v),String(index)))
      const b=node("button",v.id)
      b.dir="ltr"
      b.dataset.index=index
      b.className=v.type
      b.title=label(v)+" · "+tons(v.mass)+" · "+metres(v.length)
      b.setAttribute("aria-label",b.title)
      b.prepend(node("span",v.locomotive?"L":v.type==="empty"?"E":"C"))
      b.onclick=()=>pick(index)
      row.append(b)
    }
  }

  function vehicle(v){
    active=v
    select.value=String(choice.index)
    for(const b of el("Cars").children)b.setAttribute("aria-pressed",Number(b.dataset.index)===choice.index)
    put("Name",label(v)+" · "+metres(v.length)+" · "+tons(v.mass))
    put("Axles","Axles from front · "+v.axles.map(n=>n/1000).join(" / ")+" m")
    put("Margin",v.side+" mm each side · "+v.above+" mm above")
    put("Dimensions",metres(v.half*2)+" × "+metres(v.height))
    put("Width","Width × top above rail")
    put("Pivot",metres(v.length-2*v.pivot)+" between pivots")
    put("Spacing",metres(v.pivot)+" from each end")
    put("Gross",tons(v.mass)+" gross")
    put("Rating",tons(v.limit.normal_gross_kg)+" normal limit")
    put("AxleLoad",tons(v.mass/BigInt(v.axles.length))+" per axle")
    put("PerAxle","Even static split · "+tons(v.limit.max_axle_kg)+" limit")
    put("Tolerance","Tangent track · "+v.tolerance+" mm tolerance. Raw gaps above compare the mint vehicle outline with the gold free space. The clearance view isolates one vehicle. The model omits sway and curves.")
  }

  function fuel(){
    const f=state.inventory
    inventory=f
    const {consumed,acquired,refuelled}=view.frame.stock
    put("Total",number(f.total)+" mL on hand")
    put("Conservation",number(f.initial)+" opening + "+number(acquired)+" delivered − "+
      number(consumed)+" burned = "+number(f.total)+" mL. Transfers of "+number(refuelled)+
      " mL stay within inventory.")
    const rows=el("Balances"),units=plan.trains.flatMap(t=>t.r.power.map(p=>p.locomotive))
    const keep=rows.contains(document.activeElement)?document.activeElement.dataset.unit:null
    const remainders=[]
    rows.replaceChildren()
    let restoreFocus=null
    for(const [type,items] of [["L",f.tanks],["Pad ",f.pads]])for(const r of items){
      const line=node("tr",""),name=type+r.id,unit=node("th",name)
      line.dataset.assigned=type==="L"&&units.includes(r.id)
      unit.scope="row"
      unit.title="Opening "+number(r.opening)+" mL · Capacity "+number(r.capacity)+" mL"
      line.append(unit)
      for(const n of [r.opening,r.received,r.sent+r.used,r.ml])line.append(node("td",number(n)))
      const button=node("td","")
      if(r.last!==null){
        const b=node("button","#"+r.last)
        b.dataset.unit=name
        b.setAttribute("aria-label",name+" last changed at event "+r.last)
        b.onclick=()=>seek(r.last)
        if(keep===name)restoreFocus=b
        button.append(b)
      }else button.textContent="—"
      line.append(button)
      rows.append(line)
      if(r.remainder)remainders.push(name+" · "+number(r.remainder))
    }
    if(keep)(restoreFocus??el("Fuel").querySelector("summary")).focus({preventScroll:true})
    put("TankNote","Shaded tanks belong to the assigned units. The last column jumps to a committed change. "+
      "The meter carries fractions separately for each locomotive."+
      (remainders.length?" Numerators out of 3,600,000 per mL · "+remainders.join(" / ")+".":""))
  }
  function trackside(dir,unit){
    const j=plan.trains.findIndex(t=>t.r.dir===dir)
    boundary[j]=unit
    lens.value="passage"
    train.value=j
  }
  function focus(step){
    const j=step.train??0
    train.value=j
    lens.value=step.lens
    if(step.unit)boundary[j]=step.unit
    selected[j]=step.index??0
    shell.checked=true
    envelope.checked=false
    choice=null
    for(const name of ["Lab","Gauge","Catalog","Fuel"])el(name).open=step.detail===name
  }
  function focusVehicle(trainId,carId){
    // Resolve by native identity in this consist. A position index from a
    // different train, seed or pre-pickup roster would select the wrong car.
    const j=plan.trains.findIndex(t=>t.r.train===trainId)
    if(j<0||!data)throw Error("Missing bundled train")
    const index=carId===undefined?0:data.services[j].final.cars.findIndex(
      v=>!v.locomotive&&v.id===String(carId))
    if(index<0)throw Error("The selected car is absent from the arriving train")
    focus({train:j,index,lens:"vehicle"})
  }
  function postList(j){
    const list=el("Post")
    list.replaceChildren()
    const points=posts[j]
    for(const p of points)list.append(new Option("Section "+p.unit+" → "+(p.next??"end"),String(p.unit)))
    const chosen=points.find(p=>p.unit===boundary[j])??points.find(p=>p.wait)??points[0]
    list.value=String(chosen.unit)
    boundary[j]=chosen.unit
  }
  function passage(p){
    const {frame,t}=view,{count,total,atPost,state:stage,nose,tail}=stock.passage(p,state,view)
    const key=(id,chosen)=>el(id).setAttribute("aria-pressed",chosen)
    const names={approach:"Approaching",held:"At boundary",passing:"Rear hold",clear:"Rear clear"}
    const cleared=stage==="clear"
    el("Enter").hidden=p.exit===p.entry
    key("Exit",frame.index===p.exit&&t===frame.t)
    key("Enter",frame.index===p.entry&&t===frame.t)
    key("Last",t===p.axle)
    key("Clear",cleared&&frame.index===p.clear&&t===frame.t)
    put("AxleCount",count+" / "+total+" axles past")
    put("Here",atPost?label(atPost)+" at post":nose<0n?metres(-nose)+" to post":"Rear "+metres(tail)+" beyond post")
    put("Event","Section "+p.unit+" · "+names[stage])
    const dt=t-p.leave
    const note=stage==="approach"?"Use Watch to start two seconds before the movement through this post.":
      stage==="held"?"The head has reached the boundary. No entry into the next section has committed yet.":
      cleared?"The rear cleared at #"+p.clear+", "+number(p.rear)+" ms after movement began.":
      count===total?"All axles have passed. Section "+p.unit+" is still held until the rear-clear event.":
      number(dt)+" ms into the passage · "+metres(-tail)+" of train left."
    const gap=cleared?" The last axle passed about "+number(p.leave+p.rear-p.axle)+" ms earlier.":""
    put("Tail",note+gap)
    const strip=el("Passed")
    if(axleMarks!==state.stock){
      axleMarks=state.stock
      strip.replaceChildren()
      // Each dot sits at the physical offset of an axle from the lead end.
      // A line spans each vehicle. Both follow the train's orientation.
      const x=mm=>100*(.02+.96*(state.motion.dir==="West"?mm:axleMarks.distance-mm)/axleMarks.distance)+"%"
      let n=0
      for(const v of axleMarks.cars){
        svg(strip,"line",{x1:x(v.offset+320),x2:x(v.offset+v.length-320),y1:4,y2:4,
          stroke:v.locomotive?"#ffc36b":"#7298ac","stroke-width":4})
        for(const a of v.axles)svg(strip,"circle",{cx:x(v.offset+a),cy:14,r:2.4,"data-n":n++})
      }
      delete strip.dataset.count
    }
    if(strip.dataset.count!==String(count)){
      for(const dot of strip.querySelectorAll("circle"))dot.setAttribute("fill",Number(dot.dataset.n)<count?"#8cdec7":"#445e70")
      strip.dataset.count=count
      strip.setAttribute("aria-label",count+" of "+total+" estimated axle passages")
    }
    return atPost??state.stock.cars[nose<0n?0:state.cars.length-1]
  }
  function playPassage(){
    watch(choice.post)
  }
  el("Watch").onclick=playPassage
  el("Post").onchange=()=>{
    stop()
    boundary[choice.train]=value("Post")
    paint(view)
  }
  for(const k of ["Exit","Enter","Clear"]){
    el(k).onclick=()=>seek(choice.post[k==="Enter"?"entry":k.toLowerCase()])
  }
  el("Last").onclick=()=>{stop();seekClock(choice.post.axle)}
  function dispose(){
    const old=scene
    scene=null
    old?.dispose()
    failed=false
    stage.hidden=false
    el("Error").hidden=true
  }
  function prepare(next){
    plan=next
    active=listed=inventory=choice=view=state=posts=axleMarks=null
    if(!plan){
      data=null
      catalog.set(null)
      dispose()
      select.replaceChildren()
      for(const id of ["Cars","Balances","Graph","Post","Passed"])el(id).replaceChildren()
      return
    }
    card??=stock.cards(davis,effort)
    data=stock.bind(card,plan)
    posts=plan.trains.map((_,j)=>stock.posts(data,plan,j))
  }
  function paint(now){
    if(!data||!now)return
    view=now
    const j=Number(train.value),track=plan.trains[j]
    const change=choice?.train!==j
    state=stock.inspect(data,plan,view,j)
    // Rewinding before the pickup must remove the extra cars immediately.
    if(selected[j]>=state.cars.length)selected[j]=state.cars.length-1
    const fixed=lens.value==="passage"
    if(change||fixed&&choice?.post?.unit!==boundary[j])postList(j)
    const post=fixed?posts[j].find(p=>p.unit===boundary[j]):null
    const index=fixed?state.stock.cars.indexOf(passage(post)):selected[j]
    choice={train:j,index,lens:lens.value,visible:shell.checked,envelope:envelope.checked,post}
    el("Posts").hidden=!fixed
    envelope.disabled=choice.lens==="profile"
    const {vehicle:v,nose,tail,axles}=state.cars[index]
    const rebuild=listed!==state.stock
    if(rebuild){
      roster()
      catalog.set(state.stock,card.vehicles.empty.mass_kg,track.speed)
    }
    if(active!==v)vehicle(v)
    put("Status",state.motion.dir+" · "+where(state.motion))
    put("Position",metres(nose)+" front · "+metres(tail)+" rear from origin")
    const parts=[]
    for(const key of axles){
      if(parts.at(-1)?.key===key)parts.at(-1).n++
      else parts.push({key,n:1})
    }
    put("Sections",parts.map(({key,n})=>address(key)+" × "+n).join(" · ")+" axles")
    if(inventory!==state.inventory)fuel()
    if(change)restore()
    else if(rebuild||graphWidth!==chart.clientWidth&&el("Lab").open)lab()
    if(failed)return
    function fail(error){
      if(failed)return
      console.error(error)
      failed=true
      stage.hidden=true
      put("Error","The 3D view is unavailable. You can still inspect dimensions, fuel, force and event positions.")
      el("Error").hidden=false
    }
    try{
      if(!scene){
        const created=stockScene(stage,engine,error=>{if(scene===created)fail(error)})
        scene=created
      }
      scene.paint(state,track,choice)
    }catch(error){
      fail(error)
    }
  }
  for(const control of [train,lens])control.onchange=()=>{stop();paint(view)}
  for(const control of [shell,envelope])control.onchange=()=>paint(view)
  function pick(i){
    selected[choice.train]=i
    if(choice.post){stop();lens.value="vehicle"}
    paint(view)
  }
  select.onchange=()=>pick(Number(select.value))
  el("Reset").onclick=()=>scene?.reset()
  return {prepare,paint,dispose,trackside,playPassage,focus,focusVehicle,tour:()=>walk.tour(plan,data)}
}
