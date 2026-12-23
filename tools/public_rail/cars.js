// Five Greenbrier freight cars above their trucks. Lengths, widths, heights, inside lengths, door and tank sizes
// are the builder's published figures (gbrx.com/railcars: 28,600-gallon tank car, 5400 covered hopper, 2900
// open-top hopper, 60-foot Plate F boxcar, 52-foot mill gondola). Post spacing, bays, ladders, platforms and
// fittings are scaled from its photographs of the same cars and its drawing of the gondola. Paint, reporting
// marks and numbers are made up. Metres, +X forward, +Y up from the rail, +Z right. The hand brake is at +X.
import * as T from "three"
import {batch,serial,sides,surfaces} from "./forge.js"
import {dice} from "./pile.js"
import {crushed} from "./track.js"
import {bent,bolt,box,cast,circle,mirror,round,slab,solid,turned} from "./solids.js"
import {along,enamel,mesh,rail,sheet} from "./locomotive.js"
import {cutLever,striker} from "./couplers.js"
import {cylinder} from "./rigging.js"
import {autorack,wellCar} from "./intermodal.js"

const ACROSS=[0,Math.PI/2,0],FLAT=[Math.PI/2,0,0]
const dark=0x1b1c1d,iron=0x5c5953,steel=0x8d8a82,wire=0x55534d,amber=0xe0a01e,worn=0x6f4a34
const lerp=(a,b,t)=>a+(b-a)*t
/** The same lettering in black, for pale cars. */
const inked=serial.clone()
inked.color.set(0x24272a)
inked.onBeforeCompile=serial.onBeforeCompile
surfaces.add(inked)

/* ---------- What every car has ---------- */
/** A handhold: a bar from p to q held off the car by `out`. */
function grab(b,color,p,q,out,r=.0095){
  const at=(k,o)=>p.map((v,i)=>v+(q[i]-v)*k+out[i]*o),e=.03/Math.hypot(...p.map((v,i)=>q[i]-v))
  bent(b,color,r,[at(0,0),at(0,.7),at(e,1),at(1-e,1),at(1,.7),at(1,0)],{ring:7,steps:3,mat:enamel})
}
const rungs=(b,color,y0,y1,n,put)=>{for(let i=0;i<n;i++)grab(b,color,...put(lerp(y0,y1,i/(n-1))))}
/** Flat pictures: `place(u, v)` gives the surface from its lower left corner to its upper right. */
function picture(b,mat,rect,place,nu=1,nv=1){
  for(let i=0;i<nu;i++)for(let j=0;j<nv;j++){
    const [u,v,w,h]=[i/nu,j/nv,1/nu,1/nv]
    b.panel(0xffffff,[place(u,v),place(u+w,v),place(u+w,v+h),place(u,v+h)],mat,[rect[0]+u*rect[2],rect[1]+v*rect[3],rect[2]*w,rect[3]*h])
  }
}
const flank=(s,x,y,w,h,z)=>(u,v)=>[x+s*(u-.5)*w,y+(v-.5)*h,s*z]
/** A walkway of open steel grating in a frame, with bearing bars. */
function grating(b,color,x0,x1,z0,z1,y){
  const w=x1-x0,l=z1-z0,at=[(x0+x1)/2,y-.016,(z0+z1)/2]
  slab(b,color,box(w,l,.012),.032,{at,turn:FLAT,holes:[box(w-.05,l-.05,.004)],mat:enamel,bevel:.003})
  for(const k of sides){
    const q=[[x0,y-.004+k*.003,z1],[x1,y-.004+k*.003,z1],[x1,y-.004+k*.003,z0],[x0,y-.004+k*.003,z0]]
    b.panel(wire,k>0?q:q.reverse(),mesh,[0,0,w,l])
  }
  const long=w>l,n=Math.max(1,Math.round((long?l:w)/.11))
  for(let i=1;i<n;i++){
    const t=i/n
    b.box(color,long?at[0]:lerp(x0,x1,t),y-.016,long?lerp(z0,z1,t):at[2],long?w-.04:.006,.026,long?.006:l-.04,[],enamel)
  }
}
/** Two pressed channels under a cover plate, from x0 to x1. The coupler's pocket is between them. */
function centreSill(b,color,x0,x1){
  for(const s of sides)along(b,color,[[.165,1.07],[.18,1.07],[.18,.75],[.204,.75],[.204,.735],[.165,.735]].map(([z,y])=>[s*z,y]),x0,x1,{bevel:.002})
  along(b,color,[[-.2,1.082],[.2,1.082],[.2,1.07],[-.2,1.07]],x0,x1,{bevel:.002})
}
/** The body bolster, its centre plate and its side bearings, over a truck at `x`. */
function bolster(b,color,x,wide,top){
  along(b,color,mirror([[0,top],[wide,top],[wide,top-.1],[.95,.9],[.74,.81],[.55,.8],[.24,.737],[0,.737]]),x-.15,x+.15,{bevel:.006})
  turned(b,0x5f5a51,[[0,-.075],[.178,-.075],[.178,-.01],[.23,0],[0,0]],{axis:"y",at:[x,.738,0],around:36})
  for(const s of sides){
    slab(b,0x7c7466,box(.24,.12,.01),.022,{at:[x,.797,s*.635],turn:FLAT,bevel:.003})
    for(const k of sides)bolt(b,[x+k*.09,.79,s*.635],[0,-1,0],.028)
  }
}
/** A tapered beam from the centre sill out to the side. */
const bearer=(b,color,x,wide,top)=>{for(const s of sides)slab(b,color,[[s*.18,top],[s*wide,top],[s*wide,top-.09],[s*.6,.96],[s*.18,.86]].map(([z,y])=>[-z,y]),.014,{at:[x,0,0],turn:ACROSS,mat:enamel,bevel:.003})
  b.box(color,x,top-.006,0,.11,.012,2*wide,[],enamel)}
