// Rolling stock in metres, +X forward. Dimensions from twin.py LOCO (TSB
// R16E0102, Diesel Shop, Wabtec) and Greenbrier m.size. Section detailing
// interpreted from commons.wikimedia.org/wiki/File:Brampton_ON_CN-3048_GE-ET44AC_2022-02-16.jpg.
// Paint, identifiers and minor fittings are illustrative, never roster evidence.
import * as T from "three"
import driveModel from "./drivetrain.js"
import planes from "./surfaces.js"
import freight from "./freight_wheels.js"

const red=0xad3925, wine=0x762119, ink=0x161d23, black=0x101214, gold=0xf5b740
const frame=0x34393a, rust=0x634532, iron=0x555049, bright=0x96968c, ivory=0xf7edc9
const sides=[-1,1], V=(...v)=>new T.Vector3(...v)
const up=V(0,1,0)
const unit=new T.BoxGeometry(), rod=new T.CylinderGeometry(1,1,1,8)
const disc=new T.CylinderGeometry(1,1,1,24), dome=new T.SphereGeometry(1,32,16)
const paint=new T.MeshStandardMaterial({vertexColors:true,roughness:.54,metalness:.22})
const glass=new T.MeshStandardMaterial({vertexColors:true,metalness:.37,roughness:.14,
  transparent:true,opacity:.56,depthWrite:false})
const lamps=new T.MeshBasicMaterial({vertexColors:true,toneMapped:false})
const cached=new Map(), owned=new Set(), surfaces=new Set([paint,glass,lamps])
// Fresnel reflection over the solid seats and console. Keep the horizon
// stable in world space as the locomotive turns.
glass.onBeforeCompile=shader=>{
  shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
    vec3 ray=normalize(vViewPosition);
    vec3 refl=inverseTransformDirection(reflect(-ray,normal),viewMatrix);
    float edge=-.018+.031*sin(refl.x*29.)+.011*cos(refl.z*49.);
    float f=smoothstep(edge-.01,edge+.02,refl.y);
    float fresnel=pow(1.-abs(dot(normal,ray)),3.);
    outgoingLight=outgoingLight*.16+mix(vec3(.022,.039,.045),vec3(.093,.165,.239),f)
      *(.7+.31*sin(refl.x*8.+refl.y*14.)+fresnel);
    diffuseColor.a+=.32*fresnel;
    #include <opaque_fragment>
  `)
}
// Tileable octave noise. Red carries the broad patina, green the fine
// surface roughness and blue the directional rain and rust streaks.
function patina(){
  const n=512,bytes=new Uint8Array(n*n*4)
  let seed=765
  const noise=Float32Array.from({length:n*n},()=>((seed=Math.imul(seed,48271)>>>0)/4294967296))
  const f=(x,y)=>noise[(x&511)+n*(y&511)]
  function blend(x,y,k,l=k){
    const u=x/k,v=y/l,i=Math.floor(u),j=Math.floor(v),a=u-i,b=v-j
    return (f(i*k,j*l)*(1-a)+f((i+1)*k,j*l)*a)*(1-b)+
      (f(i*k,(j+1)*l)*(1-a)+f((i+1)*k,(j+1)*l)*a)*b
  }
  for(let y=0;y<n;y++)for(let x=0;x<n;x++){
    const i=(x+y*n)*4
    bytes[i]=blend(x,y,64)*81+blend(x,y,16)*77+blend(x,y,4)*59+f(x,y)*38
    bytes[i+1]=f(x,y)*138+blend(x,y,4)*117
    bytes[i+2]=blend(x,y,2,128)*116+blend(x,y,8,64)*81+blend(x,y,1,16)*58
    bytes[i+3]=255
  }
  const t=new T.DataTexture(bytes,n,n)
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.generateMipmaps=true
  t.minFilter=T.LinearMipmapLinearFilter
  t.magFilter=T.LinearFilter
  t.needsUpdate=true
  return t
}
const oxidation=patina()
function weather(shader){
  shader.uniforms.rustMap={value:oxidation}
  const field="varying vec3 steel;varying float unitSeed;\n"
  shader.vertexShader=field+shader.vertexShader.replace("#include <begin_vertex>",
    `#include <begin_vertex>
      steel=position;
      unitSeed=0.;
      #ifdef USE_INSTANCING
        unitSeed=fract(float(gl_InstanceID)*.618034);
      #endif
    `)
  shader.fragmentShader="uniform sampler2D rustMap;\n"+field+
    shader.fragmentShader.replace("#include <color_fragment>",`
    #include <color_fragment>
    vec2 panel=vec2(steel.x+steel.z,steel.y+steel.z*.13)+unitSeed*3.11;
    vec3 wash=texture2D(rustMap,panel*.267).rgb;
    vec3 grit=texture2D(rustMap,panel*.87).rgb;
    float rain=smoothstep(.52,.86,wash.b)*(.25+.75*grit.r);
    float dust=(1.-smoothstep(.24,2.35,steel.y))*(.18+.68*wash.r+.14*grit.g);
    float soot=smoothstep(.55,.81,wash.r)*(.4+.6*grit.r);
    diffuseColor.rgb*=(.82+.38*grit.r-.47*rain-.44*soot)*mix(vec3(1.),vec3(1.26,1.08,.89),unitSeed);
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.088,.069,.051),.41*dust);
    diffuseColor.rgb+=vec3(.042,.025,.012)*rain*grit.g;
    `).replace("#include <roughnessmap_fragment>",`
    #include <roughnessmap_fragment>
    roughnessFactor=clamp(roughnessFactor+.34*(grit.g-.5)+.26*dust,.27,.93);
    `).replace("#include <opaque_fragment>",`
    // Broad sky and ground reflections give curved tank shells and
    // painted cab shoulders different responses at grazing incidence.
    vec3 eye=normalize(vViewPosition);
    vec3 r=inverseTransformDirection(reflect(-eye,normal),viewMatrix);
    float horizon=smoothstep(-.08,.29,r.y);
    vec3 env=mix(vec3(.038,.03,.02),vec3(.11,.149,.204),horizon);
    float fres=pow(1.-clamp(dot(normal,eye),0.,1.),4.);
    outgoingLight+=env*(.028+.23*fres+.19*pow(max(0.,r.y),8.))*(1.12-roughnessFactor);
    #include <opaque_fragment>
    `)
}
paint.onBeforeCompile=weather
function halo(){
  const c=document.createElement("canvas")
  c.width=c.height=128
  const ctx=c.getContext("2d"),gradient=ctx.createRadialGradient(64,64,4,64,64,63)
  for(const [r,a] of [[0,1],[.17,.61],[.41,.2],[.7,.066],[1,0]])gradient.addColorStop(r,"rgba(255,199,100,"+a+")")
  ctx.fillStyle=gradient
  ctx.fillRect(0,0,128,128)
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  const m=new T.MeshBasicMaterial({map,transparent:true,depthWrite:false,blending:T.AdditiveBlending,toneMapped:false})
  m.onBeforeCompile=shader=>{
    shader.vertexShader="varying float facing;\n"+shader.vertexShader.replace("#include <project_vertex>",`
      #include <project_vertex>
      vec3 dir=normal;
      #ifdef USE_INSTANCING
        dir=mat3(instanceMatrix)*dir;
      #endif
      facing=dot(normalize(normalMatrix*dir),normalize(-mvPosition.xyz));
    `)
    shader.fragmentShader="varying float facing;\n"+shader.fragmentShader.replace("#include <map_fragment>",`
      #include <map_fragment>
      diffuseColor.a*=smoothstep(.23,.91,facing)*.79;
    `)
  }
  surfaces.add(m)
  return m
}
const glow=halo()

// One draw per car body series. Select the painted serial in the vertex
// shader so a long consist can retain individually lettered cars.
function stencils(){
  const c=document.createElement("canvas")
  c.width=c.height=2048
  const ctx=c.getContext("2d")
  for(let i=0;i<64;i++){
    ctx.save()
    ctx.translate((i%4)*512,Math.floor(i/4)*128)
    ctx.fillStyle="#f1ead8"
    ctx.font="bold 61px Arial"
    ctx.fillText("SPRX  "+(716128+i*7),7,58)
    ctx.font="bold 20px monospace"
    ctx.fillText("SIERRA PACIFIC    •    FREIGHT",8,91)
    ctx.fillText("SERVICE   /   CAR DEPARTMENT",8,115)
    ctx.fillRect(438,70,65,42)
    ctx.fillStyle="#232629"
    for(let j=0;j<12;j++)ctx.fillRect(442+j*5,74,j%3+1,34)
    ctx.restore()
  }
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  const mat=new T.MeshStandardMaterial({map,alphaTest:.38,roughness:.78})
  mat.onBeforeCompile=shader=>{
    shader.vertexShader=shader.vertexShader.replace("#include <uv_vertex>",`
      #include <uv_vertex>
      float id=0.;
      #ifdef USE_INSTANCING
        id=float(gl_InstanceID);
      #endif
      vMapUv=(vMapUv+vec2(mod(id,4.),15.-floor(id/4.)))/vec2(4.,16.);
    `)
  }
  surfaces.add(mat)
  return mat
}
const serial=stencils()
function batch(){
  const parts=new Map()
  function buffer(mat){
    if(!parts.has(mat))parts.set(mat,{pos:[],norm:[],rgb:[],uv:[],idx:[]})
    return parts.get(mat)
  }
  function part(geo,color,x,y,z,l,h,w,rotation,mat=paint){
    const {pos,norm,rgb,uv,idx}=buffer(mat)
    const index=pos.length/3,c=new T.Color(color)
    const q=rotation?.isQuaternion?rotation:new T.Quaternion().setFromEuler(new T.Euler(...(rotation||[])))
    const p=V(),n=V(),a=geo.attributes
    for(let i=0;i<a.position.count;i++){
      p.fromBufferAttribute(a.position,i).multiply(V(l,h,w)).applyQuaternion(q)
      n.fromBufferAttribute(a.normal,i).divide(V(l,h,w)).normalize().applyQuaternion(q)
      pos.push(p.x+x,p.y+y,p.z+z)
      norm.push(n.x,n.y,n.z)
      const ao=.86+.14*a.uv.getY(i)
      rgb.push(c.r*ao,c.g*ao,c.b*ao)
      uv.push(a.uv.getX(i),a.uv.getY(i))
    }
    if(geo.index)for(const k of geo.index.array)idx.push(index+k)
    else for(let i=0;i<a.position.count;i++)idx.push(index+i)
  }
  const box=(...a)=>part(unit,...a)
  // XY outline extruded along local Z. Rounded steel edges catch light
  // on cast housings, drawgear and thin rubber window seals.
  function casting(color,outline,depth,bevel,position,rotation=[],mat=paint,curveSegments=4){
    const geo=new T.ExtrudeGeometry(outline,{depth,bevelEnabled:bevel>0,bevelThickness:bevel,
      bevelSize:bevel,bevelSegments:2,curveSegments})
    geo.translate(0,0,-depth/2)
    part(geo,color,...position,1,1,1,rotation,mat)
    geo.dispose()
  }
  const rounded=(w,h,r)=>{
    const a=w*.5,b=h*.5
    const shape=new T.Shape()
    shape.moveTo(-a+r,-b)
    shape.lineTo(a-r,-b);shape.quadraticCurveTo(a,-b,a,-b+r)
    shape.lineTo(a,b-r);shape.quadraticCurveTo(a,b,a-r,b)
    shape.lineTo(-a+r,b);shape.quadraticCurveTo(-a,b,-a,b-r)
    shape.lineTo(-a,-b+r);shape.quadraticCurveTo(-a,-b,-a+r,-b)
    return shape
  }
  function hose(color,radius,...points){
    const curve=new T.CatmullRomCurve3(points.map(p=>V(...p)))
    const geo=new T.TubeGeometry(curve,4*(points.length-1),radius,7,false)
    part(geo,color,0,0,0,1,1,1)
    geo.dispose()
  }
  function tube(c,r,a,b,mat=paint){
    const d=V(...b).sub(V(...a)),m=V(...a).addScaledVector(d,.5)
    part(r>.065?disc:rod,c,m.x,m.y,m.z,r,d.length(),r,new T.Quaternion().setFromUnitVectors(up,d.normalize()),mat)
  }
  function pipe(c,r,...nodes){
    for(let i=1;i<nodes.length;i++)tube(c,r,nodes[i-1],nodes[i])
  }
  function panel(c,points,mat=paint,rect=[0,0,1,1]){
    const {pos,norm,rgb,uv,idx}=buffer(mat),k=pos.length/3
    const [a,b,d]=points.map(p=>V(...p))
    const n=b.sub(a).cross(d.sub(a)).normalize(),col=new T.Color(c)
    const [u,v,w,h]=rect
    for(const p of points){
      pos.push(...p)
      norm.push(n.x,n.y,n.z)
      rgb.push(col.r,col.g,col.b)
    }
    uv.push(u,v,u+w,v,u+w,v+h,u,v+h)
    idx.push(k,k+1,k+2,k,k+2,k+3)
  }
  // Convex YZ cross-sections in counterclockwise order from the nose.
  function loft(c,rings){
    const lines=rings.map(([x,profile])=>profile.map(([y,z])=>[x,y,z]))
    for(let j=1;j<lines.length;j++){
      const a=lines[j-1],b=lines[j]
      for(let i=0;i<a.length;i++){
        const k=(i+1)%a.length
        panel(c,[a[i],a[k],b[k],b[i]])
      }
    }
    for(const line of [[...lines[0]].reverse(),lines.at(-1)]){
      const v=buffer(paint),k=v.pos.length/3,col=new T.Color(c)
      for(const p of line){
        v.pos.push(...p)
        v.norm.push(line[0][0]===lines[0][0][0]?-1:1,0,0)
        v.rgb.push(col.r,col.g,col.b)
        v.uv.push(0,0)
      }
      for(let i=2;i<line.length;i++)v.idx.push(k,k+i-1,k+i)
    }
  }
  function finish(){
    const root=new T.Group()
    for(const [mat,v] of parts){
      const trimmed=mat===paint?planes.resolve(v):null
      const geo=new T.BufferGeometry()
      for(const [key,data,size] of [["position",v.pos,3],["normal",v.norm,3],["color",v.rgb,3],["uv",v.uv,2]]){
        geo.setAttribute(key,new T.Float32BufferAttribute(data,size))
      }
      geo.setIndex(v.idx)
      if(trimmed)geo.userData.trimmed=trimmed
      geo.computeBoundingSphere()
      const mesh=new T.Mesh(geo,mat)
      mesh.castShadow=mesh.receiveShadow=mat!==lamps&&mat!==glow&&mat!==glass
      root.add(mesh)
      owned.add(geo)
    }
    return root
  }
  return {box,part,tube,pipe,panel,loft,casting,rounded,hose,finish}
}

// One paint sheet per engine. The two sides have independent UV direction.
function markings(number,shortline=false){
  const canvas=document.createElement("canvas")
  canvas.width=2048
  canvas.height=1024
  const c=canvas.getContext("2d")
  const fill=(color,...rect)=>{c.fillStyle=color;c.fillRect(...rect)}
  const lettering=(str,x,y,w,h,color,style="900",font="Arial")=>{
    c.save()
    c.font=style+" 100px "+font
    c.translate(x,y)
    c.scale(w/c.measureText(str).width,h/72)
    c.fillStyle=color
    c.fillText(str,0,0)
    c.restore()
  }
  const cream="#f6e9cd",honey="#ffbd47",coal="#141c24"
  // 10.6 m access doors with rebates, latches, inspection tags and vents.
  const base=c.createLinearGradient(0,0,0,512)
  const colors=(shortline?number==="201":Number(number)%2===0)?["#351d19","#94402c","#b43824","#af311c","#5d1d17"]:
    ["#131516","#283136","#363940","#2c3336","#201e1c"]
  for(const [i,stop] of [0,.12,.34,.74,1].entries())base.addColorStop(stop,colors[i])
  fill(base,0,0,2048,512)
  for(const y of [68,363]){
    fill(coal,0,y-8,2048,44)
    fill(honey,0,y,2048,19)
    fill(cream,0,y+23,2048,3)
  }
  const road=shortline?"SHORTLINE":"SIERRA  PACIFIC"
  lettering(road,138,311,1776,152,coal,"italic 900")
  lettering(road,130,303,1776,152,cream,"italic 900")
  for(let i=0;i<16;i++){
    const x=128*i
    fill("#240e0999",x,0,4,512)
    fill("#fa987b77",x+4,0,2,510)
    for(let j=0;j<3;j++){
      fill("#3c2922",x+7,108+j*118,8,22)
      fill("#ffb276",x+8,108+j*118,8,3)
    }
    for(let j=0;j<8;j++){
      fill("#441b12",x+15,419+j*9,98,5)
      fill("#e47147",x+15,419+j*9,98,1)
    }
    fill("#331709",x+101,322,12,27)
    fill("#c4a587",x+104,322,3,22)
    if(i%3===0)fill(cream,x+76,124,28,13)
  }
  // Painted cab numerals, illuminated boards, winged nose insignia.
  fill("#ad3925",0,512,600,256)
  lettering(number,35,698,526,144,cream,"bold")
  lettering(shortline?"SL-1":"ET44AC",196,743,208,23,cream)
  fill("#0c1012",608,512,560,256)
  lettering(number,642,710,492,145,"#fff4c4","bold")
  fill("#a92e1e",1176,512,872,512)
  for(let i=0;i<3;i++)fill(honey,1198+45*i,666+i*54,828-90*i,35)
  for(const [color,r] of [[cream,167],[coal,152],[honey,136],[coal,121]]){
    c.fillStyle=color;c.beginPath();c.arc(1612,742,r,0,Math.PI*2);c.fill()
  }
  lettering(shortline?"SL":"SP",1516,793,192,100,cream,"italic 900","Georgia")
  // Deterministic oxide wash, streaks and worn paint.
  let seed=7305
  const sample=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  for(let i=0;i<5200;i++){
    fill(i%2?"#ffd6a412":"#30191413",sample()*2048,sample()*1024,1+sample()*4,sample()**4*185)
  }
  const map=new T.CanvasTexture(canvas)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  const mat=new T.MeshStandardMaterial({map,roughness:.56,metalness:.16})
  mat.onBeforeCompile=shader=>{
    weather(shader)
    // Backlit number boards stay legible after sunset.
    shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
      if(vMapUv.x>.295&&vMapUv.x<.57&&vMapUv.y>.25&&vMapUv.y<.5)
        outgoingLight+=.43*diffuseColor.rgb;
      #include <opaque_fragment>
    `)
  }
  surfaces.add(mat)
  return mat
}

