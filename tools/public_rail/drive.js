// The final drive and the axle's suspension: an axle-hung AC motor, its pinion and the axle's gear in their
// case, the bearings that hang the motor on the axle, and the springs above the axle boxes. The teeth are
// cut by FrankenSim (gear_teeth.json). Tooth counts and centres are the solver's; the motor and the bearings
// are drawn to fit between them, not from a maker's drawings. Metres, about the axle's centre.
import * as T from "three"
import teeth from "./gear_teeth.json"
import {block,both} from "./casting.js"
import {FINAL,HANGER,RIM} from "./final_drive.js"
import {batch,black,copper,gold,ivory,kit,machined,sides,surfaces,tau} from "./forge.js"
import {CUT,bent,bolt,box,cast,circle,daub,moved,nut,poured,round,slab,thread,turned} from "./solids.js"
import {FRAME,PRIMARY,SPRING,painted,axleBox,boxSprings,damperBody,damperRod,locoFrame,wheelset} from "./running.js"

const CENTERS=FINAL.centers_m,GEAR=FINAL.z,FACE=FINAL.face_m,steel=0xc9cac6,casing=0x4a4f50,dull=0x6d665c
const oil=new T.MeshStandardMaterial({vertexColors:true,roughness:.08,metalness:0})
surfaces.add(oil)

/* ---------- Teeth ---------- */
/** One gear's outline, with `backlash` metres of free play shared between the four flanks in mesh. */
function outline(wheel,backlash){
  const n=teeth.teeth[wheel?"bull":"pinion"],thin=.25*backlash/(teeth.module_m*n/2),out=[]
  const side=(wheel?teeth.bull:teeth.pinion).filter(([r],i,all)=>!i||r-all[i-1][0]>1e-7)
  for(let i=0;i<n;i++){
    const middle=i/n*tau
    for(const [r,a] of side)out.push([r*Math.cos(middle-a+thin),r*Math.sin(middle-a+thin)])
    for(let k=side.length-1;k>0;k--){const [r,a]=side[k];out.push([r*Math.cos(middle+a-thin),r*Math.sin(middle+a-thin)])}
  }
  return out
}
/** A gear's teeth and the rim they stand on. */
function rim(wheel,backlash){
  const b=batch({plain:true}),name=wheel?"bull":"pinion"
  slab(b,wheel?steel:0xb9ab8c,outline(wheel,backlash),FACE,{holes:[circle(RIM[name],0,0,wheel?96:40)],bevel:.0016,at:[0,0,GEAR],mat:machined,limit:.8})
  return b.finish()
}
/** What holds a gear's rim. `mounted` leaves off the end of the axle, for when the axle is drawn whole. */
function centre(wheel,mounted=false){
  const b=batch({plain:true}),at=[0,0,GEAR],mat=machined
  if(!wheel){
    // Shrunk on a tapered shaft and held by a nut, with a plug for the oil that floats it off again.
    turned(b,0x8f8a7f,[[.0,-.062],[.045,-.062],[.0445,.07],[.0,.07]],{at,mat,around:72})
    turned(b,steel,[[.046,.07],[.058,.07],[.058,.075],[.046,.075]],{at,mat,around:96})
    nut(b,0x6f6c66,{at:[0,0,GEAR+.075],across:.1,high:.032,bore:.0245})
    thread(b,0xa09a8f,{at:[0,0,GEAR+.095],r:.0243,long:.024,pitch:.003,mat})
    // A tab of the washer is bent up against one flat, so the nut can't back off.
    slab(b,0x8d897f,box(.024,.026,.003),.0028,{at:[.0452*Math.cos(tau/12),.0452*Math.sin(tau/12),GEAR+.0865],turn:[0,Math.PI/2,tau/12,"ZYX"],bevel:.0006})
    daub(b,ivory,{at:[.0645,0,GEAR+FACE/2+.0002],long:.0085,wide:.0105})
    return b.finish()
  }
  // A dished web between the hub and the rim, turned on both sides.
  for(const s of sides)turned(b,0x8f9190,[[.302,.057],[.276,.05],[.258,.026],[.2,.019],[.166,.022],[.148,.04],[.142,.074],[.134,.082],[.108,.082]],{at,flip:s<0,mat,around:80})
  for(let i=0;i<3;i++){
    const a=i*tau/3+.5
    turned(b,black,[[0,.0215],[.0135,.0215],[.0165,.0235]],{at:[.21*Math.cos(a),.21*Math.sin(a),GEAR],around:18})
  }
  if(!mounted){
    turned(b,0x6d675f,[[.0,-.23],[.107,-.23],[.107,.115],[.0,.115]],{at,mat,around:48})
    turned(b,CUT,[[0,.1152],[.106,.1152]].reverse(),{at,around:48})
  }
  daub(b,ivory,{at:[.3115,0,GEAR+FACE/2+.0002],long:.015,wide:.017})
  return b.finish()
}