function chain(b,from,to){
  const a=new T.Vector3(...from),d=new T.Vector3(...to).sub(a),n=Math.round(d.length()/.045),q=new T.Quaternion().setFromUnitVectors(new T.Vector3(0,1,0),d.clone().normalize())
  const link=round([[-.014,-.03],[.014,-.03],[.014,.03],[-.014,.03]],.013,3),hole=round([[-.006,-.022],[.006,-.022],[.006,.022],[-.006,.022]],.0055,2)
  for(let i=0;i<=n;i++)slab(b,iron,link,.008,{at:a.clone().addScaledVector(d,i/n).toArray(),turn:q.clone().multiply(new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),i%2*Math.PI/2)),holes:[hole],bevel:.002})
}
/** A wheel-operated hand brake facing `s` along X: gear case, wheel, release handle and the chain it winds. */
function handBrake(b,color,x,y,z,s,foot=.98){
  const at=k=>x+s*k
  slab(b,color,round([[-.13,-.2,.05],[-.17,.02,.1],[-.1,.17,.08],[.1,.17,.08],[.17,.02,.1],[.13,-.2,.05]],0,4),.1,{at:[at(.05),y,z],turn:ACROSS,mat:enamel,bevel:.02})
  turned(b,color,[[0,.09],[.06,.09],[.05,.14],[.03,.16],[.026,.21],[0,.21]],{axis:"x",at:[x,y,z],flip:s<0,around:24,mat:enamel})
  const ring=new T.TorusGeometry(.275,.0135,8,44)
  b.part(ring,color,at(.17),y,z,1,1,1,ACROSS,enamel)
  ring.dispose()
  for(let i=0;i<5;i++){
    const a=i*Math.PI*.4+.3,p=(r,t)=>[at(t),y+r*Math.cos(a),z+r*Math.sin(a)]
    bent(b,color,.0105,[p(.02,.2),p(.09,.205),p(.2,.185),p(.272,.17)],{ring:7,steps:3,mat:enamel})
  }
  bent(b,color,.009,[[at(.05),y-.14,z+.15],[at(.06),y-.2,z+.22],[at(.06),y-.24,z+.24]],{ring:7,steps:3,mat:enamel})
  chain(b,[at(.05),y-.2,z],[at(.05),foot,z])
  // A bell crank turns the chain's pull along the car.
  slab(b,iron,round([[-.03,.05],[.05,.03],[.16,-.12],[.1,-.15],[-.04,-.02]],.02,3),.02,{at:[at(.05),foot-.06,z],turn:s>0?[0,Math.PI,0]:[]})
}
/** Reservoir with its two chambers, on straps, from x0 to x1. */
function reservoir(b,color,x0,x1,y,z,r=.17){
  const m=(x0+x1)/2,h=(x1-x0)/2,end=[[r,h-.07],[r-.018,h-.03],[r*.7,h-.006],[0,h]]
  turned(b,color,[...[...end].reverse().map(([p,l])=>[p,-l]),[r,.06],[r+.022,.055],[r+.022,.085],[r,.08],...end],{axis:"x",at:[m,y,z],around:36,mat:enamel})
  for(let i=0;i<10;i++){const a=i*Math.PI/5;bolt(b,[m+.085,y+(r+.01)*Math.cos(a),z+(r+.01)*Math.sin(a)],[1,0,0],.016)}
  for(const k of [-.62,.62])turned(b,iron,[[r,-.022],[r+.007,-.022],[r+.007,.022],[r,.022]],{axis:"x",at:[m+k*h,y,z],around:36})
}
/** The control valve: a pipe bracket with a service portion on one side and an emergency portion on the other. */
function valve(b,color,x,y,z,s=1){
  slab(b,0x7e7a70,box(.22,.27,.03),.13,{at:[x,y,z],bevel:.014})
  for(const k of sides){
    slab(b,0x8b877c,round([[.1,-.12,.03],[.27,-.1,.04],[.31,.02,.05],[.24,.13,.04],[.1,.12,.02]].map(([u,...r])=>[k*u,...r]),0,3),.11,{at:[x,y,z+s*.02],bevel:.02})
    turned(b,0x8b877c,[[0,0],[.062,0],[.062,.03],[.05,.045],[.05,.09],[.03,.1],[0,.1]],{at:[x+k*.2,y+.01,z+s*.075],flip:s<0,around:24})
    for(let i=0;i<4;i++){const a=(i+.5)*Math.PI/2;bolt(b,[x+k*.2+.052*Math.cos(a),y+.01+.052*Math.sin(a),z+s*.106],[0,0,s],.016)}
  }
  for(const k of sides)rail(b,[[x+k*.2,y-.11,z],[x+k*.2,y-.17,z],[x+k*.22,y-.19,z],[x+k*.32,y-.19,z]],.012,iron)
}
/** End sill, coupler carrier, uncoupling lever and the steps under each corner. */
function endSill(b,color,d,x,s,wide,y0=.86,y1=1.12){
  const at=k=>s*(x+k)
  slab(b,color,round([[-wide,y1],[wide,y1],[wide,y0+.05],[.5,y0-.03],[.3,.74],[-.3,.74],[-.5,y0-.03],[-wide,y0+.05]],.02,2),.05,
    {at:[at(-.025),0,0],turn:ACROSS,mat:enamel,holes:[round([[-.17,.765],[-.17,1.035],[.17,1.035],[.17,.765]],.02,2)],bevel:.005})
  striker(b,s*d.l/2,s)
  cutLever(b,s*d.l/2,s,2*wide)
  for(const t of sides){
    // Two treads hung below the corner.
    const z=t*(wide-.03),u=k=>s*(x-.06-k)
    for(const [y,w] of [[.62,.012],[.36,0]])slab(b,color,box(.4,.075,.006),.012,{at:[u(.2),y,z],turn:FLAT,mat:enamel,bevel:.003})
    for(const k of [0,.4])b.box(color,u(k),.71,z,.012,.71,.055,[],enamel)
  }
}
/** The train's brake pipe, clamped under the car from end to end, with its branch to the valve. */
function brakePipe(b,d,y,z,branch){
  const e=d.l/2-.42
  rail(b,[[-e,.8,-.3],[-e+.35,.8,-.3],[-e+.8,y,z],[-e+1.4,y,z],[0,y,z],[e-1.4,y,z],[e-.8,y,z],[e-.35,.8,-.3],[e,.8,-.3]],.021,iron)
  for(let x=-Math.floor((e-1.6)/1.7)*1.7;x<=e-1.5;x+=1.7){
    turned(b,iron,[[.021,-.02],[.03,-.02],[.03,.02],[.021,.02]],{axis:"x",at:[x,y,z],around:14})
    b.box(iron,x,y+.06,z,.03,.09,.012)
  }
  if(branch)rail(b,[[branch[0],y,z],[branch[0],lerp(y,branch[1],.5),lerp(z,branch[2],.4)],branch],.016,iron)
}
const strips=(b,s,list,z,h=.46,w=.1)=>{for(const [x,y] of list)b.box(amber,x,y,s*z,w,h,.003,[],enamel)}
/** Weights, capacity and warnings, painted once for each kind of car. */
const painted=new Map()
function data(m,pale){
  if(painted.has(m.id))return painted.get(m.id)
  const canvas=document.createElement("canvas"),c=canvas.getContext("2d"),{light_lb:light,limit_lb:limit}=m.dimensions??{}
  canvas.width=1024;canvas.height=512
  const ink=pale?"#24272a":"#eee8d8"
  c.fillStyle=ink
  c.font="bold 54px Arial"
  const capacity={tank:"CAPY 28600 GAL","covered hopper":"CU FT 5400","open hopper":"CU FT 2900",boxcar:"CU FT 7550",gondola:"CU FT 3267","well car":"WELL 53 FT",autorack:"INSIDE 89 FT 9 IN"}[m.family]
  if(limit)[["LD LMT",limit],["LT WT",light]].forEach(([name,v],i)=>{c.fillText(name,8,56+i*66);c.fillText(v+" LB",250,56+i*66);c.fillText(Math.round(v*.45359237)+" KG",560,56+i*66)})
  if(capacity)c.fillText(capacity,8,188)
  // Small print, a clearance plate and a consolidated stencil.
  c.font="bold 21px Arial"
  const small={tank:["DOT 117J100W","THERMAL PROTECTION SYSTEM EQUIPPED","DO NOT STEAM TANK WITH BOILING WATER","BOTTOM OUTLET VALVE: CLOSE AND LATCH"],
    "covered hopper":["WARNING","DO NOT APPLY VIBRATOR TO ANY PART OF CAR BODY","EXCEPT HANGERS PROVIDED FOR THIS PURPOSE","CLOSE GATES BEFORE CAR IS MOVED"],
    "open hopper":["CLOSE AND SECURE","GATES BEFORE CAR IS MOVED","KEEP CLEAR OF DOORS","WHEN UNLOADING"],
    boxcar:["CLOSE AND LOCK","BOTH DOORS BEFORE MOVING CAR","EXCESS HEIGHT CAR","LUBRICATED DOOR FIXTURES"],
    "well car":["20 TO 53 FT CONTAINERS IN WELL","40 TO 53 FT CONTAINERS ON TOP","LOCK INTERBOX CONNECTORS","BEFORE CAR IS MOVED"],
    autorack:["CLOSE AND LOCK","BOTH END DOORS BEFORE MOVING CAR","CUSHIONED UNDERFRAME","EXCESS HEIGHT CAR"]}[m.family]??["LIFT AND JACK HERE","2 INCH HF COMP SHOES","36 INCH WHEELS","NO 18 BRAKE BEAMS"]
  small.forEach((line,i)=>c.fillText(line,8,262+i*30))
  c.lineWidth=5;c.strokeStyle=ink;c.strokeRect(640,232,118,118)
  c.font="bold 24px Arial";c.fillText("PLATE",660,268);c.font="bold 62px Arial";c.fillText({boxcar:"F","open hopper":"B","well car":"H",autorack:"J"}[m.family]??"C",676,332)
  // The maintenance stencil: white print in ruled boxes on a black panel.
  c.fillStyle="#141618";c.fillRect(8,392,330,112)
  c.strokeStyle="#d9d6cb";c.lineWidth=2;c.strokeRect(12,396,322,104)
  c.fillStyle="#d9d6cb";c.font="bold 13px Arial"
  for(const [i,row] of [["COTS","11-25","SPX"],["RPKD","11-25","SPX"],["LUB","11-25","SPX"],["SCT","06-26","BLT"]].entries()){c.fillRect(12,420+i*20,322,1.5);row.forEach((word,j)=>c.fillText(word,22+j*108,414+i*20+(i?1:0)))}
  for(const x of [118,226])c.fillRect(x,396,1.5,104)
  // Crude oil, UN 1267, class 3.
  c.save();c.translate(900,400);c.rotate(Math.PI/4)
  c.fillStyle="#f3efe6";c.fillRect(-74,-74,148,148);c.fillStyle="#b3231c";c.fillRect(-68,-68,136,136);c.rotate(-Math.PI/4)
  c.fillStyle="#f6f1e6";c.fillRect(-66,-20,132,40);c.font="bold 40px Arial";c.fillText("3",-11,80)
  c.fillStyle="#17181a";c.font="bold 42px Arial";c.fillText("1267",-47,15);c.restore()
  const map=new T.CanvasTexture(canvas)
  map.colorSpace=T.SRGBColorSpace;map.anisotropy=8
  const mat=new T.MeshStandardMaterial({map,transparent:true,depthWrite:false,alphaTest:.03,roughness:.6,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2})
  surfaces.add(mat);painted.set(m.id,mat)
  return mat
}
const area=(x,y,w,h)=>[x/1024,1-(y+h)/512,w/1024,h/512]
const WEIGHTS=area(0,0,860,204),SMALL=area(0,236,620,122),PLATE=area(630,222,138,138),STENCIL=area(4,388,338,120),PLACARD=area(790,290,220,220)
export function disposeCars(){painted.clear()}

