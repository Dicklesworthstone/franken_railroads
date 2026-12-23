// BDX-0089. Real local Wasm, r186 and browser canvas. Run with FRR_TWIN.
const assert=require("node:assert/strict")
const {execFileSync}=require("node:child_process")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {resolve}=require("./surfaces.js")

function surfaces(){
  // Painted square, clipped by a second square. This crosses the diagonal.
  function pair(x,z,back=false){
    const pos=[0,0,0,1,0,0,1,1,0,0,1,0,x,0,z,x+1,0,z,x+1,1,z,x,1,z]
    const idx=[0,1,2,0,2,3,...(back?[6,5,4,7,6,4]:[4,5,6,4,6,7])]
    const v={pos,idx,norm:pos.slice(),rgb:pos.slice(),uv:pos.filter((_,i)=>i%3!==2)}
    const counts=resolve(v)
    let area=0
    for(let i=0;i<v.idx.length;i+=3){
      const [a,b,c]=v.idx.slice(i,i+3).map(k=>k*3)
      const cross=(pos[b]-pos[a])*(pos[c+1]-pos[a+1])-(pos[c]-pos[a])*(pos[b+1]-pos[a+1])
      area+=Math.abs(cross)/2
    }
    assert.ok(v.uv.every((t,i)=>Math.abs(t-pos[Math.floor(i/2)*3+i%2])<1e-10))
    assert.deepEqual(resolve(v),{overlaps:0,interfaces:0})
    return {area,...counts}
  }
  assert.equal(pair(0,0).area,1)
  assert.equal(pair(.25,0).area,1.25)
  assert.equal(pair(.25,0,true).area,.5)
  assert.deepEqual(pair(1,0),{area:2,overlaps:0,interfaces:0})
  assert.equal(pair(0,.0003).area,2)
  console.log("surfaces: coplanar duplicates, partial trim, opposing interfaces, shared edges, separated faces, UVs")
}

