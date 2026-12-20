import * as T from "three"
import { OrbitControls } from "rail-orbit"
import calc from "./traction.js"
import links from "./link_run.js"
import {corridor} from "./mojave.js"

const $=id=>document.getElementById(id)
const data=JSON.parse($("payload").textContent)
const {engine,models,rail,sites,stock}=data
let route=data.route, selectedLink, reversed=false, runURL
const num=(v,n=0)=>v==null?"—":v.toLocaleString("en-US",{maximumFractionDigits:n})
function node(tag,text) {
  const e=document.createElement(tag)
  e.textContent=text
  return e
}
function link(text,url) {
  const a=node("a",text)
  a.href=url
  a.target="_blank"
  a.rel="noopener"
  return a
}
function button(text,fn) {
  const b=node("button",text)
  b.onclick=fn
  return b
}
function table(rows) {
  const t=node("table","")
  for (const row of rows) {
    const tr=t.insertRow()
    for (const value of row) {
      const cell=tr.insertCell()
      cell.append(value??"—")
    }
  }
  return t
}
function metrics(pairs) {
  $("metrics").replaceChildren(...pairs.map(([label,value])=>{
    const item=node("span",label)
    item.prepend(node("b",value))
    return item
  }))
}
function error(e) {
  $("notice").hidden=false
  $("notice").textContent=e.message
  console.error(e)
}