/* ---------- Tank car ---------- */
function tank(b,d,m){
  const c=0x202325,r=m.size.diameter/2,half=m.size.barrel/2,y=Math.min(1.13+r,d.h-.49-r),neck=.56,at=m.size.centers/2,e=d.l/2-.45,mat=data(m,false)
  // Steel jacket over the insulation. Its heads are dished with a tight knuckle.
  const head=Array.from({length:19},(_,i)=>{const t=i/18*Math.PI/2;return [r*Math.cos(t)**.74,half-neck+neck*Math.sin(t)**.86]})
  head[18]=[0,half]
  turned(b,c,[...[...head].reverse().map(([p,l])=>[p,-l]),...head],{axis:"x",at:[0,y,0],around:112,limit:.9,mat:enamel})
  // The jacket's sheets lap at each seam. The outer ones cover the head shields.
  const straight=half-neck
  for(const x of [-straight+.02,-4.95,-2.48,0,2.48,4.95,straight-.02])turned(b,c,[[r,-.05],[r+.006,-.046],[r+.006,.046],[r,.05]],{axis:"x",at:[x,y,0],around:112,mat:enamel})
  const on=(t,k=0)=>[(r+k)*Math.sin(t),y-(r+k)*Math.cos(t)]
  for(const s of sides){
    centreSill(b,dark,...(s>0?[4.95,e]:[-e,-4.95]))
    bolster(b,dark,s*at,1.32,1.1)
    // The tank sits in a saddle welded to each stub sill, on a pad that spreads its weight.
    const arc=Array.from({length:21},(_,i)=>on(lerp(-.86,.86,i/20)))
    for(const k of [-.2,.2])along(b,dark,[...arc,[1.3,1.12],[1.3,1.004],[.2,1.004],[-.2,1.004],[-1.3,1.004],[-1.3,1.12]],s*at+k-.012,s*at+k+.012,{bevel:.003})
    for(const t of [-1.05,-.62,.62,1.05])b.box(dark,s*at,(1.06+y-Math.sqrt(r*r-t*t))/2,t,.4,y-Math.sqrt(r*r-t*t)-1.04,.016,[],enamel)
    along(b,c,[...arc.map(([z,v],i)=>on(lerp(-.92,.92,i/20),.012)),...[...arc].reverse()],s*at-.42,s*at+.42,{bevel:.003})
    along(b,dark,[...Array.from({length:9},(_,i)=>on(lerp(-.24,.24,i/8))),[.2,1.08],[-.2,1.08]],...(s>0?[4.95,at-.2]:[-at+.2,-4.95]),{bevel:.004})
    endSill(b,dark,d,e,s,1.46)
    for(const t of sides)along(b,dark,[[t*1.4,1.13],[t*1.46,1.13],[t*1.46,.98],[t*1.44,.98],[t*1.44,1.11],[t*1.4,1.11]],...(s>0?[at-.2,e]:[-e,-at+.2]),{bevel:.002})
    grating(b,dark,...(s>0?[7.62,e]:[-e,-7.62]),-1.38,1.38,1.16)
    const x=k=>s*(e-k)
    rail(b,[[x(1.15),1.1,1.43],[x(1.15),2.2,1.43],[x(1.12),2.36,1.43],[x(1),2.42,1.43],[x(.16),2.42,1.43],[x(.05),2.42,1.36],[x(.02),2.42,1.24],[x(.02),2.42,-1.24],[x(.05),2.42,-1.36],[x(.16),2.42,-1.43],[x(1),2.42,-1.43],[x(1.12),2.36,-1.43],[x(1.15),2.2,-1.43],[x(1.15),1.1,-1.43]],.019,dark)
    for(const t of sides){
      rail(b,[[x(.05),1.1,t*1.42],[x(.05),2.42,t*1.38]],.019,dark)
      for(const v of [1.55,1.98])grab(b,dark,[x(.06),v,t*1.42],[x(.62),v,t*1.42],[0,0,t*.06])
      rail(b,[[x(.62),1.1,t*1.43],[x(.62),2.42,t*1.43]],.016,dark)
    }
    // The end's number and placard.
    const cap=(u,v,w,h,cy,cz)=>{const z=cz+(u-.5)*w,yy=cy+(v-.5)*h,q=Math.min(1,Math.hypot(yy-y,z)/r),t=Math.acos(Math.min(1,q**(1/.74)));return [s*(half-neck+neck*Math.sin(t)**.86+.006),yy,-s*z]}
    picture(b,serial,[0,0,1,1],(u,v)=>cap(u,v,1.7,.42,3.12,0),10,4)
    picture(b,mat,PLACARD,(u,v)=>cap(u,v,.36,.36,2.3,.62),3,3)
  }
  // The hand brake stands on two posts at one end.
  for(const z of [-.96,-.42])b.box(dark,e-.13,1.72,z,.08,1.16,.075,[],enamel)
  b.box(dark,e-.13,2.12,-.69,.03,.34,.5,[],enamel)
  handBrake(b,dark,e-.1,2.1,-.69,1)
  for(const s of sides){
    // Ladder up to the platform, following the tank round.
    const path=[[1.6,.52],[1.6,1.4],[1.6,y],[1.535,3.2],[1.33,3.72],[1.02,4.1],[.88,4.17]],curve=new T.CatmullRomCurve3(path.map(([z,v])=>new T.Vector3(0,v,z)),false,"centripetal")
    for(const x of [-.23,.23])rail(b,path.map(([z,v])=>[x,v,s*z]),.0165,dark)
    for(let i=0;i<14;i++){const p=curve.getPointAt(.015+i*.071);b.tube(dark,.0105,[-.23,p.y,s*p.z],[.23,p.y,s*p.z],enamel)}
    for(const t of [1.25,1.95,2.45])for(const x of [-.23,.23]){const [z,v]=on(t);b.tube(dark,.012,[x,v,s*z],[x,v+(v-y)*.055,s*z*1.055],enamel)}
    // A handrail runs the length of the tank.
    rail(b,[[-at+.55,1.02,s*1.44],[-at+.55,1.25,s*1.46],[-at+.62,1.32,s*1.46],[0,1.32,s*1.46],[at-.62,1.32,s*1.46],[at-.55,1.25,s*1.46],[at-.55,1.02,s*1.44]],.0175,dark)
    for(let i=0;i<9;i++){const x=(i-4)*1.38,[z,v]=on(.98);slab(b,dark,round([[z-.02,v+.03],[1.47,1.35],[1.47,1.29],[z-.03,v-.05]].map(([u,w])=>[-s*u,w]),.01,2),.01,{at:[x,0,0],turn:ACROSS,mat:enamel,bevel:.002})}
    // Markings, wrapped onto the shell.
    const wrap=(x,t0,w,h)=>(u,v)=>{const [z,yy]=on(t0+(v-.5)*h/r,.007);return [x+s*(u-.5)*w,yy,s*z]}
    picture(b,serial,[0,0,1,1],wrap(-s*4.5,1.86,2.95,.74),2,8)
    picture(b,mat,WEIGHTS,wrap(-s*4.55,1.42,1.62,.385),1,5)
    picture(b,mat,SMALL,wrap(-s*1.72,1.82,1.02,.2),1,3)
    picture(b,mat,PLATE,wrap(-s*2.72,1.95,.26,.26),1,3)
    picture(b,mat,STENCIL,wrap(s*5.6,1.62,.72,.256),1,4)
    for(const x of [-6.7,6.7])picture(b,mat,PLACARD,wrap(x,1.35,.36,.36),1,4)
    for(const x of [-7.12,-3.3,-1.1,1.1,3.3,7.12])for(let j=0;j<6;j++){
      const p=wrap(x,1.62+(j-2.5)*.0765,.1,.1155),q=[p(0,0),p(1,0),p(1,1),p(0,1)]
      b.panel(amber,q,enamel)
    }
  }
  top(b,y+r,d.h)
  // Outlet valve under the middle, in a skid that protects it, with a cap and a handle folded back.
  turned(b,dark,[[0,-.36],[.075,-.36],[.075,-.29],[.1,-.28],[.1,-.2],[.16,-.17],[.16,-.02],[.24,.04],[0,.04]],{axis:"y",at:[0,1.14,0],around:32,mat:enamel})
  for(let i=0;i<8;i++){const a=i*Math.PI/4;bolt(b,[.13*Math.cos(a),.965,.13*Math.sin(a)],[0,-1,0],.022)}
  bent(b,0x9c2a1c,.012,[[.1,.9,0],[.16,.88,.02],[.36,.87,.06]],{ring:7,steps:3,mat:enamel})
  for(const x of [-.42,.42])turned(b,iron,[[0,-.12],[.045,-.12],[.045,-.05],[.034,-.05],[.034,.05],[0,.05]],{axis:"y",at:[x,1.14,-.2],around:18})
  // Brake gear hangs from pads on the belly.
  reservoir(b,dark,-1.9,-.9,1.02,-.72);valve(b,dark,.55,.98,-.92,-1)
  for(const x of [-1.72,-1.08,.42,.68])b.box(dark,x,1.24,x<0?-.72:-.92,.05,x<0?.3:.3,.09,[],enamel)
  brakePipe(b,d,1.02,-.34,[.45,.92,-.86])
  rail(b,[[-.92,1.02,-.72],[-.5,1.0,-.8],[.2,.98,-.92]],.016,iron)
  cylinder(b,SHIFT.tank,1.58)
}
/** Manway, valve housing and the platform round them. */
function top(b,y,high){
  const c=dark
  for(const s of sides){
    grating(b,c,-1.3,1.3,...(s>0?[.52,.96]:[-.96,-.52]),y+.05)
    grating(b,c,...(s>0?[1.02,1.3]:[-1.3,-1.02]),-.52,.52,y+.05)
    for(const x of [-1.2,-.4,.4,1.2])b.box(c,x,y-.05,s*.76,.05,.18,.4,[s*.42,0,0],enamel)
    const h=high-.018,z=s*.95
    rail(b,[[-.34,y+.04,z],[-.34,h-.05,z],[-.38,h,z],[-1.2,h,z],[-1.29,h,z-s*.08],[-1.29,h,s*.2]],.0165,c)
    rail(b,[[.34,y+.04,z],[.34,h-.05,z],[.38,h,z],[1.2,h,z],[1.29,h,z-s*.08],[1.29,h,s*.2]],.0165,c)
    for(const x of [-1.27,1.27]){rail(b,[[x,y+.04,z],[x,h,z]],.0165,c);rail(b,[[x*1.016,h,s*.2],[x*1.016,h,-s*.2]],.0165,c)}
    rail(b,[[-1.27,y+.3,z],[-.34,y+.3,z]],.012,c);rail(b,[[.34,y+.3,z],[1.27,y+.3,z]],.012,c)
  }
  // The manway: neck, hinged cover and eight eye bolts that swing down.
  turned(b,c,[[0,-.12],[.36,-.12],[.31,-.02],[.3,.17],[.345,.175],[.345,.205],[0,.205]],{axis:"y",at:[-.5,y,0],around:40,mat:enamel})
  turned(b,0x34383a,[[.345,.21],[.35,.235],[.3,.25],[.12,.285],[0,.292]],{axis:"y",at:[-.5,y,0],around:40,mat:enamel})
  for(let i=0;i<8;i++){
    const a=(i+.5)*Math.PI/4,x=-.5+.365*Math.cos(a),z=.365*Math.sin(a)
    b.tube(steel,.0115,[x,y+.12,z],[x,y+.3,z]);bolt(b,[x,y+.245,z],[0,1,0],.046)
    b.box(c,x-.02*Math.cos(a),y+.225,z-.02*Math.sin(a),.07,.028,.06,[0,-a,0],enamel)
  }
  // Vent and liquid valves are under a rollover-proof housing with a hinged lid.
  turned(b,c,[[0,-.12],[.4,-.12],[.36,-.04],[.36,.27],[.385,.275],[.385,.3],[0,.3]],{axis:"y",at:[.55,y,0],around:40,mat:enamel})
  turned(b,0x34383a,[[.39,.305],[.392,.34],[.36,.362],[0,.375]],{axis:"y",at:[.55,y,0],around:40,mat:enamel})
  for(const k of sides)slab(b,c,box(.07,.16,.015),.04,{at:[.55+k*.12,y+.32,.4],bevel:.006,mat:enamel})
  for(let i=0;i<4;i++){const a=i*Math.PI/2+.8;slab(b,0x070707,round([[-.075,-.07],[.075,-.07],[.075,.07],[-.075,.07]],.04,3),.006,{at:[.55+.362*Math.cos(a),y+.13,.362*Math.sin(a)],turn:[0,Math.PI/2-a,0],bevel:0})}
}