// This function is bundled as a browser test. The offline application has
// no test-only switches or public handles to mutable simulation state.
function exercise(){
  const {engine,models}=JSON.parse(document.getElementById("payload").textContent)
  const wheelRadius=engine.wheel_m/2
  const locomotive=new T.Group()
  trucks(locomotive,engine,true,geometry(engine).truck_centers_m)
  locomotive.add(stock(null,{l:engine.pulling_m,w:engine.width_m,h:engine.height_m},true,0))
  const poses=new Poses()
  let checks=0
  function hierarchy(){
    poses.solve([locomotive])
    const solved=[]
    locomotive.traverse(o=>solved.push(o.matrixWorld.clone()))
    locomotive.updateMatrixWorld(true)
    let j=0
    locomotive.traverse(o=>{
      const predicted=solved[j++]
      for(let k=0;k<16;k++){
        const d=Math.abs(predicted.elements[k]-o.matrixWorld.elements[k])
        if(!(d<1e-10))throw Error("world matrix "+j+" component "+k+" differs by "+d)
        checks++
      }
    })
  }
  hierarchy()
  locomotive.position.set(32555,904,117)
  locomotive.rotation.set(.02,2.08,-.02)
  const truck=locomotive.trucks[1],wheel=truck.wheels[2]
  wheel.rotation.z=-138.7
  truck.rotation.y=.01
  hierarchy()
  truck.remove(wheel)
  truck.add(wheel.clone())
  hierarchy()
  // Read back the actual tooth tips and flank vertices from the mesh.
  // Check vertex intrusion into the opposite polygon through one pitch.
  function perimeter(group,n){
    const vertices=new Map(),tips=new Set()
    let p=null
    group.traverse(o=>{if(o.isMesh&&o.toothed)p=o.geometry.attributes.position})
    // The flanks end where the bevel round each tooth's face begins.
    const edge=FINAL.z+FINAL.face_m/2-.0016
    for(let i=0;i<p.count;i++){
      if(Math.abs(p.getZ(i)-edge)>1e-6)continue
      const x=p.getX(i),y=p.getY(i),r=Math.hypot(x,y)
      if(r<n*.004-.010001)continue
      const a=Math.atan2(y,x)
      vertices.set(a,{x,y,a})
      if(Math.abs(r-n*.004-.008)<1e-6)tips.add(a)
    }
    if(tips.size!==2*n)throw Error("Expected "+n+" tooth lands, got "+tips.size/2)
    return [...vertices.values()].sort((a,b)=>a.a-b.a)
  }
  function intrusion(ring,x,y){
    const a=Math.atan2(y,x)
    let lo=0,hi=ring.length
    while(lo<hi){
      const k=(lo+hi)>>1
      if(ring[k].a<a)lo=k+1
      else hi=k
    }
    const u=ring.at(lo-1),v=ring[lo%ring.length]
    return ((v.x-u.x)*(y-u.y)-(v.y-u.y)*(x-u.x))/Math.hypot(u.x-v.x,u.y-v.y)
  }
  const spring=suspensionKit()
  truck.add(spring)
  for(const dy of [-.018,0,.018]){
    wheel.position.y=wheelRadius+dy
    spring.show(wheel)
    hierarchy()
    if(Math.abs(spring.lower.position.y-dy)>1e-12||
      Math.abs(spring.coils.position.y+.209*spring.coils.scale.y-.059)>1e-12||
      Math.abs(spring.coils.position.y-dy+.15)>1e-12)throw Error("detached spring seat")
  }
  wheel.position.y=wheelRadius
  spring.show(null)
  spring.traverse(o=>{if(o.isMesh&&o.visible)throw Error("stale suspension mesh")})
  const other=suspensionKit(-1),support=axleSection(.6)
  truck.add(support,other)
  for(const tilt of [-.009,.007]){
    wheel.rotation.x=-tilt
    wheel.rotation.z+=.91
    for(const g of [other,spring,support])g.show(wheel)
    hierarchy()
    if(Math.abs(spring.lower.position.y-other.lower.position.y-2.084*Math.sin(tilt))>1e-12||
        support.rotation.x!==wheel.rotation.x||support.axle.rotation.z!==wheel.rotation.z||
        Math.abs((tapered.cone+tapered.cup)*support.cage.rotation.z-tapered.cone*wheel.rotation.z)>1e-12||
        Math.abs(tapered.cup-tapered.cone-2*tapered.roller)>1e-9)
      throw Error("unpaired journal, or rollers that slip or do not fill the bearing")
    const p=new T.Vector3(0,0,1.042).applyMatrix4(other.matrixWorld)
    const q=new T.Vector3(0,0,1.042).applyMatrix4(spring.matrixWorld)
    if(Math.abs(p.distanceTo(q)-2.084)>1e-8)throw Error("duplicated journal")
  }
  for(const g of [other,spring,support])g.show(null)
  wheel.rotation.x=0
  // Inspect the actual generated rail crowns. Slope = rise per lateral metre.
  const railsGroup=new T.Group(),stations=[0,1].map(x=>[new T.Vector3(x,0,0),new T.Vector3(1,0,0),x*.01])
  rails(railsGroup,stations,engine.gauge_m)
  const crown=railsGroup.children[1].geometry.attributes.position
  for(const i of [2,7,12,17]){
    const y=i%10===2?0:(i<10?-1:1)*.005*(engine.gauge_m+.074)
    if(Math.abs(crown.getY(i)-y)>1e-8)throw Error("wrong rail offset")
  }
  let penetration=-Infinity
  for(const gap of [0,.6,1.2]){
    const g=gearbox(gap,engine)
    const large=perimeter(g.bull,83),small=perimeter(g.pinion,20)
    if(Math.abs(g.pinion.position.x+.412)>1e-10||g.rotor.position.x!==g.pinion.position.x)throw Error("pitch centers")
    truck.add(g)
    for(const side of [-1,0,1])for(let tick=0;tick<=120;tick++){
      const angle=tick*2*Math.PI/(120*83),phi=83/20*(angle+side*gap*.0005/.332)
      g.show(wheel,{angle_rad:angle,drive:{rotor_rad:phi+.004,pinion_rad:phi}})
      if(g.bull.rotation.z!==-angle||g.pinion.rotation.z!==phi||g.rotor.rotation.z!==phi+.004||
        !g.position.equals(wheel.position))throw Error("disconnected rotor, pinion or wheel")
      if(tick===120)hierarchy()
      const a=Math.cos(angle),b=Math.sin(angle),c=Math.cos(phi),d=Math.sin(phi)
      for(const p of small){
        const x=c*p.x-d*p.y-.412,y=c*p.y+d*p.x
        if(x>-.341)penetration=Math.max(penetration,intrusion(large,x*a-y*b,x*b+y*a))
      }
      for(const p of large){
        const x=a*p.x+b*p.y+.412,y=a*p.y-b*p.x
        if(x<.089)penetration=Math.max(penetration,intrusion(small,x*c+y*d,y*c-x*d))
      }
    }
    g.show(null)
    g.traverse(o=>{if(o.isMesh&&o.visible)throw Error("stale drive mesh")})
  }
  if(!Number.isFinite(penetration)||penetration>2e-6)throw Error("tooth penetration "+penetration+" m")
  poses.dispose()
  // Both treads cross the running line in one ring of 72 points at the solver's wheel radius.
  const z=(engine.gauge_m+.074)/2,ring=new Set()
  wheel.traverse(o=>{
    if(!o.isMesh)return
    const {position}=o.geometry.attributes
    for(let i=0;i<position.count;i++){
      if(Math.abs(Math.abs(position.getZ(i))-z)>1e-6)continue
      const x=position.getX(i),y=position.getY(i),r=Math.hypot(x,y)
      if(r<wheelRadius-.01)continue
      if(Math.abs(r-wheelRadius)>1e-6)throw Error("separate tread at "+r)
      ring.add(Math.sign(position.getZ(i))+" "+(Math.round(Math.atan2(y,x)*72/(2*Math.PI))+72)%72)
    }
  })
  const knots=ring.size
  if(knots!==144)throw Error("missing tread: "+knots)
  // Two surfaces in one plane, facing the same way and differently coloured, flicker as the camera moves. Read
  // every opaque face of a model back from its meshes and measure where that happens.
  const seen=new Set()
  let faces=0,triangles=0,bodies=0,pinned=0
  function overlap(a,b,u,v){
    let poly=a.q.map(p=>[p[u],p[v]])
    const t=b.q.map(p=>[p[u],p[v]]),turn=Math.sign((t[1][0]-t[0][0])*(t[2][1]-t[0][1])-(t[1][1]-t[0][1])*(t[2][0]-t[0][0]))
    for(let i=0;i<3&&poly.length;i++){
      const [p,q]=[t[i],t[(i+1)%3]],side=c=>turn*((q[0]-p[0])*(c[1]-p[1])-(q[1]-p[1])*(c[0]-p[0])),next=[]
      for(let k=0;k<poly.length;k++){
        const c=poly[k],d=poly[(k+1)%poly.length],f=side(c),g=side(d)
        if(f>=0)next.push(c)
        if(f*g<0)next.push([c[0]+(d[0]-c[0])*f/(f-g),c[1]+(d[1]-c[1])*f/(f-g)])
      }
      poly=next
    }
    let area=0
    for(let i=2;i<poly.length;i++)area+=(poly[i-1][0]-poly[0][0])*(poly[i][1]-poly[0][1])-(poly[i-1][1]-poly[0][1])*(poly[i][0]-poly[0][0])
    return Math.abs(area)/2
  }
  function scan(name,group){
    const NEAR=5e-5,LEAST=1e-4,planes=new Map(),v=()=>new T.Vector3(),key=[]
    group.updateMatrixWorld(true)
    const home=group.matrixWorld.clone().invert()
    group.traverse(o=>{if(o.isMesh&&o.visible)key.push(o.geometry.uuid)})
    if(seen.has(key.join()))return
    seen.add(key.join())
    group.traverse(o=>{
      if(!o.isMesh||!o.visible)return
      const {position:P,color:C}=o.geometry.attributes,I=o.geometry.index.array,m=home.clone().multiply(o.matrixWorld)
      for(const attr of Object.values(o.geometry.attributes))if(!attr.array.every(Number.isFinite))throw Error("invalid vertex attribute in "+name)
      triangles+=I.length/3
      if(o.material.transparent||!C)return
      for(let i=0;i<I.length;i+=3){
        const q=[0,1,2].map(k=>v().fromBufferAttribute(P,I[i+k]).applyMatrix4(m))
        const n=v().subVectors(q[1],q[0]).cross(v().subVectors(q[2],q[0])),l=n.length()
        if(l<2*LEAST)continue
        n.divideScalar(l)
        const id=n.toArray().map(c=>Math.round(c*400)).join(),mean=f=>(f(I[i])+f(I[i+1])+f(I[i+2]))/3
        if(!planes.has(id))planes.set(id,[])
        planes.get(id).push({q,n,d:n.dot(q[0]),mat:o.material,look:[mean(k=>C.getX(k)),mean(k=>C.getY(k)),mean(k=>C.getZ(k))]})
        faces++
      }
    })
    for(const list of planes.values()){
      list.sort((a,b)=>a.d-b.d)
      for(let i=0;i<list.length;i++)for(let j=i+1;j<list.length&&list[j].d-list[i].d<4*NEAR;j++){
        const a=list[i],b=list[j]
        if(a.mat===b.mat&&a.look.every((c,k)=>Math.abs(c-b.look[k])<.04)||b.q.some(c=>Math.abs(a.n.dot(c)-a.d)>NEAR))continue
        const n=a.n.toArray().map(Math.abs),big=n.indexOf(Math.max(...n)),area=overlap(a,b,...[["y","z"],["z","x"],["x","y"]][big])/n[big]
        if(area>LEAST)throw Error(name+" has "+(area*1e4).toFixed(1)+" cm2 of flicker at "+a.q[0].toArray().map(c=>c.toFixed(3))+" facing "+a.n.toArray().map(c=>c.toFixed(2)))
      }
    }
  }
  scan("locomotive",locomotive)
  // Nothing on a truck may be inside one of its wheels: the released shoes stand just off them, and the brake's
  // levers, struts and hangers pass close by. Each truck's long end also has to clear the fuel tank in a curve.
  const inTruck=(bogie,visit)=>{
    bogie.updateMatrixWorld(true)
    const home=bogie.matrixWorld.clone().invert(),p=new T.Vector3()
    for(const root of bogie.children)if(!bogie.wheels.includes(root))root.traverse(o=>{
      if(!o.isMesh||!o.visible)return
      const P=o.geometry.attributes.position,m=home.clone().multiply(o.matrixWorld)
      for(let i=0;i<P.count;i++)visit(p.fromBufferAttribute(P,i).applyMatrix4(m))
    })
  }
  const inWheels=(bogie,shift=0)=>{
    let inside=0
    inTruck(bogie,p=>{
      const out=Math.abs(p.z)
      if(out>.69&&out<.815&&bogie.wheels.some(w=>Math.hypot(p.x+shift-w.position.x,p.y-w.radius)<w.radius-.002))inside++
    })
    return inside
  }
  const tank={low:0,high:0}
  locomotive.updateMatrixWorld(true)
  for(const root of locomotive.children)if(!locomotive.trucks.includes(root))root.traverse(o=>{
    const P=o.isMesh&&o.geometry.attributes.position,p=new T.Vector3()
    for(let i=0;i<(P?.count??0);i++){
      p.fromBufferAttribute(P,i)
      if(p.y<.3||p.y>1||Math.abs(p.x)>4.3)continue
      tank.low=Math.min(tank.low,p.x)
      tank.high=Math.max(tank.high,p.x)
    }
  })
  if(!(tank.low<-3&&tank.high>3))throw Error("no fuel tank between the trucks: "+JSON.stringify(tank))
  // A fresh pair, because one wheel above was swapped for its clone.
  const pair=new T.Group()
  trucks(pair,engine,true,geometry(engine).truck_centers_m)
  for(const bogie of pair.trucks){
    const inside=inWheels(bogie)
    if(inside)throw Error(inside+" corners of truck parts are inside its wheels")
    for(const shift of [-.03,.03])if(!inWheels(bogie,shift))throw Error("brakes moved 3 cm into the wheels went unseen")
    // Turned as far as a 175 m curve turns it, either way.
    const yaw=Math.asin(bogie.center/175)
    let near=Infinity
    inTruck(bogie,p=>{
      if(p.y<.3||p.y>1)return
      for(const a of [-yaw,yaw]){
        const x=bogie.center+p.x*Math.cos(a)+p.z*Math.sin(a)
        near=Math.min(near,bogie.center>0?x-tank.high:tank.low-x)
      }
    })
    if(!(near>.01))throw Error("a truck comes within "+near+" m of the fuel tank")
  }
  scan("final drive",gearbox(.6,engine))
  scan("suspension",suspensionKit())
  scan("axle bearing",axleSection(.6))
  const freight=new T.Group()
  trucks(freight,engine,false,12)
  scan("freight truck",freight.trucks[0])
  const truckPoses=new Poses()
  const wheelsets=freight.trucks.flatMap(t=>t.wheels).sort((a,b)=>b.parent.center+b.position.x-a.parent.center-a.position.x)
  for(const [i,w] of wheelsets.entries()){
    if(i!==w.freightAxle||w.radius!==.459||w.shoe.parent!==w.parent)throw Error("freight axle order "+i)
    const side=Math.sign(w.position.x)
    // Pressed home, the shoe's face has to lie against the tread as drawn, across its whole width: the taper
    // and the root of the flange, not only the running line. One micrometre allows for 32-bit coordinates.
    const tread=new Map(),lining=[]
    const corners=(group,visit)=>group.traverse(o=>{
      const p=o.geometry?.attributes.position
      for(let k=0;k<(p?.count??0);k++)visit(Math.abs(p.getZ(k))-z,Math.hypot(p.getX(k),p.getY(k)))
    })
    corners(w,(out,radius)=>{
      const key=Math.round(out*1e6)
      if(radius>w.radius-.009)tread.set(key,Math.max(radius,tread.get(key)??0))
    })
    const outline=[...tread].map(([k,radius])=>[k/1e6,radius]).sort((a,b)=>a[0]-b[0])
    corners(w.shoe,(out,radius)=>{
      if(Math.abs(out)>.043||radius>w.radius+.012)return
      const k=outline.findIndex(([l])=>l>=out),[l,a]=outline[k-1],[m,b]=outline[k]
      lining.push([out,radius-a-(b-a)*(out-l)/(m-l)])
    })
    const cuts=Math.min(...lining.map(p=>p[1])),face=lining.filter(([out])=>Math.abs(out)<.0399),widest=Math.max(...face.map(p=>p[1]))
    if(!(cuts>-1e-6&&widest<1e-4&&Math.min(...face.map(p=>p[0]))<-.0397&&Math.max(...face.map(p=>p[0]))>.0397))
      throw Error("shoe cuts "+-cuts+" m into the tread, or stands "+widest+" m off it")
    for(const stroke of [0,.05,.1,0]){
      const phase=41*i+stroke*37
      w.rotation.z=-phase
      w.setStroke(stroke)
      truckPoses.solve([freight])
      const p=new T.Vector3(0,-w.radius,0).applyMatrix4(w.matrixWorld)
      const a=new T.Vector3().applyMatrix4(w.matrixWorld)
      const b=new T.Vector3().applyMatrix4(w.shoe.matrixWorld)
      const d=new T.Vector3(.46,0,0).applyMatrix4(w.shoe.matrixWorld)
      if(!(Math.abs(a.x-p.x-w.radius*Math.sin(phase))<1e-9&&Math.abs(a.y-p.y-w.radius*Math.cos(phase))<1e-9&&
        Math.abs((a.x-b.x)*side-shoeGap(stroke))<1e-9&&Math.abs((b.x-d.x)*side-.46)<1e-9))
        throw Error("wheel witness or beam followed wheel rotation "+i)
    }
  }
  if(wheelsets.length!==4)throw Error("freight wheel count")
  truckPoses.dispose()
  // Joined couplers on a 175 m curve, between vehicles of different lengths: in line, touching at both ends
  // of the slack, never through one another, and clear of the castings their shanks come out of.
  const shapes=Object.fromEntries(Object.entries(PLAN).map(([k,points])=>[k,round(points,.01,4)]))
  function depth([x,z],shape){
    let within=false,near=Infinity
    shape.forEach(([a,b],i)=>{
      const [c,d]=shape[(i+1)%shape.length],u=c-a,v=d-b,f=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/(u*u+v*v||1)))
      if(b>z!==d>z&&x<a+(z-b)/(d-b)*u)within=!within
      near=Math.min(near,Math.hypot(x-a-f*u,z-b-f*v))
    })
    return within?near:-near
  }
  /** How deep the second coupler is in the first, from above, with the least gap as a negative depth. */
  function deepest(place,mine,theirs){
    const other=theirs.map(([x,z])=>{const p=new T.Vector3(x,0,z).applyMatrix4(place);return [p.x,p.z]})
    const back=place.clone().invert(),own=mine.map(([x,z])=>{const p=new T.Vector3(x,0,z).applyMatrix4(back);return [p.x,p.z]})
    return Math.max(...other.map(p=>depth(p,mine)),...own.map(p=>depth(p,theirs)))
  }
  // The castings themselves, not only their outlines: every corner of one coupler's skin, in the other's metal.
  const skins=Object.fromEntries(Object.keys(FIELDS).map(k=>[k,skin(FIELDS[k],BOUNDS[k],.014)]))
  function bite(place,a,b){
    const p=new T.Vector3(),{pos}=skins[a]
    let deep=-1
    for(let i=0;i<pos.length;i+=3){
      p.set(pos[i],pos[i+1],pos[i+2]).applyMatrix4(place)
      deep=Math.max(deep,-FIELDS[b]([p.x,p.y,p.z]))
    }
    return deep
  }
  const joined=[]
  let least=1,cast=-1
  const spacing={22.46:14.43,17.83:13.19,13.72:10.15,20.69:15.31}
  for(const [first,second] of [[22.46,22.46],[22.46,17.83],[22.46,13.72],[17.83,13.72],[20.69,20.69]]){
    const pair=[[first,(first+second)/2],[second,0]].map(([length,along])=>{
      // Both trucks of each vehicle are on the curve.
      const g=new T.Group(),half=spacing[length]/2,on=s=>new T.Vector3(175*Math.sin(s/175),904,175*(1-Math.cos(s/175)))
      const front=on(along+half),rear=on(along-half),d=front.clone().sub(rear)
      g.position.copy(front).lerp(rear,.5)
      g.rotation.y=Math.atan2(-d.z,d.x)
      g.length=length
      g.jaws=[coupler(),coupler()]
      g.add(...g.jaws)
      return g
    })
    for(let k=0;k<=6;k++){
      const closed=SLACK/12*k
      mate(...pair,closed)
      pair.forEach(g=>g.updateMatrixWorld(true))
      const jaws=[pair[0].jaws[0],pair[1].jaws[1]],place=jaws[0].matrixWorld.clone().invert().multiply(jaws[1].matrixWorld)
      const facing=new T.Vector3(1,0,0).transformDirection(place),up=new T.Vector3(0,1,0).transformDirection(place),at=new T.Vector3().setFromMatrixPosition(place)
      if(!(facing.x<-1+1e-12&&up.y>1-1e-12&&at.distanceTo(new T.Vector3(-2*closed,0,0))<1e-9))throw Error("couplers out of line by "+Math.acos(-facing.x)+" rad")
      pair.forEach((g,i)=>{
        const s=i?1:-1,back=jaws[i].matrixWorld.clone().invert(),point=x=>new T.Vector3(s*(g.length/2-x),.894,0).applyMatrix4(g.matrixWorld).applyMatrix4(back)
        const butt=point(PIVOT),room=opening(SWING[g.length>22?"engine":"car"])-.066-Math.abs(point(.425).z)
        least=Math.min(least,room)
        if(!(Math.hypot(butt.y,butt.z)<1e-9&&room>0))throw Error("shank is off its pin, or "+-room+" m into the car's end")
      })
      const nose=deepest(place,shapes.knuckle,shapes.knuckle),bottom=Math.max(deepest(place,shapes.head,shapes.knuckle),deepest(place,shapes.knuckle,shapes.head))
      if(!(Math.max(nose,bottom,deepest(place,shapes.head,shapes.head),deepest(place,shapes.ear,shapes.knuckle))<1e-4))throw Error("couplers overlap by "+Math.max(nose,bottom)+" m, closed "+closed)
      if(k%3===0)for(const [a,b] of [["knuckle","knuckle"],["knuckle","head"],["head","knuckle"],["head","head"]]){
        const deep=bite(place,a,b)
        cast=Math.max(cast,deep)
        if(!(deep<1e-4))throw Error("a "+a+" is "+deep+" m into the other coupler's "+b+", closed "+closed)
      }
      if(k===0&&!(nose>-1e-4)||k===6&&!(bottom>-5e-4))throw Error("couplers don't touch: "+nose+" "+bottom)
      if(!k){
        const bent=place.clone().multiply(new T.Matrix4().makeRotationY(Math.PI/90))
        if(!(deepest(bent,shapes.knuckle,shapes.knuckle)>1e-4&&bite(bent,"knuckle","knuckle")>1e-4))throw Error("a two degree bend at the knuckles went unseen")
      }
      joined.push(nose)
    }
  }
  // Two units joined by their hoses and cable, on the straight and on a 125 m curve either way: every line starts
  // at its fittings and ends at its coupling, and none goes through the engines, their plows or their couplers.
  const units=[0,1].map(i=>{
    const g=new T.Group()
    g.length=engine.pulling_m
    g.shell=stock(null,{l:engine.pulling_m,w:engine.width_m,h:engine.height_m},true,i)
    g.jaws=g.shell.jaws
    g.add(g.shell)
    return g
  })
  // Shorter engines have been built by now. Each body still has to be as long as its own engine.
  for(const g of units){
    const b=new T.Box3().setFromObject(g.shell.children[0])
    if(Math.abs(b.max.x-b.min.x-(engine.pulling_m-.8))>.01)throw Error("an engine "+engine.pulling_m+" m long has a body for one of "+(b.max.x-b.min.x+.8))
  }
  const own=new Set(),union=unite(...units)
  for(const g of units)g.shell.lines.traverse(o=>own.add(o))
  for(const o of union.added)o.traverse(m=>own.add(m))
  /** The faces of both engines near the joint, in the first one's frame, by 5 cm of height. */
  function around(){
    const back=units[0].matrixWorld.clone().invert(),shelves=new Map(),v=[0,1,2].map(()=>new T.Vector3())
    for(const g of units)g.traverse(o=>{
      if(!o.isMesh||own.has(o))return
      const M=back.clone().multiply(o.matrixWorld),P=o.geometry.attributes.position,I=o.geometry.index?.array??P.array.map((_,i)=>i).slice(0,P.count)
      for(let i=0;i<I.length;i+=3){
        v.forEach((q,k)=>q.fromBufferAttribute(P,I[i+k]).applyMatrix4(M))
        const xs=v.map(q=>q.x),ys=v.map(q=>q.y)
        if(Math.min(...ys)>1.45||Math.max(...xs)<-g.length/2-1.2||Math.min(...xs)>-units[0].length/2+.6)continue
        const f=v.map(q=>q.clone())
        for(let y=Math.floor(Math.min(...ys)*20);y<=Math.min(29,Math.floor(Math.max(...ys)*20));y++){
          if(!shelves.has(y))shelves.set(y,[])
          shelves.get(y).push(f)
        }
      }
    })
    return shelves
  }
  /** How many stretches along the sides of the lines cross a face. Taken at nine tenths of each line's radius. */
  function crossings(shelves,shift=0){
    const ray=new T.Ray(),a=new T.Vector3(),b=new T.Vector3(),hit=new T.Vector3(),P=union.flex.geometry.attributes.position,N=union.flex.geometry.attributes.normal
    let count=0,looked=0
    const across=(from,to)=>{
      const l=from.distanceTo(to),seen=new Set()
      ray.origin.copy(from);ray.direction.copy(to).sub(from).divideScalar(l)
      looked++
      for(let y=Math.floor(Math.min(from.y,to.y)*20);y<=Math.floor(Math.max(from.y,to.y)*20);y++)for(const f of shelves.get(y)??[]){
        if(seen.has(f))continue
        seen.add(f)
        if(ray.intersectTriangle(...f,false,hit)&&hit.distanceTo(from)<l){count++;return}
      }
    }
    for(const {from,rows,radius,hands} of union.runs)for(let i=2;i+3<rows;i++){
      if(hands&&Math.abs(i+1-rows/2)<1)continue
      for(let k=0;k<14;k+=2){
        const [m,n]=[from+i*14+k,from+(i+1)*14+k]
        a.fromBufferAttribute(P,m).addScaledVector(hit.fromBufferAttribute(N,m),-.1*radius)
        b.fromBufferAttribute(P,n).addScaledVector(hit.fromBufferAttribute(N,n),-.1*radius)
        a.x+=shift;b.x+=shift
        across(a,b)
      }
    }
    return [count,looked]
  }
  let strands=0
  for(const [turn,closed] of [[0,0],[0,SLACK/2],[1,0],[-1,0],[-1,SLACK/2]]){
    const angle=turn*engine.pulling_m/125,l=engine.pulling_m-2*closed
    units[0].position.set(0,0,0);units[0].rotation.y=0
    units[1].rotation.y=angle
    units[1].position.set(-l/2-l/2*Math.cos(angle),0,l/2*Math.sin(angle))
    mate(...units,closed)
    union.follow()
    units.forEach(g=>g.updateMatrixWorld(true))
    const P=union.flex.geometry.attributes.position,back=units[0].matrixWorld.clone().invert()
    for(const {from,rows,what,hands,out,high} of union.runs)for(const [i,g,s] of [[0,units[0],-1],[rows-1,units[1],1]]){
      const middle=new T.Vector3(),q=new T.Vector3(),z=hands?what.z:-what.z
      for(let k=0;k<14;k++)middle.add(q.fromBufferAttribute(P,from+i*14+k))
      const fitting=new T.Vector3(s*(engine.pulling_m/2-.55+out),high,z).applyMatrix4(g.matrixWorld).applyMatrix4(back)
      const far=middle.divideScalar(14).distanceTo(fitting)
      if(!(far<1e-3))throw Error("a line ends "+far+" m from its fitting")
    }
    for(const {hands} of union.runs)if(hands){
      // The two faces look at each other and touch.
      const [a,b]=hands.map(h=>new T.Vector3(.105,0,-.026).applyMatrix4(h.matrixWorld)),[u,v]=hands.map(h=>new T.Vector3(0,0,1).transformDirection(h.matrixWorld))
      if(!(a.distanceTo(b)<4e-3&&u.dot(v)<-.995))throw Error("couplings are "+a.distanceTo(b)+" m apart, facing "+u.dot(v))
    }
    const shelves=around(),[count,looked]=crossings(shelves)
    if(count)throw Error(count+" of "+looked+" strands go through an engine, on curve "+turn+", closed "+closed)
    if(!turn&&!(crossings(shelves,.12)[0]>0))throw Error("hoses moved 12 cm into a plow went unseen")
    strands+=looked
  }
  union.dispose()
  for(const m of models){
    const {length:l,width:w,height:h,diameter,barrel}=m.size
    if(!w||!h||m.family==="tank"&&(!diameter||!barrel||diameter>w||diameter>h||barrel>l))continue
    const body=stock(m,{l,w,h},false,0)
    scan(m.id,body)
    // The brake rigging is one closed linkage of rigid parts, from the piston to all eight shoes. Whatever the
    // piston does, each pin has to be in the holes of both parts that it joins.
    const car=new T.Group(),centers=m.size.centers??l*.74,r=body.brakeRig,[arm,lever]=ARMS.car,[upper,lower]=ARMS.truck
    trucks(car,engine,false,centers)
    car.add(body)
    car.position.set(32555,904,117)
    car.rotation.set(.02,2.08,-.02)
    const rig=new Poses(),hole=(o,x,y,z)=>new T.Vector3(x,y,z).applyMatrix4(o.matrixWorld)
    for(const x of [0,.001,.05,.099,.1,0]){
      r.setStroke(x)
      for(const t of car.trucks)for(const w of t.wheels)w.setStroke(x)
      rig.solve([car])
      const [rear,front]=car.trucks
      const joints=[["push rod",hole(r.rod,0,0,0),hole(r.lever,0,0,0)],
        ["tie rod, live end",hole(r.lever,0,0,-arm),hole(r.tie,0,0,0)],["tie rod, dead end",hole(r.dead,0,0,-arm),hole(r.tie,r.lengths.tie,0,0)],
        ["rear rod at the car",hole(r.lever,0,0,-lever),hole(r.toRear,r.lengths.toRear,0,0)],["rear rod at the truck",hole(rear.rigging.live,0,upper,0),hole(r.toRear,0,0,0)],
        ["front rod at the car",hole(r.dead,0,0,-lever),hole(r.toFront,0,0,0)],["front rod at the truck",hole(front.rigging.live,0,upper,0),hole(r.toFront,r.lengths.toFront,0,0)]]
      for(const [i,t] of car.trucks.entries()){
        const g=t.rigging,[tail,head]=t.wheels,inner=i?tail:head,outer=i?head:tail
        joints.push(["bottom rod, dead end",hole(g.dead,0,-lower,0),hole(g.bottom,0,0,0)],["bottom rod, live end",hole(g.live,0,-lower,0),hole(g.bottom,g.length,0,0)],
          ["live lever in its beam",hole(g.live,0,0,0),hole(inner.shoe,ARMS.beam,-.03,0)],["dead lever in its beam",hole(g.dead,0,0,0),hole(outer.shoe,ARMS.beam,-.03,0)])
      }
      for(const [name,a,b] of joints)if(!(a.distanceTo(b)<1e-9))throw Error(m.id+": "+name+" is "+a.distanceTo(b)+" m out of its hole at "+x)
      // The piston drawn is the solver's to a fifth of a millimetre.
      const moved=r.pins.push[0]-(.155-x)
      if(!(Math.abs(moved)<2e-4))throw Error(m.id+": piston is "+moved+" m from the solver's travel")
      pinned+=joints.length
    }
    // Work in equals work out, so the travel ratio is the force ratio the brake model uses.
    for(const x of [.01,.05,.09]){
      const ratio=.002/(shoeGap(x-.001)-shoeGap(x+.001))
      if(!(Math.abs(ratio/brakeDesign.rigging-1)<.01))throw Error("levers multiply the piston's force by "+ratio)
    }
    rig.dispose()
    bodies++
  }
  return {checks,penetration,knots,joined:joined.length,strands,least,bodies,pinned,models:seen.size,faces,triangles}
}

