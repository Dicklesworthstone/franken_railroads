// Wheels, trucks and tread brakes. Metres, +X forward, +Y up from the rail, +Z right.
// The wheel's tread and flange follow the AAR-1B narrow-flange contour (1 in 20 taper, 1 inch flange,
// 5 23/32 inch rim), spaced 53 3/8 inches back to back. The freight truck is the usual three-piece one for
// 6 1/2 by 9 inch journals: D5 springs, 25 3/4 inch centre plate height. The locomotive truck follows
// photographs of GE's three-axle HiAd truck, and is measured from one of an ET44AC taken square to its side;
// its castings are drawn to fit this model's wheelbase, not from GE's drawings.
import {anchor,shoeGap,strut,truckRigging} from "./rigging.js"
import * as T from "three"
import freight from "./freight_wheels.js"
import {bar,block,cut,both,drum,join,plane,pressed,twin} from "./casting.js"
import {batch,black,ivory,kit,sides,surfaces} from "./forge.js"
import {bent,bolt,box,cast,coil,daub,figures,mirror,moved,poured,rolled,round,scaled,slab,solid,turned} from "./solids.js"
import {NOSE as PADS,gearCase,motor} from "./drive.js"
import {ANCHOR,HIGH,LEVER,NOSE,PIVOT,ROD,ROLLER,WHEEL,linkage} from "./loco_brake.js"

const rusty=0x6b5240,castGrey=0x6d665c,dark=0x35332f,springSteel=0x5d564d
/** The locomotive truck's paint, dulled by road dust. */
export const painted=0x625d55
/** Steel polished by rolling and rubbing. */
export const bare=new T.MeshStandardMaterial({vertexColors:true,roughness:.27,metalness:.92})
surfaces.add(bare)
const clamp=(x,a=0,b=1)=>Math.min(b,Math.max(a,x)),ramp=(x,a,b)=>{const t=clamp((x-a)/(b-a));return t*t*(3-2*t)}
/** Little sky reaches the middle of a truck, or the space right under the car. */
const under=high=>({shade:(x,y,z)=>(.34+.66*ramp(Math.abs(z),.5,1.06))*(1-.35*ramp(y,high-.2,high+.1)),plain:true})

/**
 * The field of a cast side frame that stands at `z`: a web inside `outline`, a lip round its edge and round each of
 * the `holes`, and whatever else is cast on. Fillets fill the corners but never grow past the outline.
 */
function frameField(outline,holes,z,{web,lip,rim,fillet=.024,also=[]}){
  const edge=plane(outline),open=holes.map(h=>plane(h)),through={k:2,low:z-.4,high:z+.4,draft:0,r:.008}
  return cut(.011,both(.01,pressed(edge,through),join(fillet,
    pressed(edge,{k:2,low:z-web/2,high:z+web/2,r:.008,draft:0}),
    cut(.01,pressed(edge,{k:2,low:z-lip/2,high:z+lip/2,r:.013,draft:.03,part:z}),pressed((x,y)=>edge(x,y)+rim,through)),
    ...open.map(h=>pressed((x,y)=>h(x,y)-rim*.85,{k:2,low:z-lip*.47,high:z+lip*.47,r:.012,draft:.03,part:z})),
    ...also)),...open.map(h=>pressed(h,through)))
}
/** Darkens a casting the way `under` darkens the parts bolted to it. */
const dim=high=>{const {shade}=under(high);return {tone:(p,n,c)=>c.multiplyScalar(shade(...p))}}

/* ---------- Wheels ---------- */
/** The rolling surface, from the back of the flange to the outer edge of the rim: [radius past r, metres outwards]. */
const TREAD=[[.0105,-.0767],[.0176,-.0752],[.0228,-.0716],[.0252,-.067],[.0252,-.0626],[.0236,-.0582],[.0204,-.0545],[.0158,-.0515],[.0108,-.0492],
  [.0068,-.0465],[.0039,-.0428],[.0021,-.0375],[.0014,-.028],[0,0],[-.0014,.028],[-.0026,.052],[-.0034,.0612],[-.0062,.0664],[-.0105,.0686]]
