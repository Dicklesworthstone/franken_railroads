// Rolling stock in metres, +X forward. Dimensions from twin.py LOCO (TSB
// R16E0102, Diesel Shop, Wabtec) and Greenbrier m.size.
// Paint, identifiers and minor fittings are illustrative, never roster evidence.
import * as T from "three"
import {batch,cached,disc,dome,ink,kit,oxidation,owned,paint,red,rod,serial,sides,surfaces,unit} from "./forge.js"
import {coupler} from "./couplers.js"
import {SHIFT,carBody,disposeCars,stone} from "./cars.js"
import {carRigging} from "./rigging.js"
import {unitLines} from "./lines.js"
import {engineMarks,engineShell,lettering,liveryOf} from "./locomotive.js"
import {trucks} from "./running.js"
export {trucks}
export {axleSection,gearbox,suspensionKit} from "./drive.js"

const schemes=new Map()
/** Engines of one length share a body for each colour of paint. Their lettering and lights are their own. */
function engine(d,key,coat,lead){
  const body=kit("engine-"+coat+"-"+d.l.toFixed(3),()=>engineShell(d,coat))
  body.add(...kit("engine-marks"+key+"-"+d.l.toFixed(3),()=>engineMarks(d,schemes.get(key),lead)).children)
  return body
}
/**
 * `road`, one of locomotive.js LIVERIES' keys, paints and letters an engine as that railroad does. Its unit number
 * counts on from the road's first by `index`. Without it, engines wear the made-up red and grey coats.
 */
export function stock(m,d,loco,index,inspection=false,road){
  if(loco&&road!=null)return roadEngine(d,index,inspection,road)
  const key=inspection?"inspection-"+index:index
  const number=inspection?String(index):String(6712+index)
  if(loco&&!schemes.has(key))schemes.set(key,lettering(inspection?{number,road:"SHORTLINE",badge:"SL",model:"SL-1"}:{number,road:"SIERRA  PACIFIC",badge:"SP",model:"ET44AC"}))
  const body=loco?engine(d,key,(inspection?number==="201":index%2===0)?"red":"grey",inspection||index===0):
    kit(m.id,()=>carBody(d,m))
  return fitted(body,d,loco,m)
}
function roadEngine(d,index,inspection,road){
  const livery=liveryOf(road)
  if(!livery)throw Error("no livery for road "+JSON.stringify(road))
  const key="road-"+road+"-"+(inspection?"inspection-":"")+index
  const number=String(livery.first+Number(index))
  if(!schemes.has(key))schemes.set(key,lettering({number,road}))
  return fitted(engine(d,key,road,inspection||index===0),d,true)
}
function fitted(body,d,loco,m){
  if(loco)body.add(body.lines=unitLines(d.l/2-.55))
  if(!loco){
    body.brakeRig=carRigging(kit,m.size?.centers??d.l*.74,SHIFT[m.family],m.half)
    body.brakeRig.cylinder=SHIFT[m.family]+.45
    body.brakeRig.setStroke(0)
    body.add(body.brakeRig.group)
    if(m.family==="open hopper"){
      body.lading=kit("stone-"+m.id,()=>stone(d))
      body.add(body.lading)
    }
  }
  body.jaws=sides.map(sign=>{
    const jaw=kit("coupler",coupler)
    jaw.position.set(sign*d.l/2,.894,0)
    jaw.rotation.y=sign<0?Math.PI:0
    body.add(jaw)
    return jaw
  })
  return body
}
// The sheet supplies longitudinal dimensions and outline, not a vehicle
// make or lading. Reuse the studio's illustrative shells and rolling gear.
// Keep their painted numbers and truck pitch out of the Mojave stock cache.
export function inspectionVehicle(v,engine){
  const group=new T.Group(),l=v.length/1000,w=v.half/500,h=v.height/1000
  const span=(v.axles[v.axles.length/2-1]-v.axles[0])/1000
  trucks(group,engine,v.locomotive,l-v.pivot/500,span)
  const shell=stock({id:"shortline-"+v.type,family:"hopper",size:{centers:l-v.pivot/500},half:span/2},{l,w,h},v.locomotive,v.id,true)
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
  disposeCars()
}
