// A fixed post at the end of the last section. All four views use the
// same native train, the same cursor and the same longitudinal coordinates.
import * as T from "three"
import {OrbitControls} from "rail-orbit"
import {inspectionVehicle,shared} from "./iron.js"
import {landscapeMaterial} from "./country.js"
import {display} from "./render.js"
import {REAL} from "./land.js"
import {marks,placeConsist} from "./sheet_stock_scene.js"
import {PLACES,shortline} from "./shortline.js"
import {CLEAR,SIDING,limit,wires,yard} from "./yards.js"
import rolling from "./sheet_stock.js"
import davis from "../../crates/frr-gen/cards/davis-sl1-v1.toml"
import effort from "../../crates/frr-gen/cards/tedb-sl1-v1.toml"
import replay from "./through_timeline.js"

const performance=rolling.cards(davis,effort)
const vec=(x,y,z)=>new T.Vector3(x,y,z)
export function formation(route){return replay.stock(route,performance)}
export function limitScene(stage,engine,onError){
  const camera=new T.PerspectiveCamera(34,1,.095,60000),scene=new T.Scene()
  // What is drawn is seen from here: the camera the viewer moves, kept out of the ground.
  const lookout=new T.PerspectiveCamera()
  camera.layers.enable(REAL)
  const direction=new T.Group(),pool=new Map()
  scene.add(direction)
  const screen=display(stage,scene,lookout,onError,{before(){
    lookout.copy(camera)
    land.prepare(lookout.position,orbit.target)
    lookout.lookAt(orbit.target)
    lookout.updateMatrixWorld()
  }}),{canvas,present}=screen,gauge=engine.gauge_m
  const yards=Object.entries(PLACES).map(([id,at])=>({at,clear:CLEAR,siding:SIDING,build(){
    const all=yard(Number(id),gauge)
    wires(all)
    return all
  }}))
  const land=shortline({scene,gauge,retire:screen.retire,redraw:()=>selected&&present(),yards})
  limit(scene,gauge,"LIMIT")
  marks(scene,gauge)
  canvas.setAttribute("aria-label","Destination limit. Drag to orbit. Pinch or scroll to zoom. Double tap to reset.")
  const orbit=new OrbitControls(camera,canvas)
  Object.assign(orbit,{minDistance:1.7,maxDistance:850,maxPolarAngle:Math.PI*.503,enableDamping:false})
  let selected,closed=false,manual=false,adjusting=false,width=0,height=0
  let tap
  function aim(){
    if(!selected||closed)return
    const {sign,x,lens,v}=selected
    const truck=lens==="truck",fixed=lens==="fixed",a=Math.max(.2,camera.aspect)
    const angle=Math.tan(camera.fov*Math.PI/360)
    const overview=lens==="whole"
    const distance=overview?Math.max(80,selected.route.length*.00059/(angle*a)+19):
      fixed?Math.max(24,11.8/(angle*a)+6):
      truck?Math.max(5.8,(v.locomotive?2.9:2.35)/(angle*a)+1.5):
        Math.max(20,v.length*.00053/(angle*a)+4)
    const target=vec(x,truck ? .82:fixed?2.32:2.15,0)
    const delta=overview?vec(.18*sign,1.27,1):fixed?vec(.94*sign,.212,1):
      truck?vec(.27*sign,.084,1):vec(.61*sign,.395,1)
    adjusting=true
    orbit.target.copy(target)
    camera.position.copy(target).add(delta.setLength(distance))
    orbit.update()
    manual=adjusting=false
    present()
  }
  function change(){
    if(adjusting||closed||!selected)return
    manual=true
    present()
  }
  orbit.addEventListener("change",change)
  function resize(){
    if(closed||!stage.clientWidth||!stage.clientHeight)return false
    if(stage.clientWidth===width&&stage.clientHeight===height)return false
    width=stage.clientWidth
    height=stage.clientHeight
    camera.aspect=width/height
    camera.updateProjectionMatrix()
    return true
  }
  const observer=new ResizeObserver(()=>{
    if(resize()&&selected){
      if(manual)present()
      else aim()
    }
  })
  observer.observe(stage)
  function touch(e){
    if(e.pointerType!=="touch"||!e.isPrimary){tap=null;return}
    if(tap&&e.timeStamp-tap.timeStamp<340&&Math.hypot(e.clientX-tap.clientX,e.clientY-tap.clientY)<24){
      aim()
      tap=null
    }else tap=e
  }
  canvas.addEventListener("dblclick",aim)
  canvas.addEventListener("pointerup",touch)
  function getVehicle(v){
    const key=(v.locomotive?"L":"C")+v.id
    if(pool.has(key))return pool.get(key)
    const body=inspectionVehicle(v,engine)
    direction.add(body)
    pool.set(key,body)
    return body
  }
  function paint(route,stock,p,index,lens){
    if(closed)return
    const backward=route.t.id===2||route.s.to===3
    // The incoming train is 232 m long. At the first frame its last car
    // can still be more than 250 m from the post. Keep every body present
    // in the focus frame, then translate that frame to the measured post.
    const {focus:v,sign,count,center}=placeConsist({cars:stock.cars,motion:{advance:BigInt(p.advance)}},
      {train:Number(backward),index,lens:"whole",visible:true},direction,getVehicle)
    direction.position.x=sign*(Number(center)-route.distance)/1000
    const x=lens==="fixed"?0:lens==="whole"?sign*(p.nose-route.length/2)/1000:
      sign*(p.nose-v.offset-(lens==="truck"?v.pivot:v.length/2))/1000
    const post=PLACES[route.s.to],nose=post+sign*p.nose/1000
    land.stand(post,nose-sign*route.length/1000,nose)
    const previous=selected
    selected={route,index,lens,sign,x,v}
    Object.assign(canvas.dataset,{train:route.t.id,chain:route.distance,advance:p.advance,bodies:count,
      focus:(v.locomotive?"L":"C")+v.id,lens,passed:p.passed,axles:p.axles,center:x,
      terminal:route.s.to,vehicleOrigin:direction.position.x})
    const fit=resize()
    if(!previous||previous.route!==route||previous.index!==index||previous.lens!==lens||fit&&!manual)aim()
    else{
      const dx=x-previous.x
      orbit.target.x+=dx
      camera.position.x+=dx
      present()
    }
  }
  function dispose(){
    if(closed)return
    closed=true
    land.close()
    observer.disconnect()
    orbit.removeEventListener("change",change)
    orbit.dispose()
    canvas.removeEventListener("dblclick",aim)
    canvas.removeEventListener("pointerup",touch)
    const used=new Set()
    scene.traverse(o=>{
      if(o.isInstancedMesh)used.add(o)
      if(o.geometry&&!shared(o.geometry))used.add(o.geometry)
      if(o.material&&!shared(o.material)&&!landscapeMaterial(o.material)){
        used.add(o.material)
        if(o.material.map)used.add(o.material.map)
      }
      if(o.isLight&&o.shadow)used.add(o.shadow)
    })
    for(const thing of used)screen.retire(thing)
    screen.dispose()
    canvas.remove()
  }
  return {paint,reset:aim,dispose}
}
