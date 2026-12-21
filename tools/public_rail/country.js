// Synthetic dry-season scenery. Mesh heights, track and telemetry come
// from the archived experiment. Trees and surface finishes are illustrative.
// Visual reference: commons.wikimedia.org/wiki/File:Tehachapi_Loop.jpg
import * as T from "three"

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
export function landscapeMaterial(m){return materials.has(m)}
export function disposeCountry(){
  maps.forEach(t=>t.dispose())
  materials.forEach(m=>m.dispose())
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
const ground=shared(new T.MeshStandardMaterial({map:earth,roughness:1,vertexColors:true,side:T.DoubleSide}))
ground.onBeforeCompile=s=>{
  // Layered world space texture at centimetre, tussock and hillside scales.
  s.fragmentShader=s.fragmentShader.replace("#include <map_fragment>",`
    vec3 grain=texture2D(map,vMapUv*0.139).rgb;
    vec3 herbs=texture2D(map,vMapUv*0.0275).rgb;
    vec3 hillside=texture2D(map,vMapUv*0.0049).rgb;
    float mask=smoothstep(.21,.56,hillside.g*.72+herbs.r*.28);
    diffuseColor.rgb*=mix(vec3(.38,.49,.38),vec3(1.33,1.11,.86),mask)
      *(.08+grain*1.12+herbs*.8+hillside*.49);
  `)
}
export function turf(mesh,west,north,side,step){
  const uv=mesh.geometry.attributes.uv
  for(let i=0;i<uv.count;i++)uv.setXY(i,west+(i%side)*step,north+Math.floor(i/side)*step)
  mesh.material=ground
  mesh.receiveShadow=true
}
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
const occupied={value:new T.Vector2()}
export function footprint(tail,head){occupied.value.set(tail,head)}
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
    float under=1.-smoothstep(bedHalf-3.,bedHalf+.35,abs(p.x));
    float center=1.-.86*exp(-p.y*p.y*.37)*under;
    float tie=abs(fract((p.x+bedHalf-.15)/.62+.5)-.5)*.62;
    float foot=(1.-smoothstep(.09,.24,tie))*(1.-smoothstep(1.26,1.46,abs(p.y)));
    center*=1.-.82*foot*(1.-smoothstep(bedHalf-.1,bedHalf+.12,abs(p.x)));
    vec2 edge=abs(fract(p*.25)-.5);
    float seam=1.-.19*smoothstep(.494,.5,max(edge.x,edge.y));
    diffuseColor.rgb=vec3(.36,.414,.482)*(.058+pool*(.5+.15*grit))*center*seam;
  `)
}
export function studioFloor(parent,length){
  bedHalf.value=length/2
  const deck=new T.Mesh(new T.PlaneGeometry(260,260),concrete)
  deck.rotation.x=-Math.PI/2
  deck.position.y=-.324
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

// Crossed foliage planes with hand-built branching silhouettes. Each clump
// has a shaded interior, lit leaves on the margins, and an irregular crown.
function oak(seed,canopy=false){
  const c=canvas(512),r=dice(seed)
  const branch=(x,y,u,v,width)=>{
    c.lineCap="round";c.strokeStyle="#382d21"
    c.lineWidth=width
    c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()
    c.strokeStyle="#796448";c.lineWidth=width*.24
    c.stroke()
  }
  if(!canopy){
    branch(255,511,246,379,24)
    branch(246,379,255,300,19)
  }
  const nodes=[]
  for(let i=0;i<28;i++){
    const a=r()*Math.PI*2,rad=Math.sqrt(r())
    const x=251+rad*179*Math.cos(a),y=canopy?260+rad*178*Math.sin(a):214+rad*129*Math.sin(a)
    if(!canopy){
      branch(248,384-i*2,190+x*.26,278+y*.21,10)
      branch(190+x*.26,278+y*.21,x,y,6)
    }
    nodes.push([x,y])
  }
  nodes.sort((a,b)=>b[1]-a[1])
  for(const [x,y] of nodes){
    for(let j=0;j<140;j++){
      const a=r()*Math.PI*2,d=Math.sqrt(r())*54
      const u=x+Math.cos(a)*d,v=y+Math.sin(a)*d*.84
      const shade=(y-v)*.64+28*r()+(340-y)*.09
      const size=4+10*r()
      c.fillStyle="rgb("+(37+shade)+","+(43+shade)+","+(26+shade*.62)+")"
      c.beginPath();c.arc(u,v,size,0,Math.PI*2);c.fill()
      c.fillStyle="rgba(195,187,105,.4)"
      for(let k=0;k<5;k++)c.fillRect(u+r()*size*2-size,v-r()*size,2+r()*2,1+r()*3)
    }
  }
  return texture(c)
}
function grass(seed){
  const c=canvas(256),r=dice(seed)
  for(let i=0;i<145;i++){
    const x=43+r()*166,y=252-r()*20,u=128+(x-128)*1.29+42*r()-21
    const v=19+r()*161+Math.abs(x-128)*.58
    const grad=c.createLinearGradient(x,y,u,v)
    grad.addColorStop(0,"#786239")
    grad.addColorStop(1,["#d9b671","#efd38c","#b29754","#a09b55"][i%4])
    c.strokeStyle=grad;c.lineWidth=.7+r()*2.5
    c.beginPath();c.moveTo(x,264);c.quadraticCurveTo(x,132+r()*83,u,v);c.stroke()
    if(i%5===0){
      c.lineWidth=4
      c.beginPath();c.moveTo(u,v);c.lineTo(u+(u-x)*.18,v-18);c.stroke()
    }
  }
  return texture(c)
}
function cards(t){
  return shared(new T.MeshBasicMaterial({map:t,side:T.DoubleSide,alphaTest:.31,toneMapped:false}))
}
const trees=[cards(oak(3333)),cards(oak(25147)),cards(oak(911))]
const leaves=cards(oak(4402,true))
const tuftsFar=cards(grass(583))
function shadow(){
  const c=canvas(128),g=c.createRadialGradient(64,64,8,64,64,64)
  g.addColorStop(0,"rgba(28,19,13,.61)");g.addColorStop(.54,"rgba(37,23,12,.29)");g.addColorStop(1,"rgba(40,24,13,0)")
  c.fillStyle=g;c.fillRect(0,0,128,128)
  return shared(new T.MeshBasicMaterial({map:texture(c),transparent:true,depthWrite:false,polygonOffset:true,polygonOffsetFactor:-2}))
}
const occlusion=shadow()
// Individual arching stems near the lens. Reuse one clump and one
// scree fragment per terrain window, culling in 48 metre patches.
function steppe(parent,items){
  const r=dice(517),pos=[],rgb=[],idx=[],groups=new Map()
  for(let j=0;j<66;j++){
    const a=r()*Math.PI*2,d=Math.sqrt(r())*.365,x=Math.cos(a),z=Math.sin(a)
    const h=(1-d)*(.51+.64*r()),w=.005+.013*r()
    const k=pos.length/3
    const f=.45+.65*r()
    for(const [u,y,v] of [[d*.74,-.14,w],[d*.74,-.14,-w],[d*.99,h*.57,w*.54],[d*.99,h*.57,-w*.54],[d*1.46,h,0]]){
      pos.push(x*u-z*v,y,z*u+x*v)
      const t=f*Math.max(.06,y/h)
      rgb.push(.073+t*.94,.046+t*.644,.014+t*.23)
    }
    idx.push(k,k+1,k+2,k+1,k+3,k+2,k+2,k+3,k+4)
  }
  const stems=new T.BufferGeometry()
  stems.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  stems.setAttribute("color",new T.Float32BufferAttribute(rgb,3))
  stems.setIndex(idx)
  const chaff=grassMaterial
  const rock=new T.DodecahedronGeometry(.5)
  const stone=new T.MeshStandardMaterial({color:0x776653,roughness:1,flatShading:true})
  for(const row of items){
    const key=Math.floor(row[0]/48)+","+Math.floor(row[2]/48)
    if(!groups.has(key))groups.set(key,[])
    groups.get(key).push(row)
  }
  for(const rows of groups.values()){
    const x=rows[0][0],y=rows[0][1],z=rows[0][2]
    const group=new T.LOD(),near=new T.Group(),far=new T.Group()
    group.position.set(x,y,z)
    const tufts=new T.InstancedMesh(stems,chaff,rows.length)
    const stones=new T.InstancedMesh(rock,stone,rows.length)
    const obj=new T.Object3D(),c=new T.Color()
    rows.forEach(([u,v,t,w,h,a,f],i)=>{
      obj.position.set(u-x,v-y,t-z)
      obj.rotation.set(0,a,0)
      obj.scale.set(w,h,w)
      obj.updateMatrix()
      tufts.setMatrixAt(i,obj.matrix)
      tufts.setColorAt(i,c.setScalar(f))
      obj.position.x+=Math.sin(a)*w*.46
      obj.position.z+=Math.cos(a)*w*.46
      obj.rotation.set(.19,a,.27)
      const size=.032+Math.abs(Math.sin(a*3))**9*.36
      obj.scale.set(size,size*.55,size*.8)
      obj.updateMatrix()
      stones.setMatrixAt(i,obj.matrix)
      stones.setColorAt(i,c.setScalar(f))
    })
    stones.receiveShadow=true
    near.add(tufts,stones)
    placeCards(far,rows.map(([u,v,t,...args])=>[u-x,v-y,t-z,...args]),tuftsFar)
    group.addLevel(near,0)
    group.addLevel(far,154)
    parent.add(group)
  }
}
function placeCards(parent,items,mat){
  if(!items.length)return
  const plane=new T.PlaneGeometry(1,1)
  plane.translate(0,.5,0)
  const group=new T.InstancedMesh(plane,mat,items.length*2)
  const obj=new T.Object3D(),color=new T.Color()
  let k=0
  for(const [x,y,z,w,h,a,f] of items){
    obj.position.set(x,y,z);obj.scale.set(w,h,1)
    for(const dir of [a,a+Math.PI*.5]){
      obj.rotation.set(0,dir,0);obj.updateMatrix()
      group.setMatrixAt(k,obj.matrix)
      group.setColorAt(k++,color.setRGB(f,f,f))
    }
  }
  parent.add(group)
}
// Never infer track clearance from a bilinear blend of the 10 m DEM
// vertices. A line can pass directly through the middle of a grid cell.
function exclusion(path,step,side,west,north){
  const cells=new Map()
  const col=x=>Math.floor((x-west)/step),row=z=>Math.floor((z-north)/step)
  for(let n=1;n<path.length;n++){
    const [,x,z]=path[n-1],[,u,v]=path[n]
    const dx=u-x,dz=v-z,len=dx*dx+dz*dz
    for(let j=Math.max(0,row(Math.min(z,v)-12));j<=Math.min(side-2,row(Math.max(z,v)+12));j++){
      for(let i=Math.max(0,col(Math.min(x,u)-12));i<=Math.min(side-2,col(Math.max(x,u)+12));i++){
        const key=i+j*side
        if(!cells.has(key))cells.set(key,[])
        cells.get(key).push([x,z,dx,dz,len])
      }
    }
  }
  return (x,z,radius)=>{
    const lines=cells.get(col(x)+row(z)*side)
    if(!lines)return false
    return lines.some(([a,b,dx,dz,len])=>{
      const t=len?Math.min(1,Math.max(0,((x-a)*dx+(z-b)*dz)/len)):0
      return (x-a-t*dx)**2+(z-b-t*dz)**2<radius**2
    })
  }
}
export function meadow(parent,height,distance,step,side,west,north,path){
  const width=(side-1)*step
  const layers=[[],[],[]],bushes=[]
  const inside=exclusion(path,step,side,west,north)
  const value=(x,z)=>{
    const u=(x-west)/step,v=(z-north)/step,i=Math.floor(u),j=Math.floor(v)
    if(i<0||i>=side-1||j<0||j>=side-1)return null
    const k=i+j*side
    if(!height[k]||!height[k+1]||!height[k+side]||!height[k+1+side])return null
    const interpolate=f=>{
      const a=u-i,b=v-j
      return a+b<1?(1-a-b)*f[k]+a*f[k+1]+b*f[k+side]:
        (a+b-1)*f[k+1+side]+(1-a)*f[k+side]+(1-b)*f[k+1]
    }
    return [interpolate(height),interpolate(distance)]
  }
  for(let x=Math.floor(west/18);x<=(west+width)/18;x++)for(let z=Math.floor(north/18);z<=(north+width)/18;z++){
    const r=dice(Math.imul(x,15031097)^Math.imul(z,7797983))
    const X=(x+r())*18,Z=(z+r())*18
    const patch=Math.sin(X*.015)+Math.sin(Z*.024)+Math.cos((X+Z)*.033)
    if(r()>.182+patch*.091)continue
    const p=value(X,Z)
    if(!p||p[1]<15||inside(X,Z,12))continue
    const w=5+r()*9
    layers[Math.floor(r()*3)].push([X,p[0]-.51,Z,w,w*(.68+.22*r()),r()*6,.77+r()*.75])
  }
  // Dry grass and sage only along the railway, in world-stable cells.
  for(let j=0;j<side-1;j++)for(let i=0;i<side-1;i++){
    const k=i+j*side
    if(distance[k]>=32)continue
    const a=west+i*step,b=north+j*step
    const r=dice(Math.imul(a,1412471)^Math.imul(b,541379))
    const count=16+Math.floor(r()**2*85)
    for(let n=0;n<count;n++){
      const x=a+r()*step,z=b+r()*step,p=value(x,z)
      if(!p||inside(x,z,4.55))continue
      const shrub=r()<.043
      const w=shrub?1+r()**2*3:.31+r()**2*.99
      const row=[x,p[0]-(shrub ? .31 : .013),z,w,w*(.31+r()*.42),r()*6,.73+r()*.58]
      if(shrub){
        if(!inside(x,z,8))layers[n%3].push(row)
      }else bushes.push(row)
    }
  }
  layers.forEach((items,i)=>placeCards(parent,items,trees[i]))
  const crowns=layers.flat()
  if(crowns.length){
    const top=new T.InstancedMesh(new T.PlaneGeometry(),leaves,crowns.length)
    const o=new T.Object3D()
    crowns.forEach(([x,y,z,w,h,a,f],i)=>{
      o.position.set(x,y+h*.646,z)
      o.scale.set(w*.773,w*.791,1)
      o.rotation.set(-1.15,a,.29,"YXZ")
      o.updateMatrix()
      top.setMatrixAt(i,o.matrix)
      top.setColorAt(i,new T.Color().setRGB(f*1.22,f*1.19,f))
    })
    parent.add(top)
  }
  steppe(parent,bushes)
  const items=crowns.concat(bushes)
  if(!items.length)return
  const geo=new T.PlaneGeometry().rotateX(-Math.PI/2)
  const shadows=new T.InstancedMesh(geo,occlusion,items.length)
  const o=new T.Object3D()
  items.forEach(([x,y,z,w],i)=>{
    const a=value(x,z)?.[0]??y
    const slope=(u,v)=>((value(u,v)?.[0]??a)-a)/.3
    o.position.set(x,a+.042,z)
    o.quaternion.setFromUnitVectors(new T.Vector3(0,1,0),new T.Vector3(-slope(x+.3,z),1,-slope(x,z+.3)).normalize())
    o.scale.set(w*1.5,1,w*1.1);o.updateMatrix()
    shadows.setMatrixAt(i,o.matrix)
  })
  parent.add(shadows)
}

const grassMaterial=shared(new T.MeshBasicMaterial({vertexColors:true,side:T.DoubleSide}))
// Sky at infinity with warm atmospheric extinction near the horizon.
export function daylight(scene,sun,sky){
  sun.castShadow=true
  sun.shadow.mapSize.set(2048,2048)
  Object.assign(sun.shadow.camera,{near:2,far:230,left:-34,right:34,bottom:-34,top:34})
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.bias=-.00018
  sun.shadow.normalBias=.022
  sun.shadow.radius=1.45
  scene.add(sun.target)
  const rim=new T.DirectionalLight(0xcadfff,1.44)
  rim.position.set(14,32,-59)
  const beam=new T.SpotLight(0xffe1a2,0,105,.319,.83,1.62)
  const direction=new T.Vector3()
  scene.add(rim,beam,beam.target)
  const dome=new T.Mesh(new T.SphereGeometry(1,32,24),new T.ShaderMaterial({
    side:T.BackSide,depthWrite:false,uniforms:{grain:{value:earth},late:{value:0},sunDir:{value:direction}},
    vertexShader:`
      varying vec3 vRay;
      void main(){
        vRay=position;
        gl_Position=projectionMatrix*viewMatrix*vec4(cameraPosition+position*10.,1.);
        gl_Position.z=gl_Position.w;
      }`,
    fragmentShader:`
      varying vec3 vRay;
      uniform sampler2D grain;
      uniform vec3 sunDir;
      uniform float late;
      void main(){
        vec3 ray=normalize(vRay);
        float zenith=clamp(ray.y,0.,1.);
        vec3 sky=mix(vec3(.969,.884,.76),vec3(.159,.429,.712),1.-exp(-zenith*7.));
        vec2 u=ray.xz/(.08+zenith)*.13;
        float mist=texture2D(grain,u*.34).g*.55+texture2D(grain,u).g*.3+texture2D(grain,u*3.).r*.15;
        sky=mix(sky,vec3(1.,.97,.91),smoothstep(.38,.64,mist)*smoothstep(0.,.16,zenith)*.79);
        float angle=length(ray-normalize(sunDir));
        float sun=pow(max(0.,dot(ray,normalize(sunDir))),9.);
        sky+=sun*vec3(.45,.33,.17);
        vec3 dusk=mix(vec3(.935,.465,.264),vec3(.077,.143,.283),1.-exp(-zenith*8.));
        dusk=mix(dusk,vec3(.94,.547,.37),smoothstep(.33,.62,mist)*.72*smoothstep(0.,.05,zenith));
        dusk+=vec3(.73,.465,.213)*exp(-angle*4.1);
        dusk+=vec3(.94,.86,.52)*(exp(-angle*31.)+1.-smoothstep(.011,.012,angle));
        gl_FragColor=vec4(mix(sky,dusk,late),1.);
      }`
  }))
  dome.frustumCulled=false
  dome.renderOrder=-100
  scene.add(dome)
  return (view,target,lead,evening,focus)=>{
    dome.visible=view==="loop"||view==="pass"||view==="link"
    const late=dome.visible&&evening
    dome.material.uniforms.late.value=late?1:0
    if(view==="pass")scene.fog.color.setHex(late?0x945d54:0xc1c9cb)
    sky.color.setHex(late?0xa7b6f4:0xe3ecff)
    sky.groundColor.setHex(late?0xbe8465:0xe1c4a7)
    sky.intensity=late ? .873 : 1.15
    rim.intensity=late ? .729 : 1.44
    sun.color.setHex(late?0xffab58:0xffdfb1)
    sun.intensity=late?3.11:3.96
    for(const m of [...trees,leaves,tuftsFar,grassMaterial])m.color.setHex(late?0x866c77:0xffffff)
    if(view==="shop")direction.set(43,65,83)
    else if(late)direction.set(104,8,-1)
    else direction.set(-43,51,94)
    const center=focus.distanceToSquared(target)<90000?focus:target
    sun.target.position.copy(center)
    sun.position.copy(center).add(direction)
    beam.intensity=late&&lead?885:0
    if(beam.intensity){
      beam.position.set(11.5,2.72,0).applyQuaternion(lead.quaternion).add(target)
      beam.target.position.set(43,-1.2,0).applyQuaternion(lead.quaternion).add(target)
    }
  }
}