/* ---------- Covered hopper ---------- */
const HOPPER={gate:.56,sill:1.32,break:3.1,eave:4.16}
/** Half the car's width at a height: the sides are curved, widest a little above the middle. */
const curve=(y,wide)=>{const t=(y-2.75)/1.45;return wide-.115*t*t*(t<0?1.02:1)}
/** A tapered bay under the sill: its mouth runs from x0 to x1 at y0, and its gate is `half` to each side of `x`. */
function bay(b,color,x,[x0,x1,y0,z0],[half,y1,z1]){
  const a=[[x0,-z0],[x1,-z0],[x1,z0],[x0,z0]].map(([u,z])=>[u,y0,z]),q=[[-half,-z1],[half,-z1],[half,z1],[-half,z1]].map(([u,z])=>[x+u,y1,z]),flat=[]
  a.forEach((p,i)=>{const k=(i+1)%4;flat.push(...p,...a[k],...q[k],...p,...q[k],...q[i])})
  flat.push(...q[0],...q[1],...q[2],...q[0],...q[2],...q[3])
  solid(b,color,flat,{mat:enamel,limit:.98})
}
/** A sloping floor plate from [x, y] to [x, y], `wide` to each side. */
const slope=(b,color,p,q,wide,mat=enamel)=>{const l=Math.hypot(q[0]-p[0],q[1]-p[1]),n=[(q[1]-p[1])/l*.012,-(q[0]-p[0])/l*.012];slab(b,color,[p,q,[q[0]+n[0],q[1]+n[1]],[p[0]+n[0],p[1]+n[1]]],2*wide,{bevel:0,mat})}
function covered(b,d,m){
  const c=0xb9bdbb,e=d.l/2-.45,X=8.17,at=(m.size.centers??d.l*.74)/2,wide=d.w/2-.012,mat=data(m,true),{gate,sill,eave}=HOPPER
  const bays=[-4.45,0,4.45],mouth=.545,run=(X-4.45-mouth)/(HOPPER.break-gate),end=y=>y>=HOPPER.break?X:X-(HOPPER.break-y)*run
  centreSill(b,c,-e+.002,e-.002)
  for(const s of sides){
    sheet(b,c,(u,v)=>{const y=lerp(sill-.02,eave,v);return [lerp(-end(y),end(y),u)*1,y,s*curve(y,wide)]},8,18,.008*s*0+.006,enamel)
    // Side sill, eave rail and the seams between the side sheets.
    along(b,c,[[1.46,1.24],[1.585,1.24],[1.585,1.262],[1.52,1.275],[1.52,1.42],[1.505,1.42],[1.505,1.262],[1.46,1.262]].map(([z,y])=>[s*z,y]),-end(1.3)-.1,end(1.3)+.1,{bevel:.003})
    along(b,c,round([[1.47,eave-.05],[1.545,eave-.03],[1.56,eave+.03],[1.5,eave+.075],[1.44,eave+.06]],.012,3).map(([z,y])=>[s*z,y]),-X-.03,X+.03,{bevel:.004})
    for(const x of [-5.1,-2.55,0,2.55,5.1])for(let j=0;j<12;j++){
      const y=lerp(sill+.12,eave-.06,j/12),y2=lerp(sill+.12,eave-.06,(j+1)/12)
      if(Math.abs(x)>end(y)-.1)continue
      const z=curve(y,wide)+.002,z2=curve(y2,wide)+.002
      b.panel(0xadb1af,s>0?[[x-.02,y,z],[x+.02,y,z],[x+.02,y2,z2],[x-.02,y2,z2]]:[[x+.02,y,-z],[x-.02,y,-z],[x-.02,y2,-z2],[x+.02,y2,-z2]],enamel)
    }
    picture(b,inked,[0,0,1,1],(u,v)=>{const y=2.55+(v-.5)*.72;return [-s*4.35+s*(u-.5)*2.85,y,s*(curve(y,wide)+.012)]},1,5)
    const flush=(x,y0,w,h)=>(u,v)=>{const y=y0+(v-.5)*h;return [x+s*(u-.5)*w,y,s*(curve(y,wide)+.011)]}
    picture(b,mat,WEIGHTS,flush(-s*4.6,1.88,1.5,.356),1,3)
    picture(b,mat,SMALL,flush(s*1.2,1.95,1.1,.216),1,2)
    picture(b,mat,PLATE,flush(-s*1.1,2.6,.27,.27),1,2)
    picture(b,mat,STENCIL,flush(s*5.1,1.85,.72,.256),1,2)
    for(const x of [-5.6,-3.4,-1.15,1.15,3.4,5.6])b.box(amber,x,1.35,s*1.522,.46,.1,.003,[],enamel)
    // The end: a flat sheet above, a sloping floor below, and the web under it that carries the load to the bolster.
    const upper=Array.from({length:9},(_,i)=>{const y=lerp(HOPPER.break,eave,i/8);return [curve(y,wide)-.004,y]}).reverse()
    along(b,c,mirror([[0,4.52],[.5,4.5],[1.1,4.36],...upper]),...(s>0?[X-.014,X]:[-X,-X+.014]),{bevel:.002})
    slope(b,c,[s*X,HOPPER.break],[s*end(sill+.02),sill+.02],1.5)
    for(const x of [at-.17,at+.17])along(b,c,mirror([[0,HOPPER.break-(X-x)/run-.01],[1.47,HOPPER.break-(X-x)/run-.01],[1.5,1.24],[1.42,1.1],[0,1.08]]),s*x-.006,s*x+.006,{bevel:.001})
    bolster(b,c,s*at,1.46,1.13)
    slab(b,c,[[X-.02,HOPPER.break-.03],[X-.62,1.12],[X-.74,1.12],[X-.3,HOPPER.break-.38]].map(([x,y])=>[s*x,y]),.012,{at:[0,0,0],bevel:.002,mat:enamel})
    ends(b,c,d,e,s,X)
  }
  roof(b,c,X,eave,d.h)
  bays.forEach((x,i)=>{
    const away=mouth+.78,edge=end(sill+.02)
    bay(b,c,x,[i===0?-edge:x-away,i===2?edge:x+away,sill+.02,1.49],[mouth,gate,.76])
    // Gate frame, the sliding gate's racks and the capstans that a man turns from either side.
    slab(b,0x9ea2a0,box(1.24,1.66,.02),.09,{at:[x,gate-.02,0],turn:FLAT,holes:[box(1.02,1.46,.01)],bevel:.006,mat:enamel})
    slab(b,0x777a78,box(1.1,1.5,.01),.014,{at:[x,gate-.045,0],turn:FLAT,bevel:.002})
    b.tube(steel,.022,[x-.68,gate-.03,-1.06],[x-.68,gate-.03,1.06])
    for(const s of sides){
      for(let k=0;k<11;k++)b.box(steel,x-.66+k*.045-.45,gate-.065,s*.52,.02,.02,.05)
      b.box(0x9ea2a0,x-.68,gate-.0,s*.86,.12,.14,.02,[],enamel)
      turned(b,0x8d918f,[[0,0],[.06,0],[.06,.07],[.045,.08],[.045,.14],[.02,.14],[.02,.1],[0,.1]],{at:[x-.68,gate-.03,s*1],flip:s<0,around:20,mat:enamel})
    }
    if(i<2)for(const k of [.68,1.08])b.box(c,SHIFT["covered hopper"]+k,1.13,.86,.1,.05,1.3,[],enamel)
  })
  sleeves(b,c,bays,.86)
  // Reservoir and valve stand on the platform under the sloping floor.
  reservoir(b,c,X-.82,X+.06,1.72,.32);valve(b,c,X-.24,1.42,1.12,1)
  for(const k of [X-.68,X-.12])b.box(c,k,1.35,.32,.06,.5,.05,[],enamel)
  b.box(c,X-.24,1.2,1.1,.14,.2,.08,[],enamel)
  brakePipe(b,d,.93,-.42,[X-.4,1.24,1])
  cylinder(b,SHIFT["covered hopper"],1.11)
}
/** Collars where the brake rods pass through the bays. */
function sleeves(b,color,bays,half){
  for(const x of bays)for(const s of sides)turned(b,color,[[.034,-.02],[.055,-.02],[.055,.02],[.034,.02]],{axis:"x",at:[x+s*half,.77,.232],around:18,mat:enamel})
}
/** Platform, corner posts, ladders and railings at the end of a covered hopper. */
function ends(b,c,d,e,s,X){
  const x=k=>s*(e-k),mast=s*(X+.13)
  endSill(b,c,d,e,s,1.5)
  grating(b,c,...(s>0?[X-.55,e]:[-e,-X+.55]),-1.44,1.44,1.15)
  for(const t of sides){
    along(b,c,[[t*1.463,1.16],[t*1.5,1.16],[t*1.5,.98],[t*1.485,.98],[t*1.485,1.145],[t*1.463,1.145]],...(s>0?[6.1,e-.002]:[-e+.002,-6.1]),{bevel:.002})
    b.box(c,mast,2.72,t*1.49,.075,3.2,.06,[],enamel)
    b.box(c,mast,2.72,t*1.02,.06,3.2,.045,[],enamel)
    rungs(b,c,1.42,4.12,9,y=>[[mast+s*.03,y,t*1.05],[mast+s*.03,y,t*1.46],[s*.055,0,0]])
    b.box(c,mast-s*.32,2.05,t*1.49,.05,1.86,.05,[],enamel)
    rungs(b,c,1.42,2.92,5,y=>[[mast-s*.31,y,t*1.5],[mast+s*.01,y,t*1.5],[0,0,t*.055]])
    b.box(c,s*(X+.06),3.6,t*1.49,.16,.05,.05,[],enamel);b.box(c,s*(X+.06),4.26,t*1.24,.19,.05,.55,[],enamel)
    slab(b,c,[[X,3.1],[X+.1,3.1],[X+.1,1.16],[X-.1,1.16]].map(([u,y])=>[s*u,y]),.012,{at:[0,0,t*.6],mat:enamel,bevel:.002})
  }
  rail(b,[[mast,2.06,-1.02],[mast,2.06,1.02]],.0165,c)
  if(s>0){for(const z of [-.94,-.46])b.box(c,x(.16),1.6,z,.07,.9,.06,[],enamel);b.box(c,x(.16),1.92,-.7,.03,.3,.46,[],enamel);handBrake(b,c,x(.13),1.92,-.7,1)}
}
/** Curved roof, the trough hatch along its middle, and a walkway on each side of that. */
function roof(b,c,X,eave,high){
  along(b,c,mirror([[0,4.53],[.5,4.51],[.95,4.41],[1.3,4.27],[1.47,eave+.02],[1.45,eave],[1.28,4.25],[.94,4.39],[.5,4.49],[0,4.51]]),-X,X,{bevel:.002})
  for(let x=-7.2;x<8;x+=1.6)along(b,c,mirror([[0,4.55],[.5,4.53],[.955,4.43],[1.31,4.285],[1.48,eave+.03],[1.44,eave],[0,4.4]]),x-.03,x+.03,{bevel:.004})
  const long=X-.55
  for(const s of sides)along(b,c,[[.27,4.5],[.27,4.6],[.3,4.6],[.3,4.61],[.255,4.61],[.255,4.5]].map(([z,y])=>[s*z,y]),-long,long,{bevel:.002})
  for(const s of sides)b.box(c,s*long,4.55,0,.014,.11,.52,[],enamel)
  const n=12,w=2*long/n
  for(let i=0;i<n;i++){
    const x=-long+(i+.5)*w
    along(b,0xc6cac8,round(mirror([[0,4.668],[.24,4.65,.03],[.318,4.628,.01],[.318,4.59],[.306,4.59],[.306,4.618],[.236,4.638],[0,4.656]]),0,2),x-w/2+.012,x+w/2-.012,{bevel:.003})
    for(const k of [-.36,0,.36])along(b,c,mirror([[0,4.69],[.25,4.672],[.34,4.64],[.34,4.61],[0,4.65]]),x+k*w-.02,x+k*w+.02,{bevel:.003})
    b.box(steel,x+.2*w,4.6,.345,.05,.1,.02);b.box(steel,x-.2*w,4.6,-.345,.05,.1,.02)
  }
  for(const s of sides){
    grating(b,c,-X-.18,X+.18,...(s>0?[.52,.98]:[-.98,-.52]),high-.055)
    for(let i=0;i<13;i++)slab(b,c,[[.5,high-.09],[1,high-.09],[1.02,high-.12],[.99,4.38],[.95,4.38],[.93,high-.13],[.56,high-.13],[.55,4.46],[.5,4.46]].map(([z,y])=>[-s*z,y]),.03,{at:[(i-6)*1.32,0,0],turn:ACROSS,mat:enamel,bevel:.003})
    grating(b,c,...(s>0?[X-.28,X+.18]:[-X-.18,-X+.28]),-.52,.52,high-.055)
    for(const z of [-.3,.3])b.box(c,s*(X-.05),high-.15,z,.4,.05,.04,[],enamel)
    for(const t of sides)grab(b,c,[s*(X+.02),high-.05,t*1.04],[s*(X-.44),high-.05,t*1.04],[0,.045,0])
  }
}