const stage=$("stage")
const renderer=new T.WebGLRenderer({antialias:true,alpha:false,powerPreference:"high-performance"})
renderer.setPixelRatio(Math.min(1.6,window.devicePixelRatio))
renderer.outputColorSpace=T.SRGBColorSpace
renderer.toneMapping=T.ACESFilmicToneMapping
renderer.toneMappingExposure=1.08
stage.prepend(renderer.domElement)
const scene=new T.Scene(), camera=new T.PerspectiveCamera(39,1,.12,16000)
const orbit=new OrbitControls(camera,renderer.domElement)
orbit.maxPolarAngle=Math.PI*.999
orbit.zoomToCursor=true
const sky=new T.HemisphereLight(0xeaf6ff,0xd2b792,1.3)
const sun=new T.DirectionalLight(0xfff3d9,2.65)
sun.position.set(-550,365,315)
scene.add(sky,sun)
const ground=new T.Group(), train=new T.Group(), area=new T.Group(), nationalTrack=new T.Group()
scene.add(ground,train,area,nationalTrack)
let view="loop",follow=false,inspectEngine=false,wide=false
const materials=new Map()
const cube=new T.BoxGeometry(), drum=new T.CylinderGeometry(.5,.5,1,24), ball=new T.SphereGeometry(.5,24,12)
function material(color) {
  if (!materials.has(color)) materials.set(color,new T.MeshStandardMaterial({color,roughness:.76}))
  return materials.get(color)
}
function shape(parent,geo,color,x,y,z,l,h,w) {
  const mesh=new T.Mesh(geo,material(color))
  mesh.position.set(x,y,z)
  mesh.scale.set(l,h,w)
  parent.add(mesh)
  return mesh
}
const box=(p,...args)=>shape(p,cube,...args)
const steel=0x303837, rim=0x9fa39a, dark=0x1a2228, orange=0xe07424, yellow=0xffc44e
function truck(g,x,loco) {
  const radius=loco?engine.wheel_m/2:.459
  const span=loco?engine.truck_base_m:1.83
  const offsets=loco?[-span/2,0,span/2]:[-span/2,span/2]
  for (const t of offsets) {
    for (const side of [-1,1]) {
      const z=side*engine.gauge_m/2
      shape(g,drum,steel,x+t,radius,z,2*radius,.155,2*radius).rotation.x=Math.PI/2
      shape(g,drum,rim,x+t,radius,z+.23*side,.29,.16,.29).rotation.x=Math.PI/2
    }
  }
  for (const sign of [-1,1]) box(g,steel,x,.66,.995*sign,span+.55,.32,.19)
  box(g,dark,x,.86,0,span+.25,.32,1.75)
}
function locomotive(g,d) {
  const {l,h,w}=d
  const end=l/2
  box(g,steel,0,1.37,0,l-.85,.53,w)
  box(g,dark,0,.84,0,7.5,1,2.45)
  box(g,orange,-1,2.85,0,l-6.4,2.7,w*.67)
  box(g,steel,-1,4.27,0,l-6.35,.24,w*.7)
  box(g,orange, end-4.8,3,0,3.3,2.94,w-.15)
  box(g,steel, end-4.8,4.56,0,3.47,.23,w)
  box(g,orange,end-1.98,2.28,0,2.46,1.32,w*.87)
  box(g,steel,end-.74,1,0,.18,1.14,w-.19)
  box(g,steel,-end+4.05,3.89,0,5.24,1.14,w*.94)
  box(g,steel,0,4.6,0,1.45,.52,1.3)
  box(g,rim,end-4.8,h-.13,0,.08,.26,.08)
  for (const side of [-1,1]) {
    box(g,0x19333c,end-3.135,3.78,.69*side,.065,.83,1.21)
    box(g,0x19333c,end-4.32,3.78,side*(w/2-.06),1.55,.83,.05)
    box(g,yellow,0,1.59,w*.5*side,l-.78,.135,.05)
    box(g,yellow,-1,2.38,w*.34*side,l-6.32,.155,.04)
    box(g,0xf8efc9,end-.73,2.64,.74*side,.12,.19,.19)
    for(let i=0;i<13;i++) box(g,dark,-end+1.9+i*.347,3.9,w*.475*side,.18,.92,.08)
    for(let i=0;i<15;i++) box(g,steel,-end+1+i*1.02,2.1,w*.47*side,.055,1.05,.055)
    box(g,steel,-3.04,2.6,w*.47*side,l-7,.062,.067)
  }
}
function carbody(g,m,d) {
  const {l,w,h}=d
  const span=l-1.02
  box(g,steel,0,1.08,0,span,.27,w*.88)
  if(m.family==="tank" && m.size.diameter && m.size.barrel) {
    const diameter=m.size.diameter, barrel=m.size.barrel
    const y=1.13+diameter/2, barrelColor=0x41494b
    const body=barrel-.95
    shape(g,drum,barrelColor,0,y,0,diameter,body,diameter).rotation.z=Math.PI/2
    for(const sign of [-1,1]) {
      shape(g,ball,barrelColor,sign*body/2,y,0,.95,diameter,diameter)
      for(let i=0;i<7;i++) box(g,yellow,(i-3)*body/7,y-.65,sign*(diameter*.45),.43,.095,.04)
      for(let i=0;i<2;i++) box(g,rim,(i-.5)*.48,y,sign*(diameter/2+.03),.045,diameter,.045)
      for(let i=0;i<10;i++) box(g,rim,0,1.23+i*.3,sign*(diameter/2+.03),.54,.028,.028)
      box(g,steel,0,h-.06,sign*.78,2.45,.08,.08)
      for(const s of [-1,1]) box(g,steel,s*1.18,h-.34,sign*.78,.06,.65,.06)
    }
    box(g,steel,0,y+diameter/2,0,2.5,.12,1.74)
    shape(g,drum,dark,0,y+diameter/2+.16,0,.92,.36,.92)
  } else if(m.family==="boxcar") {
    box(g,0x96482f,0,(h+1.2)/2,0,span,h-1.2,w-.12)
    for(const s of [-1,1]) {
      for(let i=1;i<20;i++) box(g,0x693427,span*(i/20-.5),(h+1.2)/2,s*(w/2-.04),.08,h-1.2,.08)
      box(g,0x81412f,0,(h+1.22)/2,s*w/2,3.6,h-1.38,.08)
    }
  } else if(m.family!=="tank") {
    const color=m.family==="covered hopper"?0xc3c3b4:0x794539
    for(const s of [-1,1]) {
      box(g,color,0,(h+1.24)/2,s*(w/2-.12),span,h-1.24,.12)
      box(g,color,s*(span-.12)/2,(h+1.24)/2,0,.12,h-1.24,w-.12)
      for(let i=0;i<=12;i++) box(g,color,span*(i/12-.5),(h+1.24)/2,s*(w/2-.04),.1,h-1.24,.08)
    }
    if(m.family==="covered hopper"){
      box(g,color,0,h-.16,0,span,.18,w)
      box(g,steel,0,h-.05,0,span-.9,.1,.45)
    }
  }
}
function vehicle(m,loco,outline) {
  const g=new T.Group()
  const d=loco?{l:engine.pulling_m,w:engine.width_m,h:engine.height_m}:
    {l:m.size.length,w:m.size.width,h:m.size.height}
  const {l,w,h}=d
  // Missing section dimensions are never replaced with a generic car.
  if(w && h) {
    const spacing=loco?l*.608:(m.size.centers??l*.74)
    truck(g,spacing/2,loco)
    truck(g,-spacing/2,loco)
    box(g,dark,0,.89,0,l,.22,.23)
    if(loco) locomotive(g,d)
    else carbody(g,m,d)
    if(outline || (!loco && m.family==="tank" && (!m.size.barrel||!m.size.diameter))) {
      const wire=new T.LineSegments(new T.EdgesGeometry(cube),new T.LineBasicMaterial({color:0x0c766e}))
      wire.scale.set(l,h,w)
      wire.position.y=h/2
      g.add(wire)
    }
  } else box(g,yellow,0,.15,0,l-.05,.18,.18)
  return g
}
function draw() {
  if(!document.hidden && view!=="history") renderer.render(scene,camera)
}
function fit(center,offset,range=16000) {
  const aspect=stage.clientWidth/stage.clientHeight
  const scale=Math.max(1,1.3/aspect)
  camera.far=range
  camera.near=Math.max(.08,range/200000)
  camera.updateProjectionMatrix()
  orbit.target.copy(center)
  camera.position.copy(center).add(new T.Vector3(...offset).multiplyScalar(scale))
  orbit.maxDistance=range*.55
  orbit.update()
  draw()
}
function at(s) {
  const [x,y,z]=calc.pose(route.path,s)
  return new T.Vector3(x,y-(route===data.route?900:0),z)
}
function centerOf(s) {
  const a=at(Math.max(0,s-2)), b=at(Math.min(route.path.at(-1)[0],s+2))
  return b.sub(a).normalize()
}
function colors(values,lo,hi) {
  const ramp=[0x506945,0x86864d,0xb1985d,0xc7ac74,0xe2c593].map(c=>new T.Color(c))
  const rgb=[]
  for(const y of values) {
    const f=Math.max(0,Math.min(3.999,4*(y-lo)/(hi-lo)))
    const i=Math.floor(f)
    rgb.push(...ramp[i].clone().lerp(ramp[i+1],f-i).toArray())
  }
  return new T.Float32BufferAttribute(rgb,3)
}
const side=(route.n-1)*route.step
const terrainGeo=new T.PlaneGeometry(side,side,route.n-1,route.n-1)
terrainGeo.rotateX(-Math.PI/2)
const heights=route.dm.map(v=>v/10)
// Illustrative roadbed apron for the 3D mesh only. Preserve the original
// survey, profile and energy calculation. Skip the lower tunnel traversal.
function roadbed(){
  const modified=heights.slice(), nearest=new Float32Array(heights.length).fill(32)
  const below=route.path[route.cross[0]][0]
  for(let s=0;s<route.path.at(-1)[0];s+=3){
    if(Math.abs(s-below)<70) continue
    const p=at(s),cx=(p.x+side/2)/route.step,cy=(p.z+side/2)/route.step
    for(let y=Math.floor(cy)-3;y<=cy+4;y++)for(let x=Math.floor(cx)-3;x<=cx+4;x++){
      const i=y*route.n+x, dist=Math.hypot(cx-x,cy-y)*route.step
      if(dist>=nearest[i]) continue
      nearest[i]=dist
      const t=Math.min(1,(32-dist)/18)
      modified[i]=heights[i]*(1-t)+(p.y+900-.81)*t
    }
  }
  return modified
}
const graded=roadbed()
function groundMesh(){
  const mesh=$("raw").checked?heights:graded
  mesh.forEach((y,i)=>terrainGeo.attributes.position.setY(i,y-900))
  terrainGeo.attributes.position.needsUpdate=true
  terrainGeo.setAttribute("color",colors(mesh,840,1030))
  terrainGeo.computeVertexNormals()
}
groundMesh()
const terrain=new T.Mesh(terrainGeo,new T.MeshStandardMaterial({vertexColors:true,roughness:1,side:T.DoubleSide}))
ground.add(terrain)
let end=route.path.at(-1)[0]
function alignment(dir){
  const right=new T.Vector3(-dir.z,0,dir.x).normalize()
  const up=new T.Vector3().crossVectors(right,dir)
  return new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(dir,up,right))
}
function instances(items,parent,moving=false) {
  const groups=new Map()
  for(const mesh of items) {
    const name=mesh.geometry.id+"-"+mesh.material.id
    if(!groups.has(name)) groups.set(name,[])
    groups.get(name).push(mesh)
  }
  for(const set of groups.values()) {
    const group=new T.InstancedMesh(set[0].geometry,set[0].material,set.length)
    set.forEach((mesh,i)=>group.setMatrixAt(i,mesh.matrixWorld))
    if(moving){
      group.frustumCulled=false
      group.instanceMatrix.setUsage(T.DynamicDrawUsage)
      group.userData.parts=set
    }
    parent.add(group)
  }
}
function track(parent,start=0,finish=end) {
  const pieces=new T.Group()
  for(let i=1;i<route.path.length;i++){
    if(route.path[i][0]<start||route.path[i-1][0]>finish)continue
    const a=at(route.path[i-1][0]), b=at(route.path[i][0])
    const length=a.distanceTo(b), mid=a.clone().lerp(b,.5)
    const dir=b.sub(a).normalize(), q=alignment(dir)
    function beam(color,offset,h,w,y) {
      const p=mid.clone().addScaledVector(new T.Vector3(-dir.z,0,dir.x),offset)
      box(pieces,color,p.x,p.y+y,p.z,length+.03,h,w).quaternion.copy(q)
    }
    beam(0x58534a,0,1.05,5.1,-.82)
    for(const sign of [-1,1]) beam(rim,sign*(engine.gauge_m+.074)/2,.17,.074,-.085)
  }
  pieces.updateMatrixWorld()
  instances(pieces.children,parent)
  // Long links can have over 100,000 ties. Use one reusable transform.
  const first=Math.ceil(start/.62)
  const ties=new T.InstancedMesh(cube,material(0x4a382b),Math.ceil(finish/.62)-first)
  const tie=new T.Object3D()
  tie.scale.set(.2,.15,2.62)
  for(let i=0;i<ties.count;i++){
    const s=(first+i)*.62
    tie.position.copy(at(s))
    tie.position.y-=.24
    tie.quaternion.copy(alignment(centerOf(s)))
    tie.updateMatrix()
    ties.setMatrixAt(i,tie.matrix)
  }
  parent.add(ties)
}
track(ground)
function clear(group) {
  group.traverse(m=>{
    if(m.isInstancedMesh) m.dispose()
    if(m.geometry && ![cube,ball,drum,terrainGeo].includes(m.geometry)) m.geometry.dispose()
    if(m.material && ![...materials.values()].includes(m.material)) m.material.dispose()
  })
  group.clear()
}
const sliders=[
  ["engines","ET44AC units",1,6,1,2,""],
  ["cars","Cars",1,60,1,18,""],
  ["load","Rated load",0,100,5,80,"%"],
  ["mph","Speed",2,60,1,18," mph"],
  ["efficiency","Fuel to wheel",15,50,1,33,"%"],
  ["rolling","Rolling drag",1,10,.5,2," ‰"],
  ["grade","Assumed grade",-4,4,.1,2,"%"]]
