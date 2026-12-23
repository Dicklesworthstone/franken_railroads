// A GE Evolution Series ET44AC above its trucks. Length, width and height are the solver's sources (twin.py).
// Everything between is scaled from a broadside photograph of CSX 3415 and checked against views of NS 3673 and
// UP 2688, all on Wikimedia Commons: "CSX 3415 (ET44AC-H).jpg", "NS 3673 (ET44AC) (27125022199).jpg" and "Union
// Pacific 2688 ET44AC (designation C45AH) in Guanajuato, Mexico (FXE Route).jpg". The "red" and "grey" coats, their
// railroad and their numbers are made up. LIVERIES paints six real railroads' schemes, from the sources given there.
// Metres, +X forward, +Y up from the rail, +Z right.
import * as T from "three"
import {batch,dome,glass,glow,lamps,sides,surfaces,weather} from "./forge.js"
import {bent,bolt,box,circle,grow,mirror,round,slab,solid,turned} from "./solids.js"
import {SWING,cutLever,striker} from "./couplers.js"

/** Gloss paint over primer: no metal shows, so it reflects as a varnish does. */
export const enamel=new T.MeshStandardMaterial({vertexColors:true,roughness:.34,metalness:0})
enamel.defines.BUCKLED=""
enamel.onBeforeCompile=weather
enamel.userData.own=true
/** Wire screens and finned cores. A face's uv is in metres. */
export const mesh=new T.MeshStandardMaterial({vertexColors:true,roughness:.62,metalness:.25})
mesh.defines.USE_UV=""
mesh.onBeforeCompile=shader=>{
  shader.fragmentShader=shader.fragmentShader.replace("#include <color_fragment>",`
    #include <color_fragment>
    {
      // Wires 5 mm wide, 20 mm apart, which even out to their average with distance.
      vec2 at=vUv*50.,w=max(fwidth(at),vec2(1e-4));
      vec2 wire=mix(smoothstep(.375-w,.375+w,abs(fract(at)-.5)),vec2(.25),smoothstep(.3,.9,w));
      diffuseColor.rgb*=mix(.1,1.,1.-(1.-wire.x)*(1.-wire.y));
    }`)
}
surfaces.add(enamel)
surfaces.add(mesh)

const HOOD=.96,WIDE=1.5,DECK=1.64,LEDGE=2.53,END=[0,Math.PI/2,0],FLAT=[Math.PI/2,0,0]
const dark=0x141516,iron=0x5c5953,bright=0xa9a79e,cream=0xe9dfc4,gold=0xd9982e,wire=0x54524c
export const COATS={
  red:{body:0xa0301f,roof:0x1d1f21,sill:0x1a1b1d},
  grey:{body:0x33393d,roof:0x191b1c,sill:0x17181a}
}
/** An outline of [z, y] points drawn out along the engine from x0 to x1. */
export const along=(b,color,outline,x0,x1,more={})=>slab(b,color,outline.map(([z,y,...r])=>[-z,y,...r]),x1-x0,{at:[(x0+x1)/2,0,0],turn:END,bevel:.008,mat:enamel,...more})
/** Flat faces joined between cross-sections of [z, y] points, each given for the right half from top to bottom. */
function shell(b,color,stations){
  const rings=stations.map(([x,half])=>mirror(half).map(([z,y])=>[x,y,z])),flat=[]
  const face=(points,from)=>{
    const [p,q,r]=points.map(v=>new T.Vector3(...v)),n=q.clone().sub(p).cross(r.clone().sub(p))
    const middle=points.reduce((m,v)=>m.add(new T.Vector3(...v)),new T.Vector3()).divideScalar(points.length)
    if(n.dot(middle.sub(from))<0)points=[...points].reverse()
    for(let i=2;i<points.length;i++)flat.push(...points[0],...points[i-1],...points[i])
  }
  const heart=new T.Vector3((stations[0][0]+stations.at(-1)[0])/2,2.7,0)
  for(let j=1;j<rings.length;j++)rings[j].forEach((p,i)=>{const k=(i+1)%rings[j].length;face([p,rings[j][k],rings[j-1][k],rings[j-1][i]],heart)})
  face(rings[0],heart)
  face(rings.at(-1),heart)
  solid(b,color,flat,{mat:enamel,limit:.985})
}
/** A pressed door on the side `s`, hung on three hinges with two paddle latches. */
function door(b,color,x,y,w,h,z,s,hung=-1){
  // It shuts nearly flush, on a rubber seal that shows as a dark line round it.
  slab(b,0x131415,box(w-.001,h-.001,.026),.005,{at:[x,y,s*z],bevel:0})
  z-=.007
  slab(b,color,box(w-.013,h-.013,.022),.024,{at:[x,y,s*z],mat:enamel,bevel:.0025})
  const hinge=x+hung*(w/2-.004),latch=x-hung*(w/2-.07)
  for(const k of h>1?[-.4,0,.4]:[-.3,.3]){
    b.tube(color,.0085,[hinge,y+k*h-.04,s*(z+.013)],[hinge,y+k*h+.04,s*(z+.013)],enamel)
    b.box(color,hinge-hung*.03,y+k*h,s*(z+.0125),.055,.045,.005,[],enamel)
  }
  for(const k of h>1?[-.27,.27]:[0]){
    slab(b,dark,box(.05,.1,.012),.004,{at:[latch,y+k*h,s*(z+.0125)],bevel:.001,mat:enamel})
    b.box(iron,latch,y+k*h+.012,s*(z+.018),.03,.06,.008)
  }
}
/** Pressed louvres in a frame. */
function louvre(b,color,x,y,w,h,z,s,turn=[0,0,0]){
  const n=Math.round(h/.062)
  slab(b,dark,box(w-.03,h-.03),.004,{at:[x,y,s*(z-.012)],turn,bevel:0})
  slab(b,color,box(w,h,.02),.03,{at:[x,y,s*z],turn,mat:enamel,holes:[box(w-.07,h-.07,.01)],bevel:.004})
  for(let i=0;i<n;i++)b.box(color,x,y-h/2+.035+(h-.07)*(i+.5)/n,s*(z+.001),w-.066,.0035,.056,[s*.72,0,0],enamel)
}
/** A framed wire screen on the side `s`. */
function screen(b,color,x,y,w,h,z,s){
  slab(b,color,box(w,h,.018),.028,{at:[x,y,s*z],mat:enamel,holes:[box(w-.07,h-.07,.008)],bevel:.004})
  const u=(w-.06)/2,v=(h-.06)/2,q=s*(z-.002)
  b.panel(wire,[[x-u*s,y-v,q],[x+u*s,y-v,q],[x+u*s,y+v,q],[x-u*s,y+v,q]],mesh,[0,0,2*u,2*v])
}
export const rail=(b,points,r=.0175,color=bright)=>bent(b,color,r,points,{ring:10,steps:5,mat:enamel})
/** A square post with a foot and two bolts, and a ring for the rail. */
function post(b,x,z,y0,y1){
  const s=Math.sign(z)
  b.box(dark,x,(y0+y1)/2,z,.05,y1-y0-.02,.014,[],enamel)
  slab(b,dark,box(.11,.12,.012),.01,{at:[x,y0+.055,z+s*.008],bevel:.002,mat:enamel})
  for(const k of sides)bolt(b,[x+k*.032,y0+.055,z+s*.013],[0,0,s],.022)
  turned(b,dark,[[.0178,-.022],[.026,-.022],[.026,.022],[.0178,.022]],{axis:"x",at:[x,y1,z],around:14,mat:enamel})
}

