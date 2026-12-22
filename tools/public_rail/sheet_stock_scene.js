// A straight inspection track fixed to a selected vehicle. The route event
// stream determines chainage. The studio mesh is an illustrative shell.
import * as T from "three"
import {OrbitControls} from "rail-orbit"
import {display} from "./render.js"
import {inspectionVehicle,shared} from "./iron.js"
import {landscapeMaterial,rails,timbering,sleeper,spikeHeads} from "./country.js"

const vec=(x,y,z)=>new T.Vector3(x,y,z)
function yard(scene,gauge){
  const bed=new T.Group(),cube=new T.BoxGeometry()
  const along=vec(1,0,0)
  rails(scene,[-255,255].map(x=>[vec(x,0,0),along]),gauge)
  // Same rail, timber, fastener and tie pitch as the adjacent equipment shop.
  const pitch=.62,n=820,side=(gauge+.074)/2
  const ties=new T.InstancedMesh(sleeper(),timbering,n)
  const plates=new T.InstancedMesh(cube,new T.MeshStandardMaterial({color:0x776352,roughness:.8}),n*2)
  const transform=new T.Matrix4()
  const frame=(x,y,z,w,h,d)=>transform.makeScale(w,h,d).setPosition(x,y,z)
  for(let i=0;i<n;i++){
    const x=(i-n/2)*pitch
    ties.setMatrixAt(i,frame(x,-.245,0,.23,.16,2.6))
    for(let j=0;j<2;j++)plates.setMatrixAt(2*i+j,frame(x,-.157,(2*j-1)*side,.202,.016,.34))
  }
  ties.receiveShadow=plates.receiveShadow=true
  const spikes=spikeHeads(plates,0,n*2)
  bed.add(ties,plates,spikes)

  const c=document.createElement("canvas")
  c.width=c.height=512
  const ctx=c.getContext("2d")
  let seed=7342
  const noise=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  ctx.fillStyle="#655f55"
  ctx.fillRect(0,0,512,512)
  for(let i=0;i<18000;i++){
    const k=Math.floor(70+75*noise())
    const x=noise()*512,y=noise()*512,r=noise()*3+1
    ctx.fillStyle="rgb("+k+","+(k-3)+","+(k-10)+")"
    ctx.beginPath()
    ctx.moveTo(x-r,y)
    ctx.lineTo(x,y+r*.86)
    ctx.lineTo(x+r*.8,y-r*.56)
    ctx.lineTo(x-r*.33,y-r*.97)
    ctx.fill()
  }
  const ballast=new T.CanvasTexture(c)
  ballast.colorSpace=T.SRGBColorSpace
  ballast.wrapS=ballast.wrapT=T.RepeatWrapping
  ballast.repeat.set(512/(pitch*8),1)
  ballast.anisotropy=8
  const strip=new T.Mesh(new T.BoxGeometry(512,.15,4.55),new T.MeshStandardMaterial({map:ballast,roughness:1}))
  strip.position.y=-.4
  strip.receiveShadow=true
  // A virtual measuring deck. Marks move with the rail at the replay speed,
  // never with the orbiting camera. The longer white marks are five metres apart.
  const concrete=document.createElement("canvas")
  concrete.width=concrete.height=1024
  const paint=concrete.getContext("2d")
  paint.fillStyle="#424d52"
  paint.fillRect(0,0,1024,1024)
  for(let i=0;i<65000;i++){
    paint.fillStyle=noise()>.5?"#27343739":"#91a2a824"
    paint.fillRect(noise()*1024,noise()*1024,2+noise()*4,1+noise()*2)
  }
  for(let i=0;i<1024;i+=256){
    paint.fillStyle="#16282f95"
    paint.fillRect(i,0,2,1024)
    paint.fillRect(0,i,1024,2)
    paint.fillStyle="#c2cdd03d"
    paint.fillRect(i+2,0,1,1024)
    paint.fillRect(0,i+2,1024,1)
  }
  const road=new T.CanvasTexture(concrete)
  road.colorSpace=T.SRGBColorSpace
  road.wrapS=road.wrapT=T.RepeatWrapping
  road.repeat.set(200,200)
  road.anisotropy=8
  const floor=new T.Mesh(new T.PlaneGeometry(4000,4000),new T.MeshStandardMaterial({map:road,roughness:.93}))
  floor.rotation.x=-Math.PI/2
  floor.position.y=-.47
  floor.receiveShadow=true
  const marks=new T.Group()
  const ticks=new T.InstancedMesh(cube,new T.MeshStandardMaterial({color:0xb5c5cb}),2*520)
  const edge=new T.InstancedMesh(cube,new T.MeshStandardMaterial({color:0xf8ba4d}),2)
  for(let i=0;i<2;i++){
    const z=2*i-1
    edge.setMatrixAt(i,frame(0,-.463,z*2.48,530,.008,.075))
    for(let j=-260;j<260;j++){
      const long=j%5===0
      ticks.setMatrixAt(520*i+j+260,frame(j,-.46,z*(long?2.96:2.79),long ? .08 : .04,.01,long ? .66 : .32))
    }
  }
  marks.add(ticks,edge)
  scene.add(floor,strip,bed,marks)
  return (center,sign)=>{
    bed.position.x=-sign*Number(center%620n)/1000
    strip.position.x=-sign*Number(center%4960n)/1000
    marks.position.x=-sign*Number(center%5000n)/1000
    floor.position.x=marks.position.x
  }
}

