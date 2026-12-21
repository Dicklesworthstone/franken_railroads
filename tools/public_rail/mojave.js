// Local 10 m relief and interactive profile for the optional Mojave export.
import * as T from "three"
import physics from "./pass_run.js"
import motion from "./motion.js"
import {meadow,turf} from "./country.js"

function surface(data,i,j,path,below,raw,colors){
  const {size,step,tiles}=data
  const n=size/step, side=3*n+1
  const geometry=new T.PlaneGeometry(3*size,3*size,side-1,side-1)
  geometry.rotateX(-Math.PI/2)
  const height=new Float32Array(side*side)
  const west=(i-1)*size,north=(j-1)*size
  for(let r=0;r<3;r++)for(let c=0;c<3;c++){
    const tile=tiles[(i+c-1)+","+(j+r-1)]
    if(!tile)throw Error("Missing DEM tile")
    const bytes=Uint8Array.from(atob(tile),ch=>ch.charCodeAt(0))
    if(bytes.length!==2*(n+1)**2)throw Error("Incomplete DEM tile")
    const values=new DataView(bytes.buffer)
    for(let y=0;y<=n;y++)for(let x=0;x<=n;x++){
      const dm=values.getInt16(2*(y*(n+1)+x),true)
      height[(r*n+y)*side+c*n+x]=dm===-32768?NaN:dm/10
    }
  }
  // Illustrative cut/fill apron only. Exclude the lower crossing, leave
  // raw ground untouched in the profile and don't invent boundary triangles.
  const dist=new Float32Array(height.length).fill(55)
  if(!raw){
    const natural=height.slice()
    for(const [s,x,z,h] of path){
      if(Math.abs(s-below)<75)continue
      const cx=(x-west)/step,cy=(z-north)/step
      if(cx< -6||cx>side+6||cy< -6||cy>side+6)continue
      for(let y=Math.max(0,Math.floor(cy)-5);y<=Math.min(side-1,cy+6);y++){
        for(let u=Math.max(0,Math.floor(cx)-5);u<=Math.min(side-1,cx+6);u++){
          const k=y*side+u,d=Math.hypot(cx-u,cy-y)*step
          if(d>=dist[k])continue
          dist[k]=d
          const w=Math.min(1,(55-d)/35)
          height[k]=natural[k]*(1-w)+(h-.81)*w
        }
      }
    }
  }
  if(height.some(Number.isNaN)){
    const triangles=[],index=geometry.index.array
    for(let k=0;k<index.length;k+=3){
      const a=index[k],b=index[k+1],c=index[k+2]
      if(Number.isFinite(height[a]+height[b]+height[c]))triangles.push(a,b,c)
    }
    geometry.setIndex(triangles)
  }
  height.forEach((h,k)=>{
    if(!Number.isFinite(h))height[k]=0
    geometry.attributes.position.setY(k,height[k])
  })
  geometry.computeVertexNormals()
  // Hillshade follows the local slope, including the optional cut/fill.
  const rgb=colors(height,180,1280)
  const normal=geometry.attributes.normal
  for(let k=0;k<height.length;k++){
    const shade=1-.65*Math.min(1,Math.hypot(normal.getX(k),normal.getZ(k)))
    rgb.setXYZ(k,rgb.getX(k)*shade,rgb.getY(k)*shade,rgb.getZ(k)*shade)
  }
  geometry.setAttribute("color",rgb)
  const mesh=new T.Mesh(geometry,null)
  turf(mesh,west,north,side,step)
  mesh.position.set(west+size*1.5,0,north+size*1.5)
  const group=new T.Group()
  group.add(mesh)
  if(!raw)meadow(group,height,dist,step,side,west,north,path)
  return group
}

function download(id,name,object){
  const a=document.getElementById(id)
  if(a.href.startsWith("blob:"))URL.revokeObjectURL(a.href)
  a.href=URL.createObjectURL(new Blob([JSON.stringify(object)],{type:"application/json"}))
  a.download=name+".json"
}