/* ---------- Motor ---------- */
const DRIVE_END=.2,race={inner:.068,pitch:.079,roller:.0105,at:.362}
/** The outline that wraps two circles, as a gear case or a belt does. */
function wrap(x0,r0,x1,r1,n=20){
  const lean=Math.acos((r0-r1)/Math.abs(x1-x0)),s=Math.sign(x1-x0),out=[]
  for(let i=0;i<=n;i++){const a=lean+(tau-2*lean)*i/n;out.push([x0+s*r0*Math.cos(a),r0*Math.sin(a)])}
  for(let i=0;i<=n;i++){const a=-lean+2*lean*i/n;out.push([x1+s*r1*Math.cos(a),r1*Math.sin(a)])}
  return out
}
/** The rubber pads on a motor's nose: how far from the axle along the track and across it, and above and below its centre. */
export const NOSE=[-CENTERS-.37,-.15,.063]
/** The motor on the axle at `x`, `y`. `open` cuts back its end so you can see the windings. */
export function motor(b,x,y,open=false){
  const cx=x-CENTERS,at=[cx,y,0]
  // The frame is a chamfered box round the stator, ribbed and bolted through.
  const shell=round([[.272,.18],[.272,-.18],[.17,-.283],[-.17,-.283],[-.278,-.18],[-.278,.19],[-.17,.292],[.17,.292]],.05,3)
  const bore=open?[circle(.262,0,0,72).reverse()]:[]
  if(open){
    slab(b,casing,shell,.5,{at:[cx,y,-.25],bevel:.012})
    slab(b,casing,shell,.22,{at:[cx,y,DRIVE_END-.11],bevel:.004,holes:bore})
  }else slab(b,casing,shell,.7,{at:[cx,y,DRIVE_END-.35],bevel:.012})
  for(const z of [-.5,-.36,-.2,-.04,.1,.185])slab(b,casing,shell.map(([u,v])=>[u*1.035,v*1.035]),.022,{at:[cx,y,z],bevel:.004,holes:z>0?bore:[]})
  for(const z of [-.43,-.28,-.12,.03])for(const v of [-.09,.02,.13])slab(b,0x15171a,box(.004,.075,.001),.1,{at:[cx-.279,y+v,z],bevel:0})
  turned(b,casing,[[0,0],[.13,0],[.135,.008],[.16,.03],[.245,.08],[.262,.1],[.262,.12]].map(([r,l])=>[r,l]),{at:[cx,y,DRIVE_END-.82],around:40})
  // The nose rests on the truck between rubber blocks; the other side hangs on the axle by a tube.
  slab(b,casing,round([[cx-.26,y+.09,.02],[cx-.26,y-.09,.02],[cx-.4,y-.045,.03],[cx-.4,y+.045,.03]]),.2,{at:[0,0,-.15],bevel:.008})
  for(const s of sides)slab(b,black,box(.09,.03,.008),.17,{at:[x+NOSE[0],y+s*NOSE[2],NOSE[1]],bevel:.004})
  if(!open){
    turned(b,casing,[[.12,-.5],[.152,-.5],[.158,-.49],[.158,-.36],[.142,-.35],[.142,.2],[.158,.21],[.158,.36],[.152,.37],[.12,.37]],{at:[x,y,0],around:36})
    slab(b,casing,round([[x-.02,y+.15,.02],[x-.02,y-.15,.02],[cx+.24,y-.17],[cx+.24,y+.17]]),.5,{at:[0,0,-.08],bevel:.01})
  }
  const bell=[[.262,.2],[.285,.2],[.285,.228],[.262,.24],[.175,.335],[.15,.345],[.15,.405],[.104,.405],[.104,.33],[.155,.318],[.245,.222]]
  const sweep=open?[3.93-tau,1.68]:undefined
  turned(b,casing,open?bell:[...bell,bell[0]],{at,around:open?44:52,sweep})
  // Bearing cover and its screws, and the bolts that hold the end to the frame.
  turned(b,0x474c4e,[[.062,.405],[.142,.405],[.146,.41],[.146,.42],[.12,.427],[.075,.427],[.062,.42],[.062,.405]],{at,around:44,...(open?{sweep:[3.93-tau,1.68]}:{})})
  for(let i=0;i<20;i++){
    const a=(i+.5)*tau/20,hidden=open&&a>1.6&&a<4
    if(hidden)continue
    bolt(b,[cx+.273*Math.cos(a),y+.273*Math.sin(a),.229],[0,0,1],.024)
    if(i%2)bolt(b,[cx+.13*Math.cos(a),y+.13*Math.sin(a),.425],[0,0,1],.017)
  }
  if(!open)return
  // The stator: a stack of thin plates, with the coils leaving its slots, crossing over and going back in.
  turned(b,0x53565a,[[.262,.152],[.164,.152],[.164,.0]],{at,mat:machined,around:72})
  for(let i=0;i<48;i++){
    const put=(k,r,z)=>[cx+r*Math.cos((i+k)*tau/48),y+r*Math.sin((i+k)*tau/48),z]
    bent(b,i%3?0x8f3d1c:0xa04a22,.0062,[put(0,.178,.13),put(0,.178,.17),put(2.6,.19,.236),put(4.6,.206,.262),put(6.6,.222,.236),put(9.2,.232,.17),put(9.2,.232,.13)],{ring:6,steps:3})
    slab(b,0xd8cfae,box(.05,.0042,.001),.012,{at:put(.5,.2,.156),turn:[0,0,(i+.5)*tau/48],bevel:0})
  }
  for(const [r,z] of [[.184,.215],[.228,.214]])turned(b,0xd9d2bd,[[r-.003,z-.004],[r+.003,z-.004],[r+.003,z+.004],[r-.003,z+.004],[r-.003,z-.004]],{at,around:60})
  // The bearing's outer race, cut with the end cover.
  turned(b,steel,[[race.pitch+race.roller,race.at-.024],[.104,race.at-.024],[.104,race.at+.024],[race.pitch+race.roller,race.at+.024]],{at,mat:machined,around:40,sweep:[3.93-tau,1.68]})
}
function rotor(){
  const b=batch({plain:true}),mat=machined
  turned(b,0x5c6063,[[.0,.06],[.161,.06],[.161,.152],[.062,.152]],{mat,around:72})
  // Copper bars through the rotor, joined by a ring at each end: a squirrel cage.
  turned(b,copper,[[.116,.166],[.158,.166],[.158,.192],[.116,.192],[.116,.166]],{mat,around:72})
  for(let i=0;i<56;i++)slab(b,copper,box(.026,.0075,.001),.018,{at:[.143*Math.cos(i*tau/56),.143*Math.sin(i*tau/56),.158],turn:[0,0,i*tau/56],mat,bevel:0})
  turned(b,0x8b8a85,[[.106,.152],[.106,.2],[.064,.2],[.064,.33],[.0575,.335]],{mat,around:44})
  turned(b,steel,[[.0575,race.at-.026],[race.inner,race.at-.026],[race.inner,race.at+.026],[.0575,race.at+.026]],{mat,around:44})
  turned(b,0x8b8a85,[[.0575,.388],[.07,.392],[.07,.436],[.0615,.44],[.052,.446],[.046,.458]],{mat,around:44})
  slab(b,ivory,box(.02,.006,.001),.001,{at:[.132,0,.1925],bevel:0})
  return b.finish()
}
/** The rollers and the cage that spaces them. */
function rollers(){
  const b=batch({plain:true}),n=17
  for(let i=0;i<n;i++){
    const a=i*tau/n,u=race.pitch*Math.cos(a),v=race.pitch*Math.sin(a)
    turned(b,0xd4d6d6,[[0,-.021],[.0095,-.021],[race.roller,-.0195],[race.roller,.0195],[.0095,.021],[0,.021]],{at:[u,v,race.at],mat:machined,around:16})
    const c=a+tau/n/2
    slab(b,0xb98a3e,box(.011,.0055,.001),.046,{at:[race.pitch*Math.cos(c),race.pitch*Math.sin(c),race.at],turn:[0,0,c],bevel:.0008,mat:machined})
  }
  for(const s of sides)turned(b,0xb98a3e,[[.0725,-.0025],[.0855,-.0025],[.0855,.0025],[.0725,.0025],[.0725,-.0025]],{at:[0,0,race.at+s*.0245],mat:machined,around:44})
  return b.finish()
}