/** How much larger than the wheel's radius the tread is, `out` metres outwards of the running line. */
function flare(out){
  const i=TREAD.findIndex(([,l])=>l>=out),[u,l]=TREAD[i-1],[v,m]=TREAD[i]
  return u+(v-u)*(out-l)/(m-l)
}
function wheel(b,r,s,z,heavy){
  const hub=heavy?.158:.146,bore=.1,rim=r-(heavy?.062:.052),steps=9
  // The plate leans out from the hub and curves back under the rim, so it can bend as the rim heats.
  const plate=t=>({at:.032*(1-t)**1.5-.014*t+.02*Math.sin(Math.PI*t),half:.0122+.012*Math.exp(-t/.09)+.014*Math.exp(-(1-t)/.08)})
  const across=(k,way)=>{const t=k/steps,{at,half}=plate(t);return [hub+.004+(rim-hub-.008)*t,at+way*half]}
  const row=[...Array(steps+1).keys()]
  const back=[[bore,-.082],[hub-.012,-.082],[hub,-.07],...row.map(k=>across(k,-1)),[rim+.004,-.0712],[rim+.011,-.0767]]
  const front=[[rim+.006,.0686],[rim,.063],...row.map(k=>across(steps-k,1)),[hub,.08],[hub-.012,.093],[bore,.093]]
  const at=[0,0,z],where={at,flip:s<0,around:heavy?72:64,mat:rolled}
  turned(b,0x4b3d34,[...back,[r+TREAD[0][0],TREAD[0][1]]],where)
  turned(b,0xb9b6ae,TREAD.slice(0,18).map(([u,l])=>[r+u,l]),{...where,mat:bare})
  turned(b,0x5a493d,[[r+TREAD[17][0],TREAD[17][1]],[r+TREAD[18][0],TREAD[18][1]],...front],where)
}
/** `section` leaves out the right-hand wheel, for looking at the gears behind it. */
export function wheelset(gauge,r,loco,section=false){
  const b=batch({plain:true,shade:(x,y,z)=>.42+.58*ramp(Math.abs(z),.5,.8)}),z0=gauge/2+.037
  // Raised seats where the wheels are pressed on, a taper down to the body, and the journals.
  const half=[[.0,0],[loco?.106:.0905,0],[loco?.106:.0937,.3],[.1016,.58],[.1125,.645],[.1125,.852],[.0975,.875],[.0975,.905],[.0786,.93],[.0786,1.104]]
  const left=[...half].reverse().map(([a,l])=>[a,-l]),right=section?[[loco?.106:.0905,.3]]:half.slice(2)
  turned(b,0x4d4339,[[0,-1.104],...left.slice(0,-1),...right,[0,right.at(-1)[1]]],{around:28,mat:rolled})
  for(const s of sides){
    if(section&&s===1)continue
    const z=s*z0
    wheel(b,r,s,z,loco)
    if(loco){
      daub(b,ivory,{at:[0,r-.03,z+s*.0688],long:.032,wide:.04,mat:rolled})
      continue
    }
    // Backing ring and seal wear ring turn with the axle; so does the cap, held by three screws and a locking plate.
    turned(b,dark,[[.09,.1],[.119,.1],[.124,.108],[.122,.128],[.109,.142],[.109,.152]],{at:[0,0,z],flip:s<0,around:36,mat:rolled})
    const face=1.114*s
    turned(b,0x494139,[[.02,-.01],[.101,-.01],[.1035,-.004],[.1035,.014],[.097,.024],[.052,.028],[.047,.02],[0,.02]],{at:[0,0,face],flip:s<0,around:36,mat:rolled})
    slab(b,0x6b6458,round([0,1,2].flatMap(i=>{const a=i*2.0944+Math.PI/2;return [[.082*Math.cos(a-.2),.082*Math.sin(a-.2)],[.082*Math.cos(a+.2),.082*Math.sin(a+.2)],[.053*Math.cos(a+1.047),.053*Math.sin(a+1.047)]]}),.012,2),.004,{at:[0,0,face+s*.03],bevel:.001,mat:rolled})
    for(let i=0;i<3;i++){
      const a=i*2.0944+Math.PI/2
      bolt(b,[.064*Math.cos(a),.064*Math.sin(a),face+s*.032],[0,0,s],.036,0x8e8677)
    }
    // A painted mark that starts at the rail, so you can see the wheel turn or stop.
    daub(b,0xd9b25a,{at:[0,-(r-.036),z+.0688*s],long:.05,wide:.046,mat:rolled})
  }
  return b.finish()
}

/* ---------- Tread brakes ---------- */
const arc=(inner,outer,from,to,n=10)=>[
  ...Array.from({length:n+1},(_,j)=>{const a=from+(to-from)*j/n;return [outer*Math.cos(a),outer*Math.sin(a)]}),
  ...Array.from({length:n+1},(_,j)=>{const a=to+(from-to)*j/n;return [inner*Math.cos(a),inner*Math.sin(a)]})]
/** A composition shoe on its steel back, keyed to a cast head. It is on the +X side of the wheel centred on `x`, `y`, or behind it. */
/**
 * The cast head that holds a shoe, seen with the wheel's centre at 0: a curved plate with lugs that bear on the
 * shoe's back, two ribs behind it, and a hub for the beam. The key goes down a slot through all of them.
 */
function brakeHead(r){
  const sector=(from,to,half,middle=0)=>(x,y)=>{const d=Math.hypot(x,y);return Math.max(Math.abs(d-(from+to)/2)-(to-from)/2,d*(Math.abs(Math.abs(Math.atan2(y,x))-middle)-half))}
  const rib=round([...arc(r+.06,r+.07,-.31,.31,8).slice(0,9),[r+.108,.085,.02],[r+.108,-.085,.02]],0)
  return cut(.003,join(.012,
    pressed(sector(r+.0515,r+.066,.335),{k:2,low:-.036,high:.036,r:.0045,draft:0}),
    pressed(sector(r+.054,r+.08,.04,.27),{k:2,low:-.036,high:.036,r:.0055,draft:0}),
    twin(2,pressed(rib,{k:2,low:.017,high:.033,r:.005,draft:.02})),
    block([r+.093,0,0],[.019,.045,.034],.009)),
    pressed(sector(r+.04,r+.081,.5),{k:2,low:-.0115,high:.0115,r:.002,draft:0}))
}
function shoe(b,r,z,{x=0,y=0,behind=false,shade}={}){
  const turn=[0,behind?Math.PI:0,-.06],at=[x,y,z],put={at,turn}
  // The lining's face follows the tread's taper and the root of the flange, as a worn-in one does. It is made
  // of flats that touch the wheel's circle at their middles, so a pressed shoe never cuts into the wheel.
  const wide=.04285,flats=12,step=.367/flats,face=out=>(r+flare(out))/Math.cos(step/2)
  const ring=[[r+.043,-wide],[r+.043,wide],[face(wide)+.003,wide],...[.0398,.028,0,-.028,-.0375,-.0398].map(l=>[face(l),l]),[face(-wide)+.003,-wide]]
  for(const sweep of [[-.375,-.008],[.008,.375]])turned(b,0x373432,ring,{...put,flip:z<0!==behind,around:flats,sweep,cut:0x373432})
  slab(b,0x5b5148,arc(r+.043,r+.05,-.385,.385),.082,{bevel:.001,...put})
  poured(b,castGrey,brakeHead(r),[[r*.93,-.2,-.045],[r+.118,.2,.045]],{cell:.007,...put,shade})
  slab(b,0x7d7464,round([[r+.052,.2],[r+.062,.205],[r+.078,-.02],[r+.066,-.19],[r+.056,-.19],[r+.066,0]],.01),.02,{bevel:.002,...put})
}
/** A truss brake beam with its two shoes, and the strut that a truck lever pushes on. */
export function brakeBeam(gauge,r,lean=1){
  const shade=(x,y,z)=>.4+.6*ramp(Math.abs(z),.4,.85),b=batch({plain:true,shade}),c=gauge/2+.037,x=r+.106
  for(const s of sides){
    shoe(b,r,s*c,{shade})
    // The ends slide in guides on the inside of the sideframes.
    slab(b,castGrey,box(.055,.022,.004),.12,{at:[x+.012,-.03,s*(c+.1)],bevel:.003})
    bent(b,rusty,.0155,[[x+.004,-.03,s*(c-.02)],[x+.04,-.03,s*.5],[x+.112,-.03,s*.045]],{steps:5})
  }
  slab(b,rusty,round([[-.022,.035],[.022,.035],[.022,.026],[-.008,.022],[-.008,-.022],[.022,-.026],[.022,-.035],[-.022,-.035]],.003,2),c*2,{at:[x+.006,-.03,0],bevel:.002})
  strut(b,x-.01,lean)
  return b.finish()
}

