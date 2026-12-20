// Rolling stock in metres, +X forward. Dimensions from twin.py LOCO (TSB
// R16E0102, Diesel Shop, Wabtec) and Greenbrier m.size. Section detailing
// interpreted from commons.wikimedia.org/wiki/File:Brampton_ON_CN-3048_GE-ET44AC_2022-02-16.jpg.
// Paint, identifiers and minor fittings are illustrative, never roster evidence.
import * as T from "three"

const red=0xad3925, wine=0x762119, ink=0x161d23, black=0x101214, gold=0xf5b740
const frame=0x34393a, rust=0x634532, iron=0x555049, bright=0x96968c, ivory=0xf7edc9
const sides=[-1,1], V=(...v)=>new T.Vector3(...v)
const up=V(0,1,0)
const unit=new T.BoxGeometry(), rod=new T.CylinderGeometry(1,1,1,8)
const disc=new T.CylinderGeometry(1,1,1,24), dome=new T.SphereGeometry(1,32,16)
const paint=new T.MeshStandardMaterial({vertexColors:true,roughness:.59,metalness:.16})
const glass=new T.MeshStandardMaterial({vertexColors:true,metalness:.42,roughness:.17})
const lamps=new T.MeshBasicMaterial({vertexColors:true,toneMapped:false})
const cached=new Map(), owned=new Set(), surfaces=new Set([paint,glass,lamps])
// Keep reflected sky in world space as the cab turns. The dark band at
// the base of the glazing suggests the distant ridgeline and cab interior.
glass.onBeforeCompile=shader=>{
  shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
    vec3 refl=inverseTransformDirection(reflect(-normalize(vViewPosition),normal),viewMatrix);
    float edge=-.073+.018*sin(refl.x*29.)+.011*cos(refl.z*49.);
    float f=smoothstep(edge-.04,edge+.02,refl.y);
    outgoingLight=outgoingLight*.43+mix(vec3(.018,.034,.039),vec3(.158,.24,.29),f)
      *(.74+.26*sin(refl.x*8.+refl.y*14.));
    #include <opaque_fragment>
  `)
}
// Paint wear must travel with the metal, including on instanced trucks.
paint.onBeforeCompile=shader=>{
  const field="varying vec3 localSteel;\n"
  shader.vertexShader=field+shader.vertexShader.replace("#include <begin_vertex>",
    "#include <begin_vertex>\nlocalSteel=position;")
  shader.fragmentShader=field+shader.fragmentShader.replace("#include <color_fragment>",`
    #include <color_fragment>
    vec3 p=localSteel;
    float ribs=(p.x+p.z)*113.;
    float streak=.5+.5*cos(ribs+4.*sin(ribs*.077)+.17*sin(p.y*6.));
    float dust=1.-smoothstep(.38,1.98,p.y);
    float stain=pow(streak,6.)*(.58+.42*sin(p.x*18.+p.y*2.));
    diffuseColor.rgb*=1.-stain*.22-.095*sin(p.y*2.67)-.17*dust;
    diffuseColor.rgb+=vec3(.037,.026,.018)*dust*(stain+.22);
  `)
}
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
  surfaces.add(m)
  return m
}
const glow=halo()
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
    for(const k of geo.index.array)idx.push(index+k)
  }
  const box=(...a)=>part(unit,...a)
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
      const geo=new T.BufferGeometry()
      for(const [key,data,size] of [["position",v.pos,3],["normal",v.norm,3],["color",v.rgb,3],["uv",v.uv,2]]){
        geo.setAttribute(key,new T.Float32BufferAttribute(data,size))
      }
      geo.setIndex(v.idx)
      geo.computeBoundingSphere()
      const mesh=new T.Mesh(geo,mat)
      mesh.castShadow=mesh.receiveShadow=mat!==lamps&&mat!==glow
      root.add(mesh)
      owned.add(geo)
    }
    return root
  }
  return {box,part,tube,pipe,panel,loft,finish}
}

// One paint sheet per engine. The two sides have independent UV direction.
function markings(number){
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
  const cream="#fff0c4",honey="#ffbd47",coal="#141c24"
  // 10.6 m access doors with rebates, latches, inspection tags and vents.
  const base=c.createLinearGradient(0,0,0,512)
  for(const [stop,color] of [[0,"#351d19"],[.12,"#94402c"],[.34,"#b43824"],[.74,"#af311c"],[1,"#5d1d17"]])base.addColorStop(stop,color)
  fill(base,0,0,2048,512)
  for(const y of [68,363]){
    fill(coal,0,y-8,2048,44)
    fill(honey,0,y,2048,19)
    fill(cream,0,y+23,2048,3)
  }
  lettering("SIERRA  PACIFIC",138,311,1776,152,coal,"italic 900")
  lettering("SIERRA  PACIFIC",130,303,1776,152,cream,"italic 900")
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
  lettering("ET44AC",196,743,208,23,cream)
  fill("#0c1012",608,512,560,256)
  lettering(number,642,710,492,145,"#fff4c4","bold")
  fill("#a92e1e",1176,512,872,512)
  for(let i=0;i<3;i++)fill(honey,1198+45*i,666+i*54,828-90*i,35)
  for(const [color,r] of [[cream,167],[coal,152],[honey,136],[coal,121]]){
    c.fillStyle=color;c.beginPath();c.arc(1612,742,r,0,Math.PI*2);c.fill()
  }
  lettering("SP",1516,793,192,100,cream,"italic 900","Georgia")
  fill("#282825",0,776,1168,248)
  for(let i=0;i<3;i++){
    lettering("SPRX",14+i*380,872,222,58,"#e8e5cc")
    lettering("SIERRA  PACIFIC",15+i*380,930,264,26,"#c7c8bc")
    lettering("TANK  DIVISION",15+i*380,970,264,26,"#c7c8bc")
  }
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

function runningGear(span,loco){
  const {box,tube,finish}=batch()
  const axle=loco?[-span/2,0,span/2]:[-span/2,span/2]
  box(black,0,.86,0,span+.18,.25,1.8)
  for(const s of sides){
    const z=1.02*s
    box(iron,0,.83,z,span+.58,.21,.21)
    box(frame,0,.49,z,span+.32,.13,.18)
    for(const x of axle){
      box(iron,x,.63,z,.51,.48,.26)
      box(black,x,.58,z,.41,.38,.28)
      tube(iron,.16,[x,.56,z],[x,.56,z+.21*s])
      tube(rust,.091,[x,.56,z+.21*s],[x,.56,z+.23*s])
      for(const t of sides)box(black,x+t*.32,.63,z,.08,.45,.13)
    }
    for(let i=1;i<axle.length;i++){
      const mid=(axle[i]+axle[i-1])/2
      for(const sign of sides){
        const x=mid+sign*.37
        box(iron,x,.68,z,.22,.53,.22,[0,0,sign*.35])
        for(let j=0;j<5;j++)tube(j%2?black:iron,.115,[x,.49+.06*j,z+.1*s],[x,.54+.06*j,z+.1*s])
      }
      tube(frame,.108,[mid-.32,.75,z+.13*s],[mid+.32,.75,z+.13*s])
    }
  }
  return finish()
}
function wheelset(gauge,r){
  const {tube,finish}=batch()
  tube(iron,.089,[0,0,-1],[0,0,1])
  for(const s of sides){
    const z=s*(gauge/2+.037)
    for(const [color,radius,start,end] of [[frame,r+.028,-.091,-.065],[bright,r,-.065,.06],[iron,r-.036,.06,.072],[black,r-.086,.072,.08],[rust,.21,.08,.13]]){
      tube(color,radius,[0,0,z+s*start],[0,0,z+s*end])
    }
    for(let i=0;i<5;i++){
      const x=.295*Math.cos(i*1.25664),y=.295*Math.sin(i*1.25664)
      tube(iron,.029,[x,y,z+.08*s],[x,y,z+.098*s])
    }
  }
  return finish()
}

function engineBody(d,mat,lead){
  const b=batch(),{box,tube,pipe,loft,part}=b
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
    for(let j=-7;j<=7;j++){
      const z=j*.125,span=Math.sqrt(1-z*z)
      tube(iron,.021,[x-span,4.62,z],[x+span,4.62,z])
    }
  }
  box(iron,.1,4.75,0,1.79,.09,1.53)
  box(black,.1,4.827,0,1.37,.068,1.1)
  for(let j=0;j<6;j++)box(iron,-.47+j*.22,4.87,0,.044,.04,1.12)
  // Compound cab roof, tapered nose, windshield gaskets, wipers and mirrors.
  loft(red,[[4.76,section(1.64,4.66,1.43,.33)],[5.11,section(1.64,4.71,1.506,.36)],
    [7.642,section(1.64,4.71,1.506,.36)],[7.96,section(1.64,4.64,1.39,.32)]])
  loft(ink,[[4.71,section(4.29,4.83,1.538,.38)],[8.05,section(4.29,4.83,1.538,.38)]])
  box(iron,6.22,4.863,0,1.33,.071,1.06)
  const snout=(w,h)=>[[1.63,-w],[h-.37,-w],[h,-.22],[h,.22],[h-.37,w],[1.63,w]]
  loft(red,[[7.89,snout(1.43,3.43)],[9.31,snout(1.394,3.36)],[9.867,snout(1.005,3.28)]])
  for(const s of sides){
    const z=s*.693
    box(black,7.984,3.828,z,.085,.9,1.319)
    box(0x405967,8.034,3.828,z,.034,.796,1.204,[],glass)
    box(ink,8.143,4.26,z,.47,.049,1.347,[0,0,-.121])
    box(black,8.078,4.545,s*.591,.071,.363,1.068)
    face(b,mat,8.117,4.545,s*.591,.965,.316,[.3,.256,.265,.241])
    tube(black,.017,[8.08,4.189,z-.23*s],[8.085,3.68,z+.034*s])
    tube(black,.021,[8.09,3.75,z-.27*s],[8.092,3.588,z+.319*s])
    box(black,6.274,3.767,s*1.519,1.825,.942,.063)
    box(0x47616b,6.274,3.767,s*1.555,1.693,.826,.019,[],glass)
    box(ink,6.34,3.77,s*1.57,.075,.85,.033)
    box(ink,6.31,4.26,s*1.61,2.046,.057,.426,[-s*.16,0,0])
    skin(b,mat,s,6.32,2.823,1.514,1.68,.74,[.002,.254,.287,.242])
    for(let j=0;j<3;j++){
      box(wine,5.32+j*.83,2.035,1.514*s,.785,.631,.027)
      for(let k=0;k<6;k++)box(red,5.32+j*.83,1.86+k*.064,1.54*s,.67,.032,.058)
    }
    pipe(ink,.022,[7.04,4.02,s*1.51],[7.31,4.05,s*1.867],[7.31,3.4,s*1.867],[7.04,3.43,s*1.51])
    box(frame,7.34,3.764,s*1.835,.096,.424,.218,[0,s*.49,0])
    for(const x of [7.37,7.47])box(wine,x,2.963,s*1.516,.018,2.493,.012)
    for(let j=0;j<4;j++)tube(iron,.022,[8.37,2.45+j*.144,1.446*s],[8.84,2.45+j*.144,1.446*s])
  }
  face(b,mat,9.88,2.298,0,1.97,1.14,[.577,.006,.421,.49])
  box(ink,9.93,3.005,0,.147,.51,.346)
  for(const s of sides){
    const x=s*front
    box(ink,x-s*.43,1.44,0,.985,.307,2.34)
    box(gold,x+s*.065,1.45,0,.028,.102,2.31)
    box(black,x-s*.116,.984,0,.29,.748,2.48)
    box(iron,x+s*.124,.382,0,.142,.467,2.596,[0,0,s*.25])
    box(black,x+s*.168,.194,0,.153,.082,2.666)
    box(black,x+s*.038,.88,0,.131,.531,.706)
    box(rust,x+s*.28,.883,0,.472,.259,.276)
    box(iron,x+s*.491,.884,.044,.099,.318,.352)
    for(const t of sides){
      for(let j=0;j<5;j++){
        const a=x-s*(.134+j*.18),y=.32+j*.259
        box(frame,a,y,t*1.311,.363,.071,.519)
        box(gold,a+s*.18,y,t*1.311,.032,.042,.509)
      }
      for(const z of [1.093,1.53])pipe(ivory,.024,[x-s*.04,.39,t*z],[x-s*.04,1.656,t*z],[x-s*.93,2.396,t*z],[x-s*1.34,2.396,t*z])
      pipe(ivory,.026,[x-s*.045,1.6,t*1.076],[x-s*.045,2.363,t*1.076],[x-s*.045,2.505,t*.91],[x-s*.045,2.505,t*.448],[x-s*.045,1.614,t*.448])
      for(let j=0;j<3;j++){
        const z=t*(.53+j*.165)
        pipe(black,.032,[x+s*.063,1.128,z],[x+s*.293,.659,z-.061*t],[x+s*.25,.526,z-.098*t])
        box(bright,x+s*.25,.531,z-.098*t,.073,.1,.087)
      }
      for(let j=0;j<5;j++)box(bright,x+s*.216,.297,t*(.441+j*.176),.041,.036,.035)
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

function tankBody(d,m,mat){
  const b=batch(),{box,tube,part,pipe}=b
  const r=m.size.diameter/2,half=(m.size.barrel-.95)/2,y=Math.min(1.13+r,d.h-.49-r)
  const barrel=0x303339
  tube(barrel,r,[-half,y,0],[half,y,0])
  box(ink,0,1.052,0,d.l-.56,.226,.61)
  for(const s of sides){
    part(dome,barrel,s*half,y,0,.48,r,r)
    box(frame,s*(d.l/2-.96),1.143,0,1.379,.125,d.w-.24)
    box(iron,s*(d.l/2-.213),.896,0,.426,.22,.22)
    for(const t of sides){
      const x=(d.l/2-.425)*s
      pipe(frame,.027,[x,1.16,t*1.278],[x,2.115,t*1.278],[x,2.115,0])
      box(frame,s*(half-.47),1.366,t*.61,1.27,.477,.274)
    }
    for(let i=-5;i<=5;i++){
      const x=i*(half-.43)/5
      box(gold,x,y-.53,s*(Math.sqrt(r*r-.53**2)+.01),.38,.088,.022,[s*.358,0,0])
    }
    skin(b,mat,s,-half*.612*s,y+.084,r+.005,2.58,.673,[.002,.003,.179,.235])
    for(const x of [-.285,.285])pipe(iron,.026,[x,1.197,s*(r+.022)],[x,y+r-.256,s*(r+.07)],[x,y+r+.106,s*.82])
    for(let i=0;i<11;i++)tube(bright,.016,[-.27,1.225+i*.268,s*(r+.075)],[.27,1.225+i*.268,s*(r+.075)])
    pipe(iron,.026,[-1.183,y+r,s*.803],[-1.183,d.h-.04,s*.803],[1.183,d.h-.04,s*.803],[1.183,y+r,s*.803])
    tube(frame,.025,[0,y+r,s*.803],[0,d.h-.04,s*.803])
    for(let i=1;i<4;i++){
      const x=i*half*s/3.4
      tube(0x424343,r+.012,[x-.019,y,0],[x+.019,y,0])
    }
  }
  box(frame,0,y+r,0,2.51,.085,1.739)
  tube(iron,.519,[0,y+r,0],[0,y+r+.24,0])
  tube(ink,.57,[0,y+r+.24,0],[0,y+r+.289,0])
  return b.finish()
}

const schemes=new Map()
export function stock(m,d,loco,index){
  const id=loco?index:0
  if(!schemes.has(id))schemes.set(id,markings(String(6712+id)))
  const mat=schemes.get(id)
  return loco?kit("engine"+id,()=>engineBody(d,mat,id===0)):
    kit(m.id,()=>tankBody(d,m,mat))
}
export function trucks(g,engine,loco,spacing){
  const r=loco?engine.wheel_m/2:.459
  const span=loco?engine.truck_base_m:1.83
  g.trucks=sides.map(sign=>{
    const frame=kit("truck"+loco,()=>runningGear(span,loco))
    frame.position.x=sign*spacing/2
    frame.center=frame.position.x
    frame.wheels=(loco?[-span/2,0,span/2]:[-span/2,span/2]).map(x=>{
      const wheel=kit("axle"+loco,()=>wheelset(engine.gauge_m,r))
      wheel.position.set(x,r,0)
      wheel.radius=r
      frame.add(wheel)
      return wheel
    })
    g.add(frame)
    return frame
  })
}
export function shared(item){return owned.has(item)||surfaces.has(item)}
export function disposeStock(){
  for(const g of owned)g.dispose()
  for(const m of surfaces){m.map?.dispose();m.dispose()}
  for(const g of [unit,rod,disc,dome])g.dispose()
  cached.clear()
  owned.clear()
  surfaces.clear()
  schemes.clear()
}