/* ---------- Gear case ---------- */
const HULL=[.366,.142]
export function gearCase(b,x,y){
  const hull=wrap(0,HULL[0],-CENTERS,HULL[1]),z=GEAR+.012,color=0x2b2e31
  slab(b,color,moved(hull,x,y),.188,{at:[0,0,z],bevel:.014})
  // Its halves are bolted along the centre line.
  slab(b,color,box(HULL[0]+HULL[1]+CENTERS+.07,.03,.006),.215,{at:[x-(CENTERS+HULL[1]-HULL[0])/2,y-.012,z],bevel:.004})
  for(const u of [-.52,-.26,.0,.3])for(const s of sides)bolt(b,[x+u,y+.003,z+s*.1],[0,1,0],.022)
  slab(b,color,moved(wrap(0,.2,-CENTERS,.09),x,y),.2,{at:[0,0,z],bevel:.008})
  turned(b,0x5c5a52,[[0,0],[.026,0],[.026,.012],[.017,.016],[.017,.03],[0,.03]],{axis:"y",at:[x-.2,y-.29,z+.08],around:20})
  for(const u of [-.33,.08])slab(b,color,box(.02,.24,.006),.2,{at:[x+u,y+.16,z],bevel:.004})
}
/** The bottom of the case, cut open, with the oil the gear carries round to the pinion. */
function pan(){
  const b=batch({plain:true}),below=-.055,hull=wrap(0,HULL[0],-CENTERS,HULL[1],48),inner=wrap(0,HULL[0]-.007,-CENTERS,HULL[1]-.007,48)
  const cut=(points,h)=>{
    const out=[]
    points.forEach((p,i)=>{
      const q=points[(i+1)%points.length]
      if(p[1]<=h)out.push(p)
      if((p[1]<=h)!==(q[1]<=h)){const t=(h-p[1])/(q[1]-p[1]);out.push([p[0]+(q[0]-p[0])*t,h])}
    })
    return out
  }
  // Walk the outside from one cut edge to the other and come back along the inside.
  const strip=(o,i)=>{
    const from=l=>{const k=l.findIndex((p,j)=>Math.abs(p[1]-below)<1e-9&&Math.abs(l[(j+1)%l.length][1]-below)<1e-9);return [...l.slice(k+1),...l.slice(0,k+1)]}
    return [...from(cut(o,below)),...from(cut(i,below)).reverse()]
  }
  const shell=strip(hull,inner),z=GEAR+.004
  slab(b,0x33373a,shell,.196,{at:[0,0,z],bevel:0,limit:.8})
  slab(b,CUT,shell,.003,{at:[0,0,z+.0995],bevel:0})
  slab(b,0x2b2e31,strip(inner,wrap(0,HULL[0]-.04,-CENTERS,HULL[1]-.04,48)),.006,{at:[0,0,z-.094],bevel:0})
  slab(b,0x3a240c,cut(wrap(0,HULL[0]-.0075,-CENTERS,HULL[1]-.0075,64),-.306),.18,{at:[0,0,z],bevel:0,mat:oil})
  return b.finish()
}

