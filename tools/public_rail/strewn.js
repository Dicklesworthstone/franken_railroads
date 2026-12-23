// Grass and rocks, strewn over the ground. Both are drawn in more detail near the camera, and grass is
// only grown there. Metres, +Y up.
import * as T from "three"
import {dice,lens,wind} from "./flora.js"
import {NOISE,grain,keep,relief} from "./soil.js"

export const kept=g=>{g.userData.kept=true;return g}
/** Calls `tend(camera, x, y, z)` when the camera has moved `step` metres, before the picture is drawn. */
export class Tended extends T.Object3D{
  constructor(step,tend){
    super()
    // The renderer updates these for each camera, before it looks at what they hold.
    this.isLOD=this.autoUpdate=true
    this.step=step
    this.tend=tend
    this.eye=new T.Vector3()
    this.seen=new T.Vector3(1e9,0,0)
  }
  update(camera){
    this.eye.setFromMatrixPosition(camera.matrixWorld)
    this.worldToLocal(this.eye)
    if(this.eye.distanceTo(this.seen)<this.step&&!this.more)return
    this.seen.copy(this.eye)
    this.more=this.tend(camera,this.eye)
  }
}

/* ---------- Grass ---------- */
/** One tuft of dry annual grass, wild oats and brome, with nodding seed heads. Unit size, scaled where it stands. */
function tuft(blades,wide,seed){
  const r=dice(seed),pos=[],nor=[],col=[],idx=[]
  for(let j=0;j<blades;j++){
    const a=r()*6.283,d=Math.sqrt(r())*.62,x=Math.cos(a),z=Math.sin(a),h=(1-d*.5)*(.42+.62*r()),w=(.0042+.005*r())*wide,lean=d*.35+.2*r()
    const k=pos.length/3,f=.7+.55*r(),head=r()<.45,turn=a+(r()-.5)*2,u=Math.cos(turn),v=Math.sin(turn)
    // Up from the root, and over.
    ;[[0,-.05],[lean*.3,h*.55],[lean,h]].forEach(([out,y],i)=>{
      for(const s of i<2?[1,-1]:[0]){
        const side=s*w*(i?.8:1)
        pos.push(x*d+u*out-v*side,y,z*d+v*out+u*side)
        nor.push(u*.35-v*s*.3,.85,v*.35+u*s*.3)
        const t=f*(.3+.7*i/2)
        col.push(.4*t,.3*t,.128*t)
      }
    })
    idx.push(k,k+1,k+2,k+1,k+3,k+2,k+2,k+3,k+4)
    if(head){
      const b=pos.length/3,s=w*2.4
      for(const [e,y,side] of [[0,h,0],[.05,h+.02,s],[.05,h+.02,-s],[.13,h-.03,0]]){
        pos.push(x*d+u*(lean+e)-v*side,y,z*d+v*(lean+e)+u*side)
        nor.push(u*.3,.9,v*.3)
        col.push(.47*f,.375*f,.19*f)
      }
      idx.push(b,b+1,b+2,b+1,b+3,b+2)
    }
  }
  const g=new T.BufferGeometry()
  for(const [n,data] of [["position",pos],["normal",nor],["color",col]])g.setAttribute(n,new T.Float32BufferAttribute(data,3))
  g.setIndex(idx)
  return kept(g)
}
const TUFTS=[[44,1],[15,2.3],[7,4.6]].map(([blades,wide],i)=>[tuft(blades,wide,517+i),tuft(blades,wide,99+i)])
/** Grass is drawn out to here, in metres, thinning into the straw painted on the ground. */
export const lawn={value:75}
const straw=keep(new T.MeshStandardMaterial({vertexColors:true,side:T.DoubleSide,roughness:.82}))
straw.onBeforeCompile=s=>{
  Object.assign(s.uniforms,{uTime:wind.time,uWind:wind.speed,uToward:wind.toward,uLawn:lawn})
  s.vertexShader="uniform float uTime,uWind,uLawn;uniform vec2 uToward;varying float vDeep;\n"+s.vertexShader
    .replace("#include <begin_vertex>",`#include <begin_vertex>
      {
        vec3 root=instanceMatrix[3].xyz;
        float far=distance((modelMatrix*vec4(root,1.)).xyz,cameraPosition);
        transformed*=1.-smoothstep(uLawn*(.45+.5*fract(root.x*7.31)),uLawn,far);
        vDeep=smoothstep(0.,.5,position.y);
        // Gusts cross the field as waves. The stems bend and don't stretch.
        float gust=.5+.5*sin(uTime*1.7-dot(root.xz,uToward)*.31+sin(root.x*.7)*.6);
        float bend=.018*uWind*(.45+gust)*position.y*position.y+.012*sin(uTime*(6.+2.*fract(root.x*3.7))+root.z*5.)*position.y;
        vec3 push=transpose(mat3(instanceMatrix))*vec3(uToward.x,0.,uToward.y);
        transformed+=normalize(push)*bend;
        transformed.y-=bend*bend*.5;
      }`)
  s.fragmentShader="varying float vDeep;\n"+s.fragmentShader
    // Lit like the field it stands in, whichever way a blade faces.
    .replace("#include <normal_fragment_begin>","vec3 normal=normalize(vNormal);vec3 nonPerturbedNormal=normal;")
    .replace("#include <aomap_fragment>","reflectedLight.indirectDiffuse*=.35+.65*vDeep;reflectedLight.directDiffuse*=.5+.5*vDeep;reflectedLight.indirectSpecular*=.4*vDeep;")
    .replace("#include <opaque_fragment>",`
      #if NUM_DIR_LIGHTS>0
        float behind=pow(clamp(dot(-normalize(vViewPosition),directionalLights[0].direction),0.,1.),3.);
        #ifdef HILL_SHADE
          behind*=boreSun;
        #endif
        outgoingLight+=diffuseColor.rgb*directionalLights[0].color*behind*vDeep*.3;
      #endif
      #include <opaque_fragment>`)
}
/**
 * Grass over `cells`, each a [west, north, height] corner of a square `side` metres across. `plant` lists a
 * cell's tufts as [x, y, z, width, height, turn, tone], in no order, so any part of a list is spread evenly.
 */