/* ---------- Under the deck ---------- */
function frame(b,c,front){
  b.box(c.sill,0,1.3,0,2*front-.9,.56,.62,[],enamel)
  for(const s of sides){
    along(b,c.sill,[[1.5,DECK],[1.5,1.31],[1.43,1.31],[1.43,1.33],[1.478,1.345],[1.478,1.6],[.5,1.6],[.5,DECK]].map(([z,y])=>[s*z,y]),-front,front,{bevel:.003})
    b.box(c.stripe??gold,0,1.545,s*1.5015,2*front-1.62,.09,.004,[],enamel)
    b.box(c.line??cream,0,1.605,s*1.5015,2*front-1.62,.014,.004,[],enamel)
    // Cross-bearers, conduit and the train's air pipes.
    for(let i=0;i<=18;i++)b.box(c.sill,-9.18+i*1.02,1.44,s*.88,.05,.3,1.12,[],enamel)
    rail(b,[[-9.6,1.24,s*1.2],[-4.4,1.24,s*1.2],[-4.1,1.27,s*1.2],[4.1,1.27,s*1.2],[4.5,1.24,s*1.2],[9.6,1.24,s*1.2]],.021,iron)
    rail(b,[[-9.6,1.2,s*1.29],[9.6,1.2,s*1.29]],.014,iron)
    for(let i=0;i<14;i++)b.box(iron,-9.1+i*1.4,1.27,s*1.24,.03,.1,.14)
  }
}
/** The fuel tank, with the two main air reservoirs hung in a notch on its right side. */
function tank(b,c){
  const left=[[-1.02,.2],[-1.46,.55],[-1.5,1.24],[-1.44,1.28]]
  const whole=round([[1.44,1.28],[1.5,1.24],[1.46,.55],[1.02,.2],...left],.05,3),notched=round([[1,1.28],[1,.8],[1.34,.7],[1.47,.62],[1.45,.54],[1.02,.2],...left],.04,3)
  along(b,c.sill,whole,-3.9,-3.16,{bevel:.018})
  along(b,c.sill,notched,-3.17,1.63,{bevel:.004})
  along(b,c.sill,whole,1.62,3.46,{bevel:.018})
  for(const x of [-3.16,-1.6,0,1.62,2.55])along(b,c.sill,grow(x>-3.1&&x<1.6?notched:whole,.007),x-.018,x+.018,{bevel:.003})
  for(const x of [-2.32,.34]){
    const at=[x,1,1.262]
    const end=[[.268,.83],[.25,.9],[.2,.955],[.11,.985],[0,.99]]
    turned(b,0x232527,[...[...end].reverse().map(([r,l])=>[r,-l]),...end],{axis:"x",at,around:44,mat:enamel})
    for(const k of [-.62,.62])turned(b,iron,[[.269,-.03],[.275,-.03],[.275,.03],[.269,.03]],{axis:"x",at:[x+k,1,1.262],around:44})
    turned(b,iron,[[0,-1.02],[.035,-1.02],[.035,-.985],[0,-.985]],{axis:"x",at,around:16})
    rail(b,[[x+.7,.735,1.262],[x+.7,.7,1.26],[x+.74,.69,1.2]],.012,iron)
  }
  rail(b,[[-1.34,1,1.262],[-1.12,1.04,1.24],[-.86,1.04,1.24],[-.64,1,1.262]],.024,iron)
  rail(b,[[-3.3,1,1.262],[-3.48,1.12,1.2],[-3.5,1.34,1.05]],.024,iron)
  rail(b,[[1.32,1,1.262],[1.5,1.12,1.18],[1.52,1.34,1.05]],.024,iron)
  for(const s of sides){
    // Fuel gauge, filler and the emergency stop beside it.
    const x=s>0?2.1:1.1
    slab(b,cream,box(.09,.5,.02),.012,{at:[x,.92,s*1.487],turn:[-s*.055,0,0],mat:enamel})
    slab(b,0x7d1c14,box(.035,.42,.01),.008,{at:[x,.92,s*1.495],turn:[-s*.055,0,0],mat:enamel})
    turned(b,iron,[[0,0],[.075,0],[.075,.05],[.062,.06],[.062,.1],[.05,.11],[0,.11]],{at:[x+.34,1.02,s*1.47],flip:s<0,around:28})
    slab(b,0x9c1f14,box(.13,.13,.02),.03,{at:[x+.62,1.08,s*1.5],mat:enamel})
    turned(b,0xb8281a,[[0,0],[.032,0],[.03,.03],[0,.034]],{at:[x+.62,1.08,s*1.512],flip:s<0,around:20,mat:enamel})
  }
}

/* ---------- The hood ---------- */
function hood(b,c){
  const top=round(mirror([[0,4.52],[.74,4.52,.1],[HOOD-.012,4.36,.07],[HOOD-.012,DECK]]),0,3)
  along(b,c.body,top,-9.72,5.98,{bevel:.012})
  // A black roof, a rail along each edge of it, and lifting eyes.
  along(b,c.roof,round(mirror([[0,4.532],[.745,4.532,.1],[.84,4.46],[.8,4.42]]),0,3),-4.4,5.96)
  for(const s of sides){
    // The electrical compartments behind the cab fill the walkway, so the handrail climbs over them.
    along(b,c.body,round([[WIDE,DECK],[WIDE,LEDGE,.05],[.9,LEDGE],[.9,DECK]].map(([z,...r])=>[s*z,...r]),0,3),2.2,5.99,{bevel:.012})
    along(b,c.roof,[[1.46,LEDGE+.006],[.95,LEDGE+.006],[.95,LEDGE-.004],[1.46,LEDGE-.004]].map(([z,y])=>[s*z,y]),2.22,5.97,{bevel:.001})
    for(const [x,w] of [[2.67,.9],[3.6,.92],[4.53,.92],[5.46,.92]])door(b,c.body,x,2.1,w,.8,WIDE,s,x>4?1:-1)
    louvre(b,c.body,3.6,1.94,.52,.24,WIDE+.012,s)
    louvre(b,c.body,4.53,1.94,.52,.24,WIDE+.012,s)
    // Blower intakes above them.
    for(const x of [5.5,4.6,2.66])louvre(b,c.body,x,4,.62,.68,HOOD+.004,s)
    screen(b,c.body,3.62,4.14,.6,.26,HOOD+.004,s)
    for(const x of [5.5,4.6,3.62,2.66])door(b,c.body,x,3.06,.8,.98,HOOD,s,s)
    // Exhaust gas cooling: a wide screen over four doors.
    screen(b,c.body,1.15,4.14,1.44,.48,HOOD+.004,s)
    for(let i=0;i<4;i++)door(b,c.body,.36+i*.5,2.76,.5,2.12,HOOD,s,i%2?1:-1)
    // Tall doors along the engine.
    for(let i=0;i<9;i++)door(b,c.body,-4.13+i*.5,3.02,.5,2.64,HOOD,s,i%2?1:-1)
    // The radiator room: wire screens under the roof's overhang, and doors with screens in them.
    for(let i=0;i<4;i++)screen(b,c.sill,-8.98+i*1.12,3.53,1.08,.46,HOOD+.004,s)
    for(let i=0;i<10;i++){
      const x=-9.4+i*.5,open=[0,1,3,4,6,9].includes(i)
      if(open)screen(b,c.body,x,2.42,.48,1.44,HOOD+.004,s)
      else door(b,c.body,x,2.42,.5,1.46,HOOD,s,i%2?1:-1)
    }
    // Kick strip with drain holes along the foot of the doors.
    b.box(c.sill,-3.76,1.675,s*(HOOD+.008),11.9,.07,.012,[],enamel)
    for(let i=0;i<6;i++)turned(b,iron,[[.03,-.012],[.048,-.012],[.048,.012],[.03,.012]],{at:[-4.1+i*1.9,4.62,s*.62],around:16})
  }
  // The exhaust stack stands in a raised housing over the engine's free end.
  along(b,c.roof,round(mirror([[0,4.78],[.62,4.78,.06],[.86,4.5,.03],[.86,4.36]]),0,3),-4.42,-2.72,{bevel:.02})
  slab(b,0x2b2724,box(.98,.42,.09),.13,{at:[-3.5,4.83,0],turn:FLAT,holes:[box(.9,.34,.07)],bevel:.008})
  slab(b,0x050505,box(.94,.38,.07),.01,{at:[-3.5,4.79,0],turn:FLAT,bevel:0})
  slab(b,c.roof,box(1.5,1.12,.06),.09,{at:[1.15,4.56,0],turn:FLAT,mat:enamel,bevel:.015})
  screenTop(b,1.15,4.607,0,1.3,.94)
  radiators(b,c)
  horn(b)
}
function screenTop(b,x,y,z,w,l){
  slab(b,iron,box(w,l,.03),.02,{at:[x,y,z],turn:FLAT,holes:[box(w-.08,l-.08,.02)],bevel:.003})
  b.panel(wire,[[x-w/2,y,z+l/2],[x+w/2,y,z+l/2],[x+w/2,y,z-l/2],[x-w/2,y,z-l/2]],mesh,[0,0,w,l])
}
/** Flat radiator cores in a roof that flares out past the walkway, so hot air leaves upwards. */
function radiators(b,c){
  const inner=[.34,4.69],outer=[1.53,4.28],fall=Math.atan2(inner[1]-outer[1],outer[0]-inner[0]),long=Math.hypot(inner[1]-outer[1],outer[0]-inner[0])
  along(b,c.roof,round(mirror([[0,4.69],[...inner,.02],[...outer,.03],[1.53,3.87,.03],[1.02,3.8,.02],[.92,3.55]]),0,3),-10.5,-4.46,{bevel:.03})
  for(const s of sides){
    const turn=[-(Math.PI/2-s*fall),0,0],n=[0,Math.cos(fall),s*Math.sin(fall)],middle=[(inner[1]+outer[1])/2,(inner[0]+outer[0])/2*s]
    const at=(x,t,up)=>[x,middle[0]-t*Math.sin(fall)+n[1]*up,middle[1]+s*t*Math.cos(fall)+n[2]*up]
    for(const [x0,x1] of [[-10.22,-7.62],[-7.2,-4.74]]){
      const w=x1-x0,h=long-.16,x=(x0+x1)/2
      slab(b,0x3a3c3d,box(w,h,.03),.05,{at:at(x,0,.018),turn,holes:[box(w-.12,h-.12,.015)],mat:enamel,bevel:.006})
      const v=h/2-.05,corners=[[x0+.05,v],[x1-.05,v],[x1-.05,-v],[x0+.05,-v]].map(([p,t])=>at(p,t,.006))
      b.panel(wire,s>0?corners:[...corners].reverse(),mesh,[0,0,w-.1,2*v])
      // Bars that a boot can stand on.
      const m=Math.round(w/.13)
      for(let i=1;i<m;i++)b.box(0x47494a,...at(x0+i*w/m,0,.026),.012,h-.1,.026,turn)
      for(const t of [-.28,.28])b.box(0x47494a,...at(x,t,.03),w-.1,.03,.03,turn)
    }
    slab(b,c.sill,box(.3,long-.1,.02),.024,{at:at(-7.41,0,.012),turn,mat:enamel})
    for(let i=0;i<11;i++)bolt(b,[-10.3+i*.57,4.07,s*1.53],[0,0,s],.03,0x3c3e40)
  }
}
/** Five chimes, two of them facing back. */
function horn(b){
  slab(b,dark,box(.5,.12,.03),.05,{at:[-1.1,4.58,0],turn:FLAT})
  turned(b,iron,[[0,-.4],[.03,-.4],[.03,.4],[0,.4]],{at:[-1.1,4.68,0],around:18})
  for(const [z,l,way] of [[-.34,.52,1],[-.17,.4,-1],[0,.62,1],[.17,.44,-1],[.34,.36,1]]){
    const bell=[[0,-.05],[.036,-.05],[.036,0],[.018,.02],[.02,l*.5],[.032,l*.8],[.052,l*.94],[.075,l],[.069,l],[.046,l*.93],[.02,l*.75],[0,l*.7]]
    turned(b,0x77736a,bell,{axis:"x",at:[-1.1,4.74,z],flip:way<0,around:26})
  }
}

