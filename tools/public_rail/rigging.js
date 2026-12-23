// A freight car's brake rigging: one cylinder under the car, two levers beside it, a rod to each truck, and two
// levers and a rod in the truck. Every part is rigid. Positions come from closing the linkage, so each pin sits in
// both of the parts it joins at any piston travel. The lever arms give the solver's rigging ratio (brakes.js): its
// 100 mm of piston travel takes up 12.5 mm at each of the four beams, and so multiplies the piston's push by eight.
// The builder's drawing of the 52-foot mill gondola (gbrx.com) shows this layout, with the cylinder at mid-car.
// The arms, pin positions and lever angle here are chosen to fit this truck; they aren't a builder's figures.
import * as T from "three"
import {batch,bright,iron,ivory,sides} from "./forge.js"
import {bent,bolt,box,circle,round,slab,turned} from "./solids.js"

/** How far each shoe stands off its wheel with the brakes released, and the piston travel that closes it. */
export const CLEARANCE=.0125,TRAVEL=.1
const rusty=0x6b5240,worn=0x7d7262,grey=0x4b4e4d,V=(...v)=>new T.Vector3(...v)

/* ---------- In the truck ---------- */
// Truck levers lean 40 degrees out from the middle, which brings their tops up beside the car's centre sill.
// Points in that leaning plane are [towards the middle of the car, up the lever] from the height of the beams.
const LEAN=40*Math.PI/180,BEAM=.429
const lift=([x,e])=>V(x,BEAM+e*Math.cos(LEAN),e*Math.sin(LEAN))
const hyp=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1])
/** Where circles about a and b cross, on the left of the way from a to b, or on the right of it. */
function cross(a,ra,b,rb,left){
  const d=hyp(a,b),k=(d*d+ra*ra-rb*rb)/(2*d),h2=ra*ra-k*k
  if(!(h2>=0))throw RangeError("The brake rigging cannot close")
  const u=[(b[0]-a[0])/d,(b[1]-a[1])/d],h=left?Math.sqrt(h2):-Math.sqrt(h2)
  return [a[0]+k*u[0]-h*u[1],a[1]+k*u[1]+h*u[0]]
}
/** The strut's pin, from the axle. The lever's other two pins are this far above and below it. */
const PIN=.62,UPPER=.2844,LOWER=.1533,STANCE=Math.atan2(.02,.152)
const beside=(half,gap)=>half-PIN-gap
/** The dead lever's top is held by a link from the bolster. */
const ANCHOR=[-.2,.171]
const built=(()=>{
  const x=beside(.915,CLEARANCE/2),u=[Math.sin(STANCE),Math.cos(STANCE)]
  const top=[-x+UPPER*u[0],UPPER*u[1]],foot=[-x-LOWER*u[0],-LOWER*u[1]]
  return {hold:hyp(top,ANCHOR),rod:-2*foot[0]}
})()
/** The pins of one truck's rigging with its shoes `gap` metres off the wheels. */
export function truckPins(half,gap){
  const x=beside(half,gap),wide=beside(half,0)-beside(.915,0)
  const live=[x,0],dead=[-x,0],anchor=[ANCHOR[0]-wide,ANCHOR[1]]
  const held=cross(dead,UPPER,anchor,built.hold,true),along=(a,b,k)=>[a[0]+(a[0]-b[0])*k,a[1]+(a[1]-b[1])*k]
  const deadFoot=along(dead,held,LOWER/UPPER)
  const liveFoot=cross(deadFoot,built.rod+2*wide,live,LOWER,false)
  return {live,dead,held,anchor,deadFoot,liveFoot,pull:along(live,liveFoot,UPPER/LOWER)}
}