/* ---------- Three-piece freight truck ---------- */
const JOURNAL=1.0033
function freightSide(span,r){
  const b=batch(under(.95)),a=span/2,z=JOURNAL,at=[0,0,z]
  // The casting: a deep compression member over the bolster, a tension member below, jaws over the bearings.
  const outline=round(mirror([[0,.84],[.3,.84,.09],[.6,.775,.1],[a-.03,.75,.06],[a+.15,.742,.06],[a+.205,.67,.05],[a+.2,.44,.025],[a+.152,.4,.012],
    [a+.147,.565,.012],[a+.13,.617,.012],[a-.13,.617,.012],[a-.147,.565,.012],[a-.152,.4,.012],[a-.2,.41,.03],[.6,.33,.1],[.41,.175,.1],[0,.158]]),0,3)
  const window_=round([[.237,.742,.045],[.237,.262,.03],[-.237,.262,.03],[-.237,.742,.045]],0,3)
  const side=round([[.35,.742,.05],[.35,.262,.06],[.46,.292,.06],[.655,.44,.06],[.69,.6,.06],[.65,.7,.06]],0,3)
  const frame=frameField(outline,[window_,side,side.map(([x,y])=>[-x,y])],z,{web:.055,lip:.17,rim:.034,also:[
    // The pedestals over the bearings are solid, and the spring seat is a shelf on three gussets.
    twin(0,block([a,.675,z],[.15,.05,.083],.012)),
    // The top member is a closed box with a flat face.
    pressed([[-a-.1,.9],[a+.1,.9],[a+.1,.68],[.62,.7],[.35,.735],[-.35,.735],[-.62,.7],[-a-.1,.68]],{k:2,low:z-.085,high:z+.085,r:.012,draft:0}),
    block([0,.246,z],[.25,.018,.22],.01),
    ...[-.16,0,.16].map(x=>block([x,.205,z],[.011,.05,.16],.006))]})
  poured(b,castGrey,frame,[[-a-.21,.15,z-.225],[a+.21,.845,z+.225]],{cell:.0125,mat:scaled,error:.0006,...dim(.95)})
  for(const s of sides){
    // Wear plates on the columns, and the seat that carries the springs.
    slab(b,0x8a8274,box(.008,.3,.002),.15,{at:[s*.233,.565,z],bevel:.001})
    slab(b,castGrey,round([[s*.36,.735],[s*.43,.72],[s*.44,.6],[s*.36,.56]],.02,2),.012,{at:[0,0,z+.034],bevel:.003})
    slab(b,castGrey,box(.075,.05,.012),.1,{at:[s*.5,.42,z-.12],bevel:.005})
  }
  // The foundry's pattern number and date stand proud of the top member.
  figures(b,castGrey,"33417",{at:[-.235,.768],field:frame,within:[z+.04,z+.12]})
  figures(b,castGrey,"9 11",{at:[.09,.768],field:frame,within:[z+.04,z+.12]})
  for(const s of sides){
    const x=s*a
    // The bearing's outer race stands still. The adapter rides on it under a rubber pad.
    turned(b,0x4a453f,[[.09,-.098],[.119,-.098],[.1262,-.091],[.1262,-.03],[.1238,-.026],[.1238,.026],[.1262,.03],[.1262,.091],[.119,.098],[.09,.098]],{at:[x,r,z],around:40})
    for(const e of sides)turned(b,black,[[.088,0],[.113,0],[.113,.006],[.088,.008]],{at:[x,r,z+e*.098],flip:e<0,around:36})
    const cap=Array.from({length:13},(_,i)=>{const q=.2+(Math.PI-.4)*i/12;return [.1272*Math.cos(q),.1272*Math.sin(q)]})
    slab(b,0x6a5a4a,moved([[.138,.02],[.142,.12],[.122,.145],[-.122,.145],[-.142,.12],[-.138,.02],...cap.reverse()],x,r),.176,{at,bevel:.003})
    slab(b,black,box(.236,.011,.002),.17,{at:[x,r+.1515,z],bevel:.002})
  }
  // Nine D5 springs, 5 1/2 inches across, with smaller ones inside those you can see.
  for(const [j,dz] of [[0,.145],[1,0],[2,-.145]])for(const i of [-1,0,1]){
    const seat=[i*.152,.275,z+dz]
    coil(b,springSteel,{at:seat,mean:.058,bar:.0238,high:.203,turns:5.1,ring:6,per:j?10:16})
    if(!j)coil(b,0x443f3a,{at:seat,mean:.034,bar:.0155,high:.203,turns:8,ring:5,per:10,hand:-1})
  }
  // Friction wedges: the springs push them up between the bolster's sloping pockets and the columns.
  for(const s of sides)for(const dz of [-.062,.062])
    slab(b,0x6e6252,round([[s*.229,.7],[s*.229,.492],[s*.204,.482],[s*.147,.7]],.006,2),.095,{at:[0,0,z+dz],bevel:.003})
  return b.finish()
}
/** A value given at a few places along the beam, eased from each to the next. */
const eased=list=>z=>{
  const i=Math.max(1,list.findIndex(([at])=>z<at)),[[a,u],[c,v]]=z>=list.at(-1)[0]?[[0,0],list.at(-1)]:[list[i-1],list[i]]
  return u+(v-u)*ramp(z,a,c)
}
/** The bolster: a hollow beam, deep and low in the middle, its ends leaning in to leave room for the friction wedges. */
const BOLSTER=(()=>{
  const END=1.218,r=.014,top=eased([[.2,.628],[.5,.705],[.8,.705],[.88,.708]]),low=eased([[.2,.352],[.5,.41],[.8,.41],[.88,.479]])
  const narrow=eased([[.2,.168],[.5,.148],[.8,.148],[.88,.1415]]),wide=eased([[.2,.19],[.5,.185],[.8,.185],[.88,.2035]])
  const half=(y,z)=>{const l=low(z);return wide(z)+(narrow(z)-wide(z))*clamp((y-l)/(top(z)-l))}
  const body=p=>{
    const z=Math.abs(p[2]),u=(Math.abs(p[0])-half(p[1],z))*.98+r,v=Math.max(p[1]-top(z),low(z)-p[1])+r,w=z-END+r
    return Math.hypot(Math.max(u,0),Math.max(v,0),Math.max(w,0))+Math.min(Math.max(u,v,w),0)-r
  }
  // Two cores leave the ends open with a rib between, and another goes through from side to side.
  const mouth=twin(0,twin(2,pressed(round([[.014,.686],[.112,.686],[.164,.504],[.014,.504]],.018,3),{k:2,low:.86,high:1.3,r:.01,draft:0})))
  const tunnel=twin(2,block([0,.545,.635],[.4,.062,.085],.035))
  const field=cut(.01,join(.028,body,drum([0,0,0],.238,{low:.55,high:.654,r:.008}),twin(2,block([0,.7,.635],[.143,.017,.066],.01))),mouth,tunnel)
  const tone=(p,n,c)=>{
    // Little light gets far into either.
    if(mouth(p)<.004)c.multiplyScalar(.06+.94*Math.exp(-(END-Math.abs(p[2]))/.06))
    else if(tunnel(p)<.004)c.multiplyScalar(.1+.9*Math.exp(-Math.max(0,half(p[1],Math.abs(p[2]))-Math.abs(p[0]))/.05))
  }
  return {field,tone,box:[[-.245,.34,-END-.01],[.245,.73,END+.01]]}
})()
function freightMiddle(){
  const how=under(.8),b=batch(how)
  poured(b,0x665f55,BOLSTER.field,BOLSTER.box,{cell:.0125,error:.0006,tone:BOLSTER.tone,shade:how.shade})
  // The car turns on this bowl.
  turned(b,castGrey,[[.0,.0],[.222,0],[.222,.045],[.214,.05],[.188,.05],[.184,.044],[.184,.022],[.03,.022],[.03,.05],[0,.05]],{axis:"y",at:[0,.62,0],around:40})
  for(const s of sides){
    // Side bearings steady it.
    slab(b,castGrey,box(.27,.052,.01),.1,{at:[0,.733,s*.635],bevel:.005})
    slab(b,0x7c7466,box(.17,.024,.006),.074,{at:[0,.768,s*.635],bevel:.003})
    for(const x of [-.118,.118])bolt(b,[x,.758,s*.635],[0,1,0],.03)
  }
  return b.finish()
}