// Rasterize the full trace once per setting change. Only the cursor moves
// during playback. Preserve the extrema of very short braking intervals.
function speedChart(canvas,run){
  const buffer=document.createElement("canvas")
  const w=buffer.width=canvas.width,h=buffer.height=canvas.height
  const c=buffer.getContext("2d"),screen=canvas.getContext("2d")
  const x=s=>s/run.end*w,y=v=>h-9-(h-20)*v/run.limits.speed_cap_mps
  const rows=run.trace.rows
  c.fillStyle="#cce6dd"
  c.beginPath()
  for(const [s,,v] of rows)c.lineTo(x(s),y(v))
  c.closePath()
  c.fill()
  c.lineWidth=4
  for(const brake of [false,true]){
    c.beginPath()
    c.strokeStyle=brake?"#ba6600":"#107566"
    for(let i=1;i<rows.length;i++){
      const [a,,u,,force]=rows[i-1],[b,,v]=rows[i]
      if((force<0)!==brake)continue
      c.moveTo(x(a),y(u))
      c.lineTo(x(b),y(v))
    }
    c.stroke()
  }
  if(run.stop){
    c.fillStyle="#ba6600"
    c.beginPath()
    c.arc(x(run.stop.station_m),y(0),8,0,Math.PI*2)
    c.fill()
  }
  return s=>{
    screen.clearRect(0,0,w,h)
    screen.drawImage(buffer,0,0)
    screen.fillStyle="#102e33"
    screen.fillRect(x(s)-2,0,4,h)
  }
}