// One cutaway per bogie, shared geometry across all units. The massless
// pinion follows the rotor in free play and the loaded flank in contact.
export function gearbox(clearance,engine){
  const g=new T.Group(),x=-CENTERS
  g.shell=kit("motor-open",()=>{const b=batch({plain:true});motor(b,0,0,true);return b.finish()})
  g.pan=kit("gear-pan",pan)
  for(const [name,wheel] of [["bull",true],["pinion",false]]){
    const toothed=kit(name+clearance,()=>rim(wheel,clearance/1000))
    toothed.traverse(o=>{o.toothed=name})
    g[name]=kit(name+"-centre",()=>centre(wheel))
    g[name].add(toothed)
  }
  g.rotor=kit("rotor",rotor)
  g.rollers=kit("motor-rollers",rollers)
  g.bull.add(kit("rearWheel",()=>wheelset(engine.gauge_m,engine.wheel_m/2,true,true)))
  g.rollers.position.x=g.rotor.position.x=g.pinion.position.x=x
  g.add(g.shell,g.pan,g.bull,g.pinion,g.rotor,g.rollers)
  g.traverse(o=>{if(o.isMesh)o.drivePart=g})
  g.show=(wheel,sample)=>{
    const visible=!!wheel
    if(g.exposed!==visible){
      g.traverse(o=>{if(o.isMesh)o.visible=visible})
      g.exposed=visible
    }
    if(!visible)return
    g.position.copy(wheel.position)
    // The rear truck's motors lie the other way round, and seen from there everything turns the other way.
    const way=wheel.facing<0?-1:1
    g.rotation.y=way<0?Math.PI:0
    g.bull.rotation.z=-sample.angle_rad*way
    g.pinion.rotation.z=sample.drive.pinion_rad*way
    g.rotor.rotation.z=sample.drive.rotor_rad*way
    // Rolling between a turning race and a fixed one, the rollers go round at half the race's surface speed.
    g.rollers.rotation.z=g.rotor.rotation.z*race.inner/(2*race.pitch)
  }
  return g
}

