// An illustrative tangent at the terminal limit. Only gauge, rolling
// stock, head displacement and the marked post enter the measurement.
import * as T from "three"
import {rails,timbering,sleeper,spikeHeads} from "./country.js"
import {premises,loader} from "./through_industry.js"
import {countryside} from "./through_valley.js"
const vec=(x,y,z)=>new T.Vector3(x,y,z)
function canvas(w,h=w){
  const c=document.createElement("canvas")
  c.width=w
  c.height=h
  return c.getContext("2d")
}
function texture(ctx,x=1,y=1){
  const t=new T.CanvasTexture(ctx.canvas)
  t.colorSpace=T.SRGBColorSpace
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.repeat.set(x,y)
  t.anisotropy=8
  return t
}
function earth(dice,stone,x,y){
  const ctx=canvas(512)
  ctx.fillStyle=stone?"#534d47":"#837962"
  ctx.fillRect(0,0,512,512)
  for(let i=0;i<26500;i++){
    const cx=dice()*512,cy=dice()*512,r=2+dice()*4
    const c=stone?72+dice()*86:84+dice()*36
    ctx.fillStyle="rgb("+c+","+(c-(stone?7:3))+","+(c-(stone?12:28))+")"
    ctx.beginPath()
    ctx.moveTo(cx-r,cy)
    ctx.lineTo(cx,cy+r*.7)
    ctx.lineTo(cx+r*.73,cy-r*.44)
    ctx.lineTo(cx-r*.23,cy-r*.94)
    ctx.fill()
    ctx.fillStyle=stone?"#1e1d2254":"#3e38271b"
    ctx.fillRect(cx,cy,r,r/2)
  }
  return new T.MeshStandardMaterial({map:texture(ctx,x,y),roughness:1})
}
function tracks(scene,gauge,dice){
  const cube=new T.BoxGeometry(),steel=new T.MeshStandardMaterial({color:0x785f49,roughness:.86})
  const rock=earth(dice,true,146,1)
  const count=1180,pitch=.62,len=count*pitch,side=(gauge+.074)/2
  for(const z of [0,-7]){
    rails(scene,[-len/2,len/2].map(x=>[vec(x,0,z),vec(1,0,0)]),gauge)
    const bed=new T.Mesh(new T.BoxGeometry(len,.44,4.45),rock)
    bed.position.set(0,-.52,z)
    bed.receiveShadow=true
    scene.add(bed)
    for(const sign of [-1,1]){
      const ridge=new T.Mesh(new T.BoxGeometry(len,.17,1.04),rock)
      ridge.rotation.x=sign*.45
      ridge.position.set(0,-.6,z+sign*2.6)
      ridge.receiveShadow=true
      scene.add(ridge)
    }
    const ties=new T.InstancedMesh(sleeper(),timbering,count)
    const plates=new T.InstancedMesh(cube,steel,2*count)
    const matrix=new T.Matrix4()
    for(let i=0;i<count;i++){
      const x=(i-count/2)*pitch
      ties.setMatrixAt(i,matrix.makeScale(.229,.16,2.61).setPosition(x,-.245,z))
      for(const j of [0,1])plates.setMatrixAt(i*2+j,
        matrix.makeScale(.202,.016,.34).setPosition(x,-.157,z+(2*j-1)*side))
    }
    ties.receiveShadow=plates.receiveShadow=true
    scene.add(ties,plates)
    if(!z)scene.add(spikeHeads(plates,count-296,count+296))
  }
  const surface=new T.PlaneGeometry(2200,2200,384,384)
  const tint=[],pos=surface.getAttribute("position")
  for(let i=0;i<pos.count;i++){
    const x=pos.getX(i),z=-pos.getY(i)
    const l=.68+.17*Math.sin(x*.29+z*.18)+.13*Math.cos(z*.51+x*.127)+.22*dice()
    const shade=Math.min(1,Math.abs(z+3.5)*.073)
    tint.push(l*(1-.24*shade),l*.96,l*.93)
  }
  surface.setAttribute("color",new T.Float32BufferAttribute(tint,3))
  const base=earth(dice,false,174,174)
  base.vertexColors=true
  const floor=new T.Mesh(surface,base)
  floor.rotation.x=-Math.PI/2
  floor.position.y=-.73
  floor.receiveShadow=true
  scene.add(floor)
}
// Use instances for cladding, utility lines, catwalks, posts and grass.
function parts(scene){
  const items=new Map()
  const up=vec(0,1,0)
  const shapes={box:new T.BoxGeometry(),pipe:new T.CylinderGeometry(1,1,1,16),
    drum:new T.CylinderGeometry(1,1,1,48),cap:new T.CylinderGeometry(.11,1,1,48),
    rock:new T.DodecahedronGeometry(),leaf:new T.IcosahedronGeometry(1)}
  function add(kind,color,x,y,z,w,h,d,q=new T.Quaternion()){
    if(!items.has(kind))items.set(kind,[])
    items.get(kind).push([new T.Matrix4().compose(vec(x,y,z),q,vec(w,h,d)),new T.Color(color)])
  }
  function beam(color,r,a,b){
    const dir=b.clone().sub(a),length=dir.length()
    const centre=a.clone().lerp(b,.5)
    add("pipe",color,centre.x,centre.y,centre.z,r,length,r,new T.Quaternion().setFromUnitVectors(up,dir.normalize()))
  }
  return {add,beam,box:(...args)=>add("box",...args),finish(){
    for(const [kind,list] of items){
      const m=new T.MeshStandardMaterial({color:0xffffff,roughness:.89,flatShading:kind==="leaf"})
      const mesh=new T.InstancedMesh(shapes[kind],m,list.length)
      list.forEach(([matrix,color],i)=>{mesh.setMatrixAt(i,matrix);mesh.setColorAt(i,color)})
      mesh.castShadow=kind!=="rock"
      mesh.receiveShadow=true
      scene.add(mesh)
    }
  }}
}
function lettering(scene,word,x,y,z,w,h,color,paper){
  const ink=canvas(1024,144)
  ink.fillStyle=paper
  ink.fillRect(0,0,1024,144)
  ink.fillStyle=color
  ink.font="800 97px sans-serif"
  ink.textAlign="center"
  ink.fillText(word,512,109,982)
  const plate=new T.Mesh(new T.PlaneGeometry(w,h),
    new T.MeshStandardMaterial({map:texture(ink),roughness:.82}))
  plate.position.set(x,y,z)
  scene.add(plate)
}
function elevator(scene,b,x,z){
  const {box,add,beam}=b
  const wall=0xb4af9d,clad=0xc6c3b6,steel=0x565c59,paint=0x9e5036
  loader(b,x,z)
  box(0x8d8779,x,.05,z,56,1.6,14)
  for(let j=0;j<6;j++){
    const s=x+(j-2.5)*8.85
    add("drum",j%2?wall:clad,s,12,z,4.36,23,4.36)
    add("cap",0xacaeab,s,24.5,z,4.47,2.2,4.47)
    add("pipe",steel,s,25.6,z,.63,.42,.63)
    for(const y of [2,6,10,14,18,22,23.5])add("drum",0x8b877e,s,y,z,4.39,.11,4.39)
    for(let i=0;i<60;i++)add("drum",0xa8a49b,s,1+.37*i,z,4.374,.036,4.374)
    box(steel,s,26,z,.38,1.5,.38)
    for(const side of [-1,1])box(steel,s+side*3.6,27,z+1,.07,1.3,.07)
    for(const offset of [-.52,.52])box(steel,s+offset,1.7,z+4.4,.072,2,.18)
    box(0x5a5548,s,1.7,z+4.36,1,1.9,.13)
  }
  box(0xb0aba1,x,26.4,z,55,.55,2.45)
  for(const dz of [-1,1])for(const y of [27.01,27.52])box(steel,x,y,z+dz,55,.06,.06)
  box(paint,x-15,15,z+6,7,31,6)
  box(0xe8ddc5,x-15,28,z+6,8.3,4.6,7.2)
  box(steel,x-15,30.66,z+6,8.7,.72,7.8)
  for(let i=-3;i<=3;i++)box(0x425d68,x-15+i,28.42,z+9.68,.78,1.27,.16)
  for(let k=0;k<=9;k++)box(0xb6a690,x-18+k*.66,14,z+9,.065,23,.08)
  for(const side of [-1,1]){
    const from=vec(x-15,27,z+6),to=vec(x+side*25,9,z+17)
    beam(steel,.45,from,to)
    beam(0xd0bc9a,.12,from.clone().add(vec(0,.94,0)),to.clone().add(vec(0,.97,0)))
  }
  for(let j=-4;j<=4;j++)box(steel,x+j*3,6.8,z+9,.24,15,.25)
  box(steel,x,13,z+9,25,2.8,.32)
  lettering(scene,"SHORTLINE  •  GRAIN",x,13.02,z+9.18,24.9,2.67,"#f4e3bd","#354e54")
}
function depot(scene,b,x,z,sign){
  const {box,add}=b
  const blue=0x667f83
  box(0xa99986,x,0,z,61,1.6,15)
  box(blue,x,4.7,z,60,8.22,14)
  box(0x524637,x,8.86,z,61,.28,14.67)
  for(let i=-1;i<=1;i++)box(0x9a9d91,x+i*18,9.54,z,3,1.29,2.3)
  for(let k=0;k<120;k++)box(0x7f9590,x+29.8-k*.5,4.7,z+7,.064,8.2,.12)
  for(let k=-2;k<=2;k++){
    const edge=x+11*k
    box(0x47443a,edge,3.3,z+7.1,5,5,.3)
    box(0xe2d7c2,edge,3.36,z+7.26,4.5,4.85,.14)
    for(let j=0;j<12;j++)box(0xadab96,edge,1+j*.41,z+7.35,4.5,.035,.05)
    for(const side of [-1,1]){
      add("pipe",0xe3a63f,edge+side*2.8,.37,z+7.8,.105,2.25,.105)
      box(0x2d4c55,edge+side*3.65,4.3,z+7.15,1.74,1.78,.18)
    }
  }
  box(0xe5d7b9,x,6,z+8.25,59,.16,2.8)
  for(const side of [-1,1]){
    for(let k=0;k<28;k++)box(0x829591,x+side*30,4.7,z+6.9-.5*k,.115,8.15,.069)
    for(let k=-1;k<=1;k++){
      box(0x344c51,x+side*30.1,4.85,z+k*3.7,.147,2.51,2.92)
      box(0x354041,x+side*30.24,6.17,z+k*3.7,.53,.12,3.18)
      for(const y of [4.3,5.3])box(0x92a09b,x+side*30.19,y,z+k*3.7,.12,.063,3)
    }
    box(0xc0b49e,x+29*side,3.74,z+7.5,.2,8.32,.16)
    box(0x9c957a,x+27*side,.018,z+7.61,5,1.42,.55)
  }
  lettering(scene,sign,x,7.55,z+7.35,20,1.77,"#344c55","#e6dbba")
}
// Lowland river valley. Fixed scenery gives the viewer parallax and
// a stationary scale against which to read the train's forward motion.
function field(b,dice){
  const {box,add,beam}=b
  for(let i=-7;i<=7;i++){
    const x=i*43+18,z=-12.7
    add("pipe",0x765338,x,4.1,z,.16,10,.16)
    box(0x866543,x,8.1,z,.17,.19,3.25)
    for(const d of [-1.43,-.68,.68,1.43]){
      add("pipe",0x4b7973,x,8.4,z+d,.089,.42,.089)
      if(i===7)continue
      const f=k=>vec(x+43*k/12,8.59-1.22*Math.sin(Math.PI*k/12),z+d)
      for(let k=0;k<12;k++)beam(0x433f38,.018,f(k),f(k+1))
    }
    if(i%3===0){
      add("pipe",0xa8a89b,x,7,z+.57,.39,1.28,.39)
      box(0x524336,x,6.7,z+.47,.19,.13,.97)
    }
  }
  for(let j=0;j<4700;j++){
    const x=(dice()-.5)*267,z=(j%2?1:-1)*(1.4+dice()*.85)
    const r=.023+dice()*.052
    add("rock",j%2?0x716555:0x544c45,x,-.31,z,r*1.6,r*.82,r)
  }
  for(let i=-50;i<=50;i++){
    const x=i*5
    box(i%2?0xeed29a:0xfaf3d6,x,-.278,1.82,.095,.034,.64)
    if(i%5===0){
      add("pipe",0x665746,x,.01,-2.55,.06,1.47,.06)
      box(0xf6e1b6,x,.66,-2.55,.42,.37,.063)
    }
  }
  box(0xffca60,0,-.071,0,.16,.041,4.64)
  box(0x746e61,0,-.26,2.36,.44,.22,.44)
  box(0xfab833,0,.87,2.36,.115,2.33,.115)
  box(0xffdd92,0,2,2.36,.59,.46,.09)
  box(0x3c3940,0,2,2.411,.38,.115,.022)
}
function sky(scene,dice){
  const ctx=canvas(1536,512)
  const g=ctx.createLinearGradient(0,0,0,512)
  for(const [at,tone] of [[0,"#34688e"],[.32,"#5c97be"],[.442,"#a8cde4"],[.501,"#f3dfc8"],[1,"#e5d7bf"]]){
    g.addColorStop(at,tone)
  }
  ctx.fillStyle=g
  ctx.fillRect(0,0,1536,512)
  for(let i=0;i<39;i++){
    const x=1500*dice(),y=150+82*dice()
    for(let j=0;j<64;j++){
      ctx.fillStyle="rgba(255,245,230,.061)"
      ctx.beginPath()
      const cx=x+dice()*190,cy=y+5*dice()+8*Math.sin((cx-x)/32)
      for(const k of [cx,cx-1536]){
        ctx.moveTo(k,cy)
        ctx.ellipse(k,cy,4+dice()*36,.5+dice()*3.5,0,0,Math.PI*2)
      }
      ctx.fill()
    }
  }
  const dome=new T.Mesh(new T.SphereGeometry(965,48,32),new T.MeshBasicMaterial({
    map:texture(ctx),side:T.BackSide,depthWrite:false,fog:false,toneMapped:false}))
  dome.renderOrder=-100
  scene.background=new T.Color(0xd6dfdf)
  scene.fog=new T.Fog(0xc9d3d5,43,715)
  scene.add(dome)
}
export function landscape(scene,gauge){
  let seed=43725
  const dice=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  sky(scene,dice)
  tracks(scene,gauge,dice)
  const b=parts(scene)
  const sites=new Map()
  field(b,dice)
  countryside(scene,b,dice)
  b.finish()
  const sun=new T.DirectionalLight(0xffe0ae,3.7)
  sun.castShadow=true
  Object.assign(sun.shadow.camera,{left:-34,right:34,bottom:-27,top:27,near:.5,far:196})
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.mapSize.set(2048,2048)
  sun.shadow.bias=-.00021
  sun.shadow.normalBias=.018
  const edge=new T.DirectionalLight(0xc7deff,1.31)
  edge.position.set(33,19,-21)
  const bounce=new T.DirectionalLight(0xffebce,.82)
  bounce.position.set(13,3,17)
  scene.add(sun,sun.target,edge,bounce,new T.HemisphereLight(0xe8f2ff,0xd9bb94,1.48))
  return (x,id)=>{
    if(!sites.has(id)){
      const group=new T.Group(),app=parts(group)
      premises(group,app,id,lettering,elevator,depot)
      app.finish()
      sites.set(id,group)
      scene.add(group)
    }
    for(const [key,site] of sites)site.visible=id===key
    sun.target.position.set(x,0,0)
    sun.position.set(x-46,53,48)
  }
}
