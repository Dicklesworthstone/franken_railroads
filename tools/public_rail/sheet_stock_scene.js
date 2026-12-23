// A straight inspection track fixed to a selected vehicle. The route event
// stream determines chainage. The studio mesh is an illustrative shell.
import * as T from "three"
import {OrbitControls} from "rail-orbit"
import {display} from "./render.js"
import {inspectionVehicle,shared} from "./iron.js"
import {landscapeMaterial} from "./country.js"
import {REAL} from "./land.js"
import {LENGTH,shortline} from "./shortline.js"
import {limit} from "./yards.js"

const vec=(x,y,z)=>new T.Vector3(x,y,z)
/**
 * Marks for measuring: paint on the outside of both rails every metre, a broader band every five, and a white
 * survey stake beside the ballast there. They're set out from the west yard, like the chainage.
 */
export function marks(scene,gauge){
  const n=520,group=new T.Group(),white=new T.MeshStandardMaterial({color:0xe9e6dc,roughness:.7}),wood=new T.MeshStandardMaterial({color:0x9a7a52,roughness:.9})
  const paint=new T.InstancedMesh(new T.BoxGeometry(1,.076,.004),white,2*n),tops=new T.InstancedMesh(new T.BoxGeometry(.05,.16,.022),white,2*(n/5)),stakes=new T.InstancedMesh(new T.BoxGeometry(.048,.62,.02),wood,2*(n/5))
  const m=new T.Matrix4(),web=gauge/2+.0373+.0102
  for(let i=0;i<n;i++)for(const side of [0,1]){
    const x=i-n/2,z=2*side-1,long=x%5===0
    paint.setMatrixAt(2*i+side,m.makeScale(long ? .13 : .034,1,1).setPosition(x,-.094,z*web))
    if(!long)continue
    const k=2*Math.floor(i/5)+side
    stakes.setMatrixAt(k,m.makeTranslation(x,-.62,z*3.45))
    tops.setMatrixAt(k,m.makeTranslation(x,-.38,z*3.45))
  }
  stakes.castShadow=tops.castShadow=true
  group.add(paint,tops,stakes)
  scene.add(group)
  return group
}

function cage(group,points,length,color){
  const mesh=new T.LineSegments(new T.EdgesGeometry(new T.BoxGeometry(1,1,1)),
    new T.LineBasicMaterial({color,transparent:true,opacity:.95,depthTest:false}))
  const low=points[0][1],high=points[2][1],width=points[1][0]-points[0][0]
  mesh.position.y=(high+low)/2000
  mesh.scale.set(length,(high-low)/1000,width/1000)
  mesh.renderOrder=5
  group.add(mesh)
  return mesh
}
/** The posts at section ends: one is built, and the rest are the same one again. */
function crossings(group,gauge){
  let first=null
  return ()=>{
    const post=first?first.clone():new T.Group()
    if(!first)limit(first=post,gauge,"SECTION")
    group.add(post)
    return post
  }
}

// Keep the pose in the same local frame as the observer. Positive x is
// forward in the train frame. Rotate that frame once for westbound travel.
export function placeConsist(s,choice,direction,getVehicle){
  const {train,index,lens,visible}=choice
  const focus=s.cars[index].vehicle,stationary=lens==="passage"
  const center=stationary?choice.post.at:s.motion.advance-BigInt(focus.offset+focus.length/2)
  const offset=Number(s.motion.advance-center)
  direction.rotation.y=train?Math.PI:0
  for(const body of direction.children)body.visible=false
  let count=0
  for(const [i,{vehicle:v}] of s.cars.entries()){
    if(lens==="profile"&&i!==index)continue
    if(stationary?Math.abs(offset-v.offset-v.length/2)>245000:lens!=="whole"&&Math.abs(i-index)>2)continue
    const body=getVehicle(v)
    body.visible=true
    body.position.x=(offset-v.offset-v.length/2)/1000
    body.shell.visible=visible
    for(const truck of body.trucks)for(const wheel of truck.wheels){
      wheel.rotation.z=-Number(s.motion.advance)/1000/wheel.radius
    }
    count++
  }
  return {focus,center,offset,sign:train?-1:1,count}
}

