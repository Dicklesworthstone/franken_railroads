// Draws what grading.js works out: the ground beside the track, and the tunnels' portals and linings.
import * as T from "three"
import {BACK,BORE,DITCH,Earthworks,LEVEL,REACH,WALL} from "./grading.js"
import {NOISE,keep,turfed} from "./soil.js"

const COLUMNS=[2.9,LEVEL,DITCH[0],DITCH[1],7,8.5,10.5,13,16,20,25,30,REACH]
const ACROSS=[...COLUMNS.map(v=>-v).reverse(),0,...COLUMNS]
/** Ground as a sheet of `rows` of [x, z, height] points. A hem hangs from its outer edges. */
function sheet(rows,origin){
  const wide=rows[0].length,pos=[],place=[],idx=[],whole=[]
  for(const row of rows)for(const [x,z,y] of row){
    whole.push(Number.isFinite(y))
    pos.push(x-origin.x,(whole.at(-1)?y:0)-origin.y,z-origin.z)
    place.push(x,z)
  }
  for(let r=1;r<rows.length;r++)for(let c=1;c<wide;c++){
    const d=r*wide+c,k=d-1,b=d-wide,a=b-1
    if(whole[a]&&whole[b]&&whole[k]&&whole[d])idx.push(a,b,k,b,d,k)
  }
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  g.setAttribute("place",new T.Float32BufferAttribute(place,2))
  g.setIndex(idx)
  g.computeVertexNormals()
  // Wound for whichever way the rows run.
  const n=g.attributes.normal
  if(n.getY(Math.floor(n.count/2))<0){
    for(let i=0;i<idx.length;i+=3)[idx[i],idx[i+1]]=[idx[i+1],idx[i]]
    g.setIndex(idx)
    g.computeVertexNormals()
  }
  const p=g.attributes.position
  rows.forEach((_,r)=>{for(const c of [0,wide-1])p.setY(r*wide+c,p.getY(r*wide+c)-.7)})
  const mesh=new T.Mesh(g,turfed)
  mesh.receiveShadow=true
  return mesh
}
/** The formation and its sides between two stations, less any tunnels. `at` gives the rail and `heading` its direction. */
export function formation(works,from,to,at,heading,origin){
  const group=new T.Group()
  let open=[[from,to]]
  for(const t of works.tunnels)open=open.flatMap(([a,b])=>t.to<=a||t.from>=b?[[a,b]]:[[a,t.from],[t.to,b]].filter(([c,d])=>d-c>.01))
  for(const [a,b] of open){
    const n=Math.max(1,Math.ceil((b-a)/5)),stations=new Set(Array.from({length:n+1},(_,i)=>a+(b-a)*i/n))
    for(const t of works.tunnels)for(const v of [1,2,3.5])for(const s of [t.from-v,t.to+v])if(s>a&&s<b)stations.add(s)
    group.add(sheet([...stations].sort((p,q)=>p-q).map(v=>{
      // A hair short of a portal, where the ground is still the cutting's.
      const s=Math.min(b-.02,Math.max(a+.02,v)),p=at(s),d=heading(s),l=Math.hypot(d.x,d.z)
      return ACROSS.map(v=>{const x=p.x-d.z/l*v,z=p.z+d.x/l*v;return [x,z,works.shape(x,z)]})
    }),origin))
  }
  return group
}

let mould=null
/**
 * Old concrete: marks of the boards and lifts it was poured in, streaks, and `soot`, which is how black smoke has
 * made it, or -1 for the face, where the soot is over the arch. uv is in metres.
 */