function skin(b,mat,side,x,y,z,w,h,rect){
  const x0=x-w*side/2,x1=x+w*side/2,Y=y-h/2,H=y+h/2
  b.panel(0xffffff,[[x0,Y,z*side],[x1,Y,z*side],[x1,H,z*side],[x0,H,z*side]],mat,rect)
}
function face(b,mat,x,y,z,w,h,rect){
  b.panel(0xffffff,[[x,y-h/2,z+w/2],[x,y-h/2,z-w/2],[x,y+h/2,z-w/2],[x,y+h/2,z+w/2]],mat,rect)
}
function section(floor,top,width,cut=.16){
  return [[floor,-width],[top-cut,-width],[top,-width+cut],[top,width-cut],[top-cut,width],[floor,width]]
}
function kit(key,build){
  if(!cached.has(key))cached.set(key,build())
  return cached.get(key).clone()
}

function runningGear(span,loco,y){
  const {box,tube,pipe,part,rounded,casting,hose,finish}=batch()
  const axle=loco?[-span/2,0,span/2]:[-span/2,span/2]
  // Journal and wheel axis share the same tread radius above rail.
  // Cast sideframes, bolster, journal caps and brake cylinders. The
  // spring packs are helices with a dark inner core, not stacked discs.
  box(black,0,.832,0,span+.18,.215,1.784)
  box(frame,0,1.012,0,.584,.231,2.071)
  // Axle-hung traction motors, reduction housings and cable looms.
  // Interior envelopes are illustrative. Their axes use the wheel datum.
  if(loco)for(const x of axle){
    tube(ink,.256,[x-.49,y,-.58],[x-.49,y,.39])
    for(const z of [-.57,-.5,-.39,.17,.26,.35])
      tube(iron,.269,[x-.49,y,z],[x-.49,y,z+.027])
    tube(black,.379,[x,y,.388],[x,y,.628])
    tube(iron,.39,[x,y,.504],[x,y,.527])
    casting(iron,rounded(.612,.47,.115),.208,.017,[x-.414,y,.508])
    for(const z of [-.25,-.18,-.11])
      hose(black,.027,[x-.588,y-.153,z],[x-.928,.28,z],[x-.959,.874,z],[x-.72,1.11,z])
  }
  const coil=new T.Curve()
  coil.getPoint=t=>V(.09*Math.cos(10*Math.PI*t),.366*t,.09*Math.sin(10*Math.PI*t))
  const spring=new T.TubeGeometry(coil,50,.019,5,false)
  for(const s of sides){
    const z=1.02*s
    const outline=new T.Shape()
    const a=span/2
    outline.moveTo(-a-.279,.832)
    for(const [u,h] of [[-a-.232,.924],[-a+.157,.972],[-a+.316,1.021],
      [a-.316,1.021],[a-.157,.972],[a+.232,.924],[a+.279,.832],[a+.254,y-.107],
      [a-.128,y-.107],[a-.39,.412],[a-.517,.311],[-a+.517,.311],
      [-a+.39,.412],[-a+.128,y-.107],[-a-.254,y-.107]])outline.lineTo(u,h)
    outline.closePath()
    for(let i=1;i<axle.length;i++){
      const mid=(axle[i]+axle[i-1])/2
      const cut=rounded(.976,.454,.066)
      const opening=new T.Path()
      cut.getPoints(4).forEach((p,j)=>opening[j?"lineTo":"moveTo"](p.x+mid,p.y+.641))
      outline.holes.push(opening)
    }
    casting(iron,outline,.186,.019,[0,0,z])
    box(0x696152,0,.922,z+.111*s,span+.297,.041,.038)
    for(const x of axle){
      casting(frame,rounded(.451,.453,.066),.054,.016,[x,y+.064,z+.103*s])
      tube(0x746c5c,.164,[x,y,z+.119*s],[x,y,z+.182*s])
      tube(iron,.134,[x,y,z+.183*s],[x,y,z+.207*s])
      tube(rust,.102,[x,y,z+.207*s],[x,y,z+.225*s])
      for(let j=0;j<6;j++){
        const u=x+.114*Math.sin(j*Math.PI/3),v=y+.114*Math.cos(j*Math.PI/3)
        tube(bright,.018,[u,v,z+.209*s],[u,v,z+.234*s])
      }
      for(const t of sides){
        box(black,x+t*.218,y+.076,z+.11*s,.062,.376,.091)
        box(iron,x+t*.431,.571,z-.137*s,.106,.317,.114,[0,0,t*.196])
      }
      if(loco){
        for(const t of sides){
          box(0x776959,x+t*.194,y+.04,z+.155*s,.036,.374,.026)
          for(const h of [y-.109,y+.212])
            tube(bright,.023,[x+t*.191,h,z+.145*s],[x+t*.191,h,z+.185*s])
        }
        casting(0x625c52,rounded(.321,.142,.026),.058,.008,[x,y+.266,z+.115*s])
        box(frame,x,y+.262,z+.153*s,.211,.087,.017)
        for(let j=0;j<4;j++)box(bright,x-.075+.046*j,y+.265,z+.163*s,.022,.042,.005)
        hose(black,.019,[x-.061,y,z+.215*s],[x-.12,.644,z+.247*s],[x-.33,.824,z+.211*s],[x-.49,.856,z+.136*s])
      }
    }
    if(loco){
      // Outboard air cylinders, clevis pins and linkages to brake rigging.
      for(const t of sides){
        const x=t*(span/2-.075),z0=z+s*.246
        tube(frame,.134,[x,.997,z0],[x-t*.41,.997,z0])
        for(const a of [0,.09,.381]){
          tube(0x807565,.143,[x-t*a,.997,z0],[x-t*(a+.022),.997,z0])
        }
        tube(black,.075,[x,.997,z0],[x+t*.14,.997,z0])
        tube(bright,.038,[x+t*.14,.997,z0],[x+t*.417,.997,z0])
        for(const d of [-1,1]){
          box(iron,x+t*.453,.787,z0+d*.052,.075,.52,.034,[0,0,t*.214])
        }
        tube(rust,.052,[x+t*.408,.995,z0-.094],[x+t*.408,.995,z0+.094])
        hose(black,.023,[x-t*.31,1.05,z0],[x-t*.472,1.16,z0],[x-t*.501,1.18,z])
      }
      pipe(0x8b735b,.015,[-1.59,1.091,z+s*.17],[1.54,1.091,z+s*.17],[1.72,1.04,z])
      for(let j=-4;j<=4;j++)
        tube(iron,.023,[j*.362,1.091,z+s*.091],[j*.362,1.091,z+s*.192])
    }
    for(let i=1;i<axle.length;i++){
      const mid=(axle[i]+axle[i-1])/2
      for(const sign of sides){
        box(iron,mid+sign*.521,.617,z+.085*s,.141,.566,.104,[0,0,-sign*.285])
        for(const y0 of [.345,.912])box(0x786656,mid+sign*.391,y0,z+.133*s,.075,.053,.029)
      }
      for(let j=-1;j<=1;j++){
        const u=mid+j*.216
        tube(black,.077,[u,.407,z+.024*s],[u,.776,z+.024*s])
        part(spring,0x756756,u,.407,z+.033*s,1,1,1)
      }
      tube(frame,.111,[mid-.364,.793,z+.145*s],[mid+.277,.793,z+.145*s])
      tube(iron,.128,[mid+.215,.793,z+.145*s],[mid+.258,.793,z+.145*s])
      tube(bright,.046,[mid+.261,.793,z+.145*s],[mid+.472,.793,z+.145*s])
      pipe(black,.022,[mid-.287,.817,z+.238*s],[mid-.397,.963,z+.241*s],[mid-.764,.991,z+.193*s])
    }
  }
  spring.dispose()
  return finish()
}
function wheelset(gauge,r,loco,section=false){
  const {tube,part,box,finish}=batch()
  tube(iron,.089,[0,0,-1],[0,0,section?.39:1])
  for(const s of sides){
    if(section&&s===1)continue
    const z=s*(gauge/2+.037)
    function turned(points,metal){
      const geo=new T.LatheGeometry(points.map(p=>new T.Vector2(...p)),loco?72:96)
      part(geo,metal,0,0,z,1,1,1,[s*Math.PI/2,0,0])
      geo.dispose()
    }
    if(loco){
      // Revolve the tread, fillets, rim and dished web as a single wheel.
      // Radius at rail centre is nominal. Flange and web are visual only.
      const profile=[
        [.095,-.119],[.176,-.119],[.194,-.095],[.207,-.043],
        [.253,-.027],[r-.133,-.05],[r-.093,-.096],[r+.009,-.096],
        [r+.026,-.087],[r+.029,-.077],[r+.024,-.066],[r+.006,-.051],
        [r+.001,-.039],[r,0],[r-.002,.054],[r-.009,.066],
        [r-.059,.066],[r-.078,.058],[r-.099,.014],[r-.136,.002],
        [.266,.028],[.203,.064],[.191,.095],[.181,.112],[.095,.112]]
      // Share section knots along the material boundaries. The polished
      // surface is the rolling surface, exactly at r, with no overlay.
      turned(profile.slice(0,13),frame)
      turned(profile.slice(12,16),0xbdb6aa)
      turned(profile.slice(15),frame)
      box(ivory,0,r-.035,z+s*.067,.032,.048,.003)
      tube(iron,.126,[0,0,z],[0,0,z+s*.216])
      continue
    }
    // One continuous dished section. The rolling band and its fillet
    // meet at shared rings. A painted index starts at the contact point.
    const profile=[[.089,-.116],[.167,-.116],[.188,-.091],[.198,-.038],
      [.219,-.018],[.282,-.039],[.337,-.067],[.355,-.091],[.372,-.096],
      [r+.013,-.096],[r+.028,-.082],[r+.025,-.073],[r+.009,-.058],
      [r+.002,-.044],[r,0],[r-.002,.05],[r-.006,.059],[r-.013,.064],
      [r-.071,.064],[r-.084,.056],[r-.101,.02],[.328,-.006],[.294,-.009],
      [.264,.002],[.225,.025],[.199,.052],[.186,.105],[.173,.117],[.089,.117]]
    turned(profile.slice(0,14),0x584a40)
    turned(profile.slice(13,17),0xc6c3b7)
    turned(profile.slice(16,20),0x76675a)
    turned(profile.slice(19,26),0x463d36)
    turned(profile.slice(25),0x72675b)
    box(gold,0,-(r-.042),z+.065*s,.046,.053,.0025)
    box(ivory,.034,-(r-.042),z+.065*s,.008,.053,.0025)
    // Bearing seal, stepped end cap and triangular bolt pattern.
    turned([[.091,.107],[.114,.107],[.126,.126],[.126,.143],[.116,.149],
      [.116,.18],[.107,.185],[.107,.22],[.095,.233],[.09,.233]],frame)
    tube(iron,.097,[0,0,z+.222*s],[0,0,z+.253*s])
    tube(0x373531,.082,[0,0,z+.252*s],[0,0,z+.26*s])
    for(let i=0;i<3;i++){
      const x=.053*Math.cos(i*2*Math.PI/3),y=.053*Math.sin(i*2*Math.PI/3)
      tube(black,.023,[x,y,z+.259*s],[x,y,z+.265*s])
      tube(bright,.018,[x,y,z+.264*s],[x,y,z+.28*s])
    }
  }
  return finish()
}