/* ---------- Under the car ---------- */
// In plan, [along, across] from the middle of the rigging, at the height of the cylinder.
const HIGH=.78,ACROSS=.87,LEVER=.635,FAR=1.40
/** The push rod's pin with the brakes released. */
export const PUSH=V(.155,HIGH,ACROSS)
const swing=(from,angle,r)=>[from[0]-r*Math.sin(angle),from[1]-r*Math.cos(angle)]
const REST={live:.134,dead:-.055}
function layout(arm,centers,shift,half,live=REST.live){
  const foot=truckPins(half,CLEARANCE),t=lift(foot.pull),rear=V(-centers/2+t.x-shift,t.y,t.z),front=V(centers/2-t.x-shift,t.y,t.z)
  const push=[PUSH.x,ACROSS],hinge=[FAR,ACROSS],at=p=>V(p[0],HIGH,p[1])
  return {arm,centers,shift,half,hinge,live,
    tie:hyp(swing(push,live,arm),swing(hinge,REST.dead,arm)),
    toRear:at(swing(push,live,LEVER)).distanceTo(rear),toFront:at(swing(hinge,REST.dead,LEVER)).distanceTo(front)}
}
/** Closes the levers and rods under the car on trucks whose shoes are `gap` off their wheels. */
function carPins(plan,gap){
  const {arm,centers,shift,half,hinge,tie,toRear,toFront}=plan
  const foot=truckPins(half,gap),t=lift(foot.pull),rear=V(-centers/2+t.x-shift,t.y,t.z),front=V(centers/2-t.x-shift,t.y,t.z)
  const flat=(length,p)=>Math.sqrt(length**2-(p.y-HIGH)**2)
  const deadEnd=cross(hinge,LEVER,[front.x,front.z],flat(toFront,front),false)
  const deadAngle=Math.atan2(hinge[0]-deadEnd[0],hinge[1]-deadEnd[1]),deadTie=swing(hinge,deadAngle,arm)
  // The push rod keeps its end of the live lever on the cylinder's axis; turn the lever until the tie rod fits.
  const reach=flat(toRear,rear)
  const lever=angle=>{
    const z=ACROSS-LEVER*Math.cos(angle),x=rear.x+Math.sqrt(reach**2-(z-rear.z)**2),push=[x+LEVER*Math.sin(angle),ACROSS]
    return {push,end:[x,z],tie:swing(push,angle,arm)}
  }
  let a=plan.live-.27*(1-gap/CLEARANCE),b=a+.01,fa=hyp(lever(a).tie,deadTie)-tie
  for(let i=0;i<30&&Math.abs(b-a)>1e-15;i++){
    const fb=hyp(lever(b).tie,deadTie)-tie
    if(fb===fa)break
    ;[a,b,fa]=[b,b-fb*(b-a)/(fb-fa),fb]
  }
  return {...lever(b),angle:b,deadAngle,deadEnd,deadTie,hinge,rear,front,foot}
}
/** The arm that gives exactly the solver's piston travel, on a car of ordinary length. */
const usual=arm=>layout(arm,13,0,.915)
const ARM=(()=>{
  const miss=arm=>PUSH.x-carPins(usual(arm),0).push[0]-TRAVEL
  let a=.26,b=.262,fa=miss(a)
  for(let i=0;i<30&&Math.abs(b-a)>1e-14;i++){const fb=miss(b);if(fb===fa)break;[a,b,fa]=[b,b-fb*(b-a)/(fb-fa),fb]}
  return b
})()
/**
 * One car's rods. On a short car they lie at steeper angles, which would change the piston's travel, so the live
 * lever's resting angle is set to bring the travel back to the solver's, as a car's slack adjuster does.
 */
function fitted(centers,shift,half){
  const miss=live=>PUSH.x-carPins(layout(ARM,centers,shift,half,live),0).push[0]-TRAVEL
  let a=REST.live,b=a+.001,fa=miss(a)
  for(let i=0;i<30&&Math.abs(b-a)>1e-14;i++){const fb=miss(b);if(fb===fa)break;[a,b,fa]=[b,b-fb*(b-a)/(fb-fa),fb]}
  return layout(ARM,centers,shift,half,b)
}
/** From each lever's working pin to its other two, and from an axle to its beam's pin. */
export const ARMS={car:[ARM,LEVER],truck:[UPPER,LOWER],beam:PIN}
const known=new Map(),nominal=usual(ARM)
/** The shoes' distance from the wheels when the piston has moved `stroke`. */
export function shoeGap(stroke){
  const s=Math.max(0,Math.min(TRAVEL,stroke))
  if(s===0)return CLEARANCE
  if(s===TRAVEL)return 0
  if(!known.has(s)){
    const miss=gap=>PUSH.x-carPins(nominal,gap).push[0]-s
    let a=CLEARANCE*(1-s/TRAVEL),b=a+1e-5,fa=miss(a)
    for(let i=0;i<20&&Math.abs(b-a)>1e-14;i++){const fb=miss(b);if(fb===fa)break;[a,b,fa]=[b,b-fb*(b-a)/(fb-fa),fb]}
    if(known.size>4096)known.clear()
    known.set(s,b)
  }
  return known.get(s)
}