function concrete(){
  if(mould)return mould
  const m=mould=keep(new T.MeshStandardMaterial({color:new T.Color(.41,.375,.32),roughness:.93}))
  m.onBeforeCompile=s=>{
    s.vertexShader="attribute float soot;varying float vSoot;varying vec2 vAt;\n"+s.vertexShader.replace("#include <begin_vertex>","#include <begin_vertex>\nvSoot=soot;vAt=uv;")
    s.fragmentShader="varying float vSoot;varying vec2 vAt;"+NOISE+"\n"+s.fragmentShader
      .replace("#include <map_fragment>",`
        float board=vAt.y/.19,near_=1.-smoothstep(12.,40.,length(vViewPosition));
        float mark=smoothstep(.42,.5,abs(fract(board)-.5))*near_+.8*smoothstep(.485,.5,abs(fract(vAt.y/1.52)-.5));
        float blotch=noise21(vAt*.55)*.5+noise21(vAt*2.3+7.)*.3+noise21(vAt*11.)*.2;
        float streak=noise21(vec2(vAt.x*4.7,vAt.y*.31+3.))*noise21(vec2(vAt.x*13.,vAt.y*.5));
        float black=vSoot<0.?exp(-abs(vAt.x)/1.5-max(0.,vAt.y-${BORE.crown.toFixed(2)})/.9)*smoothstep(5.2,7.,vAt.y):vSoot;
        diffuseColor.rgb*=mix(.66,1.16,blotch)*(1.-.17*mark)*(1.-.5*streak)*(.94+.12*hash21(floor(vec2(board,vAt.x/2.4))));
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.02,.018,.016),.86*black);`)
  }
  m.customProgramCacheKey=()=>"old concrete"
  return m
}
/** The opening from the left foot over the crown to the right, `out` metres outside the lining. */
export function arch(out=0,foot=-1.1){
  const {half,crown,radius}=BORE,r=radius+out,y=crown-radius,a=Math.asin((half+out)/r),points=[[-half-out,foot]]
  for(let i=0;i<=14;i++){const t=-a+2*a*i/14;points.push([r*Math.sin(t),y+r*Math.cos(t)])}
  return [...points,[half+out,foot]]
}
const drawn=(points,holes=[])=>{
  const path=(P,p)=>(p.forEach(([x,y],i)=>i?P.lineTo(x,y):P.moveTo(x,y)),P.closePath(),P)
  const shape=path(new T.Shape(),points)
  shape.holes=holes.map(h=>path(new T.Path(),h))
  return shape
}
const poured=(shape,deep,z)=>{
  const g=new T.ExtrudeGeometry(shape,{depth:deep,bevelEnabled:false,curveSegments:1}).translate(0,0,z)
  const p=g.attributes.position,n=g.attributes.normal,uv=g.attributes.uv
  for(let i=0;i<p.count;i++)uv.setXY(i,Math.abs(n.getZ(i))>.5?p.getX(i):p.getX(i)+p.getZ(i),p.getY(i))
  g.setAttribute("soot",new T.BufferAttribute(new Float32Array(p.count).fill(-1),1))
  return g
}
const boards=new Map()
function board(number){
  if(boards.has(number))return boards.get(number)
  const c=document.createElement("canvas"),x=c.getContext("2d")
  c.width=c.height=128
  x.fillStyle="#d8d4c6";x.fillRect(0,0,128,128)
  x.strokeStyle="#22201c";x.lineWidth=5;x.strokeRect(6,6,116,116)
  x.fillStyle="#1a1916";x.font="bold 88px Helvetica, Arial, sans-serif";x.textAlign="center";x.textBaseline="middle"
  x.fillText(number,64,70)
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  const m=keep(new T.MeshStandardMaterial({map,roughness:.7}))
  boards.set(number,m)
  return m
}
/** A portal, its wings and the ground made up behind it. Its front faces +Z before it is turned. */
export function portal(works,p,origin){
  const group=new T.Group(),face=new T.Group()
  // The wings run on half a metre into the ground they end at.
  const ends=[-1,1].map(way=>works.wing(p,way).end),[left,right]=ends.map(v=>v+.5),top=u=>Earthworks.wall(p,u)-p.y
  const crest=[[-left,top(left)],[-WALL.half,WALL.top],[WALL.half,WALL.top],[right,top(right)]]
  const wall=new T.Mesh(poured(drawn([...crest,[right,-2.6],[-left,-2.6]],[arch(0,-1.7)]),WALL.thick,-WALL.thick),concrete())
  const cap=new T.Mesh(poured(drawn([...crest.map(([x,y])=>[x,y+.12]),...[...crest].reverse().map(([x,y])=>[x,y-.2])]),WALL.thick+.24,-WALL.thick-.06),concrete())
  const ring=new T.Mesh(poured(drawn([...arch(.46,-1.3),...arch(0,-1.3).reverse()]),.13,0),concrete())
  const sign=new T.Mesh(new T.PlaneGeometry(.62,.62).translate(0,BORE.crown+.93,.012),board(p.number))
  for(const o of [wall,cap,ring]){o.castShadow=o.receiveShadow=true;face.add(o)}
  face.add(sign)
  // +Z looks out of the hill.
  face.rotation.y=Math.atan2(-p.dx,-p.dz)
  face.position.set(p.x-origin.x,p.y-origin.y,p.z-origin.z)
  group.add(face)
  const steps=[.02,1.2,2.6,4.2,6,8,10.5,13.5,17,21,25.5,BACK]
  const across=[...ACROSS,...ends.flatMap((v,i)=>[v,v+.3].map(u=>i?u:-u))].sort((a,b)=>a-b)
  group.add(sheet(steps.map(into=>across.map(side=>{
    // The first row laps over the end of the cutting's ground, so that no seam shows.
    const [x,z]=Earthworks.from(p,into>.02?into:-.06,side)
    return [x,z,works.shape(...Earthworks.from(p,into,side))]
  })),origin))
  return group
}
/** The inside of a tunnel between two of its stations, for whichever part of the track it goes with. The page dims its daylight. */
export function lining(t,from,to,at,heading,origin){
  const section=arch(),stations=new Set([from,to])
  for(let s=Math.ceil(from/6)*6;s<to;s+=6)stations.add(s)
  const pos=[],nor=[],uv=[],soot=[],idx=[],n=section.length
  const around=section.map((_,i)=>section.slice(1,i+1).reduce((sum,p,k)=>sum+Math.hypot(p[0]-section[k][0],p[1]-section[k][1]),0))
  ;[...stations].sort((a,b)=>a-b).forEach((s,r)=>{
    const p=at(s),d=heading(s),l=Math.hypot(d.x,d.z),x=-d.z/l,z=d.x/l
    section.forEach(([u,y],i)=>{
      const a=section[Math.max(0,i-1)],b=section[Math.min(n-1,i+1)],m=Math.hypot(b[0]-a[0],b[1]-a[1]),nu=(b[1]-a[1])/m,ny=-(b[0]-a[0])/m
      pos.push(p.x+u*x-origin.x,p.y+y-origin.y,p.z+u*z-origin.z)
      nor.push(nu*x,ny,nu*z)
      uv.push(s-t.from,around[i])
      soot.push(.25+.6*Math.max(0,Math.min(1,(y-3.5)/3.2)))
      if(r&&i){const k=pos.length/3-1;idx.push(k-n-1,k-1,k-n,k-n,k-1,k)}
    })
  })
  const g=new T.BufferGeometry()
  for(const [name,data,k] of [["position",pos,3],["normal",nor,3],["uv",uv,2],["soot",soot,1]])g.setAttribute(name,new T.Float32BufferAttribute(data,k))
  g.setIndex(idx)
  const mesh=new T.Mesh(g,concrete())
  mesh.receiveShadow=true
  return mesh
}