// Hypothetical single-sided tread brake. Concentric liner sections,
// backing, keyed carrier, beam and retaining pins, dimensions in metres.
function brakeBeam(gauge,r){
  const {tube,casting,rounded,finish}=batch()
  function section(inner,outer,from,to){
    const shape=new T.Shape()
    shape.moveTo(inner*Math.cos(from),inner*Math.sin(from))
    for(let j=0;j<=24;j++){
      const a=from+(to-from)*j/24
      shape.lineTo(outer*Math.cos(a),outer*Math.sin(a))
    }
    for(let j=24;j>=0;j--){
      const a=from+(to-from)*j/24
      shape.lineTo(inner*Math.cos(a),inner*Math.sin(a))
    }
    return shape
  }
  const center=gauge/2+.037
  tube(frame,.043,[r+.117,0,-center],[r+.117,0,center])
  for(const s of sides){
    const z=s*center
    for(const a of [-.356,-.117,.122])
      casting(0xb06e42,section(r+.003,r+.038,a,a+.231),.073,.002,[0,0,z])
    casting(0x66564a,section(r+.041,r+.064,-.36,.36),.093,.003,[0,0,z])
    casting(iron,section(r+.068,r+.09,-.294,.294),.071,.005,[0,0,z])
    casting(frame,rounded(.119,.15,.022),.108,.006,[r+.107,0,z])
    for(const y of [-.125,.125]){
      const x=r+.064
      tube(black,.023,[x,y,z-.055],[x,y,z+.055])
      tube(bright,.013,[x,y,z-.063],[x,y,z+.063])
    }
    tube(0x9b835e,.03,[r+.116,0,z-.074],[r+.116,0,z+.074])
    tube(iron,.019,[r+.116,0,z-.084],[r+.116,0,z+.084])
  }
  return finish()
}

// Offset jaw, guard arm, pin and release lever in the coupler pocket.
function knuckle(){
  const b=batch(),{tube,box,casting,rounded,hose}=b
  // Coordinates relative to the common pulling plane. Opposed hooks
  // reach across it on opposite sides. Fine casting details are illustrative.
  const top=[Math.PI/2,0,0],metal=0x805d42
  function steel(c,points,depth,y,r){
    const section=new T.Shape(points.map(p=>new T.Vector2(...p)))
    casting(c,section,depth,r,[0,y,0],top)
  }
  box(0x50473d,-.376,0,0,.408,.174,.188)
  const guard=[[-.336,-.078],[-.196,-.155],[-.073,-.213],[.042,-.221],[.091,-.184],
    [.051,-.161],[-.047,-.161],[-.143,-.093],[-.168,.045],[-.211,.122],[-.336,.089]]
  steel(metal,guard,.194,0,.014)
  const cheek=[[-.321,-.065],[-.202,-.123],[-.139,-.108],[-.091,.052],[-.024,.105],
    [-.029,.147],[-.072,.182],[-.163,.17],[-.226,.095],[-.321,.083]]
  for(const sign of sides){
    steel(0x926445,cheek,.031,.112*sign,.009)
    tube(0x635348,.057,[-.092,.107*sign,.116],[-.092,.142*sign,.116])
    tube(0xb49972,.033,[-.092,.14*sign,.116],[-.092,.158*sign,.116])
    casting(0x3c3028,rounded(.111,.051,.023),.003,.001,[-.22,.138*sign,.008],top)
  }
  steel(0x694932,[[-.145,.058],[-.122,.14],[-.062,.151],[.045,.126],[.122,.065],
    [.114,.022],[.069,.012],[.023,.061],[-.037,.076],[-.105,.031]],.167,.001,.008)
  tube(0x846244,.058,[-.093,-.096,.117],[-.093,.096,.117])
  tube(iron,.013,[-.093,.153,.05],[-.093,.153,.181])
  tube(black,.022,[-.24,-.151,0],[-.24,-.2,0])
  for(let j=0;j<3;j++){
    const ring=new T.TorusGeometry(.027,.006,6,16)
    b.part(ring,iron,-.24,-.208-.043*j,0,.76,1,1,[0,j%2*Math.PI/2,0])
    ring.dispose()
  }
  // Sagging hose halves move with the connection. No air flow model.
  tube(frame,.033,[-.55,-.068,.286],[-.393,-.068,.286])
  tube(metal,.042,[-.406,-.068,.286],[-.349,-.101,.265])
  box(wine,-.39,-.015,.286,.128,.015,.024)
  hose(0x151619,.028,[-.351,-.1,.265],[-.29,-.233,.192],
    [-.225,-.354,.117],[-.141,-.412,.058],[-.04,-.438,.008])
  tube(0x937451,.037,[-.082,-.429,.027],[-.025,-.441,.004])
  tube(iron,.055,[-.027,-.441,.004],[0,-.441,0])
  return b.finish()
}
function coupler(b,x,s){
  const {box,tube}=b
  box(black,x-s*.471,.89,0,.26,.41,.505)
  box(iron,x-s*.443,.693,0,.25,.053,.483)
  for(const t of sides){
    box(0x64574a,x-s*.356,.889,t*.204,.076,.372,.053)
    for(const y of [.755,1.022]){
      tube(iron,.022,[x-s*.322,y,t*.204],[x-s*.295,y,t*.204])
    }
  }
}