export function stockScene(stage,engine,onError){
  const camera=new T.PerspectiveCamera(34,1,.12,60000),scene=new T.Scene()
  // What is drawn is seen from here: the camera the viewer moves, kept out of the ground.
  const lookout=new T.PerspectiveCamera()
  camera.layers.enable(REAL)
  const screen=display(stage,scene,lookout,onError,{before(){
    lookout.copy(camera)
    land.prepare(lookout.position,orbit.target)
    lookout.lookAt(orbit.target)
    lookout.updateMatrixWorld()
  }})
  const canvas=screen.canvas
  canvas.setAttribute("aria-label","Shortline vehicle inspection. Drag to orbit, pinch or scroll to zoom. Double tap to reset.")
  const orbit=new OrbitControls(camera,canvas)
  orbit.minDistance=1.3
  orbit.maxDistance=740
  orbit.maxPolarAngle=Math.PI*.51
  orbit.enableDamping=false
  const direction=new T.Group(),indicators=new T.Group()
  scene.add(direction,indicators)
  const land=shortline({scene,gauge:engine.gauge_m,retire:screen.retire,redraw:()=>ready&&present()})
  const measure=marks(scene,engine.gauge_m),pool=new Map(),bounds=new Map(),posts=[],crossing=crossings(indicators,engine.gauge_m)
  let state,j,selected,lens,envelope,viewTrack,ready=false,closed=false
  let changed=false,w=0,h=0,adjusting=false
  const present=screen.present
  function reset(){
    if(!ready||closed)return
    const sign=j?-1:1,car=state.cars[selected].vehicle
    const wide=lens==="whole",running=lens==="truck",plate=lens==="profile",post=lens==="passage"
    const size=wide?state.stock.distance*.001:car.length*.001
    const tan=Math.tan(camera.fov*Math.PI/360),width=tan*camera.aspect
    const fit=post?Math.max(13,7.4/width+4):wide?size*(.53/width+.15):
      running?Math.max(5.1,(car.locomotive?2.85:2.35)/width+1.45):
      plate?Math.max(3.18/tan,2.52/width):Math.max(18.2,size*.54/width+4.35)
    const x=post?0:running?sign*(car.length/2-car.pivot)/1000:
      wide?sign*((car.offset+car.length/2)-state.stock.distance/2)/1000:plate?sign*size/2:sign*1.34
    const target=vec(x,running ? .77 : plate?2.6:1.94,0)
    const delta=post?vec(.56*sign,.118,1):running?vec(.27*sign,.076,1):wide?vec(.28*sign,.59,1):
      plate?vec(sign,0,0):vec(.61*sign,.343,1)
    delta.setLength(fit)
    adjusting=true
    orbit.target.copy(target)
    camera.position.copy(target).add(delta)
    orbit.update()
    adjusting=false
    changed=false
    present()
  }
  function resize(){
    if(closed||!stage.clientWidth||!stage.clientHeight)return
    const a=stage.clientWidth,b=stage.clientHeight
    if(Math.abs(w-a)<2&&Math.abs(h-b)<2)return
    w=a;h=b
    camera.aspect=w/h
    camera.updateProjectionMatrix()
    if(!changed)reset()
    else present()
  }
  function move(){
    if(adjusting||!ready||closed)return
    changed=true
    present()
  }
  orbit.addEventListener("change",move)
  const observer=new ResizeObserver(resize)
  observer.observe(stage)
  let lastTap=null
  function touch(e){
    if(e.pointerType!=="touch"||!e.isPrimary){lastTap=null;return}
    if(lastTap&&e.timeStamp-lastTap.timeStamp<340&&Math.hypot(e.clientX-lastTap.clientX,e.clientY-lastTap.clientY)<24){
      reset()
      lastTap=null
    }else lastTap=e
  }
  canvas.addEventListener("dblclick",reset)
  canvas.addEventListener("pointerup",touch)
  function getVehicle(v){
    const id=(v.locomotive?"L":"C")+v.id
    if(pool.has(id))return pool.get(id)
    const body=inspectionVehicle(v,engine)
    body.userData.ref=id
    direction.add(body)
    pool.set(id,body)
    return body
  }
  function paint(s,track,choice){
    const cameraChange=!ready||j!==choice.train||lens!==choice.lens||lens!=="passage"&&selected!==choice.index||
      (lens==="whole"&&state.stock!==s.stock)
    state=s
    viewTrack=track
    ;({train:j,index:selected,lens,envelope}=choice)
    const {focus,center,offset,sign,count}=placeConsist(s,choice,direction,getVehicle)
    const along=Number(center)/1000,whole=lens==="whole"||lens==="passage"
    // Westbound trains count from the other yard.
    const stand=train=>sign>0?train:LENGTH-train
    const near=whole?s.cars:s.cars.slice(Math.max(0,selected-2),selected+3)
    const front=(Number(s.motion.advance)-near[0].vehicle.offset)/1000,last=near.at(-1).vehicle
    const back=(Number(s.motion.advance)-last.offset-last.length)/1000
    land.stand(stand(along),stand(back),stand(front))
    measure.position.x=-(((stand(along)%5)+5)%5)
    for(const group of bounds.values())group.visible=false
    if(envelope||lens==="profile"){
      const section=lens==="profile",key=focus.type+(section?"-section":"-full")
      if(!bounds.has(key)){
        const group=new T.Group()
        cage(group,focus.outline,section ? .01 : focus.length/1000,0x72ffdc)
        cage(group,focus.free,.01,0xffc261)
        scene.add(group)
        bounds.set(key,group)
      }
      const group=bounds.get(key)
      group.position.x=sign*(section?focus.length/2:offset-focus.offset-focus.length/2)/1000
      group.visible=Math.abs(group.position.x)<245
    }
    const boundaries=[...viewTrack.route.map(s=>s.start),viewTrack.distance]
    for(const [i,x] of boundaries.entries()){
      const post=posts[i]??=crossing()
      post.position.x=sign*Number(x-center)/1000
      post.visible=Math.abs(post.position.x)<250
    }
    for(let i=boundaries.length;i<posts.length;i++)posts[i].visible=false
    canvas.dataset.focus=(focus.locomotive?"L":"C")+focus.id
    canvas.dataset.chain=String(center)
    canvas.dataset.advance=String(s.motion.advance)
    canvas.dataset.bodies=String(count)
    canvas.dataset.lens=lens
    canvas.dataset.axles=focus.axles.join(",")
    ready=true
    resize()
    if(cameraChange)reset()
    else present()
  }
  function dispose(){
    if(closed)return
    closed=true
    land.close()
    observer.disconnect()
    orbit.removeEventListener("change",move)
    orbit.dispose()
    canvas.removeEventListener("dblclick",reset)
    canvas.removeEventListener("pointerup",touch)
    const owned=new Set()
    scene.traverse(o=>{
      if(o.isInstancedMesh)owned.add(o)
      if(o.geometry&&!shared(o.geometry))owned.add(o.geometry)
      if(o.material&&!shared(o.material)&&!landscapeMaterial(o.material)){
        owned.add(o.material)
        if(o.material.map)owned.add(o.material.map)
      }
      if(o.isLight&&o.shadow)owned.add(o.shadow)
    })
    for(const r of owned)screen.retire(r)
    screen.dispose()
    canvas.remove()
  }
  return {paint,reset,dispose}
}
