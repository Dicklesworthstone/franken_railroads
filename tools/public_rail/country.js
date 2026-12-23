// Synthetic dry-season scenery. Mesh heights, track and telemetry come
// from the archived experiment. Trees and surface finishes are illustrative.
// Visual reference: commons.wikimedia.org/wiki/File:Tehachapi_Loop.jpg
import * as T from "three"
import {disposeSky} from "./daylight.js"
import {disposeFlora,floraMaterial} from "./flora.js"
import {disposeMeadow,meadowMaterial} from "./soil.js"
import {FLOOR,disposeTrack,occupied} from "./track.js"
export {daylight} from "./daylight.js"
export {meadow} from "./meadow.js"
export {turf} from "./soil.js"
export {footprint} from "./track.js"

function dice(seed){
  return ()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
}
function canvas(size){
  const el=document.createElement("canvas")
  el.width=el.height=size
  return el.getContext("2d")
}
const maps=[],materials=new Set()
function texture(c){
  const t=new T.CanvasTexture(c.canvas)
  t.colorSpace=T.SRGBColorSpace
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.anisotropy=4
  maps.push(t)
  return t
}
function shared(m){materials.add(m);return m}
export function landscapeMaterial(m){return materials.has(m)||floraMaterial(m)||meadowMaterial(m)}
export function disposeCountry(){
  maps.forEach(t=>t.dispose())
  materials.forEach(m=>m.dispose())
  disposeSky()
  disposeFlora()
  disposeMeadow()
  disposeTrack()
}

function noiseTile(){
  const c=canvas(512),img=c.createImageData(512,512),rand=dice(4251)
  const field=Float32Array.from({length:512**2},()=>rand()-.5)
  const at=(x,y)=>field[(x&511)+512*(y&511)]
  function noise(x,y,period){
    x/=period;y/=period
    const u=Math.floor(x),v=Math.floor(y)
    const a=x-u,b=y-v
    return (at(u,v)*(1-a)+at(u+1,v)*a)*(1-b)+(at(u,v+1)*(1-a)+at(u+1,v+1)*a)*b
  }
  for(let y=0;y<512;y++)for(let x=0;x<512;x++){
    const i=4*(512*y+x)
    const a=noise(x,y,64)*.55+noise(x,y,16)*.45+noise(x,y,4)*.4+noise(x,y,2)*.35+at(x,y)*.55
    img.data[i]=Math.max(20,162+129*a)
    img.data[i+1]=Math.max(20,156+118*a+noise(x,y,16)*27)
    img.data[i+2]=Math.max(20,147+106*a)
    img.data[i+3]=255
  }
  c.putImageData(img,0,0)
  return texture(c)
}
const earth=noiseTile()
function gravel(){
  const c=canvas(512),random=dice(134)
  c.fillStyle="#5f5348"
  c.fillRect(0,0,512,512)
  for(let i=0;i<25000;i++){
    const x=512*random(),y=512*random(),a=1+4*random(),v=Math.floor(53+random()*113)
    c.fillStyle="rgb("+v+","+(v-7)+","+(v-14)+")"
    c.beginPath()
    c.moveTo(x-a,y)
    c.lineTo(x-.44*a,y-.63*a)
    c.lineTo(x+a,y-.25*a)
    c.lineTo(x+.65*a,y+a)
    c.closePath();c.fill()
    c.fillStyle="rgba(246,235,214,.35)"
    c.fillRect(x-a*.42,y-a*.64,a,.95)
  }
  return texture(c)
}
const stones=gravel()
// Continuous ambient occlusion beneath the cars, including those beyond
// the high-resolution shadow frustum. Station is measured along the roadbed.