for(const [id,title,min,max,step,value] of sliders) {
  const label=node("label","")
  const output=node("output","")
  output.id=id+"Value"
  const slider=node("input","")
  Object.assign(slider,{id,type:"range",min,max,step,value})
  slider.setAttribute("aria-label",title)
  slider.oninput=()=>update(true)
  const caption=node("span",title)
  caption.id=id+"Caption"
  label.append(output,caption,slider)
  $("controls").append(label)
}
for(const m of models) $("model").add(new Option(m.model,m.id))
$("model").value="28600-gallon-crude-oil-tank-car"
const model=()=>models.find(m=>m.id===$("model").value)
function parameters(){
  const values={}
  for(const [id,,, ,,,unit] of sliders) {
    const x=$(id).valueAsNumber
    values[id]=x
    $(id+"Value").textContent=num(x,2)+unit
  }
  values.load/=100
  values.rolling/=1000
  values.efficiency/=100
  // Pass routes are stationed along the rail, so vehicle lengths need no
  // horizontal projection. Variable grades are evaluated by the pass model.
  values.grade=view==="loop"?route.grade:view==="pass"?0:values.grade/100
  return values
}
// A range control can round a fractional upper bound up or down. Keep the
// physical endpoint in JS and clamp the displayed input before interpolation.
function station(){
  const slider=$("station")
  const value=slider.valueAsNumber
  const stopAt=view==="pass"?passRun?.stop?.station_m:null
  if(stopAt!=null&&Math.abs(value-stopAt)<1e-8)return stopAt
  return value>=end-1e-8?end:Math.max(Number(slider.min),value)
}
let vehiclesOnRail=[], trip=null, animation=0, previous=null, finished=false
function readout(){
  const national=view==="link"
  const h=at(station()).y+(view==="loop"?900:0)
  $("distance").textContent=num(station())+" m · "+num(h,1)+(national?" m relative to source start":" m modeled elevation")
}
function stop(reset) {
  cancelAnimationFrame(animation)
  animation=0
  previous=null
  $("play").textContent=$("drive").textContent=reset?"Run train":"Resume"
  if(reset){
    trip=null
    finished=false
    $("trip").textContent="Steady speed · acceleration and stops excluded"
  }
}
function step(ms){
  if(previous===null) previous=ms
  const delta=Math.min(250,Math.max(0,ms-previous))
  if(delta<1000/30){animation=requestAnimationFrame(step);return}
  previous=ms
  trip.seconds+=delta*Number($("rate").value)/1000
  const state=view==="pass"?passRun.advance(trip.start,trip.seconds):
    calc.traverse(trip.p,trip.k,trip.start,end,trip.seconds)
  const previousHead=view==="pass"&&!follow?at(station()):null
  $("station").value=state.station
  readout()
  $("trip").textContent=num(state.elapsed,1)+" s · "+(state.gallons===null?"Fuel use unavailable":
    num(state.gallons,2)+(view==="pass"?" US gal traction since start":" US gal estimated since start"))
  if(view==="pass"){
    // Preserve the user's viewing angle and pan as local terrain tiles change.
    if(previousHead){
      const delta=at(station()).sub(previousHead)
      orbit.target.add(delta)
      camera.position.add(delta)
    }
    trip.k=pass.refresh(station(),at(station()),state.current)
    readings(trip.k,trip.p,true)
  }
  for(const g of vehiclesOnRail){
    park(g,station()-g.userData.offset,g.userData.length)
    g.updateMatrixWorld()
  }
  for(const group of train.children){
    const parts=group.userData.parts
    if(parts){
      parts.forEach((m,i)=>group.setMatrixAt(i,m.matrixWorld))
      group.instanceMatrix.needsUpdate=true
    }else if(group.userData.car){
      group.position.copy(group.userData.car.position)
      group.quaternion.copy(group.userData.car.quaternion)
    }
  }
  profile(trip.k)
  if(follow)cameraFit()
  else draw()
  if(state.complete){
    stop(false)
    finished=true
    $("play").textContent=$("drive").textContent="Run again"
    trip=null
  }else animation=requestAnimationFrame(step)
}
$("drive").onclick=$("play").onclick=()=>{
  if(animation){stop(false);return}
  if(!trip){
    if(station()>=end||finished){
      $("station").value=$("station").min
      if(view==="pass")cameraFit()
    }
    finished=false
    const p=parameters()
    if(view==="link")p.grade=route.grade
    const start=station()
    trip={p,k:view==="pass"?passRun.at(start):calc.work(engine,model(),p),start,seconds:0}
  }
  $("play").textContent=$("drive").textContent="Pause"
  animation=requestAnimationFrame(step)
}
function park(group,x,l) {
  // Per-car accumulated offsets can differ from the consist length by ulps.
  const nose=at(x), tail=at(x-l<0 && x-l>-1e-8?0:x-l)
  group.position.copy(nose).lerp(tail,.5)
  group.quaternion.copy(alignment(nose.sub(tail).normalize()))
}
function cameraFit(){
  if(view==="shop"){
    fit(new T.Vector3(0,2,0),[10,5,Math.max(24,(inspectEngine?engine.pulling_m:model().size.length)*1.08)],800)
  } else if(view==="loop"||view==="link"||view==="pass"){
    const s=station()
    if(follow&&!$("station").disabled){
      const p=at(s-12), dir=centerOf(s-12)
      fit(p,[dir.x*26-dir.z*28,12,dir.z*26+dir.x*28],7500)
    }else if(view==="pass"){
      const p=at(s),dir=centerOf(s)
      fit(p,[dir.x*145-dir.z*320,230,dir.z*145+dir.x*320],5000)
    }else if(view==="link"){
      const box=new T.Box3().setFromPoints(route.path.map(([s])=>at(s)))
      const size=Math.max(box.getSize(new T.Vector3()).length(),50)
      fit(box.getCenter(new T.Vector3()),[0,1.55*size,.7*size],Math.max(size*9,500))
    }else fit(new T.Vector3(76,22,-48),[-435,535,540],12000)
  }else if(view==="map") frameMap()
}
function vehicles(m,p) {
  clear(train)
  vehiclesOnRail=[]
  if(view==="shop"){
    train.add(vehicle(m,inspectEngine,$("envelope").checked))
    const length=(inspectEngine?engine.pulling_m:m.size.length)+3
    for(const s of [-1,1]) box(train,rim,0,-.085,s*(engine.gauge_m+.074)/2,length,.17,.074)
    for(let x=-length/2;x<length/2;x+=.62) box(train,0x6a5241,x,-.25,0,.23,.16,2.6)
    return
  }
  const list=[]
  let offset=0
  for(let i=0;i<p.engines+p.cars;i++){
    const loco=i<p.engines, l=loco?engine.pulling_m:m.size.length
    const g=vehicle(m,loco,false)
    const horizontal=l/Math.hypot(1,p.grade)
    g.userData={offset,length:horizontal}
    vehiclesOnRail.push(g)
    park(g,station()-offset,horizontal)
    g.updateMatrixWorld()
    for(const o of [...g.children]) {
      if(o.isMesh) list.push(o)
      else {
        const holder=new T.Group()
        holder.userData.car=g
        holder.position.copy(g.position)
        holder.quaternion.copy(g.quaternion)
        holder.add(o)
        train.add(holder)
      }
    }
    offset+=horizontal
  }
  instances(list,train,true)
}
function profile(result) {
  const c=$("profile").getContext("2d")
  c.clearRect(0,0,1400,180)
  const x=s=>s/end*1400
  c.fillStyle="#102e3322"
  const span=view==="pass"?result.length:result.length/Math.hypot(1,route.grade)
  if(!$("station").disabled)c.fillRect(x(station()-span),0,x(span),180)
  const national=view==="link"
  const rise=route.path.at(-1)[3]-route.path[0][3]
  for(const col of national?[3]:[4,3]){
    c.beginPath()
    for(const p of route.path) c.lineTo(x(p[0]),view==="pass"?175-p[col]*.128:national?
      90-(p[col]-route.path[0][3]-rise/2)*140/Math.max(Math.abs(rise),1):165-(p[col]-855)*1.3)
    c.lineWidth=4
    c.strokeStyle=col===4?"#357968":"#ce7d0b"
    c.stroke()
  }
  c.fillStyle="#102e33"
  if(!$("station").disabled)c.fillRect(x(station()),0,4,180)
  if(view==="pass"){
    c.font="20px system-ui"
    for(let km=25; km<end/1000; km+=25){
      c.fillText(km+" km",x(km*1000)+6,174)
    }
  }
}
let passRun
function seek(s){
  $("station").value=s
  update(true)
}
const relief=$("relief")?JSON.parse($("relief").textContent):null
const pass=relief?corridor({source:relief,engine,scene,colors,clear,track,num,$,seek}):null
function describeRun(m,run,grade){
  const {p,k,total,fits,start}=run
  const {id,net,a,b,source,length,miles}=selectedLink
  $("runSummary").textContent="Node "+route.from+" → "+route.to+" · "+num(length,1)+" m horizontal"
  const duration=total?num(total.elapsed,1)+" s · "+(total.gallons===null?"fuel unavailable":num(total.gallons,2)+" US gal estimated"):"unavailable"
  $("runInfo").textContent="Source curve "+id+" · NET "+net+". Gold shows assumed grade, dark shows the train. Rail elevation and actual grade are unknown. Grade control applies from "+a+" to "+b+" and changes sign in reverse. The zero datum is arbitrary. This geometry may be historical, non-freight or represent several tracks. No operating rights implied. Full run with the whole train on the link · "+duration+"."
  const output={schema:"frr.link-experiment/v1",scope:"hypothetical",arc:id,net,source_page_sha256:source,
    source_miles:miles,source_nodes:[a,b],source_grade_assumption:grade,reverse:reversed,
    horizontal_m:length,from:route.from,to:route.to,assumed_travel_grade:p.grade,
    rail_elevation_m:null,measured_grade:null,model:m.id,car_source:m.source.url,
    locomotive:"ET44AC",locomotive_source:engine.source.url,nominal_lb:engine.nominal_lb,
    rolling_coefficient:p.rolling,thermal_efficiency:p.efficiency,mph:p.mph,cars:p.cars,engines:p.engines,
    rated_load_fraction:p.load,mass_kg:k.mass,train_m:k.length,wheel_kw:k.kw,
    demand_N:k.demand,available_N:k.available,brake_required_N:k.brake,fits,
    within_force_limits:k.feasible,estimated_diesel_US_gal_h:fits?k.gph:null,
    whole_train_run:total?{start_m:start,end_m:length,seconds:total.elapsed,diesel_US_gal:total.gallons}:null}
  if(runURL) URL.revokeObjectURL(runURL)
  runURL=URL.createObjectURL(new Blob([JSON.stringify(output,null,2)],{type:"application/json"}))
  $("saveRun").href=runURL
  $("saveRun").download="experiment-"+id+".json"
}
function update(keep=false,approach=false){
  stop(true)
  const m=model(), settings=parameters(), national=view==="link"
  const mountain=view==="pass"
  const moving=mountain&&$("mode").value!=="steady"
  $("scenarioType").textContent=moving?"Variable-speed scenario":"Constant-speed scenario"
  $("mphCaption").textContent=moving?"Speed cap":"Speed"
  $("mph").setAttribute("aria-label",$("mphCaption").textContent)
  $("motionMethod").hidden=!moving
  $("steadyMethod").hidden=moving
  if(mountain){
    const configured=pass.configure(reversed,m,settings)
    route=configured.route
    passRun=configured.run
    end=route.end
    $("station").min=passRun.start
    $("station").max=end
    if(approach&&configured.preview!=null)$("station").value=configured.preview
    else if(!keep)$("station").value=route.cross[1]
    if(moving)$("trip").textContent=passRun.failure?"Trajectory unavailable":"Starts and ends at rest · seek resumes at planned speed"
  }
  const run=national?links.experiment(selectedLink,reversed,engine,m,settings):null
  const p=run?.p??settings, k=mountain?pass.refresh(station(),at(station())):run?.k??calc.work(engine,m,p)
  const loop=view==="loop"||national||mountain, isLoco=!loop && inspectEngine
  const fits=run?.fits??true
  const rebuild=national&&(route.link!==selectedLink||route.grade!==p.grade||route.reverse!==reversed)
  if(rebuild){
    route={...run.route,link:selectedLink,reverse:reversed}
    end=selectedLink.length
    clear(nationalTrack)
    track(nationalTrack)
  }
  if(national)describeRun(m,run,settings.grade)
  const dims=isLoco?{length:engine.pulling_m,width:engine.width_m,height:engine.height_m}:m.size
  $("station").min=mountain?passRun.start:fits?(run?.start??Math.ceil(k.length)):0
  $("station").max=end
  if(national && (!keep || $("station").disabled)) $("station").value=$("station").min
  $("close").disabled=$("station").disabled=!fits
  $("play").disabled=!k.feasible||!fits||(mountain&&!!passRun.failure)
  $("drive").hidden=!moving||$("play").disabled
  if(fits)readout()
  else $("distance").textContent="Train too long for this link"
  if(!mountain)$("title").textContent=national?"Arc "+selectedLink.id+" · "+num(100*p.grade,2)+"% assumed travel grade":
    loop?"Tehachapi Loop   /   "+num(100*route.grade,3)+"% modeled ascent":isLoco?"ET44AC   /   diesel-electric":m.model
  $("engine").setAttribute("aria-pressed",isLoco)
  $("car").setAttribute("aria-pressed",!isLoco)
  $("scenario").textContent=mountain?"Mojave · "+num(end/1000,1)+" km":national?"Link experiment":loop?"Tehachapi Loop":"Grade experiment"
  $("grade").parentElement.hidden=view==="loop"||mountain
  $("lower").hidden=$("upper").hidden=$("terrainTools").hidden=national
  $("geometry").hidden=national||mountain
  $("reverse").hidden=!national&&!mountain
  $("runReport").hidden=!national
  $("route").hidden=!loop
  $("inspect").hidden=$("shopNotes").hidden=loop
  readings(k,p,fits)
  if(loop){
    profile(k)
  }else{
    metrics([["Length",num(dims.length,3)+" m"],["Width",dims.width?num(dims.width,3)+" m":"Unknown"],
      ["Height",dims.height?num(dims.height,3)+" m":"Unknown"],[isLoco?"Nominal mass":"Tare",num((isLoco?engine.nominal_lb:m.dimensions.light_lb)*.45359237/1000,2)+" t"]])
  }
  $("shopNotes").replaceChildren(node("p",isLoco?
    "Nominal coupler span, three-axle truck wheelbase and weight from TSB R16E0102. Width, height and wheel diameter from The Diesel Shop. Configurations differ. Body panels and truck placement are illustrative.":
    "Length basis · "+m.dimensions.length_basis+". The outline uses published extreme dimensions. Body details, wheels and fittings are illustrative."))
  const partial=!dims.width||!dims.height
  if(!isLoco && (partial || (m.family==="tank" && (!dims.diameter||!dims.barrel)))){
    const msg=partial?"Missing extreme dimensions. Only the rated length is drawn.":"Missing outside tank dimensions. Showing the envelope and running gear."
    $("shopNotes").append(node("p",msg))
    if(loop) $("title").textContent=msg
  }
  $("spec").replaceChildren(link(m.model,m.source.url),table(Object.entries(m.published)),link("Wabtec ET44AC",engine.source.url),
    table(Object.entries(engine.ratings)),link("TSB dimensions",engine.pulling_source)," · ",link("Secondary dimensions",engine.envelope_source))
  if(fits) vehicles(m,p)
  else clear(train)
  if(!keep || rebuild || (loop && follow)||mountain) cameraFit()
  draw()
}
function readings(k,p,fits){
  const mountain=view==="pass",failure=mountain&&passRun.failure
  const moving=mountain&&!!passRun.limits
  $("status").textContent=failure?"Full trip exceeds "+failure.limit+" limit at "+num(failure.station_m/1000,2)+" km."+(moving?" Try fewer cars or more locomotives.":" Local demand shown."):
    !fits?"Train does not fit. Reduce cars or select a longer link.":
    !k.feasible?"Demand exceeds the force or power limit. Fuel estimate withheld.":
    moving?(k.dwell?"Stopped at the upper crossing. Idle fuel unknown.":station()===end?"Arrived at rest.":
      num(k.clock/60,2)+" min into trip · "+num(k.accel,3)+" m/s² · "+num(k.braking/3600000,1)+" kWh dissipated"):
    k.kw<0?"Braking required. Idle fuel and braking duration unknown.":k.kw===0?"Coasting. Idle fuel unknown.":"Within the simplified force and power limits. Fuel use is an estimate."
  $("status").className=k.feasible&&fits&&!failure?"":"warn"
  $("numbers").replaceChildren(table([
    ["Car payload",num(k.payload/1000,1)+" t"],["Wheel demand",num(k.kw,1)+" kW"],
    ["Grade force",num(k.gravity/1000,1)+" kN"],["Rolling force",num(k.resistance/1000,1)+" kN"],
    ...(k.hold==null?[]:[["Assumed static hold",num(Math.abs(k.hold)/1000,1)+" kN"]]),
    ["Tractive ceiling",num(k.available/1000,1)+" kN"],["Usable diesel",num(p.engines*engine.usable_gal)+" US gal"],
    ["Estimated use",!fits||k.gph===null?"Unavailable":num(k.gph,1)+" US gal/h"],
    ["Per train mile",!fits||k.gph===null?"Unavailable":num(k.gallonsPerMile,2)+" US gal"]]))
  if(view!=="shop")metrics([["Consist mass",num(k.mass/1000)+" t"],["Train length",num(k.length,1)+" m"],
    mountain?[k.kw<0?"Braking demand":"Wheel demand",k.kw==null?"—":num(Math.abs(k.kw))+" kW"]:["Rated tractive power",num(engine.kw*p.engines)+" kW"],
    [mountain?"Local traction diesel":"Estimated diesel",!fits||k.gph===null?"—":num(k.gph,1)+" gal/h"]])
}
$("method").append("The model uses 427,500 lb per diesel-electric ET44AC and 3,255 kW tractive power. Wabtec lists a 432,000 lb maximum. Resistance per vehicle = mass × gravity × (grade + rolling coefficient) / √(1 + grade²). Wheel power = applied force × speed. Traction diesel use = positive wheel work divided by assumed efficiency and ",
  link("128,488 BTU per US gallon",engine.lhv_source),".")