/* ---------- Cab and nose ---------- */
// Laminated safety glass lets about three quarters of the light through.
const CLEAR=0xe0e6e3
const PANE={middle:8.8,edge:8.6,sill:3.88,top:4.56,back:.3}
/** One windshield: its middle, its axes and its size. The two meet in a shallow V and lean back. */
function pane(t){
  const at=(z,y)=>new T.Vector3(PANE.middle-(PANE.middle-PANE.edge)*Math.abs(z)/1.5-PANE.back*(y-PANE.sill)/(PANE.top-PANE.sill),y,z)
  const a=at(t*.02,PANE.sill),c=at(t*1.5,PANE.sill),u=(t>0?a.clone().sub(c):c.clone().sub(a)),w=u.length()
  u.normalize()
  const up=at(t*.76,PANE.top).sub(at(t*.76,PANE.sill)),h=up.length()
  up.addScaledVector(u,-up.dot(u)).normalize()
  const out=u.clone().cross(up),q=new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(u,up,out))
  const middle=at(t*.76,(PANE.sill+PANE.top)/2)
  return {w,h,q,on:(x,y,z)=>middle.clone().addScaledVector(u,x).addScaledVector(up,y).addScaledVector(out,z).toArray()}
}
function cab(b,c){
  const inside=0x8d8878,window=(x0,x1)=>round([[x0,3.7],[x0,4.4],[x1,4.4],[x1,3.7]],.055,3)
  const side=[[5.98,DECK],[8.62,DECK],[8.6,PANE.sill],[8.31,4.6],[5.98,4.6]],lights=[window(6.2,6.62),window(6.72,7.72),window(7.82,8.24)]
  for(const s of sides){
    slab(b,c.body,side,.05,{at:[0,0,s*1.515],holes:lights,mat:enamel,bevel:.006})
    slab(b,inside,[[6.02,DECK+.01],[8.61,DECK+.01],[8.59,PANE.sill],[8.3,4.59],[6.02,4.59]],.01,{at:[0,0,s*1.482],holes:lights,bevel:0,mat:enamel})
    for(const l of lights){
      slab(b,0x101010,grow(l,.012),.018,{at:[0,0,s*1.54],holes:[grow(l,-.022)],bevel:.003})
      slab(b,CLEAR,grow(l,-.015),.006,{at:[0,0,s*1.522],bevel:0,mat:glass})
    }
    // The middle one slides in an aluminium frame, over an armrest.
    for(const x of [6.74,7.2,7.24,7.7])b.box(bright,x,4.05,s*1.532,.028,.66,.022)
    for(const y of [3.725,4.375])b.box(bright,7.22,y,s*1.532,.98,.026,.02)
    slab(b,0x26241f,box(.94,.09,.03),.05,{at:[7.22,3.665,s*1.56]})
    // An awning on two brackets.
    slab(b,c.sill,box(1.24,.3,.02),.008,{at:[7.22,4.44,s*1.66],turn:[Math.PI/2+s*.5,0,0],mat:enamel})
    for(const x of [6.66,7.78])b.tube(iron,.008,[x,4.3,s*1.545],[x,4.4,s*1.74])
    for(const x of [6.09,7.77]){
      const z=s*1.6
      rail(b,[[x,2.3,s*1.54],[x,2.3,z],[x,2.36,z],[x,3.5,z],[x,3.56,z],[x,3.56,s*1.54]],.014)
    }
    louvre(b,c.body,6.66,2.24,.8,.66,1.545,s)
    louvre(b,c.body,7.84,2.24,.76,.66,1.545,s)
    slab(b,c.sill,box(.2,.36,.03),.05,{at:[8.42,4.1,s*1.72],turn:[0,s*1.15,0],mat:enamel})
    b.tube(iron,.011,[8.36,4.2,s*1.53],[8.4,4.2,s*1.7])
    windshield(b,c,s)
    seat(b,s)
  }
  b.box(c.body,PANE.middle-.14,4.22,0,.06,.78,.075,[0,0,.41],enamel)
  along(b,c.body,round(mirror([[0,4.6],[1.49,4.6],[1.49,DECK]]),0,2),5.98,6.02)
  // The back wall, with the door to the walkway and the electrical cabinet beside it.
  along(b,inside,round(mirror([[0,4.515],[1.462,4.515],[1.462,2.65]]),0,2),6.022,6.034,{bevel:0})
  slab(b,0x7d786a,box(.66,1.8,.05),.03,{at:[6.045,3.52,-1.02],turn:END,bevel:.006})
  slab(b,0x1c1f20,box(.36,.46,.05),.012,{at:[6.062,4.02,-1.02],turn:END,bevel:.002})
  b.box(bright,6.075,3.45,-.76,.03,.02,.11)
  slab(b,0x7d786a,box(1.5,1.7,.03),.12,{at:[6.09,3.5,.38],turn:END,bevel:.008})
  for(const z of [.01,.38,.75]){
    slab(b,0x878272,box(.35,1.58,.02),.014,{at:[6.156,3.5,z],turn:END,bevel:.003})
    b.box(bright,6.17,3.5,z-.13,.014,.12,.018)
  }
  // The dash runs from the back of the nose to the glass, black so that it isn't reflected in it.
  slab(b,0x171817,[[8.205,-1.45],[8.205,1.45],[8.55,1.45],[8.75,0],[8.55,-1.45]],.02,{at:[0,3.962,0],turn:FLAT,bevel:.004})
  along(b,inside,round([[1.455,3.945],[1.455,2.65],[-1.455,2.65],[-1.455,3.945]],0,2),8.22,8.24,{bevel:0})
  b.box(0x24231f,7.35,2.62,0,2.7,.05,2.94)
  b.box(inside,7.2,4.53,0,2.3,.02,2.94)
  // Control stand, and the assistant's desk across from it.
  slab(b,0x2b2d2c,round([[8.5,2.64],[8.5,3.66],[8.2,3.72],[7.86,3.42],[7.9,2.64]],.04,3),1.1,{at:[0,0,.78]})
  slab(b,0x2b2d2c,round([[8.5,2.64],[8.5,3.6],[8.12,3.6],[8.1,3.5],[8.3,2.64]],.04,3),1.1,{at:[0,0,-.78]})
  for(const z of [.5,.78,1.06])slab(b,0x1d3a42,box(.24,.17,.012),.012,{at:[8.02,3.6,z],turn:[0,-Math.PI/2,.0],bevel:.002,mat:glass})
  roof(b,c)
}
function windshield(b,c,t){
  const {w,h,q,on}=pane(t),hole=box(w-.17,h-.13,.07),put=(z,more={})=>({at:on(0,0,z),turn:q,...more})
  slab(b,c.body,box(w+.02,h+.1,.01),.05,put(0,{holes:[hole],mat:enamel,bevel:.005}))
  slab(b,0x0e0e0e,grow(hole,.018),.02,put(.026,{holes:[grow(hole,-.02)],bevel:.004}))
  slab(b,CLEAR,grow(hole,-.01),.008,put(.006,{bevel:0,mat:glass}))
  // Wiper: motor under the sill, arm, and a blade held flat to the glass.
  const foot=on(t*.1,-h/2+.0,.05),tip=on(t*-.16,.1,.05)
  b.tube(dark,.007,foot,tip)
  b.tube(dark,.009,on(t*-.36,.13,.045),on(t*.06,.02,.045))
  turned(b,dark,[[0,-.02],[.026,-.02],[.026,.03],[0,.03]],{axis:"y",at:foot,around:14})
}
function seat(b,s){
  const z=s*.78,x=7.05,cloth=0x2c2a28
  slab(b,cloth,box(.5,.13,.05),.5,{at:[x,3.12,z],bevel:.03})
  slab(b,cloth,box(.13,.62,.05),.48,{at:[x-.27,3.46,z],turn:[0,0,.12],bevel:.03})
  slab(b,cloth,box(.1,.2,.04),.28,{at:[x-.33,3.9,z],turn:[0,0,.12],bevel:.025})
  turned(b,iron,[[0,0],[.16,0],[.15,.03],[.05,.05],[.05,.42],[0,.42]],{axis:"y",at:[x,2.64,z],around:20})
}
function roof(b,c){
  const over=round(mirror([[0,4.88],[.6,4.865],[1.26,4.76,.16],[1.57,4.58,.05],[1.57,4.53,.01],[1.5,4.53]]),0,4)
  along(b,c.body,over,5.93,8.3,{bevel:.015})
  // The brow over the windshield carries the number boards.
  shell(b,c.body,[[8.28,[[0,4.88],[.6,4.865],[1.24,4.77],[1.55,4.57],[1.5,4.5]]],[8.5,[[0,4.85],[.6,4.835],[1.2,4.74],[1.48,4.57],[1.44,4.5]]]])
  for(const t of sides){
    slab(b,dark,box(.94,.3,.04),.05,{at:[8.5,4.68,t*.62],turn:[0,Math.PI/2-t*.05,0],mat:enamel})
  }
  // Air conditioner, antennas under their domes, and a lifting eye at each corner.
  slab(b,0x8f8f88,box(1.05,.98,.08),.1,{at:[6.75,4.915,0],turn:FLAT,bevel:.02,mat:enamel})
  for(let i=0;i<9;i++)b.box(0x55564f,6.36+i*.098,4.968,0,.03,.006,.76)
  for(const [x,z] of [[7.72,-.4],[7.72,.4],[7.98,0]])turned(b,0xd9d5c8,[[.075,0],[.075,.012],[.066,.03],[.045,.052],[0,.062]],{axis:"y",at:[x,4.878,z],around:24,mat:enamel})
  for(const x of [6.05,8.1])for(const s of sides)turned(b,iron,[[.024,-.01],[.042,-.01],[.042,.01],[.024,.01]],{at:[x,4.8,s*1.2],around:14})
}
const NOSE=10.06
function nose(b,c){
  shell(b,c.body,[[8.3,[[0,3.93],[.72,3.93],[1.5,3.72],[1.5,DECK]]],[9.4,[[0,3.79],[.68,3.79],[1.5,3.54],[1.5,DECK]]],[NOSE,[[0,3.68],[.6,3.68],[.98,3.5],[.98,DECK]]]])
  // Black on top, so that the sun off it does not dazzle the crew.
  shell(b,c.roof,[[8.62,[[0,3.894],[.7,3.894],[.7,3.86]]],[9.4,[[0,3.795],[.67,3.795],[.67,3.76]]],[NOSE-.06,[[0,3.695],[.6,3.695],[.6,3.66]]]])
  // The front door, on the left side of the nose.
  slab(b,c.body,box(.62,1.7,.05),.03,{at:[NOSE+.006,2.6,-.56],turn:END,mat:enamel,bevel:.006})
  for(const y of [1.98,2.6,3.22]){
    b.tube(c.body,.012,[NOSE+.026,y-.06,-.87],[NOSE+.026,y+.06,-.87],enamel)
    b.box(c.body,NOSE+.022,y,-.83,.006,.05,.09,[],enamel)
  }
  slab(b,dark,box(.05,.15,.015),.006,{at:[NOSE+.024,2.6,-.31],turn:END,bevel:.001})
  b.box(bright,NOSE+.035,2.6,-.31,.012,.1,.018)
  rail(b,[[NOSE,2.3,-.18],[NOSE+.07,2.3,-.18],[NOSE+.07,2.34,-.18],[NOSE+.07,2.96,-.18],[NOSE+.07,3,-.18],[NOSE,3,-.18]],.013)
  // Headlights, one above the other in a cast housing.
  slab(b,dark,box(.34,.62,.09),.12,{at:[NOSE+.03,3.18,.12],turn:END,bevel:.02,holes:[circle(.105,0,.135,28),circle(.105,0,-.135,28)]})
  for(const s of sides){
    // Sand box filler, and rungs up to it.
    slab(b,c.sill,box(.4,.26,.05),.03,{at:[8.78,3.4,s*1.507],mat:enamel})
    b.box(bright,8.78,3.32,s*1.528,.1,.018,.014)
    for(let i=0;i<4;i++)rail(b,[[9.12,2.1+i*.36,s*1.5],[9.12,2.1+i*.36,s*1.565],[9.15,2.1+i*.36,s*1.572],[9.47,2.1+i*.36,s*1.572],[9.5,2.1+i*.36,s*1.565],[9.5,2.1+i*.36,s*1.47]],.011)
    door(b,c.body,8.72,2.4,.6,1.3,WIDE+.002,s,1)
  }
}