/* ---------- The parts ---------- */
const flat=[Math.PI/2,0,0],make=build=>{const b=batch({plain:true});build(b);return b.finish()}
/** A lever cut from plate: wide at its middle pin, narrow at its ends, with a hole for each pin. */
const plate=(b,color,ends,middle,wide,thick,where={})=>slab(b,color,
  round([[-.03,ends[0]-.034,.028],[-wide,middle,.12],[-.03,ends[1]+.034,.028],[.03,ends[1]+.034,.028],[wide,middle,.12],[.03,ends[0]-.034,.028]],.02,4),thick,
  {holes:[...ends,middle].map(y=>circle(.0145,0,y,16)),bevel:.003,...where})
const pin=(b,at,axis,long)=>{
  turned(b,worn,[[0,-long/2],[.022,-long/2],[.022,-long/2+.008],[.0135,-long/2+.01],[.0135,long/2],[0,long/2]],{at,axis,around:16})
  slab(b,0xa39a88,box(.05,.006,.002),.006,{at:axis==="y"?[at[0],at[1]+long/2-.012,at[2]]:[at[0],at[1],at[2]+long/2-.012],bevel:.001})
}
/** A round rod `long` metres from pin to pin along +X, with a forged jaw at each end. `sag` bends it down between. */
function rodded(b,long,{r=.0145,sag=0,jaw=.05,upright=true,adjuster=false}={}){
  const turn=upright?flat:[0,0,0],side=k=>upright?[0,k*.021,0]:[0,0,k*.021]
  bent(b,rusty,r,sag?[[jaw,0,0],[.12,-sag*.5,0],[long*.3,-sag,0],[long*.7,-sag,0],[long-.12,-sag*.5,0],[long-jaw,0,0]]:[[jaw,0,0],[long/2,0,0],[long-jaw,0,0]],{ring:10,steps:sag?5:2})
  for(const [x,s] of [[0,1],[long,-1]]){
    for(const k of sides)slab(b,rusty,round([[-.028*s,-.026,.024],[-.028*s,.026,.024],[(jaw+.03)*s,.02,.006],[(jaw+.03)*s,-.02,.006]],0,4),.011,{at:[x+side(k)[0],side(k)[1],side(k)[2]],turn,bevel:.002})
    slab(b,rusty,box(.036,.036,.006),.044,{at:[x+s*(jaw+.018),0,0],turn,bevel:.004})
    pin(b,[x,0,0],upright?"y":"z",.074)
  }
  if(adjuster){
    // The slack adjuster lengthens this rod as the shoes wear.
    const x=long*.42
    turned(b,0x3c4243,[[0,-.36],[.026,-.36],[.03,-.34],[.03,-.2],[.043,-.18],[.043,.2],[.034,.22],[.034,.34],[.022,.36],[0,.36]],{axis:"x",at:[x,0,0],around:28})
    for(const k of [-.17,.19])turned(b,0x7b7568,[[.043,-.012],[.049,-.012],[.049,.012],[.043,.012]],{axis:"x",at:[x+k,0,0],around:28})
  }
}
export const parts={
  /** Origin at the strut's pin, +Y up the lever. */
  truckLever:()=>make(b=>{
    plate(b,rusty,[-LOWER,UPPER],0,.04,.024)
    pin(b,[0,0,0],"z",.13)
  }),
  bottomRod:long=>make(b=>rodded(b,long,{upright:false,sag:0,jaw:.055,r:.0165})),
  /** Two flat bars from the bolster's bracket to the top of the dead lever. */
  hold:()=>make(b=>{
    for(const k of sides)slab(b,rusty,round([[-.026,-.026,.024],[-.026,.026,.024],[built.hold+.026,.026,.024],[built.hold+.026,-.026,.024]],0,4),.01,{at:[0,0,k*.022],bevel:.002})
    for(const x of [0,built.hold])pin(b,[x,0,0],"z",.074)
  }),
  /** Origin at the pushed or hinged end; the other two pins lie towards -Z. */
  carLever:()=>make(b=>{
    slab(b,rusty,round([[-.032,.036,.03],[.032,.036,.03],[.046,-ARM,.12],[.028,-LEVER-.034,.026],[-.028,-LEVER-.034,.026],[-.046,-ARM,.12]],.02,4),.025,
      {turn:flat,holes:[0,-ARM,-LEVER].map(z=>circle(.0145,0,z,16)),bevel:.003})
  }),
  tie:long=>make(b=>rodded(b,long,{r:.017,adjuster:true})),
  pull:long=>make(b=>rodded(b,long,{r:.0125})),
  /** The hollow rod and its push rod. Origin at the pin; the cylinder is towards +X. */
  push:()=>make(b=>{
    turned(b,0xb9bdb8,[[0,.09],[.0265,.09],[.0265,.46],[0,.46]],{axis:"x",around:24})
    turned(b,rusty,[[0,.07],[.034,.07],[.036,.09],[.036,.125],[.0265,.13],[0,.13]],{axis:"x",around:24})
    for(const k of sides)slab(b,rusty,round([[-.032,-.034,.03],[-.032,.034,.03],[.085,.028,.008],[.085,-.028,.008]],0,4),.014,{at:[0,k*.026,0],turn:flat,bevel:.003})
    pin(b,[0,0,0],"y",.1)
  })
}
/** The strut on a brake beam, in the beam's own frame: two plates either side of the lever, which leans to `s`. */
export function strut(b,from,s){
  const c=Math.cos(LEAN),n=s*Math.sin(LEAN),y=BEAM-.459
  for(const k of sides)slab(b,0x6d665c,round([[from,-.055,.01],[from,.055,.01],[PIN,.036,.036],[PIN+.036,.02,.02],[PIN+.036,-.02,.02],[PIN,-.036,.036]],0,3),.014,
    {at:[0,y-k*.036*n,k*.036*c],turn:[s*LEAN,0,0],holes:[circle(.0145,PIN,0,16)],bevel:.003})
  slab(b,0x6d665c,box(.13,.12,.012),.03,{at:[from,y,0],turn:[0,Math.PI/2,0],bevel:.004})
}
/** The cylinder, its bracket and the dead lever's hinge, fixed under the car at `shift`. `floor` is what it hangs from. */
export function cylinder(b,shift,floor){
  const at=[shift,HIGH,ACROSS],x=k=>shift+k
  // A pressed-steel cylinder with a flange, a cast pressure head at the hinge end and a dished cap round the rod.
  turned(b,grey,[[0,.36],[.036,.36],[.036,.42],[.07,.44],[.105,.5],[.138,.535],[.172,.538],[.172,.556],[.139,.558],[.139,1.2],[.172,1.204],[.172,1.224],[.135,1.23],[.12,1.262],[.06,1.285],[0,1.287]],{axis:"x",at,around:48})
  for(let i=0;i<8;i++){
    const a=(i+.5)*Math.PI/4,y=HIGH+.155*Math.sin(a),z=ACROSS+.155*Math.cos(a)
    bolt(b,[x(.538),y,z],[-1,0,0],.024);bolt(b,[x(1.224),y,z],[1,0,0],.024)
  }
  // The hinge bracket is bolted to the pressure head.
  for(const k of sides)slab(b,grey,round([[x(1.24),ACROSS-.1,.01],[x(FAR+.03),ACROSS-.042,.036],[x(FAR+.03),ACROSS+.042,.036],[x(1.24),ACROSS+.1,.01]],0,4),.014,{at:[0,HIGH+k*.026,0],turn:flat,bevel:.003})
  pin(b,[x(FAR),HIGH,ACROSS],"y",.1)
  // It hangs from two straps, with a stroke scale beside the rod marked every 10 mm.
  for(const k of [.68,1.08]){
    slab(b,grey,round([[-.19,floor],[.19,floor],[.15,HIGH],[.11,HIGH-.13],[0,HIGH-.158],[-.11,HIGH-.13],[-.15,HIGH]],.03,3),.02,{at:[x(k),0,ACROSS],turn:[0,Math.PI/2,0],holes:[circle(.141,0,HIGH,32)],bevel:.004})
    for(const s of sides)slab(b,grey,box(.09,.014,.003),.09,{at:[x(k),floor-.007,ACROSS+s*.14],bevel:.002})
  }
  b.box(0x33383a,x(.24),HIGH-.075,ACROSS+.02,.3,.03,.006)
  for(let i=0;i<=10;i++)b.box(i%5?bright:ivory,x(.18+.01*i),HIGH-.075,ACROSS+.024,.0025,i%5?.014:.026,.004)
  bent(b,iron,.011,[[x(.38),HIGH-.09,ACROSS+.02],[x(.44),HIGH-.1,ACROSS+.02],[x(.5),HIGH-.11,ACROSS+.02]],{ring:6,steps:2})
  // Guides carry the levers' free ends.
  for(const [k,z] of [[.12,.36],[FAR,.36]])bent(b,iron,.013,[[x(k-.17),floor,z],[x(k-.17),HIGH-.02,z],[x(k-.15),HIGH-.045,z],[x(k+.15),HIGH-.045,z],[x(k+.17),HIGH-.02,z],[x(k+.17),floor,z]],{ring:8,steps:4})
}
const lay=(o,a,b)=>{o.position.copy(a);o.quaternion.setFromUnitVectors(V(1,0,0),b.clone().sub(a).normalize())}
const plan=(o,p,angle)=>{o.position.set(p[0],HIGH,p[1]);o.rotation.set(0,angle,0)}
/** The moving parts under a car, posed by setStroke. `kit(key, build)` shares shapes between cars. */
export function carRigging(kit,centers,shift=0,half=.915){
  const laid=fitted(centers,shift,half),name="rig-"+[centers,shift,half].map(v=>v.toFixed(4)).join("/")
  const group=new T.Group()
  const rod=kit("rig-push",parts.push),lever=kit("rig-lever",parts.carLever),dead=kit("rig-lever",parts.carLever)
  const tie=kit(name+"-tie",()=>parts.tie(laid.tie)),toRear=kit(name+"-rear",()=>parts.pull(laid.toRear)),toFront=kit(name+"-front",()=>parts.pull(laid.toFront))
  group.position.x=shift
  group.add(rod,lever,dead,tie,toRear,toFront)
  const at=p=>V(p[0],HIGH,p[1])
  return {group,rod,lever,dead,tie,toRear,toFront,lengths:laid,parts:[rod,lever,dead,tie,toRear,toFront],pins:null,setStroke(stroke){
    const p=this.pins=carPins(laid,shoeGap(stroke))
    rod.position.copy(at(p.push))
    plan(lever,p.push,p.angle)
    plan(dead,p.hinge,p.deadAngle)
    lay(tie,at(p.tie),at(p.deadTie))
    lay(toRear,p.rear,at(p.end))
    lay(toFront,at(p.deadEnd),p.front)
  }}
}
/** The moving parts in one truck. `inward` is which way, along X, the middle of the car lies. */
export function truckRigging(kit,half,inward){
  const live=kit("rig-truck-lever",parts.truckLever),dead=kit("rig-truck-lever",parts.truckLever)
  const length=built.rod+2*(half-.915),bottom=kit("rig-bottom-"+length.toFixed(4),()=>parts.bottomRod(length)),hold=kit("rig-hold",parts.hold)
  const group=new T.Group(),face=new T.Group()
  // Everything lies in one leaning plane.
  face.position.y=BEAM
  face.rotation.x=LEAN
  face.add(live,dead,bottom,hold)
  group.add(face)
  const put=(o,a,b,from=0)=>{o.position.set(inward*a[0],a[1],0);o.rotation.set(0,0,Math.atan2(b[1]-a[1],inward*(b[0]-a[0]))-from)}
  return {group,live,dead,bottom,hold,length,parts:[live,dead,bottom,hold],pins:null,setGap(gap){
    const p=this.pins=truckPins(half,gap)
    put(live,p.live,p.pull,Math.PI/2)
    put(dead,p.dead,p.held,Math.PI/2)
    put(bottom,p.deadFoot,p.liveFoot)
    put(hold,p.anchor,p.held)
  }}
}
/** The bracket on the bolster that the dead lever's link is pinned to. The middle of the car is towards `s` along X. */
export function anchor(b,s){
  const p=lift(ANCHOR),turn=[LEAN,0,0],c=Math.cos(LEAN),n=Math.sin(LEAN)
  for(const k of sides)slab(b,0x665f55,round([[-.024,-.026,.022],[-.024,.026,.022],[.075,.04,.004],[.075,-.04,.004]],0,3),.014,{at:[s*p.x,p.y-k*.036*n,p.z+k*.036*c],turn:s<0?[LEAN,0,Math.PI]:turn,bevel:.003})
}