$("geometry").append("The rendered roadbed is a schematic cut and fill. Select Raw ground to see the original elevations. The profile always uses unmodified terrain. NARN arcs "+route.arcs.join(", ")+" · ",
  link("USGS 3DEP",route.source)," ground elevations sampled on a 10 m grid. The same XY occurs twice. ",
  link("California landmark 508",route.landmark)," reports 77 ft separation. We apply that rise over "+num(route.rise/route.grade,1)+" m, anchoring the upper pass to terrain. Constant slope is a hypothesis. Real cuts, structures and rail elevations can differ. Terrain and vehicle scale are 1:1. Select Hide terrain to see buried sections.")
$("actual").append(node("p","Reported US gallons by respondent for the year. Blank cells stay blank. These company totals cannot establish consumption for one model or trip."),
  table([["Filing","Freight","Yard","Total"],...data.fuel.map(f=>[link(f.name,f.source),num(f.gallons[0]),num(f.gallons[2]),num(f.gallons[3])])]))
const FRA="https://data.transportation.gov/dataset/"
$("scope").append(node("p",num(rail.links)+" US-coded links, all NET classes, including disused and non-freight geometry. "+num(rail.vertices)+" source vertices sampled. "+num(rail.unknown)+" links have zero or missing track counts and "+num(rail.multiple)+" list multiple tracks. No parallel lines are invented."),
  link("Mapzen terrain · AWS", "https://www.mapzen.com/blog/terrain-tile-service/")," · Regional elevations use the containing zoom 7 pixel, roughly a kilometre across. Never use for rail grade. ",
  link("Attribution","https://github.com/tilezen/joerd/blob/master/docs/attribution.md"),
  node("p",num(sites.rows)+" crossing reports. "+num(sites.no_location)+" lack usable coordinates, "+num(sites.outside)+" have no link within 50 m and "+num(sites.many)+" have multiple candidates. "+num(sites.open)+" records explicitly indicate open. "+num(sites.multiple_main)+" of those list multiple main tracks. Proximity provides no access or dispatch rights."),
  link("FRA crossing inventory",FRA+"m2f8-22s6")," · ",link("FRA equipment reports",FRA+"85tf-25kj"),
  node("p","Source observations have different dates and coverage. No live positions or verified operating paths. Approximate bodies use manufacturer envelope data where available. The train shown is a configurable example."))