function lights(scene){
  scene.background=new T.Color(0xa6bbc5)
  scene.fog=new T.Fog(0xa6bbc5,260,970)
  const sun=new T.DirectionalLight(0xffedcd,3.25)
  sun.position.set(17,29,16)
  sun.castShadow=true
  Object.assign(sun.shadow.camera,{left:-24,right:24,bottom:-19,top:19,near:.5,far:110})
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.mapSize.set(2048,2048)
  sun.shadow.bias=-.0002
  sun.shadow.normalBias=.014
  const fill=new T.DirectionalLight(0xabcfff,1.7)
  fill.position.set(-13,6,-22)
  const inspection=new T.DirectionalLight(0xfff2de,1.53)
  inspection.position.set(-7,2,9)
  scene.add(sun,sun.target,fill,inspection,new T.HemisphereLight(0xe5f2ff,0xc8ac8c,1.9))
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
function crossing(group){
  // The renderer collects visible mesh leaves into a single frame. Keep
  // each mesh a sibling so the scene importer sees each exactly once.
  const post=new T.Group()
  const beam=new T.Mesh(new T.BoxGeometry(.12,.055,4.2),new T.MeshBasicMaterial({color:0xf8c658}))
  post.position.y=-.07
  const mast=new T.Mesh(new T.BoxGeometry(.082,2.3,.082),new T.MeshStandardMaterial({color:0xffbd39}))
  mast.position.set(0,.68,2.04)
  const sign=new T.Mesh(new T.BoxGeometry(.45,.32,.064),new T.MeshBasicMaterial({color:0xffe38b}))
  sign.position.set(0,1.92,2.04)
  post.add(beam,mast,sign)
  group.add(post)
  return post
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
  const camera=new T.PerspectiveCamera(34,1,.12,1200),scene=new T.Scene()
  const screen=display(stage,scene,camera,onError)
  const canvas=screen.canvas
  canvas.setAttribute("aria-label","Shortline vehicle inspection. Drag to orbit, pinch or scroll to zoom. Double tap to reset.")
  const orbit=new OrbitControls(camera,canvas)
  orbit.minDistance=1.3
  orbit.maxDistance=740
  orbit.maxPolarAngle=Math.PI*.51
  orbit.enableDamping=false
  const direction=new T.Group(),indicators=new T.Group()
  scene.add(direction,indicators)
  lights(scene)
  const translate=yard(scene,engine.gauge_m),pool=new Map(),bounds=new Map(),posts=[]
  let state,j,selected,lens,envelope,viewTrack,ready=false,closed=false
  let changed=false,w=0,h=0,adjusting=false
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
    screen.present()
  }
  function resize(){
    if(closed||!stage.clientWidth||!stage.clientHeight)return
    const a=stage.clientWidth,b=stage.clientHeight
    if(Math.abs(w-a)<2&&Math.abs(h-b)<2)return
    w=a;h=b
    camera.aspect=w/h
    camera.updateProjectionMatrix()
    if(!changed)reset()
    else screen.present()
  }
  function move(){
    if(adjusting||!ready||closed)return
    changed=true
    screen.present()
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
    translate(center,sign)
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
      const post=posts[i]??=crossing(indicators)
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
    else screen.present()
  }
  function dispose(){
    if(closed)return
    closed=true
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