export function grass(parent,cells,side,plant){
  if(!cells.length)return
  const grown=new Map(),o=new T.Object3D(),c=new T.Color(),mid=side/2
  const grow=k=>{
    const [x,z,y]=cells[k],rows=plant(cells[k]),n=rows.length,g=new T.Group()
    grown.set(k,g)
    g.position.set(x+mid,y,z+mid)
    g.layers.mask=field.layers.mask
    const at=new T.InstancedBufferAttribute(new Float32Array(n*16),16),tone=new T.InstancedBufferAttribute(new Float32Array(n*3),3)
    rows.forEach(([u,v,w,wide,high,turn,f],i)=>{
      o.position.set(u-g.position.x,v-y,w-g.position.z)
      o.rotation.set(0,turn,0)
      o.scale.set(wide,high,wide)
      o.updateMatrix()
      o.matrix.toArray(at.array,i*16)
      c.setRGB(f,f*.99,f*(.86+.2*Math.sin(turn*7))).toArray(tone.array,i*3)
    })
    const ball=new T.Sphere(new T.Vector3(),side)
    g.userData.levels=n?TUFTS.map((pair,level)=>{
      const m=new T.InstancedMesh(pair[k%2],straw,0)
      Object.assign(m,{instanceMatrix:at,instanceColor:tone,count:level<2?n:Math.ceil(n*.6),boundingSphere:ball,receiveShadow:true})
      m.layers.mask=field.layers.mask
      g.add(m)
      return m
    }):[]
    field.add(g)
    g.updateMatrixWorld(true)
    return g
  }
  const field=new Tended(1.5,(camera,eye)=>{
    let left=6
    const wanted=[]
    cells.forEach(([x,z,y],k)=>{
      const far=Math.hypot(Math.max(x-eye.x,0,eye.x-x-side),Math.max(z-eye.z,0,eye.z-z-side),eye.y-y)
      if(far<lawn.value)wanted.push([far*Math.min(lens.ease,lens.value),k])
      else if(grown.has(k)){
        const g=grown.get(k)
        g.visible=false
        // Not worth keeping once it's well behind.
        if(far>lawn.value*2.5){
          g.removeFromParent()
          g.userData.levels.forEach(m=>m.dispose())
          grown.delete(k)
        }
      }
    })
    wanted.sort((a,b)=>a[0]-b[0])
    for(const [far,k] of wanted){
      let g=grown.get(k)
      if(!g){
        if(!left--)return true
        g=grow(k)
      }
      g.visible=true
      g.userData.levels.forEach((m,level)=>m.visible=level===(far<9?0:far<30?1:2))
    }
    return false
  })
  parent.add(field)
}