function cab(b,mat){
  const {box,loft,rounded,casting,tube,pipe,hose}=b
  const front=[0,Math.PI/2,0]
  const frameWindow=(p,w,h,rotation)=>{
    const seal=rounded(w,h,.105)
    seal.holes.push(rounded(w-.103,h-.099,.079))
    casting(black,seal,.047,.009,p,rotation)
    casting(0x486575,rounded(w-.075,h-.071,.083),.007,0,p,rotation,glass)
  }
  // A hollow cab. Leave actual apertures for the glazing, with jambs,
  // center post, headliner, control desk, displays and suspended seats.
  loft(red,[[4.71,section(1.64,3.42,1.39,.07)],[5.12,section(1.64,3.42,1.506,.07)],
    [7.745,section(1.64,3.42,1.506,.07)],[8.013,section(1.64,3.42,1.417,.07)]])
  box(frame,4.956,3.814,0,.11,.978,2.96)
  box(ink,6.5,4.255,0,3.1,.081,2.98)
  box(red,8.016,3.817,0,.122,.936,.098)
  box(ink,7.649,3.404,0,.65,.076,2.767)
  loft(red,[[4.72,section(4.236,4.802,1.53,.343)],[7.887,section(4.236,4.802,1.53,.343)],
    [8.097,section(4.236,4.749,1.467,.316)]])
  box(iron,6.22,4.849,0,1.33,.077,1.06)
  for(const x of [5.77,6.1,6.46])tube(bright,.074,[x,4.879,0],[x,4.893,0])
  // Tall wide nose with clipped corners and an anti-glare top.
  const snout=(w,h)=>[[1.63,-w],[h-.296,-w],[h,-.19],[h,.19],[h-.296,w],[1.63,w]]
  loft(red,[[7.947,snout(1.438,3.51)],[9.465,snout(1.434,3.44)],[9.867,snout(1.27,3.384)]])
  for(const s of sides){
    const z=s*.703
    box(red,5.18,3.817,s*1.468,.411,.936,.085)
    box(red,7.563,3.817,s*1.468,.489,.936,.085)
    box(red,7.906,3.817,s*1.417,.302,.936,.144,[0,s*.3,0])
    box(red,8.012,3.817,s*1.385,.107,.932,.116)
    box(red,6.329,3.395,s*1.482,2.014,.127,.075)
    frameWindow([8.04,3.838,z],1.323,.836,front)
    frameWindow([6.352,3.837,1.516*s],2.016,.854,[])
    box(ink,6.487,3.833,s*1.556,.076,.81,.039)
    box(bright,6.514,3.833,s*1.58,.013,.804,.009)
    box(ink,6.317,4.267,s*1.61,2.113,.046,.454,[-s*.16,0,0])
    box(iron,6.317,4.231,s*1.83,2.117,.033,.025)
    box(ink,8.148,4.282,z,.318,.034,1.334,[0,0,-.082])
    casting(black,rounded(.903,.307,.078),.092,.018,[8.103,4.516,s*.619],front)
    face(b,mat,8.17,4.516,s*.619,.83,.258,[.3,.256,.265,.241])
    // Console lamps, structural handholds, seat headrests and sun visors.
    casting(0x594b40,rounded(.605,.612,.081),.131,.021,[6.064,3.56,z],front)
    casting(0x4d4039,rounded(.368,.23,.062),.132,.024,[6.063,3.947,z],front)
    box(iron,6.034,3.599,z,.12,.43,.041)
    box(0x242e32,7.509,3.499,z,.336,.294,.783,[0,0,-.162])
    box(0x395a62,7.322,3.532,z,.016,.155,.33,[0,0,-.162])
    for(let j=0;j<5;j++)box(j===1?gold:bright,7.342,3.589,z-.319+j*.035,.018,.026,.018)
    box(0x362f29,7.886,4.126,z,.04,.157,1.196,[0,0,.09])
    tube(black,.021,[8.113,4.257,z-.22*s],[8.114,3.717,z+.143*s])
    tube(black,.017,[8.116,3.717,z+.143*s],[8.116,3.491,z+.232*s])
    tube(ink,.017,[8.13,3.994,z+.04*s],[8.13,3.497,z+.297*s])
    tube(black,.031,[8.09,4.217,z-.22*s],[8.158,4.217,z-.22*s])
    pipe(iron,.015,[8.148,3.409,z-.47*s],[8.266,3.408,z-.47*s],[8.266,3.408,z+.466*s],[8.148,3.409,z+.466*s])
    skin(b,mat,s,6.328,2.823,1.515,1.496,.636,[.002,.254,.287,.242])
    for(let j=0;j<3;j++){
      box(wine,5.32+j*.83,2.035,1.514*s,.785,.631,.027)
      for(let k=0;k<8;k++)box(red,5.32+j*.83,1.827+k*.058,1.54*s,.67,.031,.063,[-.28*s,0,0])
      box(iron,5.64+j*.83,1.738,1.545*s,.06,.083,.022)
    }
    pipe(ink,.022,[7.04,4.02,s*1.51],[7.31,4.05,s*1.846],[7.31,3.4,s*1.846],[7.04,3.43,s*1.51])
    casting(frame,rounded(.194,.435,.033),.046,.012,[7.31,3.764,s*1.819],[0,s*.49,0])
    for(const x of [7.354,7.448])box(wine,x,2.963,s*1.516,.018,2.493,.012)
    // Access hatches, grab irons with welded returns and latch plates.
    for(const x of [8.06,8.952,9.413]){
      box(wine,x,2.384,s*1.447,.015,1.388,.013)
      for(const y of [1.823,2.225,2.846])box(red,x,y,s*1.46,.057,.108,.043)
    }
    for(let j=0;j<4;j++){
      const y=2.394+j*.164
      pipe(iron,.018,[8.219,y,1.44*s],[8.219,y,1.534*s],[8.694,y,1.534*s],[8.694,y,1.44*s])
    }
    box(gold,9.154,1.896,s*1.447,.164,.108,.012)
    for(let i=0;i<3;i++)box(ink,9.154,1.872+.024*i,s*1.459,.127,.009,.014)
  }
  // Break up the face with an inset walk-through door and a chain gate.
  face(b,mat,9.878,2.398,0,2.493,1.198,[.577,.006,.421,.49])
  for(const z of [-.927,-.14]){
    box(wine,9.897,2.49,z,.024,1.612,.026)
    for(const y of [1.853,2.473,3.066]){
      box(red,9.925,y,z,.041,.126,.136)
      tube(iron,.018,[9.95,y-.093,z],[9.95,y+.093,z])
    }
  }
  box(ink,9.934,3.015,0,.147,.508,.355)
  box(red,9.937,3.056,.464,.115,.254,.268)
  box(black,10.01,3.087,.464,.054,.159,.228)
  pipe(iron,.019,[9.924,2.915,.465],[10.012,2.83,.465],[10.012,2.46,.465])
  box(wine,9.925,2.358,.51,.051,.218,.114)
  hose(black,.019,[9.969,2.73,-.145],[10.056,2.36,.036],[10.133,2.248,.305],[9.951,2.492,.52])
}