/* ---------- The two ends ---------- */
/** A curved steel sheet through points given by place(u, v), both from 0 to 1. */
export function sheet(b,color,place,nu,nv,thick,mat){
  const flat=[],p=(i,j,k)=>{const [x,y,z]=place(i/nu,j/nv);return [x-k*thick,y,z]}
  const quad=(a,c,d,e)=>flat.push(...a,...c,...d,...a,...d,...e)
  const front=place(.5,.5)[2]>0
  for(let i=0;i<nu;i++)for(let j=0;j<nv;j++)for(const k of [0,1]){
    const q=[p(i,j,k),p(i,j+1,k),p(i+1,j+1,k),p(i+1,j,k)]
    quad(...((k===0)===front?q:[...q].reverse()))
  }
  for(let i=0;i<nu;i++)for(const j of [0,nv]){const q=[p(i,j,0),p(i+1,j,0),p(i+1,j,1),p(i,j,1)];quad(...q);quad(...[...q].reverse())}
  for(let j=0;j<nv;j++)for(const i of [0,nu]){const q=[p(i,j,0),p(i,j+1,0),p(i,j+1,1),p(i,j,1)];quad(...q);quad(...[...q].reverse())}
  solid(b,color,flat,{limit:.8,mat})
}
/**
 * The snow plow at `u` out from the middle and `v` up, from 0 to 1: how far it is from the end plate, how high,
 * and how far to the side. It stays behind the coupler's face, or two units' plows would meet on a curve.
 */