/* ---------- Rocks ---------- */
// Granite parts along joints, so a boulder is a block with a dozen faces. Weather takes the edges first.
const ROCKS=[11,23,47].map(seed=>[7,3,1].map(detail=>{
  const r=dice(seed),g=new T.IcosahedronGeometry(1,detail),p=g.attributes.position,v=new T.Vector3()
  const way=()=>new T.Vector3(r()-.5,r()-.5,r()-.5).normalize(),joints=Array.from({length:13},()=>[way(),.27+.17*r()])
  const waves=Array.from({length:14},(_,i)=>{const k=5*1.32**i;return [way().multiplyScalar(k),r()*6.28,.055/k]})
  for(let i=0;i<p.count;i++){
    v.fromBufferAttribute(p,i).normalize()
    // How far out the block's surface is this way, with the corners between its faces rounded off.
    let sum=Math.exp(-22)
    for(const [n,d] of joints){const c=v.dot(n);if(c>.05)sum+=Math.exp(-44*d/c)}
    let far=-Math.log(sum)/44
    for(const [w,phase,size] of waves)far+=size*Math.sin(v.dot(w)+phase)
    p.setXYZ(i,v.x*far,v.y*far*.8,v.z*far)
  }
  // Shading runs on over a rounded edge and breaks at a sharp one.
  g.computeVertexNormals()
  const n=g.attributes.normal,flat=n.array.slice(),meet=new Map(),face=i=>new T.Vector3().fromArray(flat,i*3)
  for(let i=0;i<p.count;i++){
    const key=[p.getX(i),p.getY(i),p.getZ(i)].map(q=>Math.round(q*4e3)).join()
    if(!meet.has(key))meet.set(key,[])
    meet.get(key).push(i)
  }
  for(const list of meet.values())for(const i of list){
    const mine=face(i),sum_=new T.Vector3()
    for(const j of list){const other=face(j);if(other.dot(mine)>.8)sum_.add(other)}
    sum_.normalize()
    n.setXYZ(i,sum_.x,sum_.y,sum_.z)
  }
  return kept(g)
}))
const granite=keep(new T.MeshStandardMaterial({color:0xffffff,roughness:.94}))
granite.onBeforeCompile=s=>{
  s.uniforms.uGrain={value:grain}
  s.uniforms.uRelief={value:relief}
  s.vertexShader="varying vec3 vRock,vFace;varying float vSize;\n"+s.vertexShader
    .replace("#include <begin_vertex>","#include <begin_vertex>\nvSize=length(instanceMatrix[1].xyz);vRock=position*vSize;vFace=normal;")
  s.fragmentShader=`uniform sampler2D uGrain,uRelief;varying vec3 vRock,vFace;varying float vSize;${NOISE}\n`+s.fragmentShader
    .replace("#include <map_fragment>",`
      vec3 b=pow(abs(normalize(vFace)),vec3(4.));b/=b.x+b.y+b.z;
      float speck=texture2D(uGrain,vRock.yz*.8).g*b.x+texture2D(uGrain,vRock.xz*.8).g*b.y+texture2D(uGrain,vRock.xy*.8).g*b.z;
      float stain=noise21(vRock.xz*2.3+vRock.y*1.7),lichen=smoothstep(.62,.72,noise21(vRock.xy*5.1+vRock.z*4.));
      diffuseColor.rgb*=mix(vec3(.31,.265,.215),vec3(.225,.2,.175),stain)*(.45+1.1*speck);
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.23,.22,.125),lichen*.4*b.y);
      diffuseColor.rgb*=.55+.45*smoothstep(-.32,.05,vRock.y/vSize);`)
    .replace("#include <normal_fragment_maps>",`
      vec2 rough=(texture2D(uRelief,vRock.yz*.8).zw*b.x+texture2D(uRelief,vRock.xz*.8).zw*b.y+texture2D(uRelief,vRock.xy*.8).zw*b.z)*2.-1.;
      normal=normalize(normal+vec3(rough,0.)*.6);`)
}
/** Rocks as [x, y, z, size, turn, lean]. Each is drawn while it would cover a few pixels, and rounder the nearer it is. */
export function rocks(parent,items){
  if(!items.length)return
  const o=new T.Object3D(),c=new T.Color()
  const spots=items.map(([x,y,z,size,a,b])=>{
    o.position.set(x,y+size*(.12-.2*Math.abs(b)),z)
    o.rotation.set(b*.5,a,b*.7)
    o.scale.set(size*(1+.35*Math.sin(a*3)),size*(.72+.25*Math.cos(a*5)),size)
    o.updateMatrix()
    return o.matrix.clone()
  })
  const room=[64,256,Math.min(1200,items.length)],sets=[0,1,2].map(level=>ROCKS.map(shapes=>{
    const m=new T.InstancedMesh(shapes[level],granite,Math.ceil(room[level]/3)+1)
    m.instanceColor=new T.InstancedBufferAttribute(new Float32Array(m.instanceMatrix.count*3),3)
    m.frustumCulled=false
    m.receiveShadow=true
    m.castShadow=level<2
    return m
  }))
  const field=new Tended(4,(camera,eye)=>{
    const full=sets.map(set=>set.map(()=>0))
    items.forEach(([x,y,z,size],i)=>{
      const far=Math.hypot(x-eye.x,y-eye.y,z-eye.z)*lens.value
      if(far>size*420)return
      let level=far<14+size*14?0:far<30+size*60?1:2
      const k=i%3
      while(level<3&&full[level][k]>=sets[level][k].instanceMatrix.count)level++
      if(level>2)return
      const m=sets[level][k],n=full[level][k]++
      m.setMatrixAt(n,spots[i])
      m.setColorAt(n,c.setScalar(.85+.3*Math.abs(Math.sin(items[i][4]*11))))
    })
    sets.forEach((set,level)=>set.forEach((m,k)=>{
      m.count=full[level][k]
      m.visible=m.count>0
      m.layers.mask=field.layers.mask
      m.instanceMatrix.needsUpdate=m.instanceColor.needsUpdate=true
    }))
    return false
  })
  sets.flat().forEach(m=>field.add(m))
  parent.add(field)
}