function engineBody(d,mat,lead){
  const b=batch(),{box,tube,pipe,loft,part,hose}=b
  const front=d.l/2-.55
  box(black,0,1.265,0,d.l-1.42,.34,2.57)
  box(ink,0,1.49,0,d.l-2.9,.19,d.w-.11)
  box(frame,0,1.612,0,d.l-2.95,.075,d.w-.1)
  const tank=[[.32,-.93],[.49,-1.24],[1.25,-1.24],[1.25,1.24],[.49,1.24],[.32,.93]]
  loft(frame,[[-3.93,tank],[3.93,tank]])
  for(const s of sides){
    box(gold,0,1.495,1.508*s,d.l-2.97,.089,.024)
    box(ivory,0,1.567,1.509*s,d.l-2.98,.026,.025)
    for(let i=-9;i<=9;i++)box(bright,i,1.52,1.525*s,.053,.035,.02)
    for(const x of [-2,1.6]){
      tube(iron,.183,[x-1.46,1.03,1.295*s],[x+1.46,1.03,1.295*s])
      for(const t of sides)tube(black,.203,[x+t*.95,1.03,1.295*s],[x+t*.95+.055,1.03,1.295*s])
    }
    for(const x of [-3.74,-1,2.81,3.67])box(black,x,.79,1.258*s,.092,.68,.04)
    box(black,2.19,.95,s*1.34,.59,.66,.29)
    box(ivory,2.13,.97,s*1.493,.25,.115,.02)
    pipe(iron,.04,[3.8,.71,s*1.26],[3.92,1.04,s*1.37],[4.5,1.04,s*1.37])
  }
  // High hood, cooling grilles and overhanging radiator wings.
  loft(wine,[[-9.69,section(1.64,4.12,.96)],[-9.38,section(1.64,4.38,1.045)],
    [4.78,section(1.64,4.38,1.045)]])
  loft(ink,[[-9.55,section(4.03,4.42,1.07)],[-1.88,section(4.03,4.42,1.07)],
    [-1.44,section(4.03,4.71,1.07)],[3.87,section(4.03,4.71,1.07)],[4.47,section(4.03,4.42,1.07)]])
  const wing=[[3.14,-1.03],[4.09,-1.54],[4.47,-1.54],[4.54,-1.37],[4.54,1.37],[4.47,1.54],[4.09,1.54],[3.14,1.03]]
  loft(frame,[[-9.49,wing],[-4.24,wing]])
  // Rear access door, radiator service ladder and light cluster.
  box(red,-9.715,2.843,0,.056,2.302,.928)
  box(wine,-9.752,2.864,0,.025,2.191,.813)
  for(let j=0;j<10;j++)box(red,-9.771,2.124+.067*j,0,.036,.037,.707)
  for(const s of sides){
    pipe(iron,.019,[-9.77,1.774,s*.521],[-9.86,1.774,s*.521],[-9.86,3.849,s*.521],[-9.77,3.849,s*.521])
    for(let j=0;j<7;j++)pipe(iron,.017,[-9.703,1.957+j*.314,s*.594],[-9.864,1.957+j*.314,s*.594],[-9.864,1.957+j*.314,s*.935],[-9.703,1.957+j*.314,s*.935])
    box(black,-9.789,3.71,s*.224,.117,.285,.295)
    tube(iron,.12,[-9.844,3.71,s*.224],[-9.889,3.71,s*.224])
    tube(bright,.087,[-9.891,3.71,s*.224],[-9.909,3.71,s*.224])
  }
  b.panel(ivory,[[-9.803,2.913,-.388],[-9.803,2.913,.388],[-9.803,3.195,.388],[-9.803,3.195,-.388]],mat,[.3,.256,.265,.241])
  for(const s of sides){
    skin(b,mat,s,-.78,2.854,1.051,11.02,2.41,[.002,.502,.996,.496])
    for(let j=0;j<6;j++){
      const x=-9.23+j*.49
      box(red,x,2.36,1.06*s,.465,1.4,.055)
      for(let i=0;i<8;i++)box(wine,x,2.08+i*.051,s*1.095,.354,.028,.014)
      box(gold,x,2.26,s*1.107,.46,.11,.012)
    }
    for(const [x,y,w,h,z] of [[-6.86,4.266,5.16,.341,1.55],[3.36,4.255,1.86,.518,1.083],[-2.79,3.91,1.92,.44,1.07]]){
      box(black,x,y,z*s,w,h,.026)
      for(let j=1;j<=7;j++)box(iron,x,y-h/2+j*h/8,(z+.02)*s,w,.013,.04)
      for(let j=0;j<=Math.round(w/.35);j++)box(ink,x-w/2+.35*j,y,(z+.052)*s,.035,h,.032)
    }
    for(let i=0;i<9;i++){
      const x=-9.18+i*.58
      box(black,x,3.65,1.33*s,.52,1.02,.046,[s*.49,0,0])
      for(let j=0;j<6;j++)box(iron,x-.219+j*.088,3.65,1.363*s,.014,1.03,.02,[s*.49,0,0])
    }
    for(let i=0;i<16;i++)tube(frame,.024,[-9.75+i*.975,1.59,1.495*s],[-9.75+i*.975,2.68,1.495*s])
    for(const y of [2.13,2.68])tube(y>2.5?bright:ink,.022,[-9.81,y,1.495*s],[4.99,y,1.495*s])
  }
  for(const x of [-8.19,-5.58]){
    tube(black,1.02,[x,4.54,0],[x,4.61,0])
    for(let i=0;i<9;i++){
      const a=i*2*Math.PI/9
      box(iron,x+.576*Math.cos(a),4.618,.576*Math.sin(a),.694,.022,.171,[0,-a,.026])
    }
    tube(frame,.245,[x,4.607,0],[x,4.693,0])
    for(let j=-7;j<=7;j++){
      const z=j*.125,span=Math.sqrt(1-z*z)
      tube(iron,.014,[x-span,4.703,z],[x+span,4.703,z])
      tube(ink,.013,[x+z,4.724,-span],[x+z,4.724,span])
    }
  }
  for(const s of sides){
    for(let j=0;j<15;j++){
      const x=-5.994+j*.688
      const z=s*1.067
      for(const y of [1.917,2.578,3.23,3.818])box(frame,x,y,z,.042,.108,.036)
      tube(iron,.013,[x+.507,2.394,z],[x+.507,2.563,z])
    }
    for(let j=0;j<4;j++){
      box(0x262e36,1.429+j*.672,4.369,s*1.076,.62,.47,.029)
      for(let n=0;n<7;n++)box(iron,1.429+j*.672,4.221+n*.051,s*1.101,.551,.016,.024)
    }
    for(const x of [-3.517,-2.42,1.182,3.019]){
      box(iron,x,.741,s*1.243,.086,.841,.054)
      box(frame,x,.688,s*1.287,.157,.193,.032)
      for(const y of [.64,.74])tube(bright,.024,[x,y,s*1.309],[x,y,s*1.345])
    }
    hose(black,.043,[-3.479,1,s*1.393],[-3.756,.862,s*1.361],[-3.593,.568,s*1.306],[-3.146,.472,s*1.281])
    pipe(iron,.033,[-3.707,1.28,s*1.453],[-3.454,1.143,s*1.473],[3.077,1.143,s*1.473],[3.42,.804,s*1.379])
  }
  // Cluster of flared air horns on the lowered rear hood section.
  const bell=new T.CylinderGeometry(.126,.043,.296,14)
  for(const [z,s] of [[-.566,1],[-.281,-1],[0,1],[.281,-1],[.566,1]]){
    box(iron,-2.71,4.539,z,.104,.224,.121)
    tube(black,.071,[-2.89,4.679,z],[-2.515,4.679,z])
    part(bell,iron,-2.71+s*.307,4.679,z,1,1,1,[0,0,-s*Math.PI/2])
    tube(black,.106,[-2.71+s*.455,4.679,z],[-2.71+s*.464,4.679,z])
  }
  bell.dispose()
  box(iron,.1,4.75,0,1.79,.09,1.53)
  box(black,.1,4.827,0,1.37,.068,1.1)
  for(let j=0;j<6;j++)box(iron,-.47+j*.22,4.87,0,.044,.04,1.12)
  cab(b,mat)
  for(const s of sides){
    const x=s*front
    box(ink,x-s*.43,1.44,0,.985,.307,2.34)
    box(gold,x+s*.065,1.45,0,.028,.102,2.31)
    box(black,x-s*.116,.984,0,.29,.748,2.48)
    for(const t of sides){
      box(0x373633,x+s*.127,.392,.644*t,.097,.488,1.35,[0,s*t*.153,s*.25])
      box(black,x+s*.163,.184,.642*t,.117,.057,1.336,[0,s*t*.153,0])
      box(0x45413b,x+s*.086,.609,1.116*t,.175,.347,.33,[0,s*t*.154,s*.16])
      tube(0x573f37,.062,[x+s*.077,1.103,t*.477],[x+s*.179,1.103,t*.477])
      box(ink,x+s*.169,1.114,.919*t,.129,.084,.561,[0,t*.136,-s*.079])
      pipe(iron,.019,[x+s*.226,.985,t*.331],[x+s*.232,1.123,t*.566],[x+s*.223,1.185,t*1.247],[x+s*.234,1.043,t*1.252])
      for(let j=0;j<6;j++)box(bright,x+s*(.28-.025*j),.25,t*(.32+j*.164),.038,.043,.038)
    }
    box(black,x+s*.038,.88,0,.131,.531,.706)
    coupler(b,x+s*.55,s)
    box(ivory,x+s*.047,1.186,0,.021,.099,.217)
    for(let i=0;i<3;i++)box(ink,x+s*.059,1.156+.021*i,0,.01,.009,.177)
    hose(black,.036,[x+s*.157,.737,-.308],[x+s*.322,.383,-.389],[x+s*.419,.223,-.12],[x+s*.438,.258,.066])
    tube(iron,.055,[x+s*.438,.258,.066],[x+s*.424,.287,.154])
    for(let i=0;i<=22;i++){
      const z=-.434+i*.0394,y=2.5-.204*(1-(z/.436)**2)
      tube(i%2?iron:bright,.014,[x-s*.048,y,z-.024],[x-s*.048,y,z+.022])
    }
    for(const t of sides){
      // Sloped steel stringers connect the outer tread noses to the deck.
      for(const edge of [1.084,1.532]){
        box(frame,x-s*.559,.913,t*edge,.115,1.675,.048,[0,0,s*.607])
        for(let j=0;j<5;j++){
          const a=x-s*(.144+j*.18),y=.32+j*.259
          tube(iron,.023,[a,y,edge*t],[a,y,(edge+.046)*t])
        }
      }
      for(let j=0;j<5;j++){
        const a=x-s*(.134+j*.18),y=.32+j*.259
        box(frame,a,y,t*1.311,.363,.071,.519)
        box(gold,a+s*.18,y,t*1.311,.032,.042,.509)
      }
      for(const z of [1.093,1.53])pipe(ivory,.024,[x-s*.04,.39,t*z],[x-s*.04,1.656,t*z],[x-s*.93,2.461,t*z],[x-s*1.548,2.461,t*z],[x-s*1.548,2.461,t*.99])
      pipe(ivory,.026,[x-s*.045,1.6,t*1.076],[x-s*.045,2.363,t*1.076],[x-s*.045,2.505,t*.91],[x-s*.045,2.505,t*.448],[x-s*.045,1.614,t*.448])
      for(let j=0;j<3;j++){
        const z=t*(.53+j*.165)
        hose(0x1b1a19,.034,[x+s*.127,1.124,z],[x+s*.26,.978,z+.081*t],[x+s*.244,.615,z+.119*t],[x+s*.225,.479,z+.072*t])
        box(iron,x+s*.225,.474,z+.072*t,.073,.097,.087)
      }
    }
  }
  for(const [x,y,z] of [[10.02,3.104,0],[10.02,2.905,0],[front+.072,1.76,.852],[front+.072,1.76,-.852]]){
    tube(ink,.136,[x-.273,y,z],[x,y,z])
    tube(iron,.116,[x,y,z],[x+.019,y,z])
    tube(lead?0xfff5cd:bright,.089,[x+.019,y,z],[x+.044,y,z],lead?lamps:paint)
    if(lead){
      part(dome,0xfffcde,x+.047,y,z,.042,.086,.086,[],lamps)
      face(b,glow,x+.105,y,z,1.27,1.27,[0,0,1,1])
    }
  }
  return b.finish()
}

// BDX-0092. Illustrative horizontal cylinder. The .05 m² piston acts
// toward -X. Use a slotted lever so the pin can translate on a straight
// line while the lever turns around its fixed pivot at z=.39.
function serviceCylinder({box,tube,pipe,hose,part}){
  const y=.88,z=.69
  const axial=(color,r,a,b)=>tube(color,r,[a,y,z],[b,y,z])
  axial(0x49545a,.138,.563,1.277)
  axial(ink,.163,1.268,1.289)
  axial(iron,.166,1.292,1.316)
  axial(black,.144,1.286,1.299)
  axial(ink,.167,.529,.557)
  axial(iron,.163,.561,.585)
  axial(rust,.149,.553,.572)
  part(dome,frame,1.313,y,z,.102,.139,.139)
  part(dome,frame,.533,y,z,.084,.137,.137)
  for(let i=0;i<12;i++){
    const a=Math.PI/6*(i+.5),h=y+.149*Math.sin(a),w=z+.149*Math.cos(a)
    for(const x of [.52,1.26]){
      tube(iron,.009,[x,h,w],[x+.077,h,w])
      tube(bright,.013,[x-.006,h,w],[x+.012,h,w])
      tube(rust,.014,[x+.062,h,w],[x+.081,h,w])
    }
  }
  axial(iron,.068,.419,.479)
  axial(0xa87b47,.053,.399,.426)
  axial(black,.039,.384,.405)
  for(const x of [.732,1.138]){
    axial(ink,.146,x-.025,x+.025)
    box(frame,x,1.032,.432,.096,.089,.594)
    tube(iron,.019,[x,1.029,.839],[x,.85,.839])
    tube(bright,.028,[x,.995,.839],[x,1.028,.839])
  }
  // Inlet, hose ferrules, distribution block and branch to the tank.
  box(0x614738,1.699,.899,.592,.32,.251,.241)
  for(let i=0;i<4;i++)box(iron,1.61+i*.061,.897,.711,.025,.194,.033)
  tube(0xa8774e,.035,[1.366,y,z],[1.462,y,z])
  hose(black,.021,[1.45,y,z],[1.496,.802,.783],[1.604,.783,.809],[1.636,.85,.72])
  pipe(iron,.018,[1.82,.85,.586],[1.933,.793,.597],[1.933,.802,-.414],[-1.243,.802,-.49])
  pipe(0x8c6840,.018,[1.713,.819,.561],[1.697,.733,.304],[1.697,.995,.303])
  box(frame,.155,.983,.328,.125,.077,.316)
  tube(iron,.034,[.155,.811,.39],[.155,1.006,.39])
  // A fixed stroke scale with 10 mm graduations.
  for(const x of [.009,.201]){
    box(iron,x,.731,.572,.027,.029,.469)
    box(frame,x,.847,.345,.032,.241,.029)
    tube(bright,.007,[x,.737,.797],[x,.737,.818])
  }
  box(frame,.105,.737,.803,.212,.052,.013)
  for(let i=0;i<=10;i++)
    box(i%5?bright:gold,.155-.01*i,.743,.811,.003,i%5?.016:.034,.006)
}
function pushrod(){
  const {box,tube,finish}=batch()
  tube(0xc0c7c8,.027,[.208,.88,.69],[.627,.88,.69])
  tube(0x926335,.041,[.201,.88,.69],[.263,.88,.69])
  box(iron,.217,.88,.69,.044,.126,.082)
  for(const h of [.834,.926]){
    box(iron,.156,h,.69,.135,.031,.083)
    tube(iron,.042,[.098,h-.016,.69],[.098,h+.016,.69])
  }
  tube(bright,.022,[.155,.796,.69],[.155,.962,.69])
  tube(rust,.033,[.155,.946,.69],[.155,.974,.69])
  box(gold,.155,.81,.742,.014,.073,.117)
  return finish()
}
function brakeLever(){
  const {box,tube,finish}=batch()
  tube(rust,.052,[0,-.032,0],[0,.032,0])
  box(0x926136,0,0,.116,.064,.05,.239)
  for(const x of sides)box(iron,.034*x,0,.296,.023,.046,.161)
  box(iron,0,0,.375,.083,.044,.025)
  return finish()
}

// Brake rig, handwheel, draft pocket, end platforms and train line.
function underframe(b,d){
  const {box,tube,pipe,part}=b
  const reach=d.l/2-.587
  box(ink,0,1.056,0,d.l-1.01,.232,.394)
  for(const s of sides){
    const x=reach*s
    coupler(b,s*d.l/2,s)
    box(frame,x-s*.377,1.162,0,1.17,.078,d.w-.296)
    for(const t of sides){
      const z=(d.w/2-.193)*t
      box(iron,x-s*.396,1.092,z,.91,.137,.082)
      pipe(frame,.026,[x,1.16,z],[x,2.093,z],[x-s*.09,2.176,z],[x-s*.09,2.176,0])
      pipe(iron,.023,[x,1.704,z],[x,1.704,t*.289],[x,1.173,t*.289])
      pipe(iron,.026,[x,1.179,z],[x,.45,z],[x-s*.421,.45,z],[x-s*.421,1.179,z])
      tube(iron,.019,[x,.82,z],[x-s*.421,.82,z])
      tube(0x37312f,.027,[x-.04*s,.944,.32*t],[x-.04*s,.826,t*.286])
    }
  }
  for(const s of sides)tube(iron,.035,[-reach,.997,.303*s],[reach,.997,.303*s])
  tube(iron,.18,[-1.71,.849,-.65],[-.754,.849,-.65])
  serviceCylinder(b)
  for(const x of [-1.58,-.879]){
    const z=-.65
    box(frame,x,1.035,z*.51,.086,.127,.888)
    pipe(iron,.023,[x,1.058,z-.182],[x,.681,z-.142],[x,.645,z+.113],[x,1.052,z+.19])
  }
  box(rust,reach,1.869,.687,.137,.356,.198)
  const torus=new T.TorusGeometry(.223,.023,6,24)
  part(torus,0x895032,reach+.181,1.916,.687,1,1,1,[0,Math.PI/2,0])
  torus.dispose()
  for(let i=0;i<6;i++){
    const a=i*Math.PI/3
    tube(iron,.015,[reach+.181,1.916,.687],[reach+.181,1.916+.221*Math.cos(a),.687+.221*Math.sin(a)])
  }
}