/* ---------- GE three-axle truck ---------- */
/** Springs stand this far ahead of and behind each axle, under the middle of the side frame. */
export const PRIMARY=.45,FRAME=1.042
/** Where the frame sits above the axle: seats on the box and in the frame, from the axle's centre. */
export const SPRING={low:-.15,high:.059}
/** The rubber mounts under the locomotive's weight, ahead of and behind the truck's middle. */
const MOUNT=1.03
/** One axle box and its bearing cover, and the wings its springs stand on, about the axle's centre. Its face is towards +Z. */
export function axleBox(b){
  const body=round(mirror([[0,.185],[.195,.185,.05],[.195,0,.09],[.335,-.18,.08],[.61,-.18,.015],[.61,-.224,.015],[.32,-.24,.1],[0,-.24]]),0,3)
  poured(b,castGrey,join(.016,
    pressed(body,{k:2,low:.925,high:1.155,r:.014,draft:.03,part:1.04}),
    drum([0,0,0],.163,{k:2,low:1.02,high:1.166,r:.008}),
    twin(0,block([.61,-.205,FRAME],[.03,.036,.064],.01))),
    [[-.66,-.26,.9],[.66,.2,1.18]],{cell:.0125,mat:scaled,error:.0006,...dim(1.2)})
  for(const s of sides){
    turned(b,castGrey,[[0,0],[.112,0],[.112,.016],[.06,.018],[.06,.05],[.05,.058],[0,.058]],{axis:"y",at:[s*PRIMARY,SPRING.low-.028,FRAME],around:28})
    turned(b,black,[[.056,0],[.11,0],[.112,.008],[.056,.011]],{axis:"y",at:[s*PRIMARY,SPRING.low-.012,FRAME],around:28})
    // Wear liners where the box slides in the frame's jaws.
    slab(b,0x8b8172,box(.012,.15,.002),.14,{at:[s*.2,.075,1.04],bevel:.002})
  }
  turned(b,0x443f39,[[0,0],[.158,0],[.158,.022],[.15,.032],[.126,.034],[.12,.05],[.098,.06],[.05,.064],[0,.064]],{at:[0,0,1.155],around:44})
  for(let i=0;i<8;i++)bolt(b,[.139*Math.cos((i+.5)*Math.PI/4),.139*Math.sin((i+.5)*Math.PI/4),1.187],[0,0,1],.03)
  // Wheel speed sensor and its cable.
  turned(b,0x25272a,[[0,0],[.03,0],[.03,.04],[.02,.052],[0,.052]],{at:[.0,0,1.219],around:20})
}
/** The pair of springs between one box and the frame, standing on the box. Their height is `SPRING.high-SPRING.low`. */
export function boxSprings(b,color=springSteel){
  for(const s of sides)coil(b,color,{at:[s*PRIMARY,0,FRAME],mean:.078,bar:.034,high:SPRING.high-SPRING.low,turns:2,hand:s,ring:8,per:20})
}
/** One end of a damper: an eye with a rubber bush in it, on a pin that reaches out of the bracket behind. */
function eye(b,x,y,z){
  turned(b,castGrey,[[.0235,-.021],[.034,-.021],[.037,-.018],[.037,.018],[.034,.021],[.0235,.021]],{at:[x,y,z],around:28})
  turned(b,black,[[.0125,-.024],[.0235,-.019],[.0235,.019],[.0125,.024]],{at:[x,y,z],around:24})
  turned(b,0x8b8579,[[0,-.05],[.0125,-.05],[.0125,.026],[.024,.026],[.024,.03],[.012,.03],[.012,.052],[.0105,.054],[0,.054]],{at:[x,y,z],around:20,mat:bare})
  bolt(b,[x,y,z+.03],[0,0,1],.034)
}
/** The outer axles' dampers stand in front of the brake's rod: how far out, and the height of each eye above the axle. */
export const DAMPER={z:1.36,low:.12,high:.525}
/** The damper's body, which goes with the axle, and its rod, which goes with the frame. */
export function damperBody(b){
  const {z,low}=DAMPER
  // A bracket on top of the axle box reaches out over the bearing's cover, and a pin through its boss carries the eye.
  poured(b,castGrey,join(.014,block([0,.176,1.14],[.085,.018,.05],.008),
    twin(0,bar([.055,.18,1.17],[.012,low+.012,1.28],.02,.022)),drum([0,low,0],.037,{k:2,low:z-.112,high:z-.03,r:.006})),
    [[-.1,low-.05,1.08],[.1,.21,z-.015]],{cell:.0075,...dim(1.2)})
  for(const s of sides)bolt(b,[s*.066,.194,1.125],[0,1,0],.026)
  eye(b,0,low,z)
  turned(b,0x33363a,[[0,-.005],[.036,-.005],[.046,.008],[.046,.2],[.04,.212],[.024,.214]],{axis:"y",at:[0,low+.03,z],around:28})
  turned(b,0x9a9484,[[.047,0],[.0475,.012],[.047,.024]],{axis:"y",at:[0,low+.12,z],around:28})
}
export function damperRod(b){
  const {z,low,high}=DAMPER,long=high-low-.16
  turned(b,0xc3c1b8,[[0,0],[.0135,0],[.0135,long],[0,long]],{axis:"y",at:[0,low+.15,z],around:18,mat:bare})
  turned(b,0x33363a,[[.03,0],[.057,0],[.057,.142],[.046,.156],[.03,.156]],{axis:"y",at:[0,high-.18,z],around:28})
  poured(b,castGrey,join(.014,block([0,high+.004,1.215],[.055,.03,.085],.012),block([0,high+.004,1.158],[.11,.032,.014],.008),
    drum([0,high,0],.037,{k:2,low:z-.112,high:z-.03,r:.006})),
    [[-.13,high-.05,1.12],[.13,high+.055,z-.015]],{cell:.0075,...dim(1.2)})
  for(const s of sides)bolt(b,[s*.085,high+.004,1.172],[0,0,1],.028)
  eye(b,0,high,z)
}
/**
 * The locomotive truck's side frame, for axles `span` apart from end to end: a closed casting, deep over the middle
 * axle and stepped down either side for the rubber mounts. The end that `long` points to runs on past its axle, to
 * hold the beam under the last motor's nose.
 */