export function corridor({source,engine,scene,colors,clear,track,num,$,seek}){
  const terrain=new T.Group(),rails=new T.Group()
  scene.add(terrain,rails)
  const original=source.route
  let route,run,lastKey,tileKey,windowCenter,cursor,preview
  $("pass").hidden=false
  if(source.standalone){
    $("map").hidden=$("history").hidden=document.querySelector("footer").hidden=true
    $("scope").prepend("Standalone edition · National layers and markings require the full archive. ")
  }
  $("passMethod").textContent="The local tangent plane uses the original Tehachapi scale. USGS 3DEP ground is sampled along the line every 10 m or less. A 400 m Gaussian smoother and a 2.4% grade bound define an illustrative profile with 500 m sections. We anchor the upper crossing to ground and set the lower one 77 ft below it. The greatest absolute difference from ground is "+num(original.raw_offset_max_m,1)+" m. One line represents each source feature, including multiple-track records."
  download("saveProfile","mojave-profile",original)
  $("startRun").onclick=()=>seek(run.start)
  $("endRun").onclick=()=>seek(run.end)
  $("summit").onclick=()=>seek(route.path.reduce((best,p)=>p[3]>best[3]?p:best)[0])
  $("arc").onchange=()=>{
    const arc=route.arcs.find(a=>a.id===Number($("arc").value))
    seek(Math.max(run.start,(arc.start+arc.end)/2))
  }
  $("speedChart").onclick=$("profile").onclick=e=>{
    if(!rails.visible)return
    const rect=e.currentTarget.getBoundingClientRect()
    seek(Math.min(run.end,Math.max(run.start,run.end*(e.clientX-rect.left)/rect.width)))
  }
  function visible(on){
    rails.visible=on
    terrain.visible=on&&!$("xray").checked
    for(const id of ["passTools","passNote","passDetails","itinerary"])$(id).hidden=!on
    $("motionReadout").hidden=$("speedPanel").hidden=!on||!cursor
    $("profile").classList.toggle("seek",on)
    if(!on&&tileKey){
      clear(terrain)
      clear(rails)
      tileKey=windowCenter=null
    }
  }
  visible(false)
  function alignment(reverse){
    if(!route||reverse!==route.reverse){
      route=physics.orient(original,reverse)
      lastKey=windowCenter=null
    }
    return route
  }
  function configure(reverse,m,settings){
    const {engines,cars,load,mph,efficiency,rolling}=settings
    const p={engines,cars,load,mph,efficiency,rolling}
    const mode=$("mode").value,dynamic=mode!=="steady"
    const key=JSON.stringify([reverse,m.id,p,mode,$("dwell").value])
    if(key===lastKey)return {route,run,preview}
    alignment(reverse)
    const steady=physics.evaluate(route,engine,m,p)
    run=steady
    let comparison=null
    cursor=preview=null
    $("compare").hidden=!dynamic
    if(dynamic){
      const stop={station_m:route.cross[1],dwell_s:Number($("dwell").value)}
      const through=motion.plan(steady,engine,p)
      const call=motion.plan(steady,engine,p,stop)
      run=mode==="call"?call:through
      const a=through.total,b=call.total
      const extra=a&&b?b.seconds-a.seconds:null
      const fuel=a?.traction_diesel_US_gal!=null&&b?.traction_diesel_US_gal!=null?
        b.traction_diesel_US_gal-a.traction_diesel_US_gal:null
      comparison={stop,through:a,stopping:b,extra_seconds:extra,extra_traction_US_gal:fuel,
        through_failure:through.failure,stopping_failure:call.failure}
      $("penalty").textContent=extra===null?"Stop comparison unavailable":
        "Stop adds "+num(extra,1)+" s"+(fuel===null?"":" · "+num(fuel,2)+" US gal for traction")
      $("comparison").textContent=extra===null?"Check the selected load and locomotive count.":
        "Through "+num(a.seconds/60,1)+" min · With stop "+num(b.seconds/60,1)+" min. Includes "+
        stop.dwell_s+" s at rest. Idle fuel unknown."
      $("approach").hidden=!b
      if(b)preview=call.advance(call.start,Math.max(0,call.at(stop.station_m).clock-35)).station
      if(run.total){
        cursor=speedChart($("speedChart"),run)
        $("speedLabel").textContent="Speed · 0–"+mph+" mph"
      }
    }
    $("motionReadout").hidden=$("speedPanel").hidden=!cursor
    lastKey=key
    const {total,failure,peak,peakBrake,start,end}=run
    $("arc").replaceChildren(...route.arcs.map(a=>{
      const option=new Option("Arc "+a.id+" · "+num(a.start/1000,2)+"–"+num(a.end/1000,2)+" km"+
        (a.end<=start?" · behind initial head":""),a.id)
      option.disabled=a.end<=start
      return option
    }))
    $("passTotals").textContent=(reverse?"Westbound":"Eastbound")+" · "+(total?
      num((end-start)/1000,2)+" km with the whole train on track · "+num(total.seconds/60,1)+" min · "+
      (total.traction_diesel_US_gal===null?"Traction fuel unavailable":num(total.traction_diesel_US_gal,1)+" US gal for traction")+
      " · "+num(total.brake_kWh)+" kWh dissipated":
      "Run unavailable · "+failure.limit+" limit exceeded at "+num(failure.station_m/1000,2)+" km")
    download("savePass","mojave-"+(reverse?"reverse":"forward"),{
      schema:dynamic?"frr.mojave-motion/v1":"frr.mojave-experiment/v1",scope:"hypothetical",reverse,
      profile:original.schema,dem_sha256:original.dem_sha256,layer_sha256:original.layer_sha256,
      rail_elevation_m:null,measured_grade:null,arc_order:route.arcs,
      grade_sections_rail_m:route.grades,model:m.id,car_source:m.source.url,car_length_m:m.size.length,
      car_ratings:m.dimensions,locomotive:"ET44AC",engine,parameters:p,
      train_m:start,mass_kg:run.at(start).mass,peak_traction_N:peak,peak_braking_N:peakBrake,
      traction_limit_N:run.at(start).available,brake_limit_N:run.brakeLimit,
      ...(dynamic?{mode,comparison,limits:run.limits,trace:run.trace,
        trace_basis:"Head station along rail. Each force applies from departure to the next arrival.",
        constant_speed_failure:steady.failure}:{}),
      whole_train_run:total,first_failure:failure})
    return {route,run,preview}
  }
  let profile
  function refreshTerrain(s,position,rail){
    const {size}=source.terrain
    const i=Math.floor(position.x/size),j=Math.floor(position.z/size)
    const key=[i,j,$("raw").checked].join("/")
    terrain.visible=!$("xray").checked
    if(key!==tileKey){
      clear(terrain)
      terrain.add(surface(source.terrain,i,j,route.path,route.cross[0],$("raw").checked,colors))
      tileKey=key
    }
    // Keep ties and rails local. Cover long trains and both passes of the loop.
    if(windowCenter==null||Math.abs(s-windowCenter)>750||profile!==rail){
      profile=rail
      clear(rails)
      track(rails,Math.max(0,s-4200),Math.min(route.end,s+4200),rail)
      windowCenter=s
    }
  }
  function refresh(s,position,current){
    refreshTerrain(s,position)
    const k=current??run.at(s)
    if(cursor){
      cursor(s)
      $("velocity").textContent=num(k.speed/.44704,1)+" mph"
      $("motionReadout").dataset.state=k.demand<0?"brake":"drive"
      $("effort").textContent=k.dwell?"Stopped · "+Math.ceil(k.dwell)+" s left":
        s===run.end?"Arrived":(k.demand<0?"Braking":k.demand>0?"Pulling":"Coasting")+
        " · "+num(Math.abs(k.demand)/1000,1)+" kN"
    }
    $("arc").value=k.arc.id
    $("title").textContent="Mojave · "+num(s/1000,2)+" km · "+num(100*k.grade,2)+"% modeled grade"
    $("passSegment").textContent="Node "+k.arc.from+" → "+k.arc.to+" · "+(k.arc.tracks||"unknown")+
      " reported track"+(k.arc.tracks===1?"":"s")+" · "+num(k.arc.source_miles,3)+" mi"
    return k
  }
  function dispose(){
    for(const id of ["saveProfile","savePass"])if($(id).href)URL.revokeObjectURL($(id).href)
  }
  return {configure,visible,refresh,dispose,alignment,refreshTerrain}
}