function tankBody(d,m){
  const b=batch(),{box,tube,part,pipe}=b
  const r=m.size.diameter/2,half=(m.size.barrel-.95)/2,y=Math.min(1.13+r,d.h-.49-r)
  const barrel=/stainless/i.test(m.model)?0xa5a399:0x313438
  // Single tangent shell. A capped cylinder and two full ellipsoids
  // intersected near the shoulders, most visibly when backlit.
  const head=Array.from({length:17},(_,i)=>{
    const t=i*Math.PI/32
    return new T.Vector2(i===16?0:r*Math.cos(t),half+.475*Math.sin(t))
  })
  const shell=new T.LatheGeometry([...head.map(p=>new T.Vector2(p.x,-p.y)).reverse(),...head],96)
  part(shell,barrel,0,y,0,1,1,1,[0,0,-Math.PI/2])
  shell.dispose()
  function band(x,width,depth,c){
    // Follow the same facets as the barrel. No end discs through the tank.
    const lip=new T.LatheGeometry([[r,-width],[r+depth,-width*.72],
      [r+depth,width*.72],[r,width]].map(p=>new T.Vector2(...p)),96)
    part(lip,c,x,y,0,1,1,1,[0,0,-Math.PI/2])
    lip.dispose()
  }
  underframe(b,d)
  for(const s of sides){
    const truck=(m.size.centers??d.l*.74)*s/2
    box(frame,truck,1.127,0,1.193,.193,2.371)
    box(ink,truck,1.268,0,1.227,.186,1.482)
    for(const t of sides){
      box(frame,s*(half-.47),1.366,t*.61,1.27,.477,.274,[t*.24,0,0])
      box(iron,s*(half-.47),1.529,t*.692,1.384,.075,.432,[-t*.54,0,0])
    }
    tube(frame,.026,[-half-.19,1.208,s*(r-.17)],[half+.19,1.208,s*(r-.17)])
    for(let i=-3;i<=3;i++)tube(iron,.02,[i*half/3.33,1.208,s*(r-.17)],[i*half/3.33,y-.56,s*(r-.23)])
    const strap=s*(half-1.417)
    band(strap,.037,.02,frame)
    for(let i=-5;i<=5;i++){
      const x=i*(half-.43)/5
      box(gold,x,y-.53,s*(Math.sqrt(r*r-.53**2)+.01),.38,.088,.022,[s*.358,0,0])
    }
    for(let j=0;j<8;j++){
      const angle=(j-4)*.602/(8*r),next=angle+.602/(8*r)
      const point=(t,x)=>[s*(x-half*.612),y+(r+.004)*Math.sin(t),s*(r+.004)*Math.cos(t)]
      b.panel(0xffffff,[point(angle,-1.205),point(angle,1.205),point(next,1.205),point(next,-1.205)],
        serial,[0,j/8,1,1/8])
    }
    const stencil=half*.653*s
    box(ink,stencil,y+.04,s*(r+.007),1.427,.584,.023)
    for(let j=0;j<3;j++){
      const x=stencil+(j-1)*.438
      box(ivory,x,y+.203,s*(r+.026),.373,.062,.012)
      for(let k=0;k<6;k++)box(bright,x,y+.123-k*.053,s*(r+.026),.253+.044*(k%3),.017,.011)
    }
    for(const [x,y0] of [[half-.313,y],[-half+.313,y]]){
      box(bright,x,y0,s*(r+.024),.304,.304,.021,[0,0,Math.PI/4])
      box(wine,x,y0,s*(r+.04),.273,.273,.018,[0,0,Math.PI/4])
      box(ivory,x,y0,s*(r+.057),.314,.068,.014)
    }
    for(const x of [-.285,.285])pipe(iron,.026,[x,1.197,s*(r+.022)],[x,y+r-.256,s*(r+.07)],[x,y+r+.106,s*.82])
    for(let i=0;i<11;i++)tube(bright,.016,[-.27,1.225+i*.268,s*(r+.075)],[.27,1.225+i*.268,s*(r+.075)])
    pipe(iron,.026,[-1.183,y+r,s*.803],[-1.183,d.h-.04,s*.803],[1.183,d.h-.04,s*.803],[1.183,y+r,s*.803])
    tube(frame,.025,[0,y+r,s*.803],[0,d.h-.04,s*.803])
    for(let i=1;i<4;i++){
      const x=i*half*s/3.4
      band(x,.019,.012,0x424343)
    }
  }
  box(frame,0,y+r,0,2.51,.085,1.739)
  tube(iron,.519,[0,y+r,0],[0,y+r+.24,0])
  tube(ink,.57,[0,y+r+.24,0],[0,y+r+.289,0])
  tube(frame,.418,[0,y+r+.289,0],[0,y+r+.318,0])
  for(let j=0;j<16;j++){
    const a=j*Math.PI/8,x=Math.cos(a)*.49,z=Math.sin(a)*.49
    tube(bright,.026,[x,y+r+.277,z],[x,y+r+.32,z])
  }
  for(const s of sides){
    tube(iron,.115,[s*.838,y+r,0],[s*.838,y+r+.317,0])
    tube(frame,.145,[s*.838,y+r+.317,0],[s*.838,y+r+.362,0])
    tube(frame,.017,[-1.17,y+r+.187,s*.8],[1.17,y+r+.187,s*.8])
  }
  return b.finish()
}

function freightBody(d,m){
  const b=batch(),{box,tube,loft,pipe}=b
  const {l,w,h}=d,half=l/2-1.008,z=w/2-.084
  const hopper=m.family.includes("hopper"),covered=m.family==="covered hopper",van=m.family==="boxcar"
  const color=van?0x98462c:covered?0xafa999:hopper?0x504a42:0x673831
  const trim=covered?0x817e73:van?0x71311d:0x443430
  const floor=hopper?1.684:1.193,top=h-(covered ? .38 : van ? .19 : .065)
  const count=Math.round(half*2/(van ? .59 : 1.02))
  underframe(b,d)
  box(frame,0,floor,0,half*2,.13,w-.18)
  for(const s of sides){
    const x=s*half
    box(color,x,(top+floor)/2,0,.084,top-floor,2*z)
    box(color,0,(top+floor)/2,z*s,half*2,top-floor,.091)
    box(trim,0,top,s*z,half*2+.117,.125,.161)
    box(trim,0,floor,s*z,half*2+.109,.159,.162)
    for(let j=0;j<=count;j++){
      const u=half*(2*j/count-1)
      if(van&&Math.abs(u)<2.58)continue
      box(trim,u,(top+floor)/2,s*(z+.052),.115,top-floor,.063)
      box(color,u,(top+floor)/2,s*(z+.081),.083,top-floor,.025)
    }
    for(let j=0;j<=8;j++)box(gold,half*(j/4-1),floor,s*(z+.093),.32,.074,.018)
    for(let y=floor+.16;y<top-.15;y+=.287){
      tube(iron,.019,[x+.141*s,y,-.629],[x+.141*s,y,-1.142])
      if(van)box(trim,x+.043*s,y,.337,.069,.084,w-.91)
    }
    for(const v of [-.629,-1.142])tube(iron,.024,[x+.14*s,floor,v],[x+.14*s,top,v])
    for(const y of [top,floor])tube(iron,.025,[x,y,-.624],[x+s*.16,y,-.624])
    const name=-s*(half-1.9)
    box(ink,name,floor+.636,s*(z+.096),2.533,.692,.031)
    skin(b,serial,s,name,floor+.636,z+.117,2.397,.589,[0,0,1,1])
    if(van){
      for(const j of sides){
        box(trim,j*1.214,(floor+top)/2,s*(z+.063),2.412,top-floor-.164,.064)
        for(let k=0;k<10;k++)box(color,j*1.214,floor+.228+k*(top-floor-.365)/10,s*(z+.104),2.25,.153,.068)
        tube(iron,.041,[j*.265,floor+.136,s*(z+.159)],[j*.265,top-.134,s*(z+.159)])
        tube(0xa38969,.033,[j*.265,floor+1,s*(z+.186)],[j*.749,floor+1.16,s*(z+.186)])
      }
      for(const y of [floor+.077,top-.084])box(iron,0,y,s*(z+.118),8.76,.059,.147)
    }
  }
  if(hopper){
    for(const s of sides){
      const x=(half-1.07)*s
      box(trim,x,1.41,0,1.973,.482,.675)
      for(const t of sides){
        const v=t*(z-.233)
        box(color,x,1.433,v,2.029,.41,.089)
        pipe(iron,.044,[x-.813,1.224,v],[x,1.61,v],[x+.813,1.224,v])
        tube(trim,.057,[x,1.199,t*.26],[x,1.58,v])
      }
    }
    const n=half<7?3:4,length=(2*half-4.2)/n
    for(let j=0;j<n;j++){
      const x=(j-(n-1)/2)*length
      const large=[[1.53,-z],[floor,-z],[floor,z],[1.53,z]]
      const small=[[.564,-.735],[floor,-z],[floor,z],[.564,.735]]
      loft(color,[[x-length*.491,large],[x-length*.166,small],[x+length*.166,small],[x+length*.491,large]])
      box(iron,x,.538,0,length*.371,.104,1.554)
      tube(rust,.047,[x-.21,.611,-1.133],[x-.21,.611,1.133])
      for(const sign of sides)tube(iron,.098,[x-.21,.611,sign*1.055],[x-.21,.611,sign*1.168])
    }
  }
  if(covered||van){
    const peak=h-(covered ? .164 : .048)
    const roof=[[top-.021,-z],[top+.028,-z],[peak,-.519],[peak,.519],[top+.028,z],[top-.021,z]]
    loft(covered?color:bright,[[-half,roof],[half,roof]])
    if(covered){
      box(trim,0,peak+.052,0,half*1.93,.112,.755)
      for(const sign of sides)box(iron,0,peak+.104,sign*.676,half*1.99,.042,.302)
    }
    for(let j=-Math.floor(half);j<=half;j++){
      box(covered?iron:bright,j,peak+.036,0,.079,.069,covered ? .862 : 1.304)
    }
  }
  return b.finish()
}



const schemes=new Map()
export function stock(m,d,loco,index,inspection=false){
  const key=inspection?"inspection-"+index:index
  if(loco&&!schemes.has(key))schemes.set(key,markings(inspection?String(index):String(6712+index),inspection))
  const body=loco?kit("engine"+key,()=>engineBody(d,schemes.get(key),inspection||index===0)):
    kit(m.id,()=>m.family==="tank"?tankBody(d,m):freightBody(d,m))
  if(!loco){
    const rod=kit("serviceRod",pushrod),lever=kit("brakeLever",brakeLever)
    lever.position.set(.155,.88,.39)
    body.add(rod,lever)
    body.brakeRig={rod,lever,setStroke(x){
      rod.position.x=-x
      lever.rotation.y=-Math.atan2(x,.30)
    }}
  }
  body.jaws=sides.map(sign=>{
    const jaw=kit("knuckle",knuckle)
    jaw.position.set(sign*d.l/2,.894,0)
    jaw.rotation.y=sign<0?Math.PI:0
    body.add(jaw)
    return jaw
  })
  return body
}
// Exposed gearset. The two pitch circles are tangent. Each flank gives
// up one quarter of the total linear clearance at the pitch circle.
function involute(n,clearance){
  const {module_m:m,pressure_deg}=driveModel.teeth
  const angle=pressure_deg*Math.PI/180,R=m*n/2,base=R*Math.cos(angle)
  const root=R-1.25*m,tip=R+m
  const inv=a=>Math.tan(a)-a
  const thickness=Math.PI/(2*n)-clearance*.00025/R+inv(angle)
  const outline=new T.Shape()
  for(let i=0;i<n;i++){
    const center=2*Math.PI*i/n
    for(const side of [-1,1]){
      for(let j=0;j<=7;j++){
        const step=side<0?j:7-j
        const r=step===0?root:Math.max(root,base)+(tip-Math.max(root,base))*step/7
        const a=center+side*(thickness-inv(Math.acos(Math.min(1,base/r))))
        const x=r*Math.cos(a),y=r*Math.sin(a)
        if(!i&&j===0&&side===-1)outline.moveTo(x,y)
        else outline.lineTo(x,y)
      }
    }
  }
  outline.closePath()
  return outline
}