/* ---------- The bearings that hang the motor on the axle ---------- */
const ENDS=HANGER.at.map(z=>[z,Math.sign(z)]),OPEN=[-1.98,1.98]
/** Where each roller sits in its cage: which bearing, how far round, and its place. */
export function rollerSeats(){
  const {pitch,count,tilt}=HANGER,Z=new T.Vector3(0,0,1),Y=new T.Vector3(0,1,0),one=new T.Vector3(1,1,1)
  return ENDS.flatMap(([z,s],row)=>Array.from({length:count},(_,i)=>{
    const angle=i*tau/count,turn=new T.Quaternion().setFromAxisAngle(Z,angle).multiply(new T.Quaternion().setFromAxisAngle(Y,s<0?Math.PI-tilt:tilt))
    return {row,angle,matrix:new T.Matrix4().compose(new T.Vector3(pitch*Math.cos(angle),pitch*Math.sin(angle),z),turn,one)}
  }))
}
function support(which){
  const b=batch({plain:true}),{cone,pitch,cup,long,count,tilt}=HANGER,mat=machined,h=long/2,t=Math.tan(tilt)
  for(const [z,s] of ENDS){
    const at=[0,0,z],flip=s<0
    if(which==="axle"){
      // The cone, with a rib at its thick end that guides the rollers.
      turned(b,steel,[[.107,-h-.008],[cone-h*t-.0025,-h-.008],[cone-h*t-.0025,-h-.001],[cone-h*t,-h],[cone+h*t,h],[cone+h*t+.0075,h+.001],[cone+h*t+.0075,h+.012],[.107,h+.012]],{at,flip,mat,around:56})
    }else if(which==="cage"){
      for(let i=0;i<count;i++){
        const m=(i+.5)*tau/count,bar=new T.Quaternion().setFromAxisAngle(new T.Vector3(0,0,1),m).multiply(new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),tilt*s))
        b.part(cageBar,0xa37a3c,(pitch+.0035)*Math.cos(m),(pitch+.0035)*Math.sin(m),z,.0022,.0042,long+.006,bar,mat)
      }
      for(const e of sides){const r=pitch+e*h*t+.002;turned(b,0xa37a3c,[[r-.006,-.0016],[r+.0055,-.0016],[r+.0055,.0016],[r-.006,.0016],[r-.006,-.0016]],{at:[0,0,z+s*e*(h+.0036)],mat,around:56})}
    }else{
      turned(b,steel,[[cup-h*t,-h],[.158,-h],[.158,h],[cup+h*t,h]],{at,flip,mat,around:64,sweep:OPEN})
      turned(b,casing,[[.1585,-.075],[.2,-.075],[.205,-.068],[.205,.068],[.2,.075],[.1585,.075]],{at,around:56,sweep:OPEN})
      // The cover holds the cup in and carries the seal.
      const out=z+s*.076
      turned(b,0x474c4e,[[.112,0],[.198,0],[.198,.012],[.19,.016],[.135,.016],[.112,.01]],{at:[0,0,out],flip,around:56,sweep:OPEN})
      for(let i=0;i<14;i++){const a=(i-6.5)*.285;if(Math.abs(a)<1.9)bolt(b,[.178*Math.cos(a),.178*Math.sin(a),out+s*.016],[0,0,s],.022)}
    }
  }
  if(which==="axle"){
    turned(b,0x7a746a,[[.1062,-.62],[.1062,.4]],{mat,around:48})
    b.box(ivory,.1064,0,-.081,.001,.014,.1)
  }else if(which==="ring")
    turned(b,casing,[[.146,-.353],[.158,-.353],[.158,.201],[.146,.201]],{around:56,sweep:OPEN})
  return b.finish()
}
/** Every roller of both bearings. */
function rolling(){
  const b=batch({plain:true}),p=new T.Vector3(),q=new T.Quaternion(),s=new T.Vector3()
  for(const {matrix} of rollerSeats()){
    matrix.decompose(p,q,s)
    b.part(roller(),0xd6d8d8,p.x,p.y,p.z,1,1,1,q,machined)
  }
  return b.finish()
}
let rollShape=null
/** One roller, thicker towards the end where the races are further apart. */
export function roller(){
  if(rollShape)return rollShape
  const b=batch({plain:true}),{roller:r,pitch,long}=HANGER,h=long/2,thick=.5*r/pitch*long*.5
  turned(b,0xffffff,[[0,-h],[r-thick-.0009,-h],[r-thick,-h+.0012],[r+thick,h-.0012],[r+thick-.0009,h],[0,h]],{around:14})
  let g=null
  b.finish().traverse(o=>{if(o.isMesh)g=o.geometry})
  return rollShape=g
}
const cageBar=new T.BoxGeometry()
export function axleSection(clearance){
  const g=new T.Group()
  g.axle=kit("support-shaft",()=>support("axle"))
  if(clearance!=null)g.axle.add(kit("bull"+clearance,()=>rim(true,clearance/1000)),kit("bull-mounted",()=>centre(true,true)))
  g.cage=kit("support-cage",()=>support("cage"))
  const rollers=kit("support-rollers",rolling)
  rollers.traverse(o=>{o.rolling=true})
  g.cage.add(rollers)
  g.add(g.axle,g.cage,kit("support-ring",()=>support("ring")))
  g.traverse(o=>{if(o.isMesh)o.drivePart=g})
  g.show=wheel=>{
    if(!!wheel!==g.exposed){
      g.exposed=!!wheel
      g.traverse(o=>{if(o.isMesh)o.visible=g.exposed})
    }
    if(!wheel)return
    g.position.copy(wheel.position)
    const way=wheel.facing<0?-1:1
    g.rotation.set(wheel.rotation.x,way<0?Math.PI:0,0)
    g.axle.rotation.z=wheel.rotation.z*way
    // The outer race is fixed and nothing slips, so the rollers go round at half the cone's surface speed.
    g.cage.rotation.z=g.axle.rotation.z*HANGER.cone/(2*HANGER.pitch)
  }
  return g
}