/* ---------- Open-top hopper ---------- */
function open(b,d,m){
  const plain=m.family==="hopper",c=plain?0x6a4a38:0x707a80,e=d.l/2-.45,X=e-1.13,at=(m.size?.centers??d.l*.74)/2,Z=d.w/2-.11,H=d.h,low=1.12,gate=.56,mat=data(m,false)
  const pitch=2.3*X/5.27,n=X>4?3:2,bays=Array.from({length:n},(_,i)=>(i-(n-1)/2)*pitch),mouth=.2,first=bays[n-1]+mouth,lip=H-.42,foot=low+.04,fall=(lip-gate)/(X-first),reach=X-(lip-foot)/fall
  centreSill(b,c,-e+.002,e-.002)
  for(const s of sides){
    // Flat side sheets outside, scoured bare inside.
    slab(b,c,round([[-X+.12,H-.05],[X-.12,H-.05],[X,H-.24],[X,low],[-X,low],[-X,H-.24]],0,1),.008,{at:[0,0,s*Z],mat:enamel,bevel:.001})
    slab(b,0x7a756c,[[-X+.13,H-.06],[X-.13,H-.06],[X-.02,H-.26],[X-.02,low+.02],[-X+.02,low+.02],[-X+.02,H-.26]],.004,{at:[0,0,s*(Z-.007)],bevel:0})
    along(b,c,round([[Z-.05,H-.1],[Z+.095,H-.1],[Z+.095,H],[Z-.05,H]].map(([z,y])=>[s*z,y]),.012,2),-X-.05,X+.05,{bevel:.006})
    along(b,c,[[Z-.03,low-.05],[Z+.09,low-.05],[Z+.09,low+.05],[Z,low+.05],[Z,low-.035],[Z-.03,low-.035]].map(([z,y])=>[s*z,y]),-e+.3,e-.3,{bevel:.003})
    const posts=Math.round(2*X/.875)
    for(let i=0;i<=posts;i++){
      const x=lerp(-X+.05,X-.05,i/posts)
      hat(b,c,x,low,H-.1,Z+.003,s)
    }
    const step=(2*X-.1)/posts,mid=k=>-s*(X-.05-step*(k+.5))
    picture(b,serial,[0,0,1,1],flank(s,mid(1),H-.95,Math.min(2.5,X*.55),Math.min(.62,X*.137),Z+.1),1,1)
    if(!plain){
      picture(b,mat,WEIGHTS,flank(s,mid(.5),1.62,.78,.185,Z+.012))
      picture(b,mat,SMALL,flank(s,mid(4),1.75,.7,.138,Z+.012))
      picture(b,mat,STENCIL,flank(s,-mid(1),1.7,.62,.22,Z+.012))
      picture(b,mat,PLATE,flank(s,-mid(2),1.9,.24,.24,Z+.012))
    }
    strips(b,s,[[mid(0)-s*.28,1.62],[mid(3),1.55],[0,1.55],[-mid(3),1.55],[-mid(0)+s*.28,1.62]],Z+.008)
    // The end wall is short, and below it the floor slopes to the first bay, stiffened by two gussets.
    slab(b,c,box(2*Z,H-.06-lip+.02,.004),.01,{at:[s*(X-.01),(H-.06+lip)/2,0],turn:ACROSS,mat:enamel,bevel:.001})
    along(b,c,mirror([[0,H],[Z+.09,H],[Z+.09,H-.1],[0,H-.1]]),...(s>0?[X-.03,X+.07]:[-X-.07,-X+.03]),{bevel:.006})
    slope(b,c,[s*(X-.005),lip],[s*reach,foot],Z-.007)
    slope(b,0x7a756c,[s*(X-.012),lip+.016],[s*(reach-.01),foot],Z-.01,cast)
    const under=x=>lip-(X-x)*fall-.012
    for(const z of [-.42,.42])slab(b,c,[[X-.35,under(X-.35)],[X-.95,under(X-.95)],[X-.95,1.1],[X-.55,1.1]].map(([x,y])=>[s*x,y]),.012,{at:[0,0,z],mat:enamel,bevel:.002})
    along(b,c,mirror([[0,1.42],[.5,1.42],[Z-.12,1.2],[Z-.01,1.18],[Z-.01,low],[0,low-.03]]),s*at-.007,s*at+.007,{bevel:.001})
    bolster(b,c,s*at,Z,low)
    endSill(b,c,d,e,s,Z+.05)
    grating(b,c,...(s>0?[X-.2,e]:[-e,-X+.2]),-Z+.04,Z-.04,1.15)
    const x=k=>s*(e-k)
    for(const t of sides){
      rail(b,[[x(.05),1.1,t*(Z-.03)],[x(.05),2.2,t*(Z-.03)],[x(.09),2.27,t*(Z-.03)],[x(.17),2.3,t*(Z-.03)],[s*(X+.02),2.3,t*(Z-.03)]],.0175,c)
      rail(b,[[x(.05),2.12,t*(Z-.03)],[x(.05),2.12,t*(Z-.52)],[x(.05),2.06,t*(Z-.58)],[x(.05),1.1,t*(Z-.58)]],.0175,c)
      rungs(b,c,1.5,1.9,2,y=>[[x(.05),y,t*(Z-.05)],[x(.05),y,t*(Z-.56)],[s*.05,0,0]])
      rungs(b,c,1.5,H-.6,Math.max(4,Math.round((H-2)/.36)),y=>[[s*(X-.42),y,t*(Z+.1)],[s*(X-.04),y,t*(Z+.1)],[0,0,t*.055]])
      rungs(b,c,lip-.1,H-.3,2,y=>[[s*(X+.005),y,t*(Z-.08)],[s*(X+.005),y,t*(Z-.5)],[s*.055,0,0]])
    }
  }
  // Floors rise between the bays to a ridge.
  for(let i=1;i<n;i++){
    const m0=(bays[i-1]+bays[i])/2,y=foot+(pitch/2-mouth-.36)*1.5
    slope(b,0x7a756c,[bays[i]-mouth-.36,foot],[m0,y],Z-.01,cast)
    slope(b,0x7a756c,[m0,y],[bays[i-1]+mouth+.36,foot],Z-.01,cast)
  }
  bays.forEach((x,i)=>{
    bay(b,c,x,[i===0?-reach:x-mouth-.36,i===n-1?reach:x+mouth+.36,foot,Z-.012],[mouth,gate,Z-.34])
    slab(b,c,box(.62,2*Z-.6,.02),.05,{at:[x,gate-.02,0],turn:FLAT,mat:enamel,holes:[box(.36,2*Z-.86,.01)],bevel:.005})
    slab(b,0x6f6a60,box(.42,2*Z-.8,.01),.016,{at:[x,gate-.05,0],turn:FLAT,bevel:.003})
    // Each door is worked by a shaft across the car, with an arm and a locking dog at the side.
    const k=x+.5
    b.tube(steel,.026,[k,.72,-Z+.12],[k,.72,Z-.12])
    for(const s of sides){
      slab(b,c,round([[k-.07,low-.05],[k+.07,low-.05],[k+.045,.66],[k-.045,.66]],.015,2),.016,{at:[0,0,s*(Z-.1)],mat:enamel,bevel:.003})
      slab(b,steel,round([[k-.05,.76],[k+.05,.74],[k+.04,.66],[x+.2,.54],[x+.17,.58]],.02,3),.024,{at:[0,0,s*(Z-.42)],bevel:.004})
      turned(b,steel,[[0,0],[.05,0],[.05,.05],[.03,.06],[.03,.1],[0,.1]],{at:[k,.72,s*(Z-.09)],flip:s<0,around:18})
    }
  })
  sleeves(b,c,bays,.4)
  for(const k of [.68,1.08])b.box(c,SHIFT["open hopper"]+k,low-.02,.86,.1,.05,2*Z-1.6,[],enamel)
  reservoir(b,c,X+.06,X+.94,1.98,.42,.19);valve(b,c,X+.52,1.44,1.06,1)
  for(const k of [X+.2,X+.8])b.box(c,k,1.47,.42,.06,.68,.06,[],enamel)
  b.box(c,X+.52,1.22,1.05,.14,.2,.08,[],enamel)
  for(const z of [-.94,-.46])b.box(c,e-.16,1.6,z,.07,.9,.06,[],enamel)
  b.box(c,e-.16,1.92,-.7,.03,.3,.46,[],enamel)
  handBrake(b,c,e-.13,1.92,-.7,1)
  brakePipe(b,d,.93,-.42,[X+.3,1.25,1])
  cylinder(b,SHIFT["open hopper"],low-.02)
}
/** A heap of crushed stone, as a loader leaves it: a crown under each drop of the bucket. Filled to `d.h`'s rim. */
export function stone(d){
  const b=batch({plain:true}),X=d.l/2-.45-1.13-.32,Z=d.w/2-.13,nx=120,nz=40,r=dice(2900),v={pos:[],norm:[],rgb:[],uv:[],idx:[]}
  const crowns=Array.from({length:5},(_,i)=>[(i-2)*X*.37+(r()-.5)*.3,(r()-.5)*.35,.9+r()*.25])
  // Low bumps a foot or so across. Their places are made up.
  const lumps=Array.from({length:14},()=>[(r()-.5)*24,(r()-.5)*24,r()*6.28,.004+.007*r()])
  const height=(x,z)=>{
    let y=0,rough=0
    for(const [cx,cz,k] of crowns){const s=k*.62-Math.hypot(x-cx,(z-cz)*1.02,.12)*.5;y=y>s+.08?y:s>y+.08?s:Math.max(y,s)+(.08-Math.abs(y-s))**2/.32}
    for(const [p,q,f,k] of lumps)rough+=k*Math.sin(p*x+q*z+f)
    // It lies on the sloping floor at each end.
    return Math.max(d.h-.46+Math.max(-.2,y-.3)-.1*(Math.abs(z)/Z)**4-.5*Math.max(0,Math.abs(x)-X+.3),d.h-.37-1.165*(X+.32-Math.abs(x)))+rough
  }
  for(let i=0;i<=nx;i++)for(let j=0;j<=nz;j++){
    const x=lerp(-X,X,i/nx),z=lerp(-Z,Z,j/nz),e=.02,n=new T.Vector3(height(x-e,z)-height(x+e,z),2*e,height(x,z-e)-height(x,z+e)).normalize()
    // The car's sides keep the light from the edges of the load. The rock is paler than the ballast's granite.
    const lit=.62+.38*Math.min(1,(Z-Math.abs(z)+.05)/.5),dusty=1.5+.25*Math.sin(x*1.7+Math.sin(z*2.3))
    v.pos.push(x,height(x,z),z);v.norm.push(n.x,n.y,n.z);v.uv.push(x,-z)
    v.rgb.push(1.06*dusty*lit,dusty*lit,.88*dusty*lit)
    if(i<nx&&j<nz){const k=i*(nz+1)+j;v.idx.push(k,k+1,k+nz+2,k,k+nz+2,k+nz+1)}
  }
  b.surface(crushed(),v)
  // The largest pieces lie loose on top.
  const rock=new T.IcosahedronGeometry(1,0)
  for(let i=0;i<260;i++){
    const x=(r()-.5)*2*(X-.08),z=(r()-.5)*2*(Z-.08),s=.016+.026*r()**2,g=.62+.5*r()
    b.part(rock,new T.Color(.27*g,.255*g,.225*g).getHex(),x,height(x,z)+s*.45,z,s*(.9+.5*r()),s*(.6+.4*r()),s*(.8+.4*r()),[r()*6,r()*6,r()*6],cast)
  }
  rock.dispose()
  return b.finish()
}