const machined=new T.MeshStandardMaterial({vertexColors:true,roughness:.34,metalness:.39})
surfaces.add(machined)
// Keep the finish fixed in part space as the pinion passes the lamp.
// Mip the grain and attenuate the turning marks below a pixel.
machined.onBeforeCompile=shader=>{
  shader.uniforms.oilField={value:oxidation}
  const local="varying vec3 turned;\n"
  shader.vertexShader=local+shader.vertexShader.replace("#include <begin_vertex>",
    "#include <begin_vertex>\nturned=position;")
  shader.fragmentShader="uniform sampler2D oilField;\n"+local+
    shader.fragmentShader.replace("#include <color_fragment>",`
      #include <color_fragment>
      vec2 face=turned.xy+turned.z*vec2(.37,.31);
      float radius=length(turned.xy);
      vec3 film=texture2D(oilField,face*1.72).rgb;
      vec3 grit=texture2D(oilField,face*8.3).rgb;
      float rings=radius*5900.;
      float score=sin(rings+grit.r*1.3)*(1.-smoothstep(.6,3.,fwidth(rings)));
      float stain=smoothstep(.48,.89,film.r*.8+grit.g*.2);
      float glint=dot(turned.xy,vec2(.85,.526))/max(.001,radius);
      diffuseColor.rgb*=.61+.22*film.r+.25*grit.g+.06*score+.24*glint*glint;
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.067,.048,.029),stain*.59);
    `).replace("#include <roughnessmap_fragment>",`
      #include <roughnessmap_fragment>
      roughnessFactor=clamp(roughnessFactor+.23*stain+.21*(grit.g-.5)-.07*score,.24,.73);
    `)
}
const copper=0xd27137,steel=0xb7c5ca,blue=0x436070
const tau=2*Math.PI
function revolve(b,color,x,profile){
  const g=new T.LatheGeometry(profile.map(([r,z])=>new T.Vector2(r,z)),96)
  b.part(g,color,x,0,0,1,1,1,[Math.PI/2,0,0],machined)
  g.dispose()
}
function collar(b,color,x,r,R,z,h){
  const a=Math.min(.002,h/3,(R-r)/3)
  revolve(b,color,x,[[r,z],[R-a,z],[R,z+a],[R,z+h-a],[R-a,z+h],[r,z+h],[r,z]])
}
function bolts(b,x,n,r,z,size,opening=0){
  for(let i=0;i<n;i++){
    const a=tau*i/n,u=x+r*Math.cos(a),v=r*Math.sin(a)
    if(Math.abs(a-Math.PI)<opening)continue
    for(const [c,s,off,d] of [[ink,1.44,0,.003],[bright,1,.002,.011],[frame,.47,.010,.012]])
      b.tube(c,s*size,[u,v,z+off],[u,v,z+d],machined)
  }
}
function gear(n,clearance,mounted=false){
  const b=batch(),large=n===driveModel.teeth.bull
  const teeth=involute(n,clearance)
  const bore=new T.Path()
  bore.absarc(0,0,large?.281:.036,0,tau,true)
  teeth.holes.push(bore)
  b.casting(large?steel:0xe8b258,teeth,.112,0,[0,0,.52],[],machined,48)
  if(large){
    // A dished web with through holes, bolted boss and turned shoulders.
    const web=new T.Shape()
    web.absarc(0,0,.291,0,tau,false)
    for(let j=0;j<8;j++){
      const hole=new T.Path(),a=(j+.5)*tau/8
      hole.absarc(.209*Math.cos(a),.209*Math.sin(a),.048,0,tau,true)
      web.holes.push(hole)
    }
    b.casting(blue,web,.051,.003,[0,0,.52],[],paint,20)
    // Turned relief at the root and the hub, with two shoulder grooves.
    revolve(b,0x587685,0,[[.247,.543],[.258,.548],[.261,.551],[.266,.564],[.28,.569]])
    revolve(b,0x40505c,0,[[.112,.56],[.136,.561],[.149,.553],[.158,.545]])
    for(let i=0;i<8;i++){
      const a=tau*i/8
      b.casting(0x4c6975,b.rounded(.137,.022,.01),.012,.004,
        [.209*Math.cos(a),.209*Math.sin(a),.548],[0,0,a])
    }
    collar(b,0x414b50,0,.293,.297,.575,.003)
    collar(b,0x637279,0,.299,.301,.575,.002)
    collar(b,bright,0,.312,.313,.575,.002)
    collar(b,ink,0,.267,.287,.535,.033)
    collar(b,steel,0,.273,.292,.563,.018)
    collar(b,blue,0,.075,.149,.518,.041)
    collar(b,frame,0,.075,.117,.548,.037)
    collar(b,steel,0,.071,.108,.577,.017)
    bolts(b,0,16,.132,.558,.008)
    if(!mounted){
      b.tube(iron,.079,[0,0,-.772],[0,0,.607])
      collar(b,ink,0,.001,.073,.602,.009)
      bolts(b,0,6,.05,.610,.009)
    }
    b.box(gold,.298,0,.579,.051,.013,.009)
    b.box(ivory,.119,0,.571,.019,.012,.026)
  }else{
    b.tube(bright,.04,[0,0,.402],[0,0,.6],machined)
    collar(b,steel,0,.032,.056,.567,.022)
    collar(b,frame,0,.001,.026,.593,.009)
    b.box(ivory,.049,0,.592,.028,.009,.01)
  }
  return b.finish()
}
function motorCase(x){
  const b=batch()
  // Cut back the drive-side end shield to expose coils behind the pinion.
  b.tube(ink,.242,[x,0,-.535],[x,0,.254])
  for(let i=0;i<13;i++)collar(b,iron,x,.237,.259,-.523+i*.051,.014)
  collar(b,blue,x,.215,.27,.214,.139)
  collar(b,steel,x,.223,.266,.349,.014)
  bolts(b,x,20,.245,.361,.009)
  collar(b,black,x,.142,.224,.241,.041)
  for(let i=0;i<36;i++){
    const a=i*tau/36
    for(let j=0;j<3;j++){
      const r=.17+j*.016
      const nodes=[[-.059,.279],[-.048,.344],[0,.356],[.048,.344],[.059,.279]]
        .map(([u,z])=>[x+r*Math.cos(a+u),r*Math.sin(a+u),z+j*.004])
      b.hose(j===1?0xf19b51:copper,.0068,...nodes)
    }
    b.box(frame,x+.187*Math.cos(a),.187*Math.sin(a),.295,.062,.016,.058,[0,0,a])
  }
  // The cut edge goes around the pinion shaft, never through it.
  function shield(color,inner,outer,depth,z){
    const shape=new T.Shape()
    const a=-Math.PI+.32,beta=-a
    shape.absarc(0,0,outer,a,beta,false)
    shape.absarc(0,0,inner,beta,a,true)
    shape.closePath()
    b.casting(color,shape,depth,.002,[0,0,z],[],paint,48)
  }
  shield(ink,.094,.365,.064,.414)
  shield(blue,.345,.379,.06,.454)
  bolts(b,0,24,.361,.484,.007,.35)
  for(let i=0;i<3;i++){
    const z=-.22+i*.069
    b.hose(black,.021,[x-.199,-.09,z],[x-.389,-.074,z],[x-.454,.156,z],[x-.373,.56,z])
  }
  return b.finish()
}
function motorRotor(){
  const b=batch()
  b.tube(iron,.142,[0,0,.24],[0,0,.321])
  collar(b,steel,0,.054,.148,.316,.029)
  collar(b,blue,0,.041,.102,.341,.051)
  collar(b,iron,0,.001,.064,.383,.054)
  bolts(b,0,12,.125,.344,.007)
  b.box(gold,.119,0,.35,.057,.008,.016,[0,0,.218])
  return b.finish()
}

// One cutaway per bogie, shared geometry across all units. The massless
// pinion follows the rotor in free play and the loaded flank in contact.
export function gearbox(clearance,engine){
  const {module_m,bull,pinion}=driveModel.teeth
  const x=-module_m*(bull+pinion)/2
  const g=new T.Group()
  g.shell=kit("motorCase",()=>motorCase(x))
  g.bull=kit("bull"+clearance,()=>gear(bull,clearance))
  g.pinion=kit("pinion"+clearance,()=>gear(pinion,clearance))
  g.rotor=kit("motorRotor",motorRotor)
  g.bull.add(kit("rearWheel",()=>wheelset(engine.gauge_m,engine.wheel_m/2,true,true)))
  g.rotor.position.x=g.pinion.position.x=x
  g.add(g.shell,g.bull,g.pinion,g.rotor)
  g.traverse(o=>{if(o.isMesh)o.drivePart=g})
  g.show=(wheel,sample)=>{
    const visible=!!wheel
    if(g.exposed!==visible){
      g.traverse(o=>{if(o.isMesh)o.visible=visible})
      g.exposed=visible
    }
    if(!visible)return
    g.position.copy(wheel.position)
    g.bull.rotation.z=-sample.angle_rad
    g.pinion.rotation.z=sample.drive.pinion_rad
    g.rotor.rotation.z=sample.drive.rotor_rad
  }
  return g
}

// Cutaway of the two assumed axle-hung motor supports. The front sector
// of the outer race and the housing are removed to expose the cage.
// Rigid concentric illustration, no bearing friction in the equations.
const inner=.105,pitch=.126,outer=2*pitch-inner
function support(which){
  const b=batch()
  for(const z of [-.427,.275]){
    if(which==="axle"){
      collar(b,steel,0,.086,inner,z-.081,.162)
      for(const s of sides){
        collar(b,frame,0,.086,.116,z+s*.087-.006,.012)
        collar(b,blue,0,.086,.098,z+s*.1-.005,.01)
      }
    }else if(which==="cage"){
      for(const s of sides)collar(b,copper,0,.11,.141,z+s*.07-.006,.012)
      for(let i=0;i<15;i++){
        const a=i*tau/15,x=pitch*Math.cos(a),y=pitch*Math.sin(a)
        b.tube(steel,pitch-inner,[x,y,z-.061],[x,y,z+.061],machined)
        b.tube(gold,.006,[x,y,z-.078],[x,y,z+.078],machined)
        const t=a+tau/30
        b.box(0xb77b42,pitch*Math.cos(t),pitch*Math.sin(t),z,.012,.007,.133,[0,0,t])
      }
    }else{
      const arc=(c,r,R,h,at)=>{
        const s=new T.Shape(),a=1.98
        s.absarc(0,0,R,-a,a,false)
        s.absarc(0,0,r,a,-a,true)
        s.closePath()
        b.casting(c,s,h,.001,[0,0,at],[],machined,54)
      }
      arc(steel,outer,.162,.155,z)
      arc(blue,.161,.213,.193,z)
      for(const s of sides)arc(frame,.151,.216,.018,z+.091*s)
      bolts(b,0,22,.189,z+.1,.011,1.24)
      for(const y of [-.188,.188]){
        b.casting(blue,b.rounded(.098,.043,.009),.194,.004,[-.06,y,z])
        for(const d of [-.066,.066]){
          b.tube(ink,.018,[-.118,y,z+d],[-.098,y,z+d])
          b.tube(bright,.01,[-.126,y,z+d],[-.112,y,z+d],machined)
        }
      }
    }
  }
  if(which==="axle"){
    for(const z of [-.234,-.203,.076])
      collar(b,bright,0,.087,.092,z,.014)
    collar(b,blue,0,.087,.101,-.149,.136)
    b.box(gold,.083,0,-.081,.04,.019,.122)
  }
  return b.finish()
}
export function axleSection(clearance){
  const g=new T.Group()
  g.axle=kit("support-shaft",()=>support("axle"))
  if(clearance!=null)g.axle.add(kit("mounted"+clearance,()=>gear(driveModel.teeth.bull,clearance,true)))
  g.cage=kit("support-cage",()=>support("cage"))
  g.add(g.axle,g.cage,kit("support-ring",()=>support("outer")))
  g.traverse(o=>{if(o.isMesh)o.drivePart=g})
  g.show=wheel=>{
    if(!!wheel!==g.exposed){
      g.exposed=!!wheel
      g.traverse(o=>{if(o.isMesh)o.visible=g.exposed})
    }
    if(!wheel)return
    g.position.copy(wheel.position)
    g.rotation.x=wheel.rotation.x
    g.axle.rotation.z=wheel.rotation.z
    // Fixed outer ring, pure rolling. Roller centers travel at half
    // the inner race surface speed. Rollers are axisymmetric.
    g.cage.rotation.z=wheel.rotation.z*inner/(2*pitch)
  }
  return g
}