export const plow=(u,v)=>[.37-.3*u+.1*(1-v)**2.2-.09*v,.1+.66*v+.02*u,.3+1.14*u]
function end(b,c,front,s,width){
  const x=s*front,at=k=>x+s*k
  // The end plate, with an opening for the coupler.
  const plate=round(mirror([[0,DECK-.02],[WIDE,DECK-.02],[WIDE,.86],[1.1,.66],[0,.66]]),.03,2)
  slab(b,c.sill,plate,.04,{at:[at(-.02),0,0],turn:END,holes:[round([[-.27,.72],[-.27,1.16],[.27,1.16],[.27,.72]],.03,2)],mat:enamel,bevel:.006})
  // The anti-climber: ribs that lock with another engine's in a collision.
  for(let i=0;i<3;i++)slab(b,c.sill,round([[at(0),-.02],[at(.15-.02*i),-.012],[at(.15-.02*i),.012],[at(0),.02]].map(([u,v])=>[u*1,v]),.004,2),1.7,{at:[0,1.56-.075*i,0],mat:enamel,bevel:.004})
  b.box(c.stripe??gold,at(.012),1.575,0,.01,.05,2*WIDE-.02,[],enamel)
  striker(b,at(.55),s,SWING.engine)
  // The rod lies close to the plate, behind the hoses that hang over the plow, on two arms.
  cutLever(b,at(.55),s,width,.1)
  for(const z of [.46,width/2-.26])b.box(iron,at(.045),.862,s*z,.09,.05,.016,[],enamel)
  for(const t of sides){
    // The snow plow: a curved sheet that throws to its own side, stiffened behind.
    const blade=(u,v)=>{const [k,y,z]=plow(u,v);return [at(k),y,t*z]}
    sheet(b,0x2f3031,blade,8,8,s*.02)
    for(const u of [.25,.7]){
      const [px,,pz]=blade(u,.5)
      slab(b,0x2b2b2b,round([[x,.72],[px-s*.03,.66],[px-s*.02,.2],[at(.02),.6]],.01,2),.02,{at:[0,0,pz]})
    }
    // The bolts keep clear of where the hoses hang.
    for(const u of [.06,.4,.65,.9]){const p=blade(u,.86);bolt(b,[p[0],p[1],p[2]],[s,.12,0],.04)}
    stairs(b,c,front,s,t)
    // Ditch lights stand on the deck.
    const y=1.96,z=t*.74
    b.box(dark,at(-.16),1.74,z,.06,.2,.08)
    turned(b,dark,[[0,-.13],[.07,-.12],[.112,-.05],[.118,.02],[.118,.045],[.1,.045],[.098,.02],[0,.018]],{axis:"x",at:[at(-.14),y,z],flip:s<0,around:32})
    if(s<0)turned(b,0xbfc4c2,[[0,.02],[.096,.021]].reverse(),{axis:"x",at:[at(-.14),y,z],flip:true,around:28,mat:glass})
    // End rail from the stairs to the middle, where a chain closes the way across to the next engine.
    const r=at(-.05)
    rail(b,[[r,DECK,t*1.06],[r,2.42,t*1.06],[r,2.6,t*.98],[r,2.64,t*.8],[r,2.6,t*.62],[r,2.42,t*.54],[r,DECK,t*.54]])
    for(const h of [1.98,2.3])rail(b,[[r,h,t*1.06],[r,h,t*.54]],.011)
    bent(b,iron,.007,Array.from({length:7},(_,i)=>[r,2.42-.13*Math.sin(i/6*Math.PI),t*.54*(1-i/6)]).concat(t>0?[]:[]),{ring:6,steps:3})
  }
}
/** Four open treads between two plates, climbed facing the engine, with a grab rail at each side. */
function stairs(b,c,front,s,t){
  const near=s*(front-.05),far=s*(front-.77),middle=(near+far)/2
  const plate=[[1.55,DECK-.02],[1.55,.34],[1.33,.34],[1.02,DECK-.02]].map(([z,y])=>[-t*z,y])
  for(const x of [near,far])slab(b,c.sill,round(plate,.02,2),.016,{at:[x,0,0],turn:END,mat:enamel,bevel:.004})
  for(let i=0;i<4;i++){
    const y=.38+i*.31,z=t*(1.44-.066*i)
    slab(b,0x2f3030,box(.7,.2,.012),.026,{at:[middle,y,z],turn:FLAT,bevel:.004})
    for(let k=0;k<6;k++)b.box(0x4c4c49,middle,y+.015,z-t*(.075-.03*k),.68,.006,.008)
    b.box(gold,middle,y,z+t*.102,.7,.03,.006,[],enamel)
  }
  for(const x of [near,far])rail(b,[[x,.66,t*1.57],[x,.8,t*1.585],[x,2.2,t*1.585],[x,2.5,t*1.55],[x,2.62,t*1.42],[x,2.6,t*1.28],[x,2.44,t*1.2],[x,DECK,t*1.18]],.0175,cream)
}
function rear(b,c){
  const x=-9.72,turn=[0,-Math.PI/2,0]
  slab(b,c.body,box(.66,1.8,.05),.03,{at:[x-.006,2.66,-.4],turn,mat:enamel,bevel:.006})
  for(const y of [2.02,2.66,3.3])b.tube(c.body,.012,[x-.026,y-.06,-.72],[x-.026,y+.06,-.72],enamel)
  slab(b,dark,box(.05,.15,.015),.006,{at:[x-.024,2.66,-.14],turn,bevel:.001})
  slab(b,dark,box(.62,.34,.09),.12,{at:[x-.03,3.36,.42],turn,bevel:.02,holes:[circle(.105,.135,0,28),circle(.105,-.135,0,28)]})
  for(const z of [.285,.555]){
    turned(b,0xd2d4cf,[[0,.02],[.05,.022],[.104,.05]].reverse(),{axis:"x",at:[x-.05,3.36,z],flip:true,around:28,mat:glass})
  }
  for(let i=0;i<6;i++)rail(b,[[x,1.95+i*.32,.2],[x-.075,1.95+i*.32,.2],[x-.08,1.95+i*.32,.23],[x-.08,1.95+i*.32,.61],[x-.075,1.95+i*.32,.64],[x,1.95+i*.32,.64]],.012)
}
/** Rails along both walkways. They climb over the electrical compartments behind the cab. */
function walkways(b,front){
  const from=-(front-.84),low=2.66,high=3.44,z=WIDE-.02
  for(const s of sides){
    rail(b,[[from,DECK+.3,s*z],[from,low-.1,s*z],[from+.03,low-.02,s*z],[from+.12,low,s*z],[-4,low,s*z],[1.55,low,s*z],[1.68,low+.04,s*z],[2.2,high-.05,s*z],[2.34,high,s*z],[5.72,high,s*z],[5.84,high-.03,s*z],[5.88,high-.14,s*z],[5.88,LEDGE,s*z]])
    for(let i=0;i<9;i++)post(b,from+.3+i*1.36,s*z,DECK-.12,low)
    for(const x of [2.5,3.6,4.7])post(b,x,s*z,LEDGE-.1,high)
  }
}
/* ---------- Real railroads' paint ---------- */
// A livery paints a face by which builder made it (frame, tank, hood, cab, nose, rear, end), which of the coat's
// colours that builder gave it (body, roof, sill, and the frame's stripe and line) and where it is on the engine.
// Paint runs across doors and screens, so faces are first cut along each livery's `cuts`, planes n.p = d.
// No logo or emblem is drawn. Where a scheme carries one, that area is left in the colour around it.
// `colours` are the paint's; the lettering's colours are given with it. Each road's unit numbers start at `first`:
// plausible for its Evolution-series fleet, but illustrative, not roster evidence. Hex values are approximate unless a
// source is given for them. Trucks are drawn by running.js, which keeps its one colour.
const Y=h=>[0,1,0,h],X=x=>[1,0,0,x]
/** A plane through x + k (y - DECK) = a, which leans back as it climbs the hood. */
const lean=(a,k)=>{const l=Math.hypot(1,k);return [1/l,k/l,0,(a+k*DECK)/l]}
/** The cab sides' number panel, as the made-up coats have it. */
const NUMERAL=[7.24,3.17,1.56,.65]
// Panels in metres: `name` [middle x, middle y, length, height] on both sides of the long hood, `numeral` the same on
// the cab sides and `herald` [x, y, z, width, height] facing forward on the nose. Text items are centred at [x, y]
// metres from the panel's top left as it is read, `h` high in capitals and `w` long.
export const LIVERIES={
  // BNSF Heritage III. Wikipedia, "BNSF Railway" (Locomotive paint schemes): introduced in March 2005 on ES44DC 7701,
  // it "retained elements of earlier schemes but used black in place of dark green and included the updated BNSF
  // logo"; Heritage I took Great Northern's orange and dark green. A railpictures.net caption (found by search)
  // gives Heritage II as orange and green with yellow striping and lettering, and another notes ES44DC 7695 as the
  // only Heritage III unit with yellow logos: the long hood's BNSF is black. Not from those pages: the layout here
  // (black roof, cab roof and nose top over a yellow pinstripe, black frame and tank with a yellow line, black cab
  // number) and the hex values. The circle-and-cross herald on the nose is left plain orange; the long hood carries
  // the road name in plain bold capitals rather than the swoosh wordmark.
  BNSF:{
    first:3812,
    colours:{orange:0xe8661c,black:0x161616,yellow:0xf2c21b},
    cuts:()=>[Y(4.27),Y(4.33)],
    paint(fn,part,x,y){
      const {orange,black,yellow}=this.colours
      if(part==="line"||fn==="end"&&part==="stripe")return yellow
      if(fn==="frame"||fn==="tank"||fn==="end"||part==="roof"||part==="stripe")return black
      return y>4.33?black:y>4.27?yellow:orange
    },
    marks:{name:[-1.13,3,6.5,1.2],numeral:NUMERAL,herald:[NOSE+.024,2.42,.16,1.5,.62]},
    side:[{text:"BNSF",x:3.25,y:.6,h:1,w:4.3,color:"#161616"}],
    cab:[{text:"#",x:.78,y:.33,h:.34,w:1,color:"#161616"}]
  },
  // Union Pacific. Wikipedia, "Union Pacific Railroad" (paint scheme): "The middle two-thirds of the locomotive body
  // is painted Armour Yellow", with Harbor Mist Gray "for the body and roof above that point" and for everything
  // beneath; "A thin band of Signal Red divides this from the Harbor Mist Gray", with another along the bottom of the
  // body; "Lettering and numbering are in Signal Red, with black outlines". Colours: utahrails.net, "Union Pacific
  // Colors on the Web": Armour Yellow FFCC00, Harbormist Gray 5B5B5B to 616161; C81E23 is one of that page's UP reds,
  // which it doesn't name. railfan.com, 26 July 2022 (UP 5395): the flag moved to the nose and a larger shield
  // replaced the wings. Both are left plain yellow. Not from those pages: the red line's height, just under the cab
  // windows, carried round the hood and nose.
  UP:{
    first:2654,
    colours:{yellow:0xffcc00,gray:0x5f5f5f,red:0xc81e23},
    cuts:()=>[Y(3.6),Y(3.65)],
    paint(fn,part,x,y){
      const {yellow,gray,red}=this.colours
      if(part==="line")return red
      if(fn==="frame"||fn==="tank"||fn==="end"||part==="roof"||part==="stripe")return gray
      return y>3.65?gray:y>3.6?red:yellow
    },
    marks:{name:[-1.13,2.8,6.5,.62],numeral:NUMERAL,herald:[NOSE+.024,2.42,.16,1.5,.62]},
    side:[{text:"UNION PACIFIC",x:3.25,y:.31,h:.5,w:6.1,color:"#c81e23",outline:"#141414",edge:.03,font:"900 % Arial"}],
    cab:[{text:"#",x:.78,y:.33,h:.4,w:1.15,color:"#c81e23",outline:"#141414",edge:.022,font:"900 % Arial"}]
  },
  // CSX YN3 ("Dark Future"). Found by search, as those pages refuse automated reading: a forum.trains.com thread,
  // "CSX YN3 paint", puts blue lettering on the nose and hood ends and the large yellow lettering on the hood sides;
  // a railpictures.net caption notes black walkways on the ends and a black top to the short hood; a Trains.com news
  // item has CSX keeping the gold-and-blue scheme and dropping the boxcar brackets round its name; a photographer's
  // page on YN2 gives it a yellow nose, blue cab and grey long hood, and a forum post says YN3 dropped the grey.
  // Not from those pages: yellow up the cab's front edges, the black fuel tank, the hex values. The road name is plain
  // bold capitals. The long hood's back end stays blue and unlettered: blue lettering wouldn't show on it, and what
  // colour that end is couldn't be confirmed.
  CSXT:{
    first:3337,
    colours:{blue:0x1b2a4e,yellow:0xf5b21a,black:0x141414},
    cuts:front=>[X(8.25),X(front-.95),X(.95-front)],
    paint(fn,part,x,y,z,front){
      const {blue,yellow,black}=this.colours
      if(fn==="end"||fn==="tank")return black
      if(fn==="frame")return part==="sill"&&y>DECK-.03&&Math.abs(x)>front-.95?black:blue
      if(fn==="nose")return part==="roof"?black:yellow
      if(fn==="cab")return x>8.25&&y<4.62?yellow:blue
      return blue
    },
    marks:{name:[-1.13,3,6.5,1.6],numeral:NUMERAL,herald:[NOSE+.024,2.42,.42,1,.45]},
    side:[{text:"CSX",x:3.25,y:.8,h:1.4,w:4.8,color:"#f5b21a"}],
    cab:[{text:"#",x:.78,y:.33,h:.4,w:1.2,color:"#f5b21a"}],
    nose:[{text:"CSX",x:.5,y:.225,h:.34,w:.88,color:"#1b2a4e"}]
  },
  // Norfolk Southern. The brief: black with white lettering. Trains.com (November 2025, found by search) speaks of
  // the standard NS black and white, and a forum.trains.com post of the black and white "Thoroughbred" scheme. Not
  // from those pages: the lettering's size and placement. The horse on the nose is left plain black.
  NS:{
    first:3655,
    colours:{black:0x121314},
    cuts:()=>[],
    paint(){return this.colours.black},
    marks:{name:[-1.13,2.9,6.5,.6],numeral:NUMERAL,herald:[NOSE+.024,2.42,.16,1.5,.62]},
    side:[{text:"NORFOLK SOUTHERN",x:3.25,y:.3,h:.4,w:6.3,color:"#f2f2ee"}],
    cab:[{text:"#",x:.78,y:.33,h:.36,w:1.1,color:"#f2f2ee"}]
  },
  // Canadian National. CN's Corporate Visual Identity Guide (cn.ca, found by search) puts its locomotives at about
  // 75% black, 15% red and 10% white. beachburg.blogspot.com, "The wet noodle, safety scheme and beyond" (2014): the
  // safety scheme had "slanted white stripes against a black backdrop and a red cab", and today's look follows the
  // CN North America scheme. Not from those pages: red cab and nose with a black nose top, black hood, a white stripe
  // along the frame, white cab numbers, the hex values. The CN logo on the hood and nose is left plain.
  CN:{
    first:3118,
    colours:{red:0xd4202a,black:0x141414,white:0xf0f0ec},
    cuts:()=>[],
    paint(fn,part){
      const {red,black,white}=this.colours
      if(part==="stripe"||part==="line")return white
      if(fn==="cab")return red
      if(fn==="nose")return part==="roof"?black:red
      return black
    },
    marks:{name:[-1.13,3.12,6.5,.7],numeral:NUMERAL,herald:[NOSE+.024,2.42,.16,1.5,.62]},
    cab:[{text:"#",x:.78,y:.33,h:.38,w:1.15,color:"#f0f0ec"}]
  },
  // Canadian Pacific Kansas City. railfan.com, "CPKC releases new paint scheme": "very similar to CP's current
  // scheme", with "angled bands of yellow and black at the rear", the beaver logo on the long hood with "CPKC" in
  // white, "CPKC" on the nose and three flags below the cab windows. Railway Age and Trains.com (found by search;
  // both refuse automated reading): ES44AC 9375 was first, in May 2024, mostly CP red with gold striping and black
  // trim. Not from those pages: the bands' angle and widths, a gold line along a black frame, the hex values. The
  // shield ahead of the name and the flags are left plain red.
  CPKC:{
    first:9368,
    colours:{red:0xc8102e,gold:0xf2b230,black:0x131313},
    cuts:()=>[lean(-8.6,.22),lean(-8.25,.22)],
    paint(fn,part,x,y){
      const {red,gold,black}=this.colours
      if(part==="line")return gold
      if(fn==="frame"||fn==="tank"||fn==="end"||part==="stripe")return black
      if(fn==="hood"||fn==="rear"){
        const a=x+.22*(y-DECK)
        if(a<-8.6)return black
        if(a<-8.25)return gold
      }
      return red
    },
    marks:{name:[-1.13,3,6.5,1.1],numeral:NUMERAL,herald:[NOSE+.024,2.4,.42,1,.4]},
    side:[{text:"CPKC",x:2.25,y:.55,h:.85,w:3.4,color:"#f4f4f0"}],
    cab:[{text:"#",x:.78,y:.33,h:.36,w:1.1,color:"#f4f4f0"}],
    nose:[{text:"CPKC",x:.5,y:.2,h:.28,w:.86,color:"#f4f4f0"}]
  }
}
/** The livery for a road's key, if there is one. */
export const liveryOf=key=>Object.hasOwn(LIVERIES,key)?LIVERIES[key]:undefined
const BUILDERS=["frame","tank","hood","cab","nose","rear","end"],PARTS=["body","roof","sill","stripe","line"]
/**
 * Stand-in colours that say which builder and which of its colours made a face: full red, no green, and a blue
 * that's a different fraction of the red for each. Shading scales all three alike, so the fraction survives it.
 */