export function locoFrame(span,long){
  const p=span/2,z=FRAME,arch=x=>[[x+.222,.625,.02],[x+.222,.82,.05],[x-.222,.82,.05],[x-.222,.625,.02]]
  const half=s=>[[.42,1.11,.06],[.62,.955,.1],[p-.52,.955,.1],[p-.4,1.09,.06],[p+.46,1.09,.08],
    ...(s===long?[[p+.62,.97,.1],[p+1.2,.95,.05],[p+1.2,.625,.04]]:[[p+.62,.97,.05],[p+.63,.66,.05],[p+.57,.625,.03]]),
    ...arch(p),[.222,.625,.02],[.222,.82,.05]]
  const outline=round([[0,1.11],...half(1),[0,.82],...half(-1).reverse().map(([x,...y])=>[-x,...y])],0,3)
  const hole=s=>pressed(round([[s+.045,.845],[s+.045,.715],[s-.045,.715],[s-.045,.845]],.044,4),{k:2,low:z-.4,high:z+.4,r:.008,draft:0})
  return cut(.012,join(.024,
    pressed(outline,{k:2,low:z-.105,high:z+.105,r:.02,draft:.015,part:z}),
    block([0,.985,z],[.4,.1,.122],.02),
    // Pads over the springs, seats for the rubber mounts, and a boss under each brake lever's pivot.
    ...[-p,0,p].flatMap(x=>sides.map(s=>drum([x+s*PRIMARY,0,z],.112,{k:1,low:.614,high:.66,r:.008}))),
    ...sides.map(s=>drum([s*MOUNT,0,z-.02],.135,{k:1,low:.92,high:.963,r:.008})),
    ...sides.map(s=>drum([s*(p-LEVER),0,PIVOT],.046,{k:1,low:.93,high:.978,r:.006}))),
    ...sides.map(hole))
}

/* ---------- The locomotive's brakes ---------- */
/** The outline of a flat bar through `joints`, `half` as wide either side at each, with round ends. */
function strap(joints,half){
  const n=joints.length-1,left=[],right=[]
  joints.forEach(([x,y],i)=>{
    const a=joints[Math.max(0,i-1)],c=joints[Math.min(n,i+1)],l=Math.hypot(c[0]-a[0],c[1]-a[1]),u=(c[0]-a[0])/l,v=(c[1]-a[1])/l
    const h=half[i],on=i===0?-h:i===n?h:0
    left.push([x+u*on-v*h,y+v*on+u*h,on?h:.06])
    right.push([x+u*on+v*h,y+v*on-u*h,on?h:.06])
  })
  return round([...left,...right.reverse()],0,4)
}
/** A pin through a joint of the levers, `reach` either side of the wheel's line. */
function pin(b,[x,y],reach){
  turned(b,0x7f7564,[[0,-reach-.012],[.023,-reach-.012],[.023,-reach],[.0145,-reach],[.0145,reach],[.021,reach],[.021,reach+.004],[.0125,reach+.004],[.0125,reach+.018],[0,reach+.018]],{at:[x,y,WHEEL],around:18})
}
/** An upright lever: two bars either side of the shoe's head, pinned at the top, at the head and at the foot. */
function upright(b,joints,out){
  for(const s of sides)slab(b,castGrey,strap(joints,[.026,.036,.028]),.016,{at:[0,0,WHEEL+s*.043],bevel:.003})
  pin(b,joints[0],.052)
  pin(b,joints[1],out)
  pin(b,joints[2],.052)
}
const CYLINDER=[[0,0],[.085,0],[.108,.012],[.115,.03],[.115,.2],[.133,.203],[.133,.226],[.112,.234],[.078,.262],[.07,.326],[.05,.334],[.05,.345],[.024,.345]]
/**
 * The brake at the end of the side frame that `s` points to, in the places `linkage` works out: cylinder, rod, flat
 * lever, upright lever and shoe. With `two` it works the middle wheel's shoe as well.
 */