// Section through one journal. All stationing relative to the wheel
// center at static equilibrium. Illustrated hardware, not an OEM casting.
function saddle(){
  const {casting,rounded,box,tube,hose,finish}=batch()
  casting(0x4d524e,rounded(1.47,.109,.043),.235,.012,[0,.405,1.024])
  casting(ink,rounded(1.42,.043,.016),.035,.004,[0,.404,1.144])
  for(const side of sides){
    const x=side*.353
    casting(iron,rounded(.095,.55,.033),.137,.011,[side*.225,.147,1.013])
    box(0x948572,side*.182,.001,1.096,.023,.291,.043)
    box(0x8c8269,side*.228,.108,1.091,.031,.484,.021)
    for(const y of [-.084,.26,.39]){
      tube(black,.028,[side*.228,y,1.092],[side*.228,y,1.172])
      tube(bright,.019,[side*.228,y,1.171],[side*.228,y,1.193],machined)
    }
    tube(black,.115,[x,.324,1.042],[x,.364,1.042])
    tube(0x655949,.107,[x,.306,1.042],[x,.338,1.042])
    tube(0x899495,.013,[x,.119,1.042],[x,.324,1.042],machined)
    // Telescoping rod and upper eye. The barrel travels with the journal.
    const d=side*.538
    tube(0xe1dfc9,.022,[d,.029,1.071],[d,.341,1.071],machined)
    tube(iron,.056,[d,.326,1.071],[d,.367,1.071])
    tube(frame,.043,[d,.347,.996],[d,.347,1.135])
    tube(bright,.023,[d,.347,1.134],[d,.347,1.151])
    casting(frame,rounded(.067,.309,.023),.114,.007,[side*.615,.235,.997],[0,0,-side*.273])
    tube(iron,.033,[side*.572,.107,.992],[side*.635,.121,.992])
    tube(black,.025,[side*.617,.125,1.002],[side*.711,.36,1.002])
    for(let j=0;j<3;j++)box(gold,side*(.579+j*.041),.405,1.164,.021,.042,.004,[0,0,-.44])
  }
  casting(ink,rounded(.062,.128,.008),.027,.002,[-.236,0,1.137])
  for(let i=-8;i<=8;i++){
    const width=i%4?.017:.034
    box(i===0?gold:ivory,-.212-width/2,i*.005,1.154,width,.0018,.004)
  }
  hose(0x202120,.014,[-.205,.333,1.102],[-.077,.274,1.187],[.163,.297,1.184],[.207,.421,1.119])
  return finish()
}
function journal(){
  const {casting,rounded,box,part,tube,hose,finish}=batch()
  casting(0x664b39,rounded(.327,.33,.06),.205,.009,[0,0,1.029])
  for(const [r,z,h,c] of [[.17,1.115,.037,black],[.161,1.151,.027,0x776d61],
    [.129,1.176,.017,ink],[.114,1.191,.012,0x9a8261],[.102,1.202,.013,iron]]){
    tube(c,r,[0,0,z],[0,0,z+h])
  }
  for(let i=0;i<8;i++){
    const a=i*Math.PI/4,x=.144*Math.sin(a),y=.144*Math.cos(a)
    tube(black,.016,[x,y,1.177],[x,y,1.183])
    tube(0xcfb98b,.012,[x,y,1.182],[x,y,1.201],machined)
    box(ivory,x,y,1.202,.014,.003,.003,[0,0,-a])
  }
  part(dome,0x816048,0,0,1.212,.083,.083,.031,[],machined)
  tube(black,.032,[0,0,1.239],[0,0,1.259])
  tube(gold,.018,[0,0,1.257],[0,0,1.269])
  casting(frame,rounded(.127,.056,.008),.063,.003,[.081,.184,1.118])
  tube(ink,.021,[.119,.185,1.128],[.119,.185,1.171])
  tube(bright,.014,[.119,.185,1.169],[.119,.185,1.193])
  hose(black,.011,[0,0,1.265],[.012,.072,1.282],[.121,.161,1.244],[.119,.185,1.188])
  for(const y of [-.09,0,.09])for(const s of sides)
    tube(0xe7b473,.012,[s*.155,y,1.118],[s*.155,y,1.149])
  // Gold index on the moving axlebox. A fixed scale on the saddle
  // shows the sign of relative displacement without amplifying motion.
  box(ink,-.172,0,1.158,.058,.017,.013)
  box(gold,-.187,0,1.166,.038,.004,.005)
  for(const side of sides){
    const x=side*.353,d=side*.538
    casting(frame,rounded(.466,.079,.031),.134,.012,[side*.338,-.117,1.03])
    tube(0x625445,.112,[x,-.096,1.042],[x,-.041,1.042])
    tube(0x242119,.101,[x,-.051,1.042],[x,-.021,1.042])
    tube(ink,.058,[x,-.03,1.042],[x,.145,1.042])
    tube(0x906032,.049,[d,-.132,1.071],[d,.139,1.071])
    for(const y of [-.072,.119,.149])tube(frame,.054,[d,y,1.071],[d,y+.021,1.071])
    tube(0xb9b8a3,.042,[d,.168,1.071],[d,.181,1.071],machined)
    tube(iron,.041,[d,-.119,1.114],[d,-.119,1.138])
    tube(bright,.024,[d,-.119,1.137],[d,-.119,1.151])
    box(gold,d,.039,1.12,.041,.05,.003)
    for(let j=0;j<3;j++)box(ink,d,.03+j*.008,1.122,.031,.003,.002)
  }
  return finish()
}
function springs(){
  const {part,finish}=batch()
  for(const side of sides){
    const curve=new T.Curve()
    curve.getPoint=t=>V(.076*Math.cos(11*Math.PI*t),.34*t,.076*side*Math.sin(11*Math.PI*t))
    const coil=new T.TubeGeometry(curve,220,.019,12,false)
    part(coil,0xdb8b35,side*.353,0,1.042,1,1,1,[],machined)
    coil.dispose()
  }
  return finish()
}
export function suspensionKit(sign=1){
  const g=new T.Group()
  g.upper=kit("saddle",saddle)
  g.lower=kit("journal",journal)
  g.coils=kit("springs",springs)
  g.add(g.upper,g.lower,g.coils)
  if(sign<0)g.rotation.y=Math.PI
  g.traverse(o=>{if(o.isMesh){o.drivePart=g;o.sectionSide=sign}})
  g.show=wheel=>{
    if(!!wheel!==g.exposed){
      g.exposed=!!wheel
      g.traverse(o=>{if(o.isMesh)o.visible=g.exposed})
    }
    if(!wheel)return
    g.position.set(wheel.position.x,wheel.radius,0)
    // Wheel rotation about -X raises the right journal, relative to truck.
    const dy=wheel.position.y-wheel.radius-sign*1.042*Math.sin(wheel.rotation.x)
    g.lower.position.y=dy
    g.coils.position.y=dy-.027
    g.coils.scale.y=(.34-dy)/.34
  }
  return g
}

export function trucks(g,engine,loco,spacing,inspectionSpan){
  const r=loco?engine.wheel_m/2:freight.radius
  const span=inspectionSpan??(loco?engine.truck_base_m:freight.pitch)
  g.trucks=sides.map(sign=>{
    const frame=kit("truck"+loco+"-"+span,()=>runningGear(span,loco,r))
    frame.position.x=sign*spacing/2
    frame.center=frame.position.x
    frame.wheels=(loco?[-span/2,0,span/2]:[-span/2,span/2]).map(x=>{
      const wheel=kit("axle"+loco,()=>wheelset(engine.gauge_m,r,loco))
      wheel.position.set(x,r,0)
      wheel.radius=r
      // The truck scene graph is tail first. The dynamics trace starts
      // with axle 1 behind the pilot and counts back through each unit.
      if(loco)wheel.axle=(sign===1?0:3)+1-Math.sign(x)
      else{
        wheel.freightAxle=(sign===1?0:2)+(x>0?0:1)
        const shoe=kit("shoe",()=>brakeBeam(engine.gauge_m,r))
        // Local +X points from the wheel to the bolster. Keep the
        // brake beam on the truck, independent of wheel rotation.
        if(x>0)shoe.rotation.y=Math.PI
        wheel.shoe=shoe
        wheel.setStroke=stroke=>{
          const gap=.012*(1-Math.max(0,Math.min(1,stroke/.1)))
          shoe.position.set(x-Math.sign(x)*gap,r,0)
        }
        wheel.setStroke(0)
        frame.add(shoe)
      }
      frame.add(wheel)
      return wheel
    })
    g.add(frame)
    return frame
  })
}
// The sheet supplies longitudinal dimensions and outline, not a vehicle
// make or lading. Reuse the studio's illustrative shells and rolling gear.
// Keep their painted numbers and truck pitch out of the Mojave stock cache.
export function inspectionVehicle(v,engine){
  const group=new T.Group(),l=v.length/1000,w=v.half/500,h=v.height/1000
  const span=(v.axles[v.axles.length/2-1]-v.axles[0])/1000
  trucks(group,engine,v.locomotive,l-v.pivot/500,span)
  const shell=stock({id:"shortline-"+v.type,family:"hopper"},{l,w,h},v.locomotive,v.id,true)
  if(v.locomotive){
    shell.scale.y=(h-.894)/(engine.height_m-.894)
    shell.position.y=.894*(1-shell.scale.y)
    shell.scale.z=w/engine.width_m
  }else{
    const key="shortline-car-"+v.id
    if(!schemes.has(key)){
      const c=document.createElement("canvas")
      c.width=512;c.height=128
      const ink=c.getContext("2d")
      ink.fillStyle="#f3ebd4"
      ink.font="bold 74px monospace"
      ink.fillText("SL  "+v.id.padStart(4,"0"),12,75)
      ink.font="bold 25px monospace"
      ink.fillText("SHORTLINE   /   FREIGHT",14,112)
      const map=new T.CanvasTexture(c)
      map.colorSpace=T.SRGBColorSpace
      const material=new T.MeshStandardMaterial({map,alphaTest:.38,roughness:.78})
      schemes.set(key,material)
      surfaces.add(material)
    }
    shell.traverse(o=>{if(o.material===serial)o.material=schemes.get(key)})
    if(v.type==="loaded")shell.add(kit("shortline-load",()=>{
      const b=batch()
      b.box(0x332f29,0,h-.34,0,l-2.21,.17,w-.32)
      for(const x of [-.32,-.16,0,.16,.32]){
        b.box(0x393734,l*x,h-.21,0,l*.164,.096,w-.62)
      }
      return b.finish()
    }))
  }
  group.shell=shell
  group.add(shell)
  return group
}
export function shared(item){return owned.has(item)||surfaces.has(item)}
export function disposeStock(){
  oxidation.dispose()
  for(const g of owned)g.dispose()
  for(const m of surfaces){m.map?.dispose();m.dispose()}
  for(const g of [unit,rod,disc,dome])g.dispose()
  cached.clear()
  owned.clear()
  surfaces.clear()
  schemes.clear()
}