const TAGS=BUILDERS.flatMap((fn,i)=>PARTS.map((part,j)=>{
  const hex=0xff0000+6+6*(i*PARTS.length+j)
  return {fn,part,hex,ratio:new T.Color(hex).b}
})).sort((p,q)=>p.ratio-q.ratio)
const tagged=Object.fromEntries(BUILDERS.map(fn=>[fn,Object.fromEntries(PARTS.map(part=>[part,TAGS.find(t=>t.fn===fn&&t.part===part).hex]))]))
/** The builder and colour a vertex was tagged with, or nothing if it has a real colour. */
function tagOf(rgb,i){
  const r=rgb[3*i]
  if(rgb[3*i+1]!==0||!(r>0))return
  const ratio=rgb[3*i+2]/r
  let lo=0,hi=TAGS.length-1
  while(lo<hi){const m=(lo+hi)>>1;if(TAGS[m].ratio<ratio)lo=m+1;else hi=m}
  for(const t of [TAGS[lo],TAGS[lo-1]])if(t&&Math.abs(t.ratio-ratio)<2e-5)return t
}
/** Cuts a triangle of [x, y, z, nx, ny, nz, u, v, shade] corners along a plane, keeping its winding. */
function split(tri,[a,b,c,d]){
  const s=tri.map(p=>a*p[0]+b*p[1]+c*p[2]-d),e=1e-9,sign=s.map(v=>v>e?1:v<-e?-1:0)
  if(!sign.includes(1)||!sign.includes(-1))return [tri]
  const mix=(p,q,t)=>p.map((v,k)=>v+(q[k]-v)*t)
  const on=sign.indexOf(0)
  if(on>=0){
    const [p,q,r]=[0,1,2].map(k=>tri[(on+k)%3]),[sq,sr]=[s[(on+1)%3],s[(on+2)%3]],m=mix(q,r,sq/(sq-sr))
    return [[p,q,m],[p,m,r]]
  }
  const lone=sign.filter(v=>v>0).length===1?sign.indexOf(1):sign.indexOf(-1)
  const [p,q,r]=[0,1,2].map(k=>tri[(lone+k)%3]),[sp,sq,sr]=[0,1,2].map(k=>s[(lone+k)%3])
  const m=mix(p,q,sp/(sp-sq)),n=mix(p,r,sp/(sp-sr))
  return [[p,m,n],[m,q,r],[m,r,n]]
}
/** Replaces the stand-in colours with the livery's, cutting faces where its colours meet. */
function repaint(root,livery,front){
  const cuts=livery.cuts(front),tones=new Map()
  const tone=hex=>{if(!tones.has(hex))tones.set(hex,new T.Color(hex));return tones.get(hex)}
  root.traverse(o=>{
    if(!o.isMesh)return
    const g=o.geometry,P=g.attributes.position.array,N=g.attributes.normal.array,C=g.attributes.color.array,U=g.attributes.uv.array,I=g.index.array
    const pos=[],norm=[],rgb=[],uv=[],idx=[],kept=new Map()
    let tags=0
    const keep=i=>{
      if(!kept.has(i)){
        kept.set(i,pos.length/3)
        pos.push(P[3*i],P[3*i+1],P[3*i+2]);norm.push(N[3*i],N[3*i+1],N[3*i+2]);rgb.push(C[3*i],C[3*i+1],C[3*i+2]);uv.push(U[2*i],U[2*i+1])
      }
      return kept.get(i)
    }
    const corner=i=>[P[3*i],P[3*i+1],P[3*i+2],N[3*i],N[3*i+1],N[3*i+2],U[2*i],U[2*i+1],C[3*i]]
    for(let t=0;t<I.length;t+=3){
      const [i,j,k]=[I[t],I[t+1],I[t+2]],tag=tagOf(C,i)
      if(!tag||tagOf(C,j)!==tag||tagOf(C,k)!==tag){idx.push(keep(i),keep(j),keep(k));continue}
      tags++
      let pieces=[[corner(i),corner(j),corner(k)]]
      for(const cut of cuts)pieces=pieces.flatMap(p=>split(p,cut))
      for(const p of pieces){
        const at=[0,1,2].map(q=>(p[0][q]+p[1][q]+p[2][q])/3),col=tone(livery.paint(tag.fn,tag.part,...at,front))
        for(const v of p){
          const l=Math.hypot(v[3],v[4],v[5])||1
          idx.push(pos.length/3)
          pos.push(v[0],v[1],v[2]);norm.push(v[3]/l,v[4]/l,v[5]/l);uv.push(v[6],v[7]);rgb.push(col.r*v[8],col.g*v[8],col.b*v[8])
        }
      }
    }
    if(!tags)return
    for(const [key,data,size] of [["position",pos,3],["normal",norm,3],["color",rgb,3],["uv",uv,2]])g.setAttribute(key,new T.Float32BufferAttribute(data,size))
    g.setIndex(idx)
    g.computeBoundingSphere()
  })
  return root
}
/** The carbody in a railroad's paint: built in stand-in colours, then painted. */
function livered(d,livery){
  const front=d.l/2-.55,b=batch({plain:true,shade})
  frame(b,tagged.frame,front)
  tank(b,tagged.tank)
  hood(b,tagged.hood)
  cab(b,tagged.cab)
  nose(b,tagged.nose)
  rear(b,tagged.rear)
  walkways(b,front)
  for(const s of sides)end(b,tagged.end,front,s,d.w)
  return repaint(b.finish(),livery,front)
}
/** How much sky reaches a place on the body. */
const shade=(x,y,z)=>.55+.45*Math.min(1,Math.max(0,(y-.4)/1.2,(Math.abs(z)-1.1)/.4))
export function engineShell(d,coat){
  if(liveryOf(coat))return livered(d,liveryOf(coat))
  const c=COATS[coat],front=d.l/2-.55
  const b=batch({plain:true,shade})
  frame(b,c,front)
  tank(b,c)
  hood(b,c)
  cab(b,c)
  nose(b,c)
  rear(b,c)
  walkways(b,front)
  for(const s of sides)end(b,c,front,s,d.w)
  return b.finish()
}

