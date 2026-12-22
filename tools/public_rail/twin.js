import * as T from "three"
import {display,Poses} from "./render.js"
import { OrbitControls } from "rail-orbit"
import calc from "./traction.js"
import suspension from "./suspension.js"
import axles from "./axles.js"
import brakes from "./brakes.js"
import {wheelIndex} from "./wheel_panel.js"
import {dynamometer} from "./dynamometer.js"
import experiments from "./trial.js"
import {trainSheet} from "./sheet_panel.js"
import links from "./link_run.js"
import {corridor} from "./mojave.js"
import {stock as rollingStock,trucks,gearbox,suspensionKit,axleSection,shared,disposeStock} from "./iron.js"
import {daylight,disposeCountry,footprint,landscapeMaterial,meadow,roadbed,studioFloor,timbering,sleeper,spikeHeads,rails,turf} from "./country.js"

const $=id=>document.getElementById(id)
const data=JSON.parse($("payload").textContent)
const {engine,models,rail,sites,stock}=data
const relief=$("relief")?JSON.parse($("relief").textContent):null
const coverage=!relief?"Atlas":relief.standalone?"Standalone":"National"
const edition=$("edition").textContent
const sourceCopy=/\/(?:archived-[a-f0-9]{64}\.html|\.rejected-[^/]+\/index\.html)$/.test(location.pathname)
const repeated=/\/verification-\d+-final-[ab]\/index\.html$/.test(location.pathname)
const sourceLabel=sourceCopy?"Archive · use Start.html":repeated?"Verification copy":coverage
$("editionSource").textContent=sourceLabel
$("sheetEdition").textContent=edition+" · "+sourceLabel
document.title="FrankenRailroads · "+sourceLabel+" · "+edition
for(const id of ["editionSource","sheetEdition"]){
  $(id).title=coverage+" · "+($("edition").dataset.build??edition)+" · Open Start.html on this drive for the installed simulator."
}
// The read-only event view also works without a 3D graphics context.
const sheet=trainSheet($,engine,models)
const locoGeometry=axles.geometry(engine)
let trialMode=false, trial, origin, trialFrame, driveSample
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
const tags=Array.from({length:3},()=>{
  const tag=node("span","")
  tag.className="axleTag"
  tag.hidden=true
  stage.append(tag)
  return tag
})
const stockPoses=new Poses()
const scene=new T.Scene(), camera=new T.PerspectiveCamera(39,1,.12,16000)
const screen3d=display(stage,scene,camera,error)
const orbit=new OrbitControls(camera,screen3d.canvas)
orbit.maxPolarAngle=Math.PI*.999
orbit.zoomToCursor=true
const sky=new T.HemisphereLight(0xeaf6ff,0xd2b792,1.3)
const sun=new T.DirectionalLight(0xfff3d9,2.65)
sun.position.set(-550,365,315)
const inspectionLamp=new T.PointLight(0xfff1d8,0,4)
scene.add(sky,sun,inspectionLamp)
const light=daylight(scene,sun,sky)
const ground=new T.Group(), train=new T.Group(), area=new T.Group(), nationalTrack=new T.Group()
scene.add(ground,train,area,nationalTrack)
let view="loop",follow=false,inspectEngine=false,wide=false
const materials=new Map()
const cube=new T.BoxGeometry(),ball=new T.SphereGeometry(.5,24,12)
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
const steel=0x303837,dark=0x1a2228,yellow=0xffc44e
const {drawingLimit}=experiments
function vehicle(m,loco,outline,index=0) {
  const g=new T.Group()
  const d=loco?{l:engine.pulling_m,w:engine.width_m,h:engine.height_m}:
    {l:m.size.length,w:m.size.width,h:m.size.height}
  const {l,w,h}=d
  // Missing section dimensions are never replaced with a generic car.
  if(w && h) {
    const spacing=loco?(trial?.geometry??locoGeometry).truck_centers_m:(m.size.centers??l*.74)
    trucks(g,engine,loco,spacing)
    if(loco&&trial?.ride)for(const bogie of g.trucks){
      bogie.section=suspensionKit()
      bogie.add(bogie.section)
      if(trial.ride.roll){
        bogie.leftSection=suspensionKit(-1)
        bogie.bearings=axleSection(trial.drive?.clearance_mm)
        bogie.add(bogie.leftSection,bogie.bearings)
      }
    }
    if(loco&&trial?.drive)for(const bogie of g.trucks){
      bogie.drive=gearbox(trial.drive.clearance_mm,engine)
      bogie.add(bogie.drive)
    }
    const limited=!loco&&drawingLimit(m)
    if(!limited){
      const body=rollingStock(m,d,loco,index)
      g.shell=body
      g.jaws=body.jaws
      g.brakeRig=body.brakeRig
      g.add(body)
    }
    else box(g,dark,0,.89,0,l,.22,.23)
    if(outline||limited) {
      const wire=new T.LineSegments(new T.EdgesGeometry(cube),new T.LineBasicMaterial({color:0x0c766e}))
      wire.scale.set(l,h,w)
      wire.position.y=h/2
      g.add(wire)
    }
  } else box(g,yellow,0,.15,0,l-.05,.18,.18)
  return g
}
function driveIndex(){
  return 6*Number($("showUnit").value)+Number($("drivePick").value)-1
}
const motorLens=()=>["motor","mesh"].includes($("lens").value)
function selectedRide(){
  if(!trialFrame?.ride||$("lens").value!=="ride")return
  const j=Number($("ridePick").value)-1
  for(const bogie of selectedUnit().trucks){
    const wheel=bogie.wheels.find(w=>w.axle===j)
    if(wheel)return {wheel,bogie}
  }
}
function selectedDrive(){
  if(!trialFrame||!trial?.drive||!motorLens())return
  for(const bogie of selectedUnit().trucks){
    const wheel=bogie.wheels.find(w=>w.axle===driveIndex()%6)
    if(wheel)return {wheel,bogie}
  }
}
function selectedWheel(){
  if(!trialFrame?.freight||$("lens").value!=="tread")return
  const meta=trial.freight.axles[wheelIndex()]
  const car=vehiclesOnRail[meta.slot]
  for(const bogie of car.trucks){
    const wheel=bogie.wheels.find(w=>w.freightAxle===meta.axle)
    if(wheel)return {wheel,bogie,meta}
  }
}
function selectedUnit(){
  return trialFrame?vehiclesOnRail.find(g=>g.userData.unit===Number($("showUnit").value)):vehiclesOnRail[0]
}
function draw() {
  if(!document.hidden && view!=="history"){
    const lead=vehiclesOnRail[0]
    light(view,lead?.position??orbit.target,lead,$("dusk").getAttribute("aria-pressed")==="true",orbit.target)
    const tail=vehiclesOnRail.at(-1)?.userData
    if(tail)footprint(headAt(tail)-tail.length,station())
    else footprint(0,0)
    camera.updateMatrixWorld()
    inspectionLamp.intensity=0
    if(trialFrame?.air&&$("lens").value==="brake"){
      const tap=trial.air.taps[Number($("airCar").value)]
      const g=vehiclesOnRail[tap.slot]
      inspectionLamp.position.set(.17,.96,2.32).applyMatrix4(g.matrixWorld)
      inspectionLamp.intensity=5
    }
    const pickedWheel=selectedWheel()??selectedDrive()??selectedRide()
    $("railLoads").hidden=true
    if(pickedWheel){
      const {wheel,bogie}=pickedWheel
      inspectionLamp.position.set(wheel.position.x-.51,.97,2.05).applyMatrix4(bogie.matrixWorld)
      inspectionLamp.intensity=4.2
      if(trial.ride?.roll&&$("lens").value==="ride"){
        const face=$("sectionView").value
        if(face==="pair"){
          inspectionLamp.position.set(wheel.position.x-1.9,1.18,.15).applyMatrix4(bogie.matrixWorld)
          inspectionLamp.intensity=8
          const sample=driveSample?.state?driveSample:trialFrame.axles[6*Number($("showUnit").value)+wheel.axle]
          const anchors=[-1,1].map(sign=>new T.Vector3(wheel.position.x,0,sign*trial.ride.roll.rail_arm_m)
            .applyMatrix4(bogie.matrixWorld).project(camera))
          $("railLoads").hidden=anchors.some(a=>a.z>1||a.z< -1||Math.abs(a.x)>1)||
            Math.abs(anchors[1].x-anchors[0].x)*stage.clientWidth<244
          for(const side of ["left","right"]){
            const tag=$(side+"Load"),p=sample.pair[side]
            const x=(1+anchors[side==="left"?0:1].x)*stage.clientWidth/2
            tag.style.left=Math.max(63,Math.min(stage.clientWidth-63,x))+"px"
            tag.textContent=side[0].toUpperCase()+side.slice(1)+" · "+num(p.normal_N/1000,2)+" kN"
            if(p.gap_m!==undefined)tag.textContent+="\n"+(p.gap_m>0?"Gap "+num(p.gap_m*1000,3)+" mm":
              p.normal_N===0?"Zero load":"In contact")
          }
        }else if(face==="left")inspectionLamp.position.set(wheel.position.x+.51,.97,-2.05).applyMatrix4(bogie.matrixWorld)
      }
    }
    screen3d.present()
    for(const [i,tag] of tags.entries()){
      tag.hidden=true
      if(!trialFrame||!lead||$("lens").value!=="gear"||view!=="pass")continue
      // Place the callout over the projected axle of the actual truck.
      // The mobile camera keeps the same three journals in view.
      const picked=selectedUnit()
      const wheel=picked.trucks[1].wheels[2-i]
      const projected=new T.Vector3(0,0,1.23).applyMatrix4(wheel.matrixWorld).project(camera)
      if(Math.abs(projected.x)>.97||projected.z>1||projected.z< -1)continue
      const x=(1+projected.x)*stage.clientWidth/2,y=(1-projected.y)*stage.clientHeight/2
      if(y<95||y>stage.clientHeight-55)continue
      tag.style.left=Math.max(40,Math.min(stage.clientWidth-40,x))+"px"
      tag.style.top=y+"px"
      const w=trialFrame.axles[6*picked.userData.unit+i]
      tag.textContent="A"+(i+1)+"  "+w.slip_mps.toFixed(2)+" m/s"
      tag.hidden=false
    }
  }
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
  // OrbitControls dispatches change synchronously when the pose moves.
  if(!orbit.update())draw()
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
function gradedGround(){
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
  return {modified,nearest}
}
const {modified:graded,nearest}=gradedGround()
function groundMesh(){
  const mesh=$("raw").checked?heights:graded
  mesh.forEach((y,i)=>terrainGeo.attributes.position.setY(i,y-900))
  terrainGeo.attributes.position.needsUpdate=true
  terrainGeo.setAttribute("color",colors(mesh,840,1030))
  terrainGeo.computeVertexNormals()
}
groundMesh()
const terrain=new T.Mesh(terrainGeo,null)
turf(terrain,-side/2,-side/2,route.n,route.step)
ground.add(terrain)
const grove=new T.Group()
ground.add(grove)
function plantLoop(){
  if(!grove.children.length)meadow(grove,graded.map(h=>h-900),nearest,route.step,route.n,-side/2,-side/2,route.path)
}
let end=route.path.at(-1)[0]
function alignment(dir){
  const right=new T.Vector3(-dir.z,0,dir.x).normalize()
  const up=new T.Vector3().crossVectors(right,dir)
  return new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(dir,up,right))
}
const identity=new T.Matrix4()
// Inspect the entire wheelset without cutting the fuel tank or the
// adjacent car with the camera near plane. The rails stay continuous.
function uploadParts(group,parts,isolatedTruck){
  let i=0
  for(const mesh of parts)if(mesh.visible&&(!isolatedTruck||mesh.sectionTruck===isolatedTruck)){
    if(mesh.drivePart){
      // The cutaway has just one visible instance. Retain the complete
      // world transform in f64 until camera subtraction. Kilometer-scale
      // f32 instance translations would swamp the tooth clearance.
      mesh.matrixWorld.decompose(group.position,group.quaternion,group.scale)
      group.setMatrixAt(i++,identity)
    }else group.setMatrixAt(i++,mesh.matrixWorld)
  }
  group.count=i
  group.instanceMatrix.needsUpdate=true
}
function instances(items,parent,isolatedTruck) {
  const groups=new Map()
  for(const mesh of items) {
    const name=mesh.geometry.id+"-"+mesh.material.id+"-"+(mesh.sectionSide??0)
    if(!groups.has(name)) groups.set(name,[])
    groups.get(name).push(mesh)
  }
  for(const set of groups.values()) {
    const group=new T.InstancedMesh(set[0].geometry,set[0].material,set.length)
    group.receiveShadow=true
    group.castShadow=set[0].castShadow
    uploadParts(group,set,isolatedTruck)
    group.frustumCulled=false
    group.instanceMatrix.setUsage(T.DynamicDrawUsage)
    group.userData.parts=set
    parent.add(group)
  }
}
function track(parent,start=0,finish=end,rail) {
  const seats=rail?suspension.seats(route.path,origin,rail):null
  function bed(s){
    const p=at(s)
    if(seats)p.y+=seats.rise(s)
    return p
  }
  roadbed(parent,seats?.path??route.path,start,finish,bed,centerOf,engine.gauge_m,seats?.difference)
  // Long links can have over 100,000 ties. Use one reusable transform.
  const first=Math.ceil(start/.62)
  const ties=new T.InstancedMesh(sleeper(),timbering,Math.ceil(finish/.62)-first)
  const plates=new T.InstancedMesh(cube,material(0x473629),ties.count*2)
  const foot=new T.Object3D()
  foot.scale.set(.185,.016,.34)
  plates.receiveShadow=true
  ties.receiveShadow=true
  const tie=new T.Object3D()
  tie.scale.set(.2,.15,2.62)
  for(let i=0;i<ties.count;i++){
    const s=(first+i)*.62
    tie.position.copy(bed(s))
    tie.position.y-=.24
    tie.quaternion.copy(alignment(centerOf(s)))
    if(seats?.difference)tie.rotateX(-Math.atan(2*seats.difference(s)/(engine.gauge_m+.074)))
    tie.updateMatrix()
    ties.setMatrixAt(i,tie.matrix)
    ties.setColorAt(i,new T.Color().setScalar(.54+.68*(.5+.5*Math.sin((first+i)*783.31))))
    for(const side of [-1,1]){
      foot.position.set(0,.083,side*(engine.gauge_m+.074)/2).applyQuaternion(tie.quaternion).add(tie.position)
      foot.quaternion.copy(tie.quaternion)
      foot.updateMatrix()
      plates.setMatrixAt(2*i+(side+1)/2,foot.matrix)
    }
  }
  parent.add(ties,plates)
  if(seats){
    const length=trial.order.reduce((sum,b)=>sum+b.length,0)
    const lo=2*Math.max(0,Math.floor((origin-length-25)/.62)-first)
    const hi=2*Math.min(ties.count,Math.ceil((origin+550)/.62)-first)
    if(hi>lo)parent.add(spikeHeads(plates,lo,hi))
  }
}
track(ground)
function clear(group) {
  group.traverse(m=>{
    if(m.isInstancedMesh) screen3d.retire(m)
    if(m.geometry && !shared(m.geometry)&&![cube,ball,terrainGeo].includes(m.geometry)) screen3d.retire(m.geometry)
    if(m.material && !shared(m.material)&&!landscapeMaterial(m.material)&&![...materials.values()].includes(m.material)) screen3d.retire(m.material)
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
sheet.onOpen=()=>{if(animation)stop(false)}
function readout(){
  const national=view==="link"
  const h=at(station()).y+(view==="loop"?900:0)
  $("distance").textContent=num(station())+" m · "+num(h,1)+(national?" m relative to source start":" m modeled elevation")
}
function stop(reset) {
  cancelAnimationFrame(animation)
  $("drive").classList.remove("playing")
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
  if(trip.window){
    const rows=trip.window.rows
    trip.seconds+=delta/200000
    const j=Math.min(rows.length-1,Math.round((trip.seconds-rows[0].seconds)/trip.window.dt_s))
    const row=rows[j]
    displayTrial(Math.min(trial.frames.length-1,Math.round(row.seconds/trial.frame_period_s)),null,false,row)
    if(j===rows.length-1){
      stop(false)
      trip=null
      finished=true
      $("drive").textContent="Replay"
    }else animation=requestAnimationFrame(step)
    return
  }
  trip.seconds+=delta*Number($(trialMode?"slow":"rate").value)/1000
  if(trialMode){
    const i=Math.min(trial.frames.length-1,Math.floor(trip.seconds/trial.frame_period_s))
    displayTrial(i)
    if(i===trial.frames.length-1){
      stop(false)
      trip=null
      finished=true
      $("drive").textContent="Replay"
    }else animation=requestAnimationFrame(step)
    return
  }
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
  moveVehicles()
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
function headAt({index,offset}){
  const motion=trialFrame?.vehicles
  // Advance the entire snapshot by the inspected unit's fractional
  // travel while retaining the nearest frame's coupler offsets.
  let delta=0
  if(motion&&driveSample?.state){
    const slot=trial.ride.units[Number($("showUnit").value)].slot-1
    delta=driveSample.distance_m-motion.distance_m[slot]
  }
  return motion?origin+motion.distance_m[index]+delta-offset:station()-offset
}
function placeStock(){
  const geared=selectedDrive()
  const section=selectedRide()
  const isolatedTruck=section?.bogie.leftSection&&$("sectionView").value==="pair"?section.bogie:null
  const cutaway=geared?.bogie??selectedWheel()?.bogie??section?.bogie
  for(const g of vehiclesOnRail){
    g.userData.station=headAt(g.userData)
    if(g.brakeRig)g.brakeRig.setStroke(trialFrame?.air?.stroke_m[trial.order[g.userData.index].car]??0)
    park(g,g.userData.station,g.userData.length)
    // Omit the sideframe kit for just this truck. Keep the wheel
    // and shoe subtrees in the same FrankenThreeD pose hierarchy.
    for(const bogie of g.trucks??[]){
      bogie.section?.show(bogie===section?.bogie?section.wheel:null)
      bogie.leftSection?.show(bogie===section?.bogie?section.wheel:null)
      bogie.bearings?.show(bogie===section?.bogie?section.wheel:null)
      if(bogie.drive){
        const wheel=bogie===geared?.bogie?geared.wheel:null
        bogie.drive.show(wheel,driveSample??trialFrame.axles[driveIndex()])
      }
      const isolate=bogie===isolatedTruck
      if(bogie.drive||bogie.leftSection)for(const w of bogie.wheels)
        for(const mesh of w.children)mesh.visible=isolate?w===section.wheel:w!==geared?.wheel
      for(const mesh of bogie.children)
        if(mesh.isMesh)mesh.visible=bogie!==cutaway
    }
  }
  // Meet half way between nominal pulling faces. Pivot each shank in
  // its pocket. This is a presentation constraint, not a force input.
  for(let j=1;j<vehiclesOnRail.length;j++){
    const a=vehiclesOnRail[j-1],b=vehiclesOnRail[j]
    if(!a.jaws||!b.jaws)continue
    function face(g,sign){
      return new T.Vector3(sign*g.userData.length/2,.894,0).applyQuaternion(g.quaternion).add(g.position)
    }
    const point=face(a,-1).lerp(face(b,1),.5)
    for(const [g,sign,k] of [[a,-1,0],[b,1,1]]){
      const jaw=g.jaws[k]
      jaw.position.copy(point).sub(g.position).applyQuaternion(g.quaternion.clone().invert())
      const pocket=new T.Vector3(sign*(g.userData.length/2-.46),.894,0)
      const shaft=jaw.position.clone().sub(pocket).normalize()
      // Align the already rear-facing shank by the small angle of yaw
      // and pitch. A near-180° shortest rotation can roll the casting.
      jaw.quaternion.setFromUnitVectors(new T.Vector3(sign,0,0),shaft)
      if(sign<0)jaw.rotateY(Math.PI)
    }
  }
  stockPoses.solve(vehiclesOnRail)
  return isolatedTruck
}
function moveVehicles(){
  const isolatedTruck=placeStock()
  for(const group of train.children){
    const parts=group.userData.parts
    if(parts){
      uploadParts(group,parts,isolatedTruck)
      // Matrix count is compacted when the selected sideframe is hidden.
    }else if(group.userData.car){
      group.visible=!isolatedTruck
      group.position.copy(group.userData.car.position)
      group.quaternion.copy(group.userData.car.quaternion)
    }
  }
}
$("drive").onclick=$("play").onclick=()=>{
  if(animation){stop(false);return}
  if(!trip){
    if(trialMode){
      const time=Number($("timeStep").value)
      const window=trial.drive_window??trial.ride_window
      trip=window?{window,seconds:finished||driveSample===window.rows.at(-1)?window.rows[0].seconds:driveSample.seconds}:
        {seconds:finished||time===trial.frames.length-1?0:time*trial.frame_period_s}
      finished=false
    }else{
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
  }
  $("play").textContent=$("drive").textContent="Pause"
  $("drive").classList.add("playing")
  animation=requestAnimationFrame(step)
}
function park(group,x,l) {
  // Per-car accumulated offsets can differ from the consist length by ulps.
  const half=group.trucks?group.trucks[1].center/group.userData.pitch:l/2
  const nose=at(Math.min(x,x-l/2+half)), tail=at(Math.max(0,x-l/2-half))
  group.position.copy(nose).lerp(tail,.5)
  group.quaternion.copy(alignment(nose.sub(tail).normalize()))
  if(!group.trucks)return
  const u=group.userData.unit
  const detail=driveSample?.state&&u===Number($("showUnit").value)?driveSample:null
  const ride=detail?.state??trialFrame?.ride?.[u]
  if(ride&&group.shell){
    group.shell.position.y=ride.deck_m
    group.shell.rotation.z=ride.pitch_rad
    group.shell.rotation.x=-(ride.roll?.deck_rad??0)
  }
  const inv=group.quaternion.clone().invert()
  for(const bogie of group.trucks){
    const s=x-l/2+bogie.center/group.userData.pitch
    bogie.position.copy(at(s)).sub(group.position).applyQuaternion(inv)
    bogie.quaternion.copy(inv).multiply(alignment(centerOf(s)))
    if(ride){
      const t=bogie.center>0?0:1
      bogie.position.y+=ride.truck_m[t]
      bogie.rotateZ(ride.truck_rad[t])
      if(ride.roll)bogie.rotateX(-ride.roll.truck_rad[t])
    }
    for(const wheel of bogie.wheels){
      const w=trialFrame&&wheel.axle!=null?trialFrame.axles[group.userData.unit*6+wheel.axle]:null
      const car=trial?.order[group.userData.index].car
      if(wheel.shoe)wheel.setStroke(trialFrame?.air?.stroke_m[car]??0)
      const phase=wheel.freightAxle==null?null:trialFrame?.freight?.angle_rad[4*car+wheel.freightAxle]
      if(ride)wheel.position.y=wheel.radius-suspension.travel(ride,wheel.axle,trial.geometry.pitch_m)
      if(ride?.roll)wheel.rotation.x=ride.roll.truck_rad[Math.floor(wheel.axle/3)]-ride.roll.wheel_rad[wheel.axle]
      const raw=detail&&wheel.axle===Number($("ridePick").value)-1?detail.angle_rad:null
      wheel.rotation.z=-(raw??w?.angle_rad??phase??s*group.userData.pitch/wheel.radius)
    }
  }
}
function cameraFit(){
  const lens=$("lens")
  camera.zoom=1
  if(!follow)lens.value="wide"
  else if(lens.value==="wide")lens.value="cab"
  if(view==="shop"){
    fit(new T.Vector3(0,2,0),[11,4,Math.max(18,(inspectEngine?engine.pulling_m:model().size.length)*.89)],800)
  } else if(view==="loop"||view==="link"||view==="pass"){
    const s=station()
    if(follow&&!$("station").disabled){
      const firstCar=vehiclesOnRail.find(g=>g.userData.unit===null)?.userData
      const picked=selectedUnit()?.userData
      const focus=picked?s-headAt(picked):0
      const tap=trial?.air?.taps[Number($("airCar").value)]
      const section=selectedRide()
      if(section){
        const {bogie,wheel}=section
        const face=trial.ride.roll?$("sectionView").value:"right"
        if(face==="pair"){
          const p=new T.Vector3(wheel.position.x,wheel.radius+.035,0).applyMatrix4(bogie.matrixWorld)
          const v=new T.Vector3(-1,.097,-.137).transformDirection(bogie.matrixWorld)
          fit(p,v.multiplyScalar(3.24).toArray(),500)
          return
        }
        const sign=face==="left"?-1:1
        const p=new T.Vector3(wheel.position.x,wheel.radius+.04,.992*sign).applyMatrix4(bogie.matrixWorld)
        const offset=new T.Vector3(-.76*sign,.18,2.5*sign).transformDirection(bogie.matrixWorld).multiplyScalar(2.36)
        camera.zoom=Math.min(1.36,1.04*camera.aspect)
        fit(p,offset.toArray(),7500)
        return
      }
      const drive=selectedDrive()
      if(drive){
        const {bogie,wheel}=drive
        if(lens.value==="mesh"){
          const p=new T.Vector3(wheel.position.x-.332,wheel.radius,.576).applyMatrix4(bogie.matrixWorld)
          const offset=new T.Vector3(-.036,.022,.4).transformDirection(bogie.matrixWorld).multiplyScalar(.402)
          camera.zoom=2.57
          fit(p,offset.toArray(),500)
          return
        }
        const p=new T.Vector3(wheel.position.x-.152,wheel.radius,.49).applyMatrix4(bogie.matrixWorld)
        const offset=new T.Vector3(-.53,.27,1.85).transformDirection(bogie.matrixWorld).multiplyScalar(1.99)
        camera.zoom=1.44
        fit(p,offset.toArray(),7500)
        return
      }
      const cutaway=selectedWheel()
      if(cutaway){
        const {bogie,wheel}=cutaway
        const sign=Math.sign(wheel.position.x)
        const p=new T.Vector3(wheel.position.x-.13*sign,wheel.radius,.755).applyMatrix4(bogie.matrixWorld)
        const offset=new T.Vector3(-.69*sign,.22,2.27).transformDirection(bogie.matrixWorld).multiplyScalar(2.37)
        camera.zoom=1.29
        fit(p,offset.toArray(),7500)
        return
      }
      if(tap&&lens.value==="brake"){
        // Stay on the articulated body even when it chords a sharp curve.
        const g=vehiclesOnRail[tap.slot]
        const p=new T.Vector3(.867,.855,.69).applyMatrix4(g.matrixWorld)
        const offset=new T.Vector3(-1.17,.056,2.735).applyQuaternion(g.quaternion)
        camera.zoom=1.33
        fit(p,offset.toArray(),7500)
        return
      }
      const behind=vehiclesOnRail[Number($("drawLink").value)+1]?.userData
      const [back,rise,along,across,h,zoom]={
        cab:[9.44,2.29,24.6,16.5,1.68,1.74],
        track:[6.3,2.38,35.4,8.15,-.72,3.44],
        unit:[focus+engine.pulling_m/2-1.2,2.26,12,23,3.6,1.06],
        gear:[focus+(trial?.geometry??locoGeometry).offsets_m[1],.83,3.2,8.1,.24,1.42],
        chase:[9.6,2.74,-18.8,-9.3,5.63,1],
        draw:[behind?s-headAt(behind):9,.84,-.18,3.12,.57,1.42],
        freight:[firstCar?s-headAt(firstCar)+.5*firstCar.length:9,2.1,22.6,14.3,1.5,1.56],
        air:[54,2.5,42,117,83,1]
      }[lens.value]
      camera.zoom=zoom
      const p=at(Math.max(0,s-back))
      const dir=lens.value==="draw"||lens.value==="unit"||(lens.value==="gear"&&focus>1)?centerOf(s-back):
        lens.value==="freight"?at(Math.min(end,s-back+8)).sub(at(Math.max(0,s-back-8))).normalize():
        at(s).sub(at(s-18)).normalize()
      p.y+=rise
      fit(p,[dir.x*along-dir.z*across,h,dir.z*along+dir.x*across],7500)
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
    studioFloor(train,length)
    // Same section as the route. The web stops at the head instead of
    // passing through the crown with a second flat face at rail height.
    rails(train,[-1,1].map(s=>[new T.Vector3(s*length/2,0,0),new T.Vector3(1,0,0)]),engine.gauge_m)
    const hardware=new T.Group()
    for(let x=-length/2+.15;x<length/2;x+=.62){
      const tie=box(hardware,steel,x,-.245,0,.23,.16,2.6)
      tie.material=timbering
      tie.receiveShadow=tie.castShadow=true
      for(const side of [-1,1]){
        const z=side*(engine.gauge_m+.074)/2
        box(hardware,0x473629,x,-.157,z,.202,.016,.34)
        for(const t of [-1,1]){
          box(hardware,0x6c5846,x+.045*t,-.137,z+t*.092,.033,.039,.03)
          box(hardware,steel,x+.045*t,-.113,z+t*.082,.043,.017,.06)
        }
      }
    }
    stockPoses.solve([hardware])
    instances(hardware.children,train)
    return
  }
  const list=[]
  let offset=0
  for(let i=0;i<p.engines+p.cars;i++){
    const unit=trial?trial.order[i].unit:(i<p.engines?i:null)
    const loco=unit!==null, l=loco?engine.pulling_m:m.size.length
    const g=vehicle(m,loco,false,unit??i)
    const horizontal=l/Math.hypot(1,p.grade)
    g.userData={index:i,unit,offset,length:horizontal,pitch:Math.hypot(1,p.grade)}
    vehiclesOnRail.push(g)
    if(trial?.ride?.roll&&loco)for(const t of g.trucks)t.traverse(o=>{if(o.isMesh)o.sectionTruck=t})
    g.traverse(o=>{if(o.isMesh)list.push(o)})
    for(const o of [...g.children]){
      if(!o.isLineSegments)continue
      const holder=new T.Group()
      holder.userData.car=g
      holder.add(o)
      train.add(holder)
    }
    offset+=horizontal
  }
  const isolatedTruck=placeStock()
  for(const holder of train.children){
    holder.visible=!isolatedTruck
    holder.position.copy(holder.userData.car.position)
    holder.quaternion.copy(holder.userData.car.quaternion)
  }
  instances(list,train,isolatedTruck)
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
const pass=relief?corridor({source:relief,engine,scene,colors,clear,track,num,$,seek}):null
const bench=pass?dynamometer(engine,{table,metrics,num,link,reset:()=>update(true),
  context:{engine,models,source:relief.route,build_id:$("edition").dataset.build,
    edition_mode:relief.standalone?"standalone":"archive"},
  adopt:prepared=>{
    reversed=prepared.run.reverse
    origin=prepared.run.requested_origin_m
    follow=prepared.view.lens!=="wide"
    $("close").setAttribute("aria-pressed",follow)
    setupTrial(true,prepared)
  },
  seek:(i,detail)=>{stop(true);displayTrial(i,null,false,detail)}}):null

function displayTrial(i,build,refit=false,detail){
  driveSample=detail
  $("slow").parentElement.hidden=!!detail
  trialFrame=bench.show(i,detail)
  $("station").value=trialFrame.station_m
  const s=station()
  pass.refreshTerrain(s,at(s),trial.input.ride)
  const grade=route.grades.findLast(row=>row[0]<=s)[1]
  $("title").textContent=(reversed?"West":"East")+" · "+num(s/1000,3)+" km · "+num(100*grade,2)+"% modeled"
  if(["gear","unit"].includes($("lens").value)){
    const j=Number($("showUnit").value),i=trial.order.findIndex(b=>b.unit===j)
    const power=trialFrame.units[j]
    $("velocity").textContent=num(power.speed_mps/.44704,2)+" mph"
    $("effort").textContent="U"+(j+1)+" · "+num(power.rail_N/1000,1)+" kN · "+num(trialFrame.seconds,2)+" s"
    $("motionReadout").dataset.state=power.rail_N<0?"brake":"drive"
    $("title").textContent="U"+(j+1)+" · "+trial.order[i].group+" · #"+(i+1)+" · "+
      num(trialFrame.units[j].rail_N/1000,1)+" kN"
  }
  if(trial.ride&&$("lens").value==="ride"){
    const u=Number($("showUnit").value),j=Number($("ridePick").value)-1
    const state=detail?.state??trialFrame.ride[u],w=detail??trialFrame.axles[u*6+j]
    $("title").textContent="U"+(1+u)+" · axle "+(j+1)+" · primary suspension"
    $("velocity").textContent=num(w.normal_N/1000,2)+" kN"
    $("effort").textContent="Axle load · "+num(detail?.seconds??trialFrame.seconds,5)+" s"
    if(w.pair){
      const split=trial.ride.unilateral
      $("title").textContent="U"+(1+u)+" · axle "+(j+1)+(split?" · separation":" · crosslevel")
      const base=split?["left","right"].map(side=>[side==="left"?"Left gap":"Right gap",
        num(w.pair[side].gap_m*1000,4)+" mm"]):[
        ["Right − left",num(state.roll.crosslevel_m[j]*1000,2)+" mm"],
        ["Wheelset roll",num(Math.abs(state.roll.wheel_rad[j])<.0000005?0:state.roll.wheel_rad[j]*1000,3)+" mrad"]]
      metrics([...base,
        ...["left","right"].map(side=>[side==="left"?"Left traction":"Right traction",num(w.pair[side].contact_N/1000,2)+" kN"])])
    }else metrics([["Rail input",num(state.rail_m[j]*1000,2)+" mm"],
      ["Wheel heave",num(state.wheel_m[j]*1000,2)+" mm"],
      ["Primary travel",num(suspension.travel(state,j,trial.geometry.pitch_m)*1000,2)+" mm"],
      ["Deck pitch",num(state.pitch_rad*1000,3)+" mrad"]])
  }
  if(trial.drive&&motorLens()){
    const j=driveIndex(),a=detail??trialFrame.axles[j],d=a.drive
    $("title").textContent="U"+(1+Math.floor(j/6))+" · axle "+(1+j%6)+" · "+(d.twist_rad===0?"free play":d.twist_rad>0?"drive flank":"coast flank")
    $("velocity").textContent=num(a.motor_rpm,1)+" rpm"
    $("effort").textContent=num(a.axle_Nm/1000,2)+" kN·m · "+num(detail?.seconds??trialFrame.seconds,5)+" s"
    $("motionReadout").dataset.state=a.axle_Nm<0?"brake":"drive"
    metrics([["Wheel speed",num(a.omega_rad_s*30/Math.PI,2)+" rpm"],
      ["Rotor vs rigid",num(d.delta_rpm,3)+" rpm"],["Shaft twist",num(d.twist_rad*1000,3)+" mrad"],
      ["Stored energy",num(d.stored_J,3)+" J"]])
  }
  if(trialFrame.vehicles&&$("lens").value==="draw"){
    const j=Number($("drawLink").value),force=trialFrame.vehicles.force_N[j]
    $("title").textContent="Link "+(j+1)+" · "+num(force/1000,1)+" kN · "+
      num(trialFrame.vehicles.stroke_m[j]*1000,1)+" mm"
  }
  if(trialFrame.air&&$("lens").value==="brake"){
    const j=Number($("airCar").value),a=trialFrame.air
    const psi=(a.cylinder_Pa[j]-brakes.design.atmosphere_Pa)/brakes.psi
    $("title").textContent="Car "+(j+1)+" · "+a.mode[j]+" · "+num(psi,2)+" psi · "+num(a.stroke_m[j]*1000,1)+" mm"
    $("velocity").textContent=num(trialFrame.vehicles.speed_mps[trial.air.taps[j].slot]/.44704,2)+" mph"
    $("effort").textContent=num(a.brake_N[j]/1000,2)+" kN · "+num(trialFrame.seconds,2)+" s"
    $("motionReadout").dataset.state="brake"
  }
  if(trialFrame.freight&&$("lens").value==="tread"){
    const j=wheelIndex(),w=trial.freight.axles[j],omega=trialFrame.freight.omega_rad_s[j]
    const v=trialFrame.vehicles.speed_mps[w.slot]
    $("title").textContent="Car "+(w.car+1)+" · axle "+(w.axle+1)+" · cutaway"
    $("velocity").textContent=omega===0?"Locked":num(omega*30/Math.PI,1)+" rpm"
    $("effort").textContent=num(v,2)+" m/s car · "+num(trialFrame.seconds,2)+" s"
    $("motionReadout").dataset.state=omega===0?"brake":"drive"
    metrics([["Rim speed",num(omega*trial.freight.radius_m,2)+" m/s"],
      ["Rail force",num(trialFrame.freight.rail_N[j]/1000,2)+" kN"],
      ["Shoe torque",num(trialFrame.freight.shoe_Nm[j])+" N·m"],
      ["Locked travel",num(trialFrame.freight.locked_m[j],2)+" m"]])
  }
  if(build)vehicles(model(),build)
  else moveVehicles()
  if(trialFrame.vehicles){
    const j=Number($("drawLink").value)
    const front=vehiclesOnRail[j].userData,rear=vehiclesOnRail[j+1].userData
    $("gearPositions").textContent="Nominal pulling faces along track · "+
      num(front.station-front.length,3)+" / "+num(rear.station,3)+" m"
  }
  if(follow||build||refit)cameraFit()
  else draw()
}
function setupTrial(keep,prepared){
  stop(true)
  const p=parameters(),m=model(),span=calc.work(engine,m,p).length
  route=pass.alignment(reversed)
  end=route.end
  $("station").min=span
  $("station").max=end
  $("station").disabled=$("close").disabled=false
  $("grade").parentElement.hidden=true
  $("scenarioType").textContent="FrankenSim · longitudinal contact"
  $("scenario").textContent="ET44AC · axle dynamics"
  $("mphCaption").textContent="Entry speed"
  $("mph").setAttribute("aria-label","Entry speed")
  for(const id of ["route","itinerary","inspect","shopNotes"])$(id).hidden=true
  $("lens").hidden=$("drive").hidden=$("motionReadout").hidden=false
  $("spec").replaceChildren(link(m.model,m.source.url),table(Object.entries(m.published)),
    link("Wabtec ET44AC",engine.source.url),table(Object.entries(engine.ratings)))
  // Keep the initial footprint on the corridor. When entering from the
  // arrival endpoint leave room in front for the rolling trial.
  const requested=origin
  origin=Math.min(end-500,Math.max(span,requested))
  $("trialLocation").textContent="Starting head · "+num(origin/1000,3)+" km"+
    (Math.abs(origin-requested)>.001?" · adjusted for train length and forward track":"")
  let frame=keep?Number($("timeStep").value):Math.round(3.2/.02)
  trial=bench.run(route,m,p,origin,prepared)
  if(trial.ride){
    $("scenarioType").textContent="FrankenSim · contact and suspension"
    if(!keep&&$("lens").value==="ride"){
      const t=suspension.event(trial.ride.units[0].axles[0],"min_s").min_s
      frame=Math.round(t/trial.frame_period_s)
    }
  }
  const limit=drawingLimit(m)
  $("wheelLens").hidden=$("inspectWheel").disabled=!trial.freight||!!limit
  $("inspectWheel").title=limit||"Expose the selected wheel and brake beam"
  if(limit&&$("lens").value==="tread")$("lens").value="freight"
  if(!keep&&trial.drive&&motorLens()){
    const t=trial.drive.axles[driveIndex()].first_change_s
    if(t!=null)frame=Math.ceil(t/trial.frame_period_s)
  }
  if(!keep&&trial.freight&&$("lens").value==="tread"){
    const w=trial.freight.axles[wheelIndex()]
    if(w.lock_s!==null)frame=Math.round((w.lock_s+(w.restart_s??trial.last_sample_s))/(2*trial.frame_period_s))
  }
  $("brakeLens").hidden=$("inspectBrake").disabled=!trial.air||!!limit
  $("inspectBrake").title=limit||"Follow this car’s piston and lever"
  if(limit&&$("lens").value==="brake")$("lens").value="freight"
  trial.requested_origin_m=requested
  trial.build_id=$("edition").dataset.build
  if(trial.edition!==$("edition").textContent)throw Error("Experiment and viewer editions differ")
  trial.edition_mode=relief.standalone?"standalone":"archive"
  $("saveTrace").download=["et44ac",trial.edition,coverage.toLowerCase(),trial.build_id.slice(0,12)].join("-")+".json"
  trial.profile_sha256={dem:relief.route.dem_sha256,layer:relief.route.layer_sha256}
  bench.ready()
  displayTrial(prepared?.view.frame??Math.min(frame,trial.frames.length-1),p,false,prepared?.detail)
  bench.comparisons()
  if(!keep&&trial.ride?.unilateral&&$("lens").value==="ride"&&!$("gapPeak").disabled)$("gapPeak").click()
}
$("flipTrial").onclick=()=>{
  origin=end-origin+Number($("station").min)
  reversed=!reversed
  setupTrial(true)
}
$("pickSite").onclick=()=>{
  switchView("pass")
  seek(origin)
}
$("inspectTruck").onclick=()=>{
  $("lens").value="gear"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
$("inspectRide").onclick=()=>{
  $("lens").value="ride"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
$("sectionView").onchange=()=>$("inspectRide").click()
$("inspectMesh").onclick=()=>{
  $("lens").value="mesh"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
$("inspectDrive").onclick=()=>{
  $("lens").value="motor"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
$("inspectWheel").onclick=()=>{
  $("lens").value="tread"
  $("lens").onchange()
}
$("inspectBrake").onclick=()=>{
  $("lens").value="brake"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
$("inspectLink").onclick=()=>{
  $("lens").value="draw"
  $("lens").onchange()
  stage.scrollIntoView({block:"nearest"})
}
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
  if(trialMode)return setupTrial(keep)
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
  $("lens").hidden=!loop||!fits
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
    "Nominal coupler span, three-axle truck wheelbase and weight from TSB R16E0102. Width, height and wheel diameter from The Diesel Shop. Configurations differ. Body panels are illustrative. Truck centers are estimated at "+num(locoGeometry.truck_centers_m,2)+" m from the CN 3048 photograph.":
    "Length basis · "+m.dimensions.length_basis+". The outline uses published extreme dimensions. Body details, wheels and fittings are illustrative."))
  const msg=!isLoco&&drawingLimit(m)
  if(msg){
    $("shopNotes").append(node("p",msg))
    if(loop) $("title").textContent=msg
  }
  $("spec").replaceChildren(link(m.model,m.source.url),table(Object.entries(m.published)),link("Wabtec ET44AC",engine.source.url),
    table(Object.entries(engine.ratings)),link("TSB dimensions",engine.pulling_source)," · ",link("Secondary dimensions",engine.envelope_source))
  if(fits) vehicles(m,p)
  else {clear(train);vehiclesOnRail=[]}
  if(!keep || rebuild || (loop && follow)||mountain) cameraFit()
  else draw()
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
  const entering=next==="axles"
  const inCorridor=view==="pass"
  if(entering){
    next="pass"
    if(!trialMode)origin=inCorridor?station():60889
  }
  if(trialMode)bench.clear()
  trialMode=entering
  trial=trialFrame=null
  $("unitLens").hidden=!trialMode
  if(!trialMode&&["draw","unit","brake","tread","ride","motor","mesh"].includes($("lens").value))$("lens").value="cab"
  for(const id of ["axleControls","tracePanel","trialEvidence"])$(id).hidden=!trialMode
  $("status").hidden=$("numbers").hidden=$("method").parentElement.hidden=
    $("efficiency").parentElement.hidden=trialMode
  $("axles").setAttribute("aria-pressed",trialMode)
  stop(true)
  camera.zoom=1
  stage.classList.remove("clean")
  $("lens").hidden=true
  $("dusk").hidden=!["loop","pass","link"].includes(next)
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
    if(!inCorridor)reversed=false
    follow=!!approach||trialMode
    $("close").setAttribute("aria-pressed",follow)
  }
  regionSeq++
  const map=next==="map", loop=next==="loop"
  for(const id of ["loop","pass","shop","map","history"]) $(id).setAttribute("aria-pressed",(!trialMode&&id===next)||(next==="link"&&id==="map"))
  $("studio").hidden=next==="history"
  $("stock").hidden=next!=="history"
  if (next==="history"){marks().catch(error);return}
  $("network").hidden=$("mapInfo").hidden=!map
  $("power").hidden=map
  $("shopNotes").hidden=next!=="shop"
  $("route").hidden=!loop
  ground.visible=loop
  if(loop)plantLoop()
  nationalTrack.visible=next==="link"
  area.visible=map
  train.visible=!map
  scene.background=new T.Color(map?0x102e33:next==="shop"?0x202831:0xc2d4d8)
  scene.fog=next==="pass"?new T.FogExp2(0xc1c9cb,.00108):next==="shop"?new T.Fog(0x202831,26,65):null
  if(map)$("runReport").hidden=true
  if(map){wide=true;query()}
  else update(false,approach)
}
for(const id of ["loop","shop","map","history"]) $(id).onclick=()=>switchView(id)
if(pass){
  $("pass").onclick=()=>switchView("pass")
  $("axles").hidden=false
  $("axles").onclick=()=>switchView("axles")
}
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
  grove.visible=!$("raw").checked&&!$("xray").checked
  if(trialMode)pass.refreshTerrain(station(),at(station()),trial.input.ride)
  else if(view==="pass")pass.refresh(station(),at(station()),trip?.k)
  draw()
}
$("xray").onchange=()=>{
  terrain.visible=!$("xray").checked
  grove.visible=!$("raw").checked&&!$("xray").checked
  if(view==="pass")pass.visible(true)
  draw()
}
for(const [i,id] of ["lower","upper"].entries()) $(id).onclick=()=>{
  seek(view==="pass"?route.cross[i]:route.path[route.cross[i]][0])
}
$("close").onclick=()=>{follow=!follow;$("close").setAttribute("aria-pressed",follow);cameraFit()}
$("lens").onchange=()=>{
  follow=$("lens").value!=="wide"
  $("close").setAttribute("aria-pressed",follow)
  if(trialMode){
    const retain=motorLens()?driveSample?.drive:$("lens").value==="ride"&&driveSample?.state
    if(!retain&&trip?.window)stop(true)
    displayTrial(Number($("timeStep").value),null,true,retain?driveSample:null)
  }
  else cameraFit()
}
$("reset").onclick=()=>{$("lens").value="wide";$("lens").onchange()}
$("labels").onclick=()=>stage.classList.toggle("clean")
$("dusk").onclick=()=>{
  const late=$("dusk").getAttribute("aria-pressed")!=="true"
  $("dusk").setAttribute("aria-pressed",late)
  $("dusk").title=late?"Switch to daylight":"Switch to dusk"
  draw()
}
document.addEventListener("keydown",e=>{
  if($("sheet").open||$("work").open||$("freight").open)return
  if(!e.repeat&&!e.altKey&&!e.metaKey&&!e.ctrlKey&&e.key.toLowerCase()==="h"&&
     !e.target.matches("input,textarea,select")&&view!=="history")$("labels").click()
})
screen3d.canvas.addEventListener("click",()=>stage.classList.remove("clean"))
$("full").onclick=()=>{if(document.fullscreenElement)document.exitFullscreen();else if(stage.requestFullscreen) stage.requestFullscreen();else stage.style.height=stage.style.height?"":"85vh"}
document.onfullscreenchange=()=>{
  $("full").title=document.fullscreenElement?"Exit fullscreen":"Expand"
  $("full").setAttribute("aria-label",$("full").title)
}
let lastTap=-1000
screen3d.canvas.addEventListener("pointerup",event=>{
  if(event.timeStamp-lastTap<300 && event.isPrimary)$("reset").click()
  lastTap=event.timeStamp
})
function resize(){
  const {clientWidth:w,clientHeight:h}=stage
  if(!w||!h)return
  if(trialMode&&trialFrame&&(trial?.drive||trial?.ride))bench.redraw(Number($("timeStep").value),driveSample)
  camera.aspect=w/h
  camera.updateProjectionMatrix()
  if(follow&&vehiclesOnRail.length&&view!=="shop"&&view!=="map")cameraFit()
  else draw()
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
  sheet.dispose()
  observer.disconnect()
  orbit.dispose()
  clear(scene)
  disposeStock()
  disposeCountry()
  for(const g of [terrainGeo,cube,ball])g.dispose()
  for(const m of materials.values())m.dispose()
  if(geoURL) URL.revokeObjectURL(geoURL)
  if(runURL) URL.revokeObjectURL(runURL)
  bench?.clear()
  bench?.disposeField()
  pass?.dispose()
  screen3d.dispose()
  stockPoses.dispose()
})
resize()
const preview=pass&&(location.hash==="#motion"||(relief.standalone&&!location.hash))
function distributedExample(){
  $("dipSide").value=$("patchSide").value="both"
  $("railK").value=$("railC").value="1"
  $("sectionView").value="pair"
  $("rideEnabled").checked=$("unilateral").checked=false
  bench.synthetic()
  $("driveEnabled").checked=false
  $("resolveWheels").checked=false
  $("airEnabled").checked=false
  for(const [id,val] of Object.entries({engines:3,cars:18,mph:18,load:80,rolling:2,
    model:"28600-gallon-crude-oil-tank-car",effortStep:1,friction:.34,lowRail:.09,
    freePlay:12,stiffness:1,loading:0,sequence:"cycle",powerDelay:1,lens:"cab"}))$(id).value=val
  for(const [id,n] of [["midUnits",1],["rearUnits",1],["afterCar",9]]){
    $(id).replaceChildren(new Option(String(n),n))
  }
  $("individualCars").checked=$("slipControl").checked=true
  $("showUnit").replaceChildren(new Option("Unit 1",0))
  reversed=false
  origin=60889
}
function airExample(){
  distributedExample()
  $("airEnabled").checked=true
  $("airRelease").checked=false
  $("airCut").replaceChildren(new Option("None",0))
  $("airCar").replaceChildren(new Option("Car 1",0))
  for(const [id,val] of Object.entries({airDrop:15,effortStep:0,sequence:"steady",powerDelay:0,lens:"brake"}))$(id).value=val
}
function gearedExample(){
  distributedExample()
  $("driveEnabled").checked=true
  for(const [id,val] of Object.entries({engines:1,cars:6,load:35,sequence:"reverse",powerDelay:0,
    clearance:".6",shaft:12,shaftDamping:24,drivePick:1,lens:"motor"}))$(id).value=val
}
function suspensionExample(split=false,separation=false){
  gearedExample()
  $("rideEnabled").checked=true
  for(const [id,val] of Object.entries({ridePick:1,rideDepth:5,rideLength:1.2,rideDamping:1,
    sequence:"steady",lens:"ride"}))$(id).value=val
  if(split){
    $("dipSide").value="right"
    $("patchSide").value="left"
    $("rideDepth").value=separation?"10":"8"
    $("rideLength").value="0.6"
    $("unilateral").checked=separation
    if(separation)$("mph").value=45
  }
}
function slideExample(){
  airExample()
  $("resolveWheels").checked=true
  for(const [id,val] of Object.entries({engines:1,cars:6,load:35,lowRail:.004,
    wheelPick:0,wheelInertia:220,lens:"tread"}))$(id).value=val
}
for(const id of ["demoRide","demoTwist","demoSeparation"])$(id).onclick=()=>{
  suspensionExample(id!=="demoRide",id==="demoSeparation")
  follow=true
  $("close").setAttribute("aria-pressed",true)
  bench.resetAssumptions()
  setupTrial(false)
  stage.scrollIntoView({block:"nearest"})
}
$("demoDrive").onclick=()=>{
  gearedExample()
  follow=true
  $("close").setAttribute("aria-pressed",true)
  bench.resetAssumptions()
  setupTrial(false)
}
$("demoSlide").onclick=()=>{
  slideExample()
  follow=true
  $("close").setAttribute("aria-pressed",true)
  bench.resetAssumptions()
  setupTrial(false)
}
$("demoAir").onclick=()=>{
  airExample()
  follow=true
  $("close").setAttribute("aria-pressed",true)
  bench.resetAssumptions()
  setupTrial(false)
}
$("demoPower").onclick=()=>{
  distributedExample()
  follow=true
  $("close").setAttribute("aria-pressed",true)
  bench.resetAssumptions()
  setupTrial(false)
}
$("individualCars").checked=location.hash==="#coupled"
if(pass&&location.hash==="#distributed")distributedExample()
if(pass&&location.hash==="#brakes")airExample()
if(pass&&location.hash==="#slide")slideExample()
if(pass&&location.hash==="#suspension")suspensionExample()
if(pass&&location.hash==="#crosslevel")suspensionExample(true)
if(pass&&location.hash==="#separation")suspensionExample(true,true)
if(pass&&location.hash==="#geared")gearedExample()
if(preview){
  $("mode").value="call"
  $("mph").value=45
  $("rate").value=20
}
switchView(pass&&(location.hash==="#axles"||$("individualCars").checked)?"axles":pass&&(preview||location.hash==="#mojave")?"pass":"loop",preview)