const ballast=shared(new T.MeshStandardMaterial({map:stones,vertexColors:true,roughness:1,side:T.DoubleSide}))
ballast.onBeforeCompile=s=>{
  s.uniforms.occupied=occupied
  s.fragmentShader="uniform vec2 occupied;\n"+s.fragmentShader.replace("#include <map_fragment>",`
    #include <map_fragment>
    float gravel=diffuseColor.r;
    float outer=abs(vMapUv.x);
    float margin=.69+texture2D(map,vMapUv*.24).g*.34+gravel*.27;
    if(outer>margin)discard;
    diffuseColor.rgb*=mix(vec3(.92),vec3(1.71,1.36,.84),smoothstep(.41,margin,outer));
    float distanceToEnd=min(occupied.y-4.*vMapUv.y,4.*vMapUv.y-occupied.x);
    diffuseColor.rgb*=1.-.78*smoothstep(0.,1.5,distanceToEnd)*(1.-smoothstep(.21,.64,outer));
  `)
}
function timber(){
  const c=canvas(512),r=dice(35)
  c.fillStyle="#503d2f";c.fillRect(0,0,512,512)
  for(let i=0;i<4300;i++){
    const x=r()*512,y=r()*650-138,len=16+r()*380
    c.strokeStyle=r()>.5?"#c9a47c36":"#160e0a51"
    c.lineWidth=.5+r()**4*5
    c.beginPath()
    for(let j=0;j<=24;j++){
      const v=y+j*len/24
      c.lineTo(x+3*Math.sin(v*.025+x*.018)+7*Math.sin(v*.009+x*.024)+r()*1.5,v)
    }
    c.stroke()
  }
  return texture(c)
}
export function sleeper(){
  // Align the long grain on both the top and the vertical tie faces.
  const geo=new T.BoxGeometry(),{position:p,uv,normal}=geo.attributes
  for(let i=0;i<p.count;i++){
    if(normal.getZ(i)!==0)continue
    uv.setXY(i,.5+(normal.getY(i)?p.getX(i):p.getY(i)),.5+p.getZ(i))
  }
  return geo
}
export function spikeHeads(plates,first,last){
  // A dog spike at each edge of the rail foot, staggered along travel.
  // Section through the bent head in the transverse plane.
  const s=new T.Shape()
  s.moveTo(-.011,-.007)
  s.lineTo(.011,-.007)
  s.lineTo(.013,.012)
  s.lineTo(.029,.015)
  s.quadraticCurveTo(.025,.034,-.009,.03)
  s.lineTo(-.016,.021)
  s.closePath()
  const geo=new T.ExtrudeGeometry(s,{depth:.032,bevelSegments:2,bevelSize:.002,bevelThickness:.002})
  geo.translate(0,0,-.016)
  const heads=new T.InstancedMesh(geo,oxidized,2*(last-first))
  const a=new T.Matrix4(),b=new T.Matrix4(),scale=new T.Vector3()
  const seat=new T.Object3D(),spike=new T.Object3D()
  heads.receiveShadow=heads.castShadow=true
  let j=0
  for(let i=first;i<last;i++){
    plates.getMatrixAt(i,a)
    a.decompose(seat.position,seat.quaternion,scale)
    seat.updateMatrix()
    for(const sign of [-1,1]){
      spike.position.set(sign*.046,.008,sign*.093)
      spike.rotation.y=sign*Math.PI/2
      spike.updateMatrix()
      heads.setMatrixAt(j++,b.multiplyMatrices(seat.matrix,spike.matrix))
    }
  }
  return heads
}
export const timbering=shared(new T.MeshStandardMaterial({map:timber(),roughness:.91}))
export const railhead=shared(new T.MeshStandardMaterial({color:0xc2b9aa,roughness:.32,metalness:.42}))
// Matte floor and a soft pool of light for inspection. The underside
// remains visible from below as the stage is only front-facing.
const concrete=shared(new T.MeshStandardMaterial({map:earth,roughness:.83}))
const bedHalf={value:0}
concrete.onBeforeCompile=s=>{
  s.uniforms.bedHalf=bedHalf
  s.fragmentShader="uniform float bedHalf;\n"+s.fragmentShader.replace("#include <map_fragment>",`
    vec2 p=(vMapUv-.5)*260.;
    float grit=texture2D(map,p*.034).r;
    float pool=exp(-dot(p*vec2(.047,.082),p*vec2(.047,.082)));
    // The foot of the ballast keeps light off the floor beside it.
    vec2 past=max(abs(p)-vec2(bedHalf,4.1),0.);
    float foot=1.-.55*exp(-length(past)*2.6);
    vec2 edge=abs(fract(p*.25)-.5);
    float seam=1.-.19*smoothstep(.494,.5,max(edge.x,edge.y));
    diffuseColor.rgb=vec3(.36,.414,.482)*(.058+pool*(.5+.15*grit))*foot*seam;
  `)
}
export function studioFloor(parent,length){
  bedHalf.value=length/2
  const deck=new T.Mesh(new T.PlaneGeometry(260,260),concrete)
  deck.rotation.x=-Math.PI/2
  deck.position.y=FLOOR
  deck.receiveShadow=true
  parent.add(deck)
}
const oxidized=shared(new T.MeshStandardMaterial({color:0x744733,roughness:.8,side:T.DoubleSide}))
// Sweep one section through the same cross-sections as the bed. Offset
// boxes per segment used to leave daylight through the outside of bends.
export function rails(parent,stations,gauge){
  const side=[[-.076,-.149],[-.076,-.136],[-.012,-.114],[-.012,-.056],[-.037,-.045],[-.037,-.012]]
  const web=side.concat(side.map(([x,y])=>[-x,y]).reverse())
  web.push(web[0])
  for(const [metal,section] of [[oxidized,web],[railhead,[[-.037,-.012],[-.029,-.002],[0,0],[.029,-.002],[.037,-.012]]]]){
    const positions=[],indices=[],n=section.length
    for(const sign of [-1,1]){
      const center=sign*(gauge+.074)/2
      for(let i=0;i<stations.length;i++){
        const [p,d,slope=0]=stations[i],base=positions.length/3
        for(const [z,h] of section){
          positions.push(p.x-d.z*(center+z),p.y+h+slope*(center+z),p.z+d.x*(center+z))
        }
        if(i)for(let j=0;j<n-1;j++){
          if(metal===oxidized&&j===side.length-1)continue
          const k=base+j
          indices.push(k-n,k-n+1,k,k,k-n+1,k+1)
        }
      }
    }
    const geo=new T.BufferGeometry()
    geo.setAttribute("position",new T.Float32BufferAttribute(positions,3))
    geo.setIndex(indices)
    geo.computeVertexNormals()
    const mesh=new T.Mesh(geo,metal)
    mesh.receiveShadow=true
    parent.add(mesh)
  }
}
export function roadbed(parent,path,start,finish,at,centerOf,gauge,difference){
  const xyz=[],uv=[],rgb=[],indices=[]
  const stations=[]
  // Packed bed, drainage shoulders, deep shadow below the two running rails.
  const section=[[-4.1,-.844,.96],[-2.73,-.739,.7],[-1.7,-.303,1.14],[-1,-.286,.97],[-.75,-.285,.5],
    [-.56,-.285,.94],[0,-.278,.8],[.56,-.285,.94],[.75,-.285,.5],[1,-.286,.97],[1.7,-.303,1.14],[2.73,-.739,.7],[4.1,-.844,.96]]
  const n=section.length
  for(let i=0;i<path.length;i++){
    const s=path[i][0]
    if((i+1<path.length&&path[i+1][0]<start)||(i&&path[i-1][0]>finish))continue
    const p=at(s),d=centerOf(s),base=xyz.length/3
    d.setY(0).normalize()
    const slope=difference?2*difference(s)/(gauge+.074):0
    stations.push([p,d,slope])
    for(const [offset,h,shade] of section){
      const width=offset*(1+Math.max(0,Math.abs(offset)-1.3)*.038*Math.sin(s*2.55+offset))
      xyz.push(p.x-d.z*width,p.y+h+slope*width,p.z+d.x*width)
      uv.push(offset/4,s/4)
      rgb.push(shade,shade,shade)
    }
    if(base)for(let j=0;j<n-1;j++){
      const k=base+j
      indices.push(k-n,k-n+1,k,k,k-n+1,k+1)
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(xyz,3))
  g.setAttribute("uv",new T.Float32BufferAttribute(uv,2))
  g.setAttribute("color",new T.Float32BufferAttribute(rgb,3))
  g.setIndex(indices)
  g.computeVertexNormals()
  const mesh=new T.Mesh(g,ballast)
  mesh.receiveShadow=true
  parent.add(mesh)
  rails(parent,stations,gauge)
}