/* ---------- Lettering and lights ---------- */
/** Everything painted on one engine, as one picture with a clear background. Doors keep their gaps. */
export function lettering({number,road,badge,model}){
  const canvas=document.createElement("canvas")
  canvas.width=2048
  canvas.height=1024
  const c=canvas.getContext("2d"),ivory="#f1e7cd",amber="#eeac3c",coal="#131517"
  const words=(text,x,y,w,h,color,font)=>{
    c.save()
    c.font=font.replace("%","100px")
    c.translate(x,y)
    c.scale(w/c.measureText(text).width,h/72)
    c.fillStyle=color
    c.fillText(text,0,0)
    c.restore()
  }
  const livery=liveryOf(road)
  if(livery)roadLetters(c,livery,number)
  else{
    // 325 pixels to the metre along the engine's doors.
    words(road,14,190,2010,148,"#0f101199","italic 900 % Arial")
    words(road,8,184,2010,148,ivory,"italic 900 % Arial")
    for(let i=1;i<13;i++)c.clearRect(i*162.5-2.5,0,5,240)
    words(number,20,440,560,150,ivory,"bold % Arial")
    words(model,210,496,180,24,ivory,"bold % Arial")
    c.fillStyle=coal
    c.fillRect(640,256,568,186)
    words(number,676,408,496,118,"#fff6d2","bold % Arial")
    // The nose: three speed stripes and a round badge.
    for(let i=0;i<3;i++){
      c.fillStyle=i===1?ivory:amber
      c.beginPath()
      const y=600+i*64,cut=130+i*70
      c.moveTo(1240+cut,y);c.lineTo(2040-cut,y);c.lineTo(2040-cut-34,y+34);c.lineTo(1240+cut+34,y+34)
      c.fill()
    }
    for(const [color,r] of [[ivory,150],[coal,138],[amber,122],[coal,110]]){
      c.fillStyle=color;c.beginPath();c.arc(1640,690,r,0,Math.PI*2);c.fill()
    }
    words(badge,1558,732,164,84,ivory,"italic 900 % Georgia")
  }
  // Chips and scratches let the paint underneath show.
  let seed=7305
  const next=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  c.globalCompositeOperation="destination-out"
  for(let i=0;i<900;i++){
    const x=next()*2048,y=next()*1024
    if(x>620&&x<1220&&y>240&&y<460)continue
    c.fillStyle="rgba(0,0,0,"+(.35+.65*next())+")"
    c.fillRect(x,y,1+next()*2.4,1+next()**5*46)
  }
  const map=new T.CanvasTexture(canvas)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  const material=new T.MeshStandardMaterial({map,alphaTest:.5,roughness:.31,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2})
  material.defines.BUCKLED=""
  material.onBeforeCompile=shader=>{
    weather(shader)
    // The number boards are lit from behind.
    shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
      if(vMapUv.x>.31&&vMapUv.x<.592&&vMapUv.y>.56&&vMapUv.y<.752)outgoingLight+=.43*diffuseColor.rgb;
      #include <opaque_fragment>
    `)
  }
  if(livery)material.userData.marks=livery.marks
  surfaces.add(material)
  return material
}
/** Where each panel's picture is on the 2048 by 1024 canvas, in pixels: left, top, width, height. */
const RECT={name:[0,0,2048,222],numeral:[0,256,600,250],board:[640,256,568,186],herald:[1240,520,800,330]}
/** Where the made-up coats' lettering goes. LIVERIES give their own. */
const MARKS={name:[-1.13,3.12,6.5,.7],numeral:NUMERAL,herald:[NOSE+.024,2.42,.16,1.5,.62]}
/** The edges of the doors along the long hood: the radiator room's, the engine's and the cooler's. */
const DOORS=[...Array.from({length:11},(_,i)=>-9.65+i*.5),...Array.from({length:10},(_,i)=>-4.38+i*.5),...Array.from({length:5},(_,i)=>.11+i*.5)]
/** A railroad's road name, unit numbers and number boards, in plain lettering. */
function roadLetters(c,livery,number){
  const text=(s,x,y,w,h,color,font,outline)=>{
    c.save()
    c.font=font.replace("%","100px")
    c.translate(x,y)
    const sx=w/c.measureText(s).width,sy=h/72
    c.scale(sx,sy)
    if(outline){
      c.strokeStyle=outline[0]
      c.lineWidth=2*outline[1]/(sx+sy)
      c.lineJoin="round"
      c.strokeText(s,0,0)
    }
    c.fillStyle=color
    c.fillText(s,0,0)
    c.restore()
  }
  const place=([rx,ry,rw,rh],[pw,ph],items=[])=>{
    const sx=rw/pw,sy=rh/ph
    for(const t of items)text(t.text.replace("#",number),rx+(t.x-t.w/2)*sx,ry+(t.y+t.h/2)*sy,t.w*sx,t.h*sy,t.color,t.font??"bold % Arial",t.outline&&[t.outline,t.edge*(sx+sy)/2])
  }
  const {name,numeral,herald}=livery.marks
  place(RECT.name,name.slice(2),livery.side)
  // The doors keep their gaps. The two sides read from opposite ends.
  for(const e of DOORS)for(const u of [(e-name[0]+name[2]/2)/name[2],(name[0]+name[2]/2-e)/name[2]])if(u>.002&&u<.998)c.clearRect(u*2048-2.5,0,5,222)
  place(RECT.numeral,numeral.slice(2),livery.cab)
  // Lit number boards: black figures on white.
  c.fillStyle="#f3f1ea"
  c.fillRect(...RECT.board)
  text(number,676,408,496,118,"#141414","bold % Arial")
  place(RECT.herald,herald.slice(3),livery.nose)
}
const area=(x,y,w,h)=>[x/2048,1-(y+h)/1024,w/2048,h/1024]
export function engineMarks(d,material,lead){
  const m=material.userData.marks??MARKS
  const b=batch(),name=area(...RECT.name),numeral=area(...RECT.numeral),board=area(...RECT.board),herald=area(...RECT.herald)
  // A flat picture facing along x, turned by `yaw` about the vertical.
  const facing=(x,y,z,w,h,rect,yaw=0,way=1)=>{
    const u=[way*Math.sin(yaw)*w/2,-way*Math.cos(yaw)*w/2]
    b.panel(0xffffff,[[x-u[0],y-h/2,z-u[1]],[x+u[0],y-h/2,z+u[1]],[x+u[0],y+h/2,z+u[1]],[x-u[0],y+h/2,z-u[1]]],material,rect)
  }
  for(const s of sides){
    const beside=(x,y,z,w,h,rect)=>b.panel(0xffffff,[[x-w*s/2,y-h/2,s*z],[x+w*s/2,y-h/2,s*z],[x+w*s/2,y+h/2,s*z],[x-w*s/2,y+h/2,s*z]],material,rect)
    beside(m.name[0],m.name[1],HOOD+.0156,m.name[2],m.name[3],name)
    beside(m.numeral[0],m.numeral[1],1.5425,m.numeral[2],m.numeral[3],numeral)
    facing(8.53,4.68,s*.62,.86,.25,board,s*.05)
  }
  facing(...m.herald,herald)
  facing(-9.752,2.72,.42,.6,.2,board,0,-1)
  const front=d.l/2-.55
  for(const [x,y,z,r] of [[NOSE+.06,3.315,.12,.1],[NOSE+.06,3.045,.12,.1],[front-.118,1.96,.74,.097],[front-.118,1.96,-.74,.097]]){
    turned(b,lead?0xfff5cd:0xc9cbc4,[[r,.004],[r*.7,.016],[0,.022]].reverse().map(([p,l])=>[p,l]).reverse(),{axis:"x",at:[x,y,z],around:28,mat:lead?lamps:glass})
    if(lead){
      b.part(dome,0xfffcde,x+.004,y,z,.03,r*.86,r*.86,[],lamps)
      b.panel(0xffffff,[[x+.06,y-.63,z+.63],[x+.06,y-.63,z-.63],[x+.06,y+.63,z-.63],[x+.06,y+.63,z+.63]],glow,[0,0,1,1])
    }
  }
  return b.finish()
}
