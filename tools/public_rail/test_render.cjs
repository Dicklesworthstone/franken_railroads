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
    const p=group.children[0].geometry.attributes.position
    for(let i=0;i<p.count;i++){
      if(Math.abs(p.getZ(i)-.576)>1e-6)continue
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
      Math.abs(spring.coils.position.y+.34*spring.coils.scale.y-.313)>1e-12||
      Math.abs(spring.coils.position.y-dy+.027)>1e-12)throw Error("detached spring seat")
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
        Math.abs(2*.126*support.cage.rotation.z-.105*wheel.rotation.z)>1e-12)
      throw Error("unpaired journal or bearing cage")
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
  const mesh=wheel.children[0].geometry
  const {position}=mesh.attributes
  const z=(engine.gauge_m+.074)/2
  let knots=0
  for(let i=0;i<position.count;i++){
    if(Math.abs(Math.abs(position.getZ(i))-z)>1e-6)continue
    const r=Math.hypot(position.getX(i),position.getY(i))
    if(r<wheelRadius-.01)continue
    if(Math.abs(r-wheelRadius)>1e-6)throw Error("separate tread at "+r)
    knots++
  }
  if(knots!==146)throw Error("missing tread: "+knots)
  // Independent post-upload check for the axis-aligned plate faces.
  // A shared edge or tangent contact has zero separating-axis penetration.
  // Two micrometres covers two Float32 spacings at a ten-metre offset.
  function plates(geo){
    const P=geo.attributes.position.array,I=geo.index.array
    const planes=new Map()
    let scanned=0
    for(let i=0;i<I.length;i+=3){
      const a=3*I[i],b=3*I[i+1],c=3*I[i+2]
      for(let k=0;k<3;k++){
        if(P[a+k]!==P[b+k]||P[a+k]!==P[c+k])continue
        const x=(k+1)%3,y=(k+2)%3
        const face=[a,b,c].map(j=>[P[j+x],P[j+y]])
        const sign=Math.sign((P[b+x]-P[a+x])*(P[c+y]-P[a+y])-(P[b+y]-P[a+y])*(P[c+x]-P[a+x]))
        if(!sign)continue
        const key=[k,P[a+k],sign].join("/")
        if(!planes.has(key))planes.set(key,[])
        const list=planes.get(key)
        list.push({face,lo:Math.min(P[a+x],P[b+x],P[c+x]),hi:Math.max(P[a+x],P[b+x],P[c+x])})
        scanned++
      }
    }
    function separated(a,b){
      return a.some(([x,y],i)=>{
        const [u,v]=a[(i+1)%3],dx=u-x,dy=v-y
        const proj=([s,t])=>(s-x)*dy-(t-y)*dx
        const p=a.map(proj),q=b.map(proj)
        return Math.min(Math.max(...p),Math.max(...q))-Math.max(Math.min(...p),Math.min(...q))<=2e-6*Math.hypot(dx,dy)
      })
    }
    for(const [key,list] of planes){
      list.sort((a,b)=>a.lo-b.lo)
      for(let i=0;i<list.length;i++){
        const a=list[i]
        for(let j=i+1;j<list.length&&list[j].lo<a.hi;j++){
          const b=list[j]
          if(!separated(a.face,b.face)&&!separated(b.face,a.face))
            throw Error("coplanar "+key+" "+JSON.stringify([a,b]))
        }
      }
    }
    return scanned
  }
  const seen=new Set()
  let tested=0
  let overlaps=0,interfaces=0,triangles=0,bodies=0
  function scan(group){
    group.traverse(o=>{
      const geo=o.geometry,info=geo?.userData.trimmed
      if(!info||seen.has(geo))return
      seen.add(geo)
      tested+=plates(geo)
      overlaps+=info.overlaps
      interfaces+=info.interfaces
      triangles+=geo.index.count/3
      for(const attr of Object.values(geo.attributes)){
        if(!attr.array.every(Number.isFinite))throw Error("invalid vertex attribute")
      }
    })
  }
  scan(locomotive)
  const freight=new T.Group()
  trucks(freight,engine,false,12)
  scan(freight)
  const truckPoses=new Poses()
  const wheelsets=freight.trucks.flatMap(t=>t.wheels).sort((a,b)=>b.parent.center+b.position.x-a.parent.center-a.position.x)
  for(const [i,w] of wheelsets.entries()){
    if(i!==w.freightAxle||w.radius!==.459||w.shoe.parent!==w.parent)throw Error("freight axle order "+i)
    const side=Math.sign(w.position.x)
    const mesh=w.shoe.children[0].geometry.attributes.position
    let closest=Infinity
    for(let k=0;k<mesh.count;k++){
      const lateral=Math.abs(mesh.getZ(k))
      if(Math.abs(lateral-z)<.043)closest=Math.min(closest,Math.hypot(mesh.getX(k),mesh.getY(k)))
    }
    if(!(closest>w.radius&&closest<w.radius+.002))throw Error("shoe clearance "+closest)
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
        Math.abs((a.x-b.x)*side-.012*(1-stroke/.1))<1e-9&&Math.abs((b.x-d.x)*side-.46)<1e-9))
        throw Error("wheel witness or beam followed wheel rotation "+i)
    }
  }
  if(wheelsets.length!==4)throw Error("freight wheel count")
  truckPoses.dispose()
  for(const m of models){
    const {length:l,width:w,height:h,diameter,barrel}=m.size
    if(!w||!h||m.family==="tank"&&(!diameter||!barrel||diameter>w||diameter>h||barrel>l))continue
    const body=stock(m,{l,w,h},false,0)
    scan(body)
    const {rod,lever,setStroke}=body.brakeRig
    body.position.set(32555,904,117)
    body.rotation.set(.02,2.08,-.02)
    const rig=new Poses()
    for(const x of [0,.05,.1,0]){
      setStroke(x)
      rig.solve([body])
      const pin=new T.Vector3(.155,.88,.69).applyMatrix4(rod.matrixWorld)
      const joint=new T.Vector3(0,0,Math.hypot(.3,x)).applyMatrix4(lever.matrixWorld)
      const expected=new T.Vector3(.155-x,.88,.69).applyMatrix4(body.matrixWorld)
      if(!(pin.distanceTo(expected)<1e-9&&joint.distanceTo(pin)<1e-9))throw Error("clevis out of slot "+m.id)
    }
    rig.dispose()
    bodies++
  }
  return {checks,penetration,knots,bodies,tested,meshes:seen.size,overlaps,interfaces,triangles}
}

function bundle(){
  const cwd=__dirname
  const flags=JSON.parse(execFileSync("python3",["-B","-c",
    "import json,twin;print(json.dumps(twin.render_flags(twin.THREE)))"],{cwd,encoding:"utf8"}))
  return execFileSync("esbuild",flags,{cwd,maxBuffer:16000000,encoding:"utf8",input:`
    import * as T from "three"
    import {trucks,stock,gearbox,suspensionKit,axleSection} from "./iron.js"
    import {rails} from "./country.js"
    import {geometry} from "./axles.js"
    import {Poses} from "./render.js"
    window.result=(${exercise.toString()})()
  `})
}

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const url=pathToFileURL(join(process.env.FRR_TWIN,"index.html")).href+"#axles"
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
      if(!cpu){
        await page.addScriptTag({content:bundle()})
        assert.deepEqual(errors,[])
        const stats=await page.evaluate(()=>window.result)
        console.log("hierarchy and geometry:",stats)
        assert.equal(stats.bodies,51)
        assert.ok(stats.checks>100&&stats.interfaces>0&&stats.overlaps>0)
      }
      await page.close()
    }
  }finally{await b.close()}
}

surfaces()
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