/* ---------- Boxcar ---------- */
/** A post pressed from plate, standing on the side `s` from y0 to y1. */
const hat=(b,c,x,y0,y1,z,s,w=.075,deep=.09)=>slab(b,c,[[-w,0],[-w*.62,deep],[w*.62,deep],[w,0]].map(([u,k])=>[u,s*k]),y1-y0,{at:[x,(y0+y1)/2,s*z],turn:FLAT,mat:enamel,bevel:.004})
function boxcar(b,d,m){
  const c=0x6e2a1d,e=d.l/2-.45,X=9.36,at=(m.size.centers??d.l*.74)/2,Z=1.5,floor=1.1,eave=4.99,mat=data(m,false),half=2.438
  centreSill(b,dark,-e+.002,e-.002)
  slab(b,0x2a2723,box(2*X-.1,2*Z-.02,.01),.05,{at:[0,floor-.02,0],turn:FLAT,bevel:.004})
  for(let i=-8;i<=8;i++){const x=i*1.08;if(Math.abs(Math.abs(x)-at)>.4&&!(x>SHIFT.boxcar&&x<SHIFT.boxcar+1.5))bearer(b,dark,x,Z-.02,floor-.05)}
  for(const s of sides){
    const wall=[[-X,eave],[X,eave],[X,.96],[5.35,.96],[5.05,.8],[-5.05,.8],[-5.35,.96],[-X,.96]]
    slab(b,c,wall,.008,{at:[0,0,s*Z],mat:enamel,bevel:.001,holes:[[[-half,1.16],[-half,4.9],[half,4.9],[half,1.16]]]})
    along(b,c,round([[Z-.04,eave-.05],[Z+.09,eave-.05],[Z+.09,eave+.05],[Z-.04,eave+.08]].map(([z,y])=>[s*z,y]),.01,2),-X,X,{bevel:.004})
    along(b,c,[[Z,1.02],[Z+.075,1.02],[Z+.075,1.09],[Z+.06,1.09],[Z+.06,1.035],[Z,1.035]].map(([z,y])=>[s*z,y]),-X,X,{bevel:.002})
    for(let i=0;i<8;i++)for(const k of sides)hat(b,c,k*(half+.24+i*.935),1.09,eave-.05,Z+.004,s)
    for(const k of sides){
      along(b,c,[[Z-.04,.97],[Z+.075,.97],[Z+.075,eave],[Z-.04,eave]].map(([z,y])=>[s*z,y]),...(k>0?[X-.05,X+.004]:[-X-.004,-X+.05]),{bevel:.006})
      // Door posts, and tracks long enough for a door to slide clear of the opening.
      hat(b,c,k*(half+.05),1.09,4.94,Z+.004,s,.05,.06)
      plug(b,c,k*half/2,half,s,Z+.055,k)
      rungs(b,c,1.32,2.74,4,y=>[[k*(X-.5),y,s*(Z+.02)],[k*(X-.06),y,s*(Z+.02)],[0,0,s*.085]])
      b.box(c,k*(half+1.85),4.4,s*(Z+.05),.5,.34,.09,[],enamel);b.box(dark,k*(half+1.85),4.38,s*(Z+.097),.14,.1,.02)
      b.box(c,k*(half+1.85),1.62,s*(Z+.05),.5,.34,.09,[],enamel);b.box(dark,k*(half+1.85),1.64,s*(Z+.097),.14,.1,.02)
    }
    along(b,c,round([[Z+.02,4.95],[Z+.125,4.95],[Z+.125,5.02],[Z+.11,5.02],[Z+.02,4.985]].map(([z,y])=>[s*z,y]),.004,2),-5.1,5.1,{bevel:.002})
    along(b,0x5e5a53,[[Z+.06,1.095],[Z+.123,1.095],[Z+.123,1.15],[Z+.113,1.15],[Z+.113,1.108],[Z+.06,1.108]].map(([z,y])=>[s*z,y]),-5.1,5.1,{bevel:.002})
    for(let i=-7;i<=7;i++)b.box(c,i*.71,1.06,s*(Z+.05),.05,.09,.1,[],enamel)
    // The number crosses the posts, painted on them where they stand out.
    picture(b,serial,[0,0,1,1],flank(s,-s*6.5,2.7,3,.75,Z+.101))
    picture(b,mat,WEIGHTS,flank(s,-s*6.885,1.78,.74,.176,Z+.011));picture(b,mat,PLATE,flank(s,-s*5.95,2.05,.26,.26,Z+.011))
    picture(b,mat,STENCIL,flank(s,s*7.82,2,.66,.234,Z+.011));picture(b,mat,SMALL,flank(s,s*6.885,1.76,.72,.142,Z+.011))
    strips(b,s,[[-8.62,1.42],[-6.75,1.36],[-3.95,1.36],[3.95,1.36],[6.75,1.36],[8.62,1.42]],Z+.012,.46)
    // The end is one sheet pressed into deep horizontal ribs, with a plain painted band at the top.
    const face=k=>s*(X-.02+k),ribs=9,y=v=>lerp(1.12,4.38,v),points=[]
    for(let i=0;i<=ribs*8;i++){const v=i/(ribs*8),t=v*ribs%1;points.push([face(.075*Math.max(0,Math.sin(Math.PI*Math.min(1,t/.72)))**.7*(t<.72?1:0)),y(v)])}
    slab(b,c,[[face(0),.97],...points,[face(0),4.4],[face(-.02),4.4],[face(-.02),.97]],2*Z-.06,{mat:enamel,bevel:0,limit:.8})
    along(b,0xd9d6cc,mirror([[0,5.12],[.6,5.09],[Z,eave],[Z,4.4],[0,4.4]]),...(s>0?[X-.03,X-.012]:[-X+.012,-X+.03]),{bevel:.002})
    picture(b,inked,[0,0,1,1],(u,v)=>[s*(X+.006),4.72+(v-.5)*.5,-s*(u-.5)*2.05])
    endSill(b,c,d,X+.02,s,Z+.02)
    along(b,dark,[[-.27,1.1],[.27,1.1],[.27,1.08],[-.27,1.08]],...(s>0?[X,e]:[-e,-X]),{bevel:.002})
    bolster(b,dark,s*at,Z-.03,floor-.04)
    grating(b,c,...(s>0?[X+.03,X+.33]:[-X-.33,-X-.03]),-.75,.75,1.18)
    for(const t of sides){
      rungs(b,c,1.32,2.74,4,v=>[[s*(X+.02),v,t*(Z-.06)],[s*(X+.02),v,t*(Z-.5)],[s*.12,0,0]])
      b.box(c,s*(X+.16),1.13,t*.62,.3,.03,.05,[],enamel)
    }
    grab(b,c,[s*(X+.04),2.42,-.75],[s*(X+.04),2.42,.75],[s*.1,0,0])
    // Galvanised roof sheets, each pressed with a rib down both edges.
  }
  const zinc=0x9a9c98
  along(b,zinc,mirror([[0,5.135],[Z+.07,eave+.06],[Z+.07,eave+.045],[0,5.12]]),-X-.02,X+.02,{bevel:.001,mat:cast})
  for(let i=0;i<=20;i++)along(b,zinc,mirror([[0,5.172],[Z+.03,eave+.1],[Z+.075,eave+.055],[0,5.12]]),-X+.02+i*(2*X-.04)/20-.035,-X+.02+i*(2*X-.04)/20+.035,{bevel:.006,mat:cast})
  for(let i=0;i<20;i++)for(const s of sides){const x=-X+.02+(i+.5)*(2*X-.04)/20;slab(b,zinc,round([[-.27,.2],[.27,.2],[.16,1.3],[-.16,1.3]],.06,3).map(([u,z])=>[u,-s*z]),.022,{at:[x,5.128,0],turn:[Math.PI/2-s*.0497,0,0],bevel:.008,mat:cast})}
  handBrake(b,c,X+.1,2.0,-.98,1)
  reservoir(b,dark,SHIFT.boxcar-1.4,SHIFT.boxcar-.4,.83,-.78);valve(b,dark,SHIFT.boxcar+.45,.86,-1.05,-1)
  for(const k of [-1.2,-.6,.32,.6])b.box(dark,SHIFT.boxcar+k,1,k<0?-.78:-1.05,.05,.2,.1,[],enamel)
  brakePipe(b,d,.9,-.36,[SHIFT.boxcar+.35,.8,-.98])
  rail(b,[[SHIFT.boxcar-.42,.83,-.78],[SHIFT.boxcar-.1,.84,-.9],[SHIFT.boxcar+.12,.84,-1.05]],.016,iron)
  cylinder(b,SHIFT.boxcar,floor-.045)
}
/** One plug door. Its rods turn cranks that pull it out of the opening before it slides. */
function plug(b,c,x,w,s,z,k){
  const y0=1.17,y1=4.93,h=y1-y0,cy=(y0+y1)/2,at=(u,v,o)=>[x+u,v,s*(z+o)]
  slab(b,c,box(w-.02,h,.01),.05,{at:at(0,cy,0),mat:enamel,bevel:.006})
  slab(b,c,box(w-.04,h-.02,.01),.035,{at:at(0,cy,.03),mat:enamel,bevel:.006,holes:[0,1,2,3].flatMap(i=>[-1,1].map(q=>{
    const a=(w-.2)/2,l=(h-.3)/4;return round([[q*.03,y0-cy+.09+i*(l+.04)],[q*.03,y0-cy+.09+i*(l+.04)+l],[q*(a+.04),y0-cy+.09+i*(l+.04)+l],[q*(a+.04),y0-cy+.09+i*(l+.04)]],.02,2)}))})
  for(const u of [-.82,.82]){
    b.tube(c,.019,at(u,y0-.03,.066),at(u,y1+.03,.066),enamel)
    for(const v of [y0+.12,2.2,3.1,4.1,y1-.12])b.box(c,...at(u,v,.055),.09,.06,.03,[],enamel)
    for(const [v,q] of [[y0-.02,-1],[y1+.01,1]])slab(b,c,round([[u-.03,v-.03],[u+.03,v-.03],[u+.13,v+.03*q],[u+.1,v+.05]],.012,2).map(([p,r])=>[x+p,r]),.018,{at:[0,0,s*(z+.078)],mat:enamel,bevel:.003})
    for(const v of sides)turned(b,0x6a675f,[[0,-.02],[.05,-.02],[.05,-.008],[.06,0],[.06,.01],[0,.01]],{at:at(u,v>0?y1+.035:y0-.035,.07),flip:s<0,around:20})
  }
  // Operating gear box and its lever.
  slab(b,c,box(.34,.3,.02),.05,{at:at(k*.35,2.2,.06),mat:enamel,bevel:.01})
  turned(b,steel,[[0,0],[.045,0],[.045,.03],[0,.03]],{at:at(k*.35,2.2,.085),flip:s<0,around:18})
  bent(b,0xb8b3a5,.013,[at(k*.35,2.2,.112),at(k*.3,1.98,.118),at(k*.22,1.62,.112)],{ring:7,steps:3,mat:enamel})
  for(const v of [2.2,3.1])b.tube(c,.012,at(-.82,v+.05,.062),at(.82,v+.05,.062),enamel)
  grab(b,c,at(-k*1.05,1.75,.045),at(-k*1.05,2.25,.045),[0,0,s*.04]);grab(b,c,at(-.28,1.36,.045),at(.28,1.36,.045),[0,0,s*.04])
}