// Inspect the composed Wasm world transforms rather than the canvas labels.
// Dimensions and rates here are the independent seed 42 equipment values.
function crossings(){
  const {engine}=JSON.parse(document.getElementById("payload").textContent)
  const plan=line.prepare(sheet.validate(examples.protected))
  const stockData=vehicles.bind(vehicles.cards(davis,effort),plan)
  const direction=new T.Group(),rig=new Poses(),pool=new Map()
  const point=(node,x=0,y=0)=>new T.Vector3(x,y,0).applyMatrix4(node.matrixWorld)
  const hit=(p,x,y,name)=>{
    if(!(Math.abs(p.x-x)<1e-8&&Math.abs(p.y-y)<1e-8&&Math.abs(p.z)<1e-8))
      throw Error(name+" world position "+p.toArray()+" expected "+x+","+y+",0")
  }
  function body(v){
    if(!pool.has(v)){
      const b=inspectionVehicle(v,engine)
      direction.add(b)
      pool.set(v,b)
    }
    return pool.get(v)
  }
  let passes=0,bodies=0,wheels=0
  for(const train of [0,1]){
    const sign=train?-1:1,speed=train?16000:11080,n=train?10:11
    const posts=vehicles.posts(stockData,plan,train)
    for(const post of posts){
      const clear=plan.model.events[post.clear-1].t
      for(const t of [post.leave,post.axle-1n,post.axle,clear]){
        const view=line.atTime(plan,t)
        const s=vehicles.inspect(stockData,plan,view,train)
        const pose=placeConsist(s,{train,index:0,lens:"passage",post,visible:true},direction,body)
        if(pose.count!==n||direction.children.filter(o=>o.visible).length!==n)throw Error("missing or stale car")
        rig.solve([direction])
        const dx=Math.floor(Number(t-post.leave)*speed/1000)
        const head=(!post.next?Math.min(dx,22000+21000*(n-1)):dx)/1000
        let front=head,passed=0
        for(const [i,c] of s.cars.entries()){
          const b=pool.get(c.vehicle),length=i?21:22,r=i ? .459 : engine.wheel_m/2
          const x=metres=>sign*(front-metres)
          const ends=b.shell.jaws.map(o=>point(o)).sort((a,b)=>sign*(b.x-a.x))
          hit(ends[0],x(0),.894,"leading coupler")
          hit(ends[1],x(length),.894,"trailing coupler")
          const byPosition=(a,b)=>sign*(point(b).x-point(a).x)
          const trucks=[...b.trucks].sort(byPosition),pivot=i?2.5:3
          hit(point(trucks[0]),x(pivot),0,"leading pivot")
          hit(point(trucks[1]),x(length-pivot),0,"trailing pivot")
          const offsets=i?[1.5,3.5,17.5,19.5]:[1.5,3,4.5,17.5,19,20.5]
          const axles=trucks.flatMap(o=>o.wheels).sort(byPosition)
          if(axles.length!==offsets.length)throw Error("missing axle")
          const phase=(Number(post.at)/1000+head)/r
          for(const [k,w] of axles.entries()){
            const center=point(w)
            hit(center,x(offsets[k]),r,"wheel center")
            hit(point(w,0,-r),x(offsets[k])-sign*r*Math.sin(phase),r*(1-Math.cos(phase)),"tread rotation")
            if(sign*center.x>=-1e-8)passed++
            wheels++
          }
          front-=length
          bodies++
        }
        const expected=t===post.leave?0:(train?42:46)-(t<post.axle?1:0)
        if(passed!==expected||((front>=-1e-8)!==(t===clear)))throw Error("axles versus rear at "+post.unit+" tick "+t)
      }
      passes++
    }
  }
  rig.dispose()
  return {passes,bodies,wheels}
}