function brakes(b,p,r,s,two){
  const l=linkage(r,{between:two?p:null}),on=([i,y])=>[s*(p-i),y],z=FRAME,flip=s>0,X={axis:"x",flip}
  const along=(i,y=HIGH,out=ROD)=>[s*(p-i),y,out]
  // The cylinder is bolted to the frame past the axle, and its rod reaches back over it.
  turned(b,0x3a3d40,CYLINDER,{...X,at:along(-.45),around:40})
  for(let i=0;i<8;i++)bolt(b,[s*(p+.247),HIGH+.124*Math.cos((i+.5)*Math.PI/4),ROD+.124*Math.sin((i+.5)*Math.PI/4)],[s,0,0],.018)
  slab(b,castGrey,box(.2,.19,.02),.034,{at:along(-.35,1,z+.118),bevel:.005})
  for(const x of sides)for(const y of sides)bolt(b,along(-.35+x*.082,1+y*.077,z+.135),[0,0,1],.024)
  const reach=(ROD-PIVOT)*Math.cos(Math.asin(l.travel/(ROD-PIVOT))),fork=[LEVER-l.travel,PIVOT+reach],nose=[LEVER+l.travel,PIVOT-reach]
  turned(b,0xc3c1b8,[[0,0],[.022,0],[.022,.078],[0,.078]],{...X,at:along(-.108),around:20,mat:bare})
  turned(b,castGrey,[[.0,0],[.015,0],[.015,fork[0]-.075],[.027,fork[0]-.07],[.027,fork[0]-.032],[0,fork[0]-.032]],{...X,at:along(-.032),around:18})
  const flatwise={turn:[Math.PI/2,0,0],bevel:.002}
  for(const y of sides)slab(b,castGrey,strap([on(fork),on([fork[0]-.09,ROD])],[.028,.026]),.011,{at:[0,HIGH+y*.0215,0],...flatwise})
  turned(b,0x7f7564,[[0,-.036],[.02,-.036],[.02,-.028],[.0125,-.028],[.0125,.028],[.019,.028],[.019,.032],[.011,.032],[.011,.042],[0,.042]],{axis:"y",at:along(...[fork[0],HIGH,fork[1]]),around:16})
  // The flat lever turns on a stud in the frame, and its nose bears on a roller at the top of the upright one.
  const bars=strap([on(fork),on([LEVER,PIVOT]),on(nose)],[.028,.044,NOSE]),mid=s*(p-LEVER)
  poured(b,castGrey,join(.008,pressed(bars,{k:1,low:HIGH-.014,high:HIGH+.014,r:.005,draft:0}),drum([mid,0,PIVOT],.043,{k:1,low:.981,high:1.04,r:.005})),
    [[mid-.09,.975,WHEEL-.04],[mid+.09,1.046,ROD+.04]],{cell:.0075,...dim(1.2)})
  bolt(b,[mid,1.04,PIVOT],[0,1,0],.052)
  const roll=[[.0,-.032],[ROLLER,-.032],[ROLLER,.032],[0,.032]]
  turned(b,0x8b8579,roll,{at:[...on(l.top),WHEEL],around:24,mat:bare})
  upright(b,[l.top,l.pin,l.foot].map(on),.074)
  shoe(b,r,WHEEL,{x:s*(p-l.pin[0]+l.home[0]),y:r+l.pin[1]-l.home[1],behind:s>0})
  // Two links hang the shoe's head from a bracket on the inside of the frame.
  const [hx,hy]=on(l.hanger)
  for(const k of sides)slab(b,castGrey,strap([on(l.hanger),on(l.pin)],[.023,.023]),.012,{at:[0,0,WHEEL+k*.066],bevel:.002})
  pin(b,[hx,hy],.074)
  const inside={cell:.0085,...dim(1.2)}
  poured(b,castGrey,join(.014,drum([hx,hy,0],.03,{k:2,low:WHEEL+.076,high:.95,r:.005}),block([hx,hy-.025,.944],[.058,.062,.014],.006),bar([hx,hy-.07,.935],[hx,hy-.02,.86],.013)),
    [[hx-.07,hy-.1,WHEEL+.07],[hx+.07,hy+.05,.965]],inside)
  // The strut, with a sleeve that takes up wear.
  const ends=[l.strut.from,l.strut.to].map(on),part=t=>ends[0].map((v,k)=>v+t*(ends[1][k]-v)),way={at:[0,0,WHEEL]}
  slab(b,castGrey,strap(ends,[.024,.024]),.024,{...way,bevel:.002})
  slab(b,0x5b5148,strap([part(.3),part(.74)],[.034,.034]),.046,{...way,bevel:.004})
  for(const t of [.36,.52,.68])for(const k of sides)bolt(b,[...part(t),WHEEL+k*.023],[0,0,k],.022)
  if(!two){pin(b,ends[1],.052);return}
  // At this end the strut runs on to the middle wheel's lever, which hangs from the frame by its top.
  const m=l.second,by=([i,y])=>[s*i,y]
  upright(b,[m.top,m.pin,m.foot].map(by),.052)
  shoe(b,r,WHEEL,{x:s*(m.pin[0]-l.home[0]),y:r+m.pin[1]-l.home[1],behind:s<0})
  const [tx,ty]=by(m.top),bx=tx+s*.115
  poured(b,castGrey,join(.014,drum([tx,ty,0],.03,{k:2,low:WHEEL-.032,high:WHEEL+.032,r:.004}),bar([tx,ty,WHEEL],[bx,ty-.095,WHEEL],.026),
    bar([bx,ty-.095,WHEEL],[bx,ty-.125,.94],.027,.034),block([bx,ty-.14,.944],[.058,.064,.014],.006)),
    [[Math.min(tx,bx)-.07,ty-.22,WHEEL-.045],[Math.max(tx,bx)+.07,ty+.045,.965]],inside)
}
/** One side of the truck, its long end towards `long`. */
function locoSide(span,r,long){
  const b=batch(under(1.2)),p=span/2,z=FRAME,end=s=>p+(s===long?1.2:.63)+.012
  poured(b,painted,locoFrame(span,long),[[-end(-1),.6,z-.17],[end(1),1.125,z+.135]],{cell:.0145,mat:cast,error:.0007,...dim(1.2)})
  for(const x of [-p,0,p])for(const s of sides){
    turned(b,castGrey,[[.05,-.02],[.118,-.02],[.118,.004],[.05,.004]],{axis:"y",at:[x+s*PRIMARY,r+SPRING.high+.014,z],around:28})
    slab(b,0x8b8172,box(.01,.16,.002),.15,{at:[x+s*.217,.722,z],bevel:.002})
  }
  // Rubber and steel sandwiches carry the locomotive on the frame.
  for(const s of sides)for(let i=0;i<10;i++){
    turned(b,black,[[0,0],[.128,0],[.132,.008],[.128,.016],[0,.016]],{axis:"y",at:[s*MOUNT,.961+i*.022,z-.02],around:32})
    turned(b,0x77705f,[[0,.016],[.138,.016],[.138,.022],[0,.022]],{axis:"y",at:[s*MOUNT,.961+i*.022,z-.02],around:32})
  }
  // Plugs where the casting's core was held.
  for(const s of sides)for(const x of [-.075,.075])turned(b,painted,[[.021,-.01],[.021,.004],[.017,.008],[0,.008]],{at:[s*1.13+x,.8,z+.105],around:20})
  for(const s of sides)brakes(b,p,r,s,s===long)
  // One air pipe feeds both cylinders, and a hose joins it to the locomotive.
  const pipe=s=>[[-.44,1.01,1.28],[-.47,1.01,1.28],[-.492,1.018,1.278],[-.502,1.04,1.27],[-.503,1.1,1.235],[-.494,1.135,1.215],[-.465,1.15,1.204],[-.4,1.152,1.196],[-.1,1.151,1.187],[.35,1.15,1.185],[.8,1.15,1.185]].map(([i,y,w])=>[s*(p-i),y,w])
  bent(b,0x6f6353,.0125,[...pipe(-1),[0,1.155,1.185],...pipe(1).reverse()],{steps:5})
  for(const x of [-p+.16,-.3,.3,p-.16])slab(b,castGrey,box(.03,.13,.006),.012,{at:[x,1.1,Math.abs(x)<1?1.169:1.153],bevel:.002})
  bent(b,black,.0135,[[long*1.3,1.15,1.185],[long*1.34,1.19,1.175],[long*1.33,1.25,1.12],[long*1.25,1.31,1.02]])
  // Sand is blown down to the rail ahead of the outer wheels, for whichever way the engine runs.
  for(const s of sides){
    const x=s*(p+r)
    bent(b,black,.02,[[s*2.5,1.12,.9],[s*2.6,.8,.84],[x+s*.13,.42,.762],[x+s*.02,.2,.7545]],{steps:7})
    bent(b,0x8b8375,.0155,[[x+s*.03,.22,.7545],[x-s*.02,.12,.7545],[x-s*.075,.062,.7545]],{steps:4})
    slab(b,castGrey,round([[s*2.5,.94],[s*2.56,.94],[x+s*.12,.36],[x+s*.06,.36]],.01,2),.012,{at:[0,0,.905],bevel:.002})
  }
  return b.finish()
}
/**
 * What joins the locomotive truck's sides, with the long end towards -X. Each motor's nose rides between two rubber
 * pads in a jaw that hangs from a hollow cross member. A bolster lies on the four rubber mounts and carries the
 * locomotive's pivot.
 */