/* ---------- Mill gondola ---------- */
function gondola(b,d,m){
  const c=0x35383a,e=d.l/2-.45,X=8.06,at=(m.size.centers??d.l*.74)/2,Z=1.482,H=d.h,floor=1.113,mat=data(m,false)
  const posts=[-6.6,-5.12,-4.1,-3.08,-2.05,-1.02,0,1.02,2.05,3.08,4.1,5.12,6.6]
  centreSill(b,c,-e+.002,e-.002)
  slab(b,worn,box(2*X-.02,2*Z-.02,.005),.012,{at:[0,floor-.006,0],turn:FLAT,bevel:.002})
  slab(b,dark,box(2*X-.04,2*Z-.04,.005),.01,{at:[0,floor-.018,0],turn:FLAT,bevel:0})
  for(const x of posts)if(!(x>SHIFT.gondola&&x<SHIFT.gondola+1.5)&&Math.abs(Math.abs(x)-at)>.3)bearer(b,c,x,Z,floor-.024)
  for(const s of sides){
    slab(b,c,[[-X,H-.05],[X,H-.05],[X,.95],[5.95,.95],[5.2,.72],[-5.2,.72],[-5.95,.95],[-X,.95]],.009,{at:[0,0,s*Z],mat:enamel,bevel:.001})
    slab(b,worn,box(2*X-.03,H-.08-floor,.004),.004,{at:[0,(H-.08+floor)/2,s*(Z-.008)],bevel:0})
    along(b,c,round([[Z-.045,H-.1],[Z+.125,H-.1],[Z+.125,H],[Z-.045,H]].map(([z,y])=>[s*z,y]),.012,2),-X-.03,X+.03,{bevel:.007})
    along(b,c,[[Z,.72],[Z+.09,.72],[Z+.09,.735],[Z+.012,.735],[Z+.012,.75],[Z,.75]].map(([z,y])=>[s*z,y]),-5.2,5.2,{bevel:.002})
    for(const x of posts){
      const low=Math.abs(x)<5.2?.74:.96
      hat(b,c,x,low,H-.1,Z+.004,s,.1,.105)
      // A tie plate wraps the foot of each post.
      slab(b,0x25282a,box(.21,.2,.01),.014,{at:[x,low+.16,s*(Z+.112)],mat:enamel,bevel:.003})
      for(const [u,v] of [[-.07,-.05],[.07,-.05],[-.07,.05],[.07,.05]])bolt(b,[x+u,low+.16+v,s*(Z+.119)],[0,0,s],.024)
    }
    for(const k of sides){
      rungs(b,c,1.18,2.5,4,y=>[[k*(X-.13),y,s*Z],[k*(X-.6),y,s*Z],[0,0,s*.1]])
      for(const u of [.13,.6])b.box(c,k*(X-u),1.84,s*(Z+.05),.05,1.44,.012,[],enamel)
      along(b,c,[[Z-.03,.95],[Z+.1,.95],[Z+.1,H-.09],[Z-.03,H-.09]].map(([z,y])=>[s*z,y]),...(k>0?[X-.07,X+.012]:[-X-.012,-X+.07]),{bevel:.008})
    }
    picture(b,serial,[0,0,1,1],flank(s,-s*5.86,2.2,1.2,.3,Z+.012))
    picture(b,mat,WEIGHTS,flank(s,-s*5.86,1.5,1.05,.25,Z+.012));picture(b,mat,STENCIL,flank(s,s*5.86,1.3,.6,.213,Z+.012));picture(b,mat,PLATE,flank(s,s*4.6,1.4,.24,.24,Z+.012))
    strips(b,s,[[-7.24,1.6],[-3.9,1.4],[-1.55,1.4],[1.55,1.4],[3.9,1.4],[7.24,1.6]],Z+.008)
    // Fixed ends, ribbed, with a heavy cap.
    slab(b,c,box(2*Z,H-.06-.97,.006),.012,{at:[s*(X-.006),(H-.06+.97)/2,0],turn:ACROSS,mat:enamel,bevel:.002})
    slab(b,worn,box(2*Z-.03,H-.08-floor,.004),.004,{at:[s*(X-.018),(H-.08+floor)/2,0],turn:ACROSS,bevel:0})
    along(b,c,mirror([[0,H],[Z+.12,H],[Z+.12,H-.1],[0,H-.1]]),...(s>0?[X-.04,X+.1]:[-X-.1,-X+.04]),{bevel:.007})
    for(const y of [1.5,2.02,2.54])slab(b,c,[[0,-.09],[.09,-.05],[.09,.05],[0,.09]].map(([u,v])=>[s*u,y+v]),2*Z-1.12,{at:[s*(X-.002),0,0],mat:enamel,bevel:.006})
    for(const t of sides){
      rungs(b,c,1.3,2.62,4,y=>[[s*X,y,t*(Z-.04)],[s*X,y,t*(Z-.5)],[s*.1,0,0]])
      b.box(c,s*(X+.05),1.9,t*(Z-.55),.012,1.7,.05,[],enamel)
      rail(b,[[s*X,1.62,t*.62],[s*(X+.2),1.62,t*.62],[s*(X+.24),1.58,t*.62],[s*(X+.24),1.15,t*.62]],.014,c)
    }
    grab(b,c,[s*X,1.78,-.62],[s*X,1.78,.62],[s*.22,0,0])
    bolster(b,c,s*at,Z-.01,floor-.024)
    endSill(b,c,d,X+.04,s,Z)
    grating(b,c,...(s>0?[X+.05,e]:[-e,-X-.05]),-.7,.7,1.17)
    // Eyes for a car puller, over each truck.
    for(const k of sides)turned(b,0xb5482a,[[.04,-.016],[.068,-.016],[.068,.016],[.04,.016]],{at:[k*at,.93,s*(Z+.03)],around:20,mat:enamel})
  }
  handBrake(b,c,X+.12,2.05,-.36,1)
  reservoir(b,c,SHIFT.gondola-1.5,SHIFT.gondola-.5,.86,-.78);valve(b,c,SHIFT.gondola+.45,.86,-1.08,-1)
  for(const k of [-1.3,-.7,.32,.6])b.box(c,SHIFT.gondola+k,1.02,k<0?-.78:-1.08,.05,.18,.1,[],enamel)
  brakePipe(b,d,.92,-.36,[SHIFT.gondola+.35,.8,-1])
  rail(b,[[SHIFT.gondola-.52,.86,-.78],[SHIFT.gondola-.15,.86,-.95],[SHIFT.gondola+.12,.86,-1.08]],.016,iron)
  cylinder(b,SHIFT.gondola,floor-.024)
}

/** Where the middle of the brake rigging is, from the middle of the car. Hoppers keep it between two bays. */
export const SHIFT={tank:-.75,"covered hopper":1.28,"open hopper":.41,hopper:.41,boxcar:-.75,gondola:-.75,"well car":0,autorack:-.75}
/** What intermodal.js borrows from here: the stencil sheet and the fittings every car has. */
const house={data,grab,rungs,picture,flank,grating,bolster,bearer,centreSill,handBrake,reservoir,valve,endSill,brakePipe,strips,hat,SHIFT,WEIGHTS,SMALL,PLATE,STENCIL}
const builders={tank,"covered hopper":covered,"open hopper":open,hopper:open,boxcar,gondola,"well car":(b,d,m)=>wellCar(b,d,m,house),autorack:(b,d,m)=>autorack(b,d,m,house)}
export function carBody(d,m){
  const shade=(x,y,z)=>.62+.38*Math.min(1,Math.max(0,(y-.55)/.75,(Math.abs(z)-1.05)/.35))
  const b=batch({plain:true,shade})
  builders[m.family](b,d,m)
  return b.finish()
}