function bundle(){
  const cwd=__dirname
  const flags=JSON.parse(execFileSync("python3",["-B","-c",
    "import json,twin;print(json.dumps(twin.render_flags(twin.THREE)))"],{cwd,encoding:"utf8"}))
  return execFileSync("esbuild",flags,{cwd,maxBuffer:16000000,encoding:"utf8",input:`
    import * as T from "three"
    import {trucks,stock,gearbox,suspensionKit,axleSection,inspectionVehicle} from "./iron.js"
    import {ARMS,shoeGap} from "./rigging.js"
    import {BOUNDS,FIELDS,PIVOT,PLAN,SLACK,SWING,coupler,mate,opening} from "./couplers.js"
    import {skin} from "./casting.js"
    import {unite} from "./lines.js"
    import {round} from "./solids.js"
    import {design as brakeDesign} from "./brakes.js"
    import {placeConsist} from "./sheet_stock_scene.js"
    import vehicles from "./sheet_stock.js"
    import line from "./sheet_line.js"
    import sheet from "./sheet.js"
    import examples from "../../fixtures/shortline/train-sheet-example.json"
    import davis from "../../crates/frr-gen/cards/davis-sl1-v1.toml"
    import effort from "../../crates/frr-gen/cards/tedb-sl1-v1.toml"
    import {rails} from "./country.js"
    import {geometry} from "./axles.js"
    import {FINAL} from "./final_drive.js"
    import {HANGER as tapered} from "./final_drive.js"
    import {Poses,display} from "./render.js"
    window.geometryTest=()=> (${exercise.toString()})()
    window.postTest=()=> (${crossings.toString()})()
    window.lifecycle=async()=>{
      const results=[],errors=[]
      for(const when of ["before device","in flight","after frame"]){
        const stage=document.createElement("div")
        stage.style.cssText="width:240px;height:180px;position:fixed;left:0;top:0"
        document.body.append(stage)
        const scene=new T.Scene(),eye=new T.PerspectiveCamera(50,4/3,.1,100)
        eye.position.z=4
        const box=new T.Mesh(new T.BoxGeometry(),new T.MeshBasicMaterial({color:0xa03027}))
        scene.add(box)
        const view=display(stage,scene,eye,e=>errors.push(e.message))
        if(when!=="before device"){
          await view.present()
          if(view.canvas.dataset.ready!=="true")throw Error("no initial frame")
          box.position.x=1
          const next=view.present()
          if(when==="after frame")await next
        }
        view.retire(box.geometry)
        view.retire(box.material)
        const drain=view.dispose()
        if(!drain||drain!==view.dispose())throw Error("display cleanup must be idempotent")
        await drain
        if(view.present())throw Error("rendering after close")
        results.push([when,view.canvas.dataset.backend])
        stage.remove()
      }
      if(errors.length)throw Error(errors.join(", "))
      return results
    }
  `})
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#axles"
    const source=bundle()
    for(const cpu of [false,true]){
      const errors=[]
      const page=await b.newPage({offline:true,viewport:{width:1330,height:925}})
      page.setDefaultTimeout(90000)
      page.on("pageerror",e=>errors.push(e.stack))
      page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
      page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
      if(cpu)await page.addInitScript(()=>Object.defineProperty(navigator,"gpu",{value:undefined}))
      await page.goto(url)
      const canvas=page.locator("#stage canvas")
      const ready=async()=>{
        await page.waitForFunction(()=>["true","failed"].includes(document.querySelector("#stage canvas")?.dataset.ready))
        assert.deepEqual(errors,[])
        assert.equal(await canvas.getAttribute("data-ready"),"true")
      }
      await ready()
      const backend=await canvas.getAttribute("data-backend")
      assert.equal(backend,cpu?"exact-webgl":"general-webgpu")
      assert.equal(await canvas.getAttribute("data-poses"),"FrankenThreeD Wasm")
      await page.locator("#inspectTruck").click()
      await ready()
      const x=await page.locator(".axleTag:visible").evaluateAll(a=>a.map(e=>e.getBoundingClientRect().x))
      assert.ok(x.length===3&&x[0]>x[1]+80&&x[1]>x[2]+80,"three distinct truck journals")
      const start=await canvas.screenshot()
      await page.locator("#timeStep").fill("420")
      await ready()
      assert.ok(!start.equals(await canvas.screenshot()))
      console.log("display:",backend,"journal screen coordinates",x,"moving frame changed")
      await page.addScriptTag({content:source})
      const phases=await page.evaluate(()=>window.lifecycle())
      assert.deepEqual(phases,["before device","in flight","after frame"].map(name=>[name,backend]))
      console.log("display cleanup:",backend,phases.length,"lifecycle boundaries")
      const posts=await page.evaluate(()=>window.postTest())
      assert.deepEqual(posts,{passes:15,bodies:632,wheels:2648})
      console.log("trackside transforms:",backend,posts)
      assert.deepEqual(errors,[])
      if(!cpu){
        const stats=await page.evaluate(()=>window.geometryTest())
        console.log("hierarchy and geometry:",stats)
        assert.equal(stats.bodies,51)
        assert.ok(stats.checks>100&&stats.pinned>1000&&stats.models>20&&stats.faces>1e6)
      }
      assert.deepEqual(errors,[])
      await page.close()
    }
  }finally{await b.close()}
}

surfaces()
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