function locoMiddle(span,r){
  const how=under(1.1),b=batch(how),p=span/2,more={cell:.0135,mat:cast,error:.0007,shade:how.shade}
  const [,nose,pad]=PADS
  // The jaw for the motor whose axle is at `x`: a back plate, and a lip over and under the pads.
  const jaw=x=>[block([x-.905,r+.005,nose],[.045,.15,.105],.014),
    ...sides.map(s=>block([x-.82,r+s*(pad+.036),nose],[.1,.02,.1],.01))]
  const opening=round([[.745,-.12],[.745,.12],[.855,.12],[.855,-.12]],.05,4)
  for(const x of [p,0,-p]){
    const at=x-1.05,holes=[-.56,.2,.56].map(z=>pressed(opening.map(([y,u])=>[y,z+u]),{k:0,low:at-.3,high:at+.3,r:.008,draft:0}))
    // The short strut of each side's brake is pinned to the first of them.
    const lug=x===p?sides.flatMap(k=>sides.map(s=>pressed(strap([[p-ANCHOR[0],ANCHOR[1]],[p-ANCHOR[0],.66]],[.032,.05]),{k:2,low:k*WHEEL+s*.041-.009,high:k*WHEEL+s*.041+.009,r:.005,draft:0}))):[]
    poured(b,painted,cut(.012,join(.03,block([at,.8,0],[.12,.145,.985],.03),twin(2,block([at,.8,.945],[.14,.15,.045],.02)),
      block([x-.93,.74,nose],[.07,.08,.105],.02),...jaw(x),...lug),...holes),
      [[at-.17,x===p?.23:.38,-1],[x-.7,.965,1]],more)
  }
  poured(b,painted,join(.03,block([.03,1.232,0],[.2,.046,1.02],.02),twin(2,block([0,1.232,1.01],[1.05,.048,.075],.02)),
    twin(0,twin(2,drum([MOUNT,0,FRAME-.02],.145,{k:1,low:1.18,high:1.225,r:.01}))),drum([.03,0,0],.24,{k:1,low:1.18,high:1.284,r:.01})),[[-1.2,1.165,-1.18],[1.2,1.3,1.18]],more)
  return b.finish()
}
/** A rubber sleeve `long` by `wide` standing on `at`, folded like a concertina: `folds` folds, each `pitch` high. */
function folded(b,color,[x,y,z],long,wide,folds,pitch){
  const rings=[],flat=[]
  for(let i=0;i<=folds;i++)for(const [up,out] of i<folds?[[0,0],[.12,.002],[.42,.026],[.58,.026],[.88,.002]]:[[0,0]])
    rings.push(round(mirror([[0,wide/2+out],[long/2+out,wide/2+out,.05+out],[long/2+out,-wide/2-out,.05+out],[0,-wide/2-out]]),0,4).map(([u,v])=>[x+u,y+(i+up)*pitch,z+v]))
  for(let i=1;i<rings.length;i++)rings[i].forEach((d,k)=>{
    const m=(k+1)%rings[i].length,a=rings[i-1][k],c=rings[i-1][m],e=rings[i][m]
    flat.push(...a,...c,...e,...a,...e,...d)
  })
  // Whichever way the outline runs, the skin faces outwards.
  const [a,c,e]=[0,3,6].map(k=>new T.Vector3(...flat.slice(k,k+3))),n=c.clone().sub(a).cross(e.sub(a))
  if(n.x*(a.x-x)+n.z*(a.z-z)<0)for(let i=0;i<flat.length;i+=9)for(let k=0;k<3;k++)[flat[i+3+k],flat[i+6+k]]=[flat[i+6+k],flat[i+3+k]]
  solid(b,color,flat,{limit:.6})
}
/** The motor on one axle, with its gears cased in, about the axle's centre. */
function hungMotor(r){
  const b=batch({plain:true,shade:(x,y,z)=>under(1.1).shade(x,y+r,z)})
  motor(b,0,0)
  gearCase(b,0,0)
  // Cooling air comes down through a bellows; the three cables loop to the car body.
  slab(b,0x35383a,box(.35,.43,.035),.03,{at:[-.44,.3,-.12],turn:[Math.PI/2,0,0],bevel:.005})
  folded(b,black,[-.44,.312,-.12],.31,.39,5,.043)
  slab(b,0x35383a,box(.35,.43,.035),.016,{at:[-.44,.534,-.12],turn:[Math.PI/2,0,0],bevel:.004})
  for(const z of [-.44,-.38,-.32])bent(b,black,.022,[[-.6,.13,z],[-.74,.16,z],[-.8,.33,z-.02],[-.72,.55,z-.03]])
  return b.finish()
}