/* ---------- Springs above one axle ---------- */
const TYPICAL={truck_base_m:4.0132,wheel_m:1.0922}
/** How far above the axle's centre the scale's zero is. */
const ZERO=.135
/** The piece of truck frame over one axle box, cut off either side, with a millimetre scale. `k` is the axle: 1, 0 or -1. */
function saddle(span,r,k){
  const b=batch({plain:true}),w=.58,whole=locoFrame(span,-1),x=k*span/2
  // The real frame, sawn off either side of the axle and seen from that axle's centre.
  const piece=both(.004,p=>whole([p[0]+x,p[1]+r,p[2]]),block([0,.86-r,FRAME],[w+.03,.3,.2],.004))
  poured(b,painted,piece,[[-w-.03,.6-r,FRAME-.16],[w+.03,1.125-r,FRAME+.135]],{cell:.0125,mat:cast,error:.0006,saw:[[0,w,1],[0,-w,-1]]})
  for(const s of sides){
    turned(b,dull,[[.05,-.02],[.118,-.02],[.118,.004],[.05,.004]],{axis:"y",at:[s*PRIMARY,SPRING.high+.014,FRAME],around:28})
    slab(b,0x8b8172,box(.01,.16,.002),.15,{at:[s*.217,.722-r,FRAME],bevel:.002})
  }
  if(k)damperRod(b)
  // A scale on the frame and a pointer on the box show how far the axle has moved, at its true size.
  slab(b,0x23262a,box(.075,.12,.006),.02,{at:[-.262,ZERO,1.154],bevel:.001})
  for(let i=-10;i<=10;i++){
    const long=i%5?.018:.034
    b.box(i===0?gold:ivory,-.23-long/2,ZERO+i*.005,1.1652,long,.0013,.0012)
  }
  return b.finish()
}
function journal(outer){
  const b=batch({plain:true})
  axleBox(b)
  if(outer)damperBody(b)
  slab(b,gold,[[-.228,0],[-.206,.008],[-.17,.008],[-.17,-.008],[-.206,-.008]],.003,{at:[0,ZERO,1.1675],bevel:0})
  slab(b,dull,box(.03,.03,.004),.014,{at:[-.17,ZERO,1.16],bevel:.002})
  return b.finish()
}
export function suspensionKit(sign=1,engine=TYPICAL){
  const g=new T.Group()
  // A middle axle has other frame above it than an outer one, and no damper.
  g.upper=new T.Group()
  g.lower=new T.Group()
  const over=(o,axles)=>o.traverse(m=>{m.overAxles=axles})
  for(const k of [-1,0,1]){
    const piece=kit("saddle"+engine.truck_base_m+"-"+engine.wheel_m+"-"+k,()=>saddle(engine.truck_base_m,engine.wheel_m/2,k))
    over(piece,[k])
    g.upper.add(piece)
  }
  for(const outer of [true,false]){
    const piece=kit("journal"+outer,()=>journal(outer))
    over(piece,outer?[-1,1]:[0])
    g.lower.add(piece)
  }
  g.coils=kit("springs",()=>{const b=batch({plain:true});boxSprings(b,0xa84a22);return b.finish()})
  g.add(g.upper,g.lower,g.coils)
  if(sign<0)g.rotation.y=Math.PI
  g.traverse(o=>{if(o.isMesh){o.drivePart=g;o.sectionSide=sign}})
  g.show=wheel=>{
    const k=wheel?Math.sign(wheel.position.x)*sign:null
    if(k!==g.exposed){
      g.exposed=k
      g.traverse(o=>{if(o.isMesh)o.visible=k!==null&&(o.overAxles?.includes(k)??true)})
    }
    if(!wheel)return
    g.position.set(wheel.position.x,wheel.radius,0)
    // Wheel rotation about -X raises the right journal, relative to truck.
    const dy=wheel.position.y-wheel.radius-sign*FRAME*Math.sin(wheel.rotation.x),high=SPRING.high-SPRING.low
    g.lower.position.y=dy
    g.coils.position.y=dy+SPRING.low
    g.coils.scale.y=(high-dy)/high
  }
  return g
}