window.layers=Object.create(null)
const requests=new Map()
async function layer(key){
  if(!/^(sites|lines|stock)-[A-Z]{1,2}$/.test(key)) throw Error("Bad archive partition")
  if(!requests.has(key)) requests.set(key,new Promise((resolve,reject)=>{
    const tag=document.createElement("script")
    tag.src=(pass?"../us-runs/":"")+key+".js"
    tag.onload=()=>window.layers[key]?resolve(window.layers[key]):reject(Error("Invalid layer "+key))
    tag.onerror=()=>reject(Error("Missing layer "+key))
    document.head.append(tag)
  }))
  return requests.get(key)
}
function paginate(list,id,next,format,pick){
  let start=0
  function page(){
    $(id).replaceChildren(...list.slice(start,start+100).map(row=>button(format(row),()=>pick(row))))
    $(id).scrollTop=0
    $(next).hidden=list.length<=100
    $(next).textContent=start+100>=list.length?"First 100":"Next 100"
  }
  $(next).onclick=()=>{start=start+100>=list.length?0:start+100;page()}
  page()
}
let span=1, regionSeq=0, areaCenter=new T.Vector3()
function frameMap(){
  fit(areaCenter,[0,span*1.6,span*.55],span*10)
}
function geography(lines,anchor,main) {
  clear(area)
  const pts=[], hues=[]
  const [x,y]=anchor??lines[0]?.[8]?.[0][0]??[0,0]
  const k=Math.cos(y*Math.PI/180)
  const point=([lon,lat,z])=>[(lon-x)*111195*k,z??0,(y-lat)*111195]
  for(const row of lines){
    const color=new T.Color(row[0]===main?0xffb946:row[2]==="M"?0x9adbd5:0x668ba4)
    for(const path of row[8]){
      for(let i=1;i<path.length;i++){
        pts.push(...point(path[i-1]),...point(path[i]))
        hues.push(color.r,color.g,color.b,color.r,color.g,color.b)
      }
    }
  }
  const geo=new T.BufferGeometry()
  geo.setAttribute("position",new T.Float32BufferAttribute(pts,3))
  geo.setAttribute("color",new T.Float32BufferAttribute(hues,3))
  geo.computeBoundingBox()
  areaCenter=geo.boundingBox.getCenter(new T.Vector3())
  span=Math.max(40,...geo.boundingBox.getSize(new T.Vector3()).toArray())
  area.add(new T.LineSegments(geo,new T.LineBasicMaterial({vertexColors:true})))
  if(anchor){
    const r=span*.033
    shape(area,ball,0xff9332,0,areaCenter.y+r,0,r,r,r)
    span=Math.max(span,Math.hypot(areaCenter.x,areaCenter.z)*2.1)
  }
  frameMap()
}
const lineLabel=r=>[r[0],r[1],r[2],r[3]].filter(Boolean).join(" · ")
const fields=r=>Object.fromEntries(sites.fields.map((k,i)=>[k,r[2][i]]))
const siteLabel=r=>[r[2][0],r[2][3],r[2][6],r[2][7]].filter(Boolean).join(" · ")
let geoURL
function geojson(lines,anchor,record){
  const features=lines.map(r=>({type:"Feature",id:r[0],geometry:{type:"MultiLineString",coordinates:r[8]},
    properties:{...Object.fromEntries(rail.fields.map((k,i)=>[k,r[i]]).filter(([k])=>k!=="paths")),z:"Mapzen terrain m, zoom 7. Not rail height."}}))
  if(record) features.push({type:"Feature",geometry:anchor?{type:"Point",coordinates:anchor}:null,properties:record})
  if(geoURL) URL.revokeObjectURL(geoURL)
  geoURL=URL.createObjectURL(new Blob([JSON.stringify({type:"FeatureCollection",features})],{type:"application/geo+json"}))
  const a=node("a","Export selection · GeoJSON")
  a.href=geoURL
  a.download="rail-selection.geojson"
  $("selected").append(a)
}
const regions=[...new Set([...Object.keys(rail.states),...Object.keys(sites.states)])].sort()
for(const state of regions) $("state").add(new Option(state,state))
$("state").value="CA"
async function mapQuery(){
  const seq=++regionSeq, code=$("state").value, isSite=$("layer").value==="sites"
  $("onRail").hidden=true
  const term=$("filter").value.trim().toUpperCase()
  $("count").textContent="Opening "+code+"…"
  const source=(!isSite && !rail.states[code])?[]:await layer((isSite?"sites-":"lines-")+code)
  if(seq!==regionSeq||view!=="map")return
  const format=isSite?siteLabel:lineLabel
  const list=source.filter(r=>!term || format(r).toUpperCase().includes(term))
  $("count").textContent=num(list.length)+" of "+num(source.length)+" · "+code
  let selectedSeq=0
  async function choose(r){
    const job=++selectedSeq
    $("onRail").hidden=true
    $("selected").replaceChildren()
    clear(area)
    if(!r) {
      $("title").textContent="No matching records"
      $("metrics").replaceChildren()
      $("mapInfo").replaceChildren()
      draw()
      return
    }
    if(isSite){
      const f=fields(r), refs=[]
      for(const [arc,,state] of r[3]){
        const line=(await layer("lines-"+state)).find(v=>v[0]===arc)
        if(!line)throw Error("Missing candidate "+arc)
        refs.push(line)
      }
      if(seq!==regionSeq||job!==selectedSeq||view!=="map")return
      $("title").textContent=siteLabel(r)
      metrics([["Main tracks",f.numberofmaintracks||"—"],["Siding",f.numberofsidingtracks||"—"],["Yard",f.numberofyardtracks||"—"],["Industry",f.numberofindustrytracks||"—"]])
      $("mapInfo").replaceChildren(node("p",(r[1]?refs.length+" nearby candidates within 50 m. Marker height is schematic.":"No usable position.")+" Raw crossing report row "+r[0]+". Blank values are unknown."),
        table([["Closed",f.crossingclosed||"—"],["Revised",f.revisiondate.slice(0,10)],["Crossing",f.crossingposition],["Subdivision",f.railroadsubdivision],
          ["Reported timetable speed",f.maximumtimetablespeed?f.maximumtimetablespeed+" mph":"Unknown"],["Track signaled",f.tracksignaled]]))
      for(const [arc,m,state] of r[3]) $("mapInfo").append(button(arc+" · "+m+" m",()=>{
        $("state").value=state
        $("layer").value="lines"
        $("filter").value=String(arc)
        query()
      }))
      geojson(refs,r[1],f)
      if(refs.length) geography(refs,r[1])
      else { $("title").textContent+=" · no nearby link";draw() }
    }else{
      const paths=r[8].flat(), elev=paths.map(p=>p[2]).filter(h=>h!=null)
      $("title").textContent=wide?code+" · "+num(list.length)+" links":lineLabel(r)
      metrics([["Link",r[0]],["Source miles",num(r[5],3)],["Track field",r[4]||"Unknown"],["Ground range",elev.length?num(Math.min(...elev))+"–"+num(Math.max(...elev))+" m":"—"]])
      $("mapInfo").replaceChildren(node("p","Selected arc "+r[0]+" · nodes "+r[6]+" → "+r[7]+". Primary owner entry "+(r[1]||"unknown")+". Regional overview includes all matching NET codes. Highlighted link is gold. Heights are coarse terrain samples, unsuitable for grade or clearance."))
      geojson([r])
      geography(wide?list:[r],null,r[0])
      const open=$("onRail")
      open.hidden=false
      try{
        const link=links.project(r)
        open.textContent="3D train · "+link.id+" · "+num(link.length,1)+" m"
        open.disabled=false
        open.onclick=()=>{
          selectedLink=link
          wide=false
          $("filter").value=String(link.id)
          $("grade").value=0
          reversed=false
          follow=true
          $("close").setAttribute("aria-pressed",true)
          switchView("link")
        }
      }catch(e){
        open.disabled=true
        open.textContent="Playback unavailable · "+e.message
      }
    }
  }
  paginate(list,"rows","more",format,r=>{wide=false;choose(r).catch(error)})
  await choose(list[0])
}
const query=()=>mapQuery().catch(error)
$("filter").oninput=()=>{wide=false;query()}
$("state").onchange=$("layer").onchange=()=>{wide=true;$("filter").value="";query()}
$("wide").onclick=()=>{$("layer").value="lines";wide=true;$("filter").value="";query()}
let markSeq=0
$("stockStats").textContent=num(stock.strings)+" distinct formatted strings in "+num(stock.reports)+" Form 54 reports. "+stock.dates.join(" to ")+". The sample is incident-selected. Marks can be reused. "+stock.overlaps.length+" exact text overlaps with reviewed video crops."
function evidence(r) {
  const el=$("evidence")
  el.replaceChildren(node("h2",r[0]),node("p",[r[1]||"Undated",r[2],r[3]].filter(Boolean).join(" · ")))
  el.append(table([["Filing railroad",r[4]],["Equipment field",r[5]],["Source fields",r[6].join(", ")],["Report key",r[7]],["Row",r[8]],["Coordinates",r[9]?.join(", ")||"Unavailable"]]))
  for(const sight of stock.sightings[r[0]]||[]){
    el.append(node("h3","Same text in a reviewed crop · "+sight.credit.date))
    const img=node("img","")
    img.alt=r[0]+" · "+sight.key
    img.src="../../survey/"+sight.key+"/"+sight.at+"-text.jpg"
    const a=link("Open footage at "+sight.at/1000+" s",sight.url+"#t="+sight.at/1000)
    el.append(img,a," · ",link(sight.credit.credit,sight.credit.page)," · ",link("License",sight.credit.license),node("p","This is a text match only. Identity, movement and current status are unresolved."))
  }
}
async function marks(){
  const id=++markSeq
  const q=$("mark").value.replace(/\s/g,"").toUpperCase()
  const rows=stock.letters.includes(q[0])?await layer("stock-"+q[0]):[]
  if(id!==markSeq)return
  const matches=rows.filter(r=>r[0].replace(" ","").startsWith(q))
  $("stockCount").textContent=num(matches.length)+" matching report entries"
  paginate(matches,"matches","next",r=>r[0]+" · "+r[1]+" · "+r[2],evidence)
  if(matches.length)evidence(matches[0])
  else $("evidence").textContent="No matches. Search from the reporting initials, keeping any leading zeroes."
}
$("mark").oninput=()=>marks().catch(error)
for(const mark of stock.overlaps)$("stockStats").after(button(mark,()=>{$("mark").value=mark;marks().catch(error)}))
function switchView(next,approach=false){
  stop(true)
  if((view==="link"||view==="pass")&&next!==view){
    route=data.route
    end=route.path.at(-1)[0]
    clear(nationalTrack)
    $("station").max=end
    $("station").value=3600
    follow=false
    $("close").setAttribute("aria-pressed",false)
  }
  view=next
  $("drive").hidden=true
  pass?.visible(next==="pass")
  if(next==="pass"){
    reversed=false
    follow=!!approach
    $("close").setAttribute("aria-pressed",follow)
  }
  regionSeq++
  const map=next==="map", loop=next==="loop"
  for(const id of ["loop","pass","shop","map","history"]) $(id).setAttribute("aria-pressed",id===next||(next==="link"&&id==="map"))
  $("studio").hidden=next==="history"
  $("stock").hidden=next!=="history"
  if (next==="history"){marks().catch(error);return}
  $("network").hidden=$("mapInfo").hidden=!map
  $("power").hidden=map
  $("shopNotes").hidden=next!=="shop"
  $("route").hidden=!loop
  ground.visible=loop
  nationalTrack.visible=next==="link"
  area.visible=map
  train.visible=!map
  scene.background=new T.Color(map?0x102e33:loop||next==="pass"?0xc2d4d8:0xd3deda)
  scene.fog=next==="pass"?new T.Fog(0xc2d4d8,620,1350):null
  if(map)$("runReport").hidden=true
  if(map){wide=true;query()}
  else update(false,approach)
}
for(const id of ["loop","shop","map","history"]) $(id).onclick=()=>switchView(id)
if(pass)$("pass").onclick=()=>switchView("pass")
$("mode").onchange=$("dwell").onchange=()=>update(true)
$("approach").onclick=()=>{
  $("mode").value="call"
  $("rate").value="20"
  follow=true
  $("close").setAttribute("aria-pressed",true)
  update(true,true)
  stage.scrollIntoView({block:"nearest"})
  $("play").click()
}
$("backMap").onclick=()=>switchView("map")
$("reverse").onclick=()=>{
  reversed=!reversed
  if(view==="pass"){
    // Keep the same physical train footprint when the new head is the old tail.
    seek(end-station()+passRun.start)
  }else update()
}
$("model").onchange=()=>{inspectEngine=false;update(view==="pass")}
$("engine").onclick=()=>{inspectEngine=true;update()}
$("car").onclick=()=>{inspectEngine=false;update()}
$("envelope").onchange=()=>update(true)
$("station").oninput=()=>update(true)
$("raw").onchange=()=>{
  groundMesh()
  if(view==="pass")pass.refresh(station(),at(station()),trip?.k)
  draw()
}
$("xray").onchange=()=>{
  terrain.visible=!$("xray").checked
  if(view==="pass")pass.visible(true)
  draw()
}
for(const [i,id] of ["lower","upper"].entries()) $(id).onclick=()=>{
  seek(view==="pass"?route.cross[i]:route.path[route.cross[i]][0])
}
$("close").onclick=()=>{follow=!follow;$("close").setAttribute("aria-pressed",follow);cameraFit()}
$("reset").onclick=()=>{follow=false;$("close").setAttribute("aria-pressed",false);cameraFit()}
$("labels").onclick=()=>{$("title").hidden=!$("title").hidden;$("labels").textContent=$("title").hidden?"Show label":"Hide label"}
$("full").onclick=()=>{if(document.fullscreenElement)document.exitFullscreen();else if(stage.requestFullscreen) stage.requestFullscreen();else stage.style.height=stage.style.height?"":"85vh"}
document.onfullscreenchange=()=>{$("full").textContent=document.fullscreenElement?"Exit":"Expand"}
let lastTap=-1000
renderer.domElement.addEventListener("pointerup",event=>{
  if(event.timeStamp-lastTap<300 && event.isPrimary)$("reset").click()
  lastTap=event.timeStamp
})
function resize(){
  const {clientWidth:w,clientHeight:h}=stage
  if(!w||!h)return
  renderer.setSize(w,h,false)
  camera.aspect=w/h
  camera.updateProjectionMatrix()
  draw()
}
orbit.addEventListener("change",draw)
const observer=new ResizeObserver(resize)
observer.observe(stage)
document.addEventListener("visibilitychange",()=>{
  if(document.hidden && animation)stop(false)
  else draw()
})
window.addEventListener("pagehide",event=>{
  stop(true)
  if(event.persisted)return
  observer.disconnect()
  orbit.dispose()
  clear(scene)
  for(const g of [terrainGeo,cube,drum,ball])g.dispose()
  for(const m of materials.values())m.dispose()
  if(geoURL) URL.revokeObjectURL(geoURL)
  if(runURL) URL.revokeObjectURL(runURL)
  pass?.dispose()
  renderer.dispose()
  renderer.forceContextLoss()
})
resize()
const preview=pass&&(location.hash==="#motion"||(relief.standalone&&!location.hash))
if(preview){
  $("mode").value="call"
  $("mph").value=45
  $("rate").value=20
}
switchView(pass&&(preview||location.hash==="#mojave")?"pass":"loop",preview)