/* ---------- Putting them together ---------- */
/** A mesh's side of the truck: 1 right, -1 left, 0 between. */
const tag=(root,side)=>{root.children.forEach(o=>{o.side=side});return root}
/** Adds a pair of trucks to `g`: `g.trucks`, each with its `wheels` and the meshes of its `frame`. */
export function trucks(g,engine,loco,spacing,inspectionSpan){
  const r=loco?engine.wheel_m/2:freight.radius
  const span=inspectionSpan??(loco?engine.truck_base_m:freight.pitch)
  g.trucks=sides.map(sign=>{
    const truck=new T.Group(),name=(loco?"loco":"freight")+"-"+span
    // The locomotive's trucks both have their long end, and their motors' noses, towards the middle of the engine.
    // A freight truck looks the same turned end for end, so one casting serves both sides.
    for(const side of sides){
      const half=tag(loco?kit(name+"-side"+-sign*side,()=>locoSide(span,r,-sign*side)):kit(name+"-side",()=>freightSide(span,r)),side)
      if(side<0)half.rotation.y=Math.PI
      truck.add(half)
    }
    const middle=tag(kit(name+"-middle",()=>loco?locoMiddle(span,r):freightMiddle()),0)
    if(loco&&sign<0)middle.rotation.y=Math.PI
    truck.add(middle)
    if(!loco){
      truck.rigging=truckRigging(kit,span/2,-sign)
      truck.add(truck.rigging.group,tag(kit("rig-anchor"+sign,()=>{const b=batch(under(.8));anchor(b,-sign);return b.finish()}),0))
    }
    truck.position.x=sign*spacing/2
    truck.center=truck.position.x
    truck.wheels=(loco?[-span/2,0,span/2]:[-span/2,span/2]).map(x=>{
      const wheel=kit("axle"+loco,()=>wheelset(engine.gauge_m,r,loco))
      wheel.position.set(x,r,0)
      wheel.radius=r
      // The truck scene graph is tail first. The dynamics trace starts
      // with axle 1 behind the pilot and counts back through each unit.
      if(loco){
        wheel.axle=(sign===1?0:3)+1-Math.sign(x)
        wheel.motor=tag(kit("hung-motor",()=>hungMotor(r)),0)
        wheel.motor.position.set(x,r,0)
        // Which way the motor lies from its axle: 1 when it's behind it.
        wheel.facing=sign
        if(sign<0)wheel.motor.rotation.y=Math.PI
        wheel.motor.children.forEach(o=>{o.drives=wheel})
        truck.add(wheel.motor)
        // The boxes rise and fall with their axle, and the springs above them give.
        wheel.boxes=sides.map(side=>{
          const hold=new T.Group()
          hold.position.set(x,r,0)
          if(side<0)hold.rotation.y=Math.PI
          // Only the outer axles have dampers.
          const outer=x!==0
          hold.box=tag(kit("axle-box"+outer,()=>{const b=batch(under(1.2));axleBox(b);if(outer)damperBody(b);return b.finish()}),side)
          hold.coils=tag(kit("box-springs",()=>{const b=batch(under(1.2));boxSprings(b);return b.finish()}),side)
          hold.settle=down=>{
            hold.box.position.y=-down
            hold.coils.position.y=SPRING.low-down
            hold.coils.scale.y=(SPRING.high-SPRING.low+down)/(SPRING.high-SPRING.low)
          }
          hold.settle(0)
          hold.add(hold.box,hold.coils)
          if(outer)hold.add(hold.rod=tag(kit("box-rod",()=>{const b=batch(under(1.2));damperRod(b);return b.finish()}),side))
          truck.add(hold)
          return hold
        })
      }else{
        wheel.freightAxle=(sign===1?0:2)+(x>0?0:1)
        const shoe=kit("shoe"+(x>0),()=>brakeBeam(engine.gauge_m,r,x>0?-1:1))
        // Local +X points from the wheel to the bolster. Keep the
        // brake beam on the truck, independent of wheel rotation.
        if(x>0)shoe.rotation.y=Math.PI
        wheel.shoe=shoe
        wheel.setStroke=stroke=>{
          const gap=shoeGap(stroke)
          shoe.position.set(x-Math.sign(x)*gap,r,0)
          if(x>0)truck.rigging.setGap(gap)
        }
        wheel.setStroke(0)
        truck.add(shoe)
      }
      truck.add(wheel)
      return wheel
    })
    truck.frame=[]
    truck.traverse(o=>{if(o.side!==undefined)truck.frame.push(o)})
    g.add(truck)
    return truck
  })
}
