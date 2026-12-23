// An automatic coupler of the AAR Type E pattern, its air hose, and the end of the car it comes out of.
// The origin is the coupling line, where the two knuckles pull on each other: +X towards the other car, +Z on
// the hinge side. A coupled pair is one shape and the same shape turned half round, so everything here has to
// clear its own copy. Pin, knuckle, tail, lock and guard arm are laid out to do that with the solver's 12 mm
// of slack; they are drawn to the pattern's general sizes, not to the AAR's gauges. The knuckle's nose is
// 11 inches high with a flag hole through it, as US 6,129,227 describes the standard one.
import * as T from "three"
import {bar,block,both,cut,drum,join,plane,pressed,twin} from "./casting.js"
import {batch,ivory,sides} from "./forge.js"
import {bent,bolt,box,grow,poured,round,slab,turned} from "./solids.js"
import {bare} from "./running.js"

const rusty=0x5b4434,worn=0x66503f,dark=0x4b3f35,rod=0x7d7466,flat=[Math.PI/2,0,0]
/** Slack between a coupled pair, in metres: how far they close up before the noses bottom in the heads. */
export const SLACK=.012
/** How far behind the coupling line a shank turns: at its butt, in the draft gear's yoke. */
export const PIVOT=.8
/**
 * How far a coupler can swing to either side, in degrees: a car's by the AAR's specification (as US 6,148,733
 * quotes it), a locomotive's with alignment control (Railway Age, "Avoid locomotive jackknife derailments").
 */
export const SWING={car:13,engine:17}
const SHANK=.066,MOUTH=.425
/** Half the width of the opening a shank needs to swing that far, with 4 mm to spare. */
export const opening=degrees=>SHANK/Math.cos(degrees*Math.PI/180)+(PIVOT-MOUTH)*Math.tan(degrees*Math.PI/180)+.004
const PIN=[-.093,.122]
/** Seen from above, as [forward, towards the hinge side, corner radius]. */
export const PLAN={
  // The nose curls round to a face at x=0 that hooks behind the other nose. The tail runs back beside the lock.
  knuckle:[[.0005,-.036,.02],[0,0,.2],[.0005,.044,.02],[-.02,.075,.022],[-.062,.0765,.02],[-.11,.0745,.02],[-.15,.055,.03],[-.236,.012,.012],[-.262,.03,.012],
    [-.25,.085,.02],[-.16,.158,.03],[-.105,.176,.06],[-.03,.18,.2],[.041,.157,.2],[.0828,.1,.2],[.0929,.03,.2],[.088,-.03,.09],[.062,-.069,.026],[.018,-.066,.026]],
  // The head's front follows the other knuckle, a little more than the slack behind it, out to the guard arm's tip.
  head:[[-.106,.066,.012],[-.1065,.01,.05],[-.104,-.045,.05],[-.092,-.108,.05],[-.05,-.166,.05],[.012,-.192,.04],[.07,-.188,.01],[.094,-.2,.012],[.094,-.226,.014],
    [.035,-.258,.04],[-.06,-.25,.06],[-.16,-.2,.08],[-.27,-.105,.08],[-.38,-.068,.03],[-.38,.068,.03],[-.3,.084,.05],[-.245,.14,.05],[-.18,.172,.03],[-.166,.1,.02]],
  // Ears above and below hold the pin.
  ear:[[-.052,.16,.03],[-.04,.118,.03],[-.062,.08,.02],[-.106,.06,.02],[-.2,.06,.03],[-.26,.08,.04],[-.24,.15,.05],[-.15,.176,.04],[-.085,.178,.03]]
}
const outlines=Object.fromEntries(Object.entries(PLAN).map(([k,points])=>[k,round(points,.01,4)]))
/** Half the knuckle's height, the head's, and the clear height between the ears. */
const NOSE=.1395,HEAD=.121,GAP=.114
/** Rounded rectangles strung along x, each [x, half height, half width, middle height, middle width], run into one body. */
const spine=(rows,r)=>p=>{
  const last=rows.length-1
  let i=0
  while(i<last-1&&p[0]<rows[i+1][0])i++
  const [a,b]=[rows[i],rows[i+1]],t=Math.max(0,Math.min(1,(p[0]-a[0])/(b[0]-a[0]))),f=t*t*(3-2*t),m=k=>a[k]+(b[k]-a[k])*f
  const u=Math.abs(p[1]-m(3))-m(1)+r,v=Math.abs(p[2]-m(4))-m(2)+r,w=Math.max(rows[last][0]-p[0],p[0]-rows[0][0])+r
  return Math.hypot(Math.max(u,0),Math.max(v,0),Math.max(w,0))+Math.min(Math.max(u,v,w),0)-r
}
/** Boxes that hold the two castings. */
export const BOUNDS={knuckle:[[-.27,-NOSE,-.075],[.096,NOSE,.182]],head:[[-.862,-.176,-.262],[.098,.176,.182]]}
/** The two castings, as distance fields in the coupler's own frame. */
export const FIELDS=(()=>{
  const between=plane(round(grow(PLAN.ear.map(([x,z])=>[x,z]),.012),.03,4))
  const knuckle=cut(.007,pressed(outlines.knuckle,{low:-NOSE,high:NOSE,r:.017,draft:0}),
    // The hub is lower than the nose, to fit between the ears.
    twin(1,pressed(between,{low:GAP-.004,high:.3,r:.004,draft:0})),
    twin(1,block([-.26,.3,.05],[.155,.2,.2],.004)),
    drum([.043,0,.062],.0175,{low:-.3,high:.3}),
    drum([PIN[0],0,PIN[1]],.0215,{low:-.3,high:.3}))
  const edge=plane(outlines.head),inner=(x,z)=>edge(x,z)+.03
  const head=cut(.008,
    join(.028,
      // A lip runs round the top and the bottom of the head. Its fillet stays inside the outline, clear of the other nose.
      both(.003,pressed(outlines.head,{low:-.3,high:.3,r:.003,draft:0}),join(.022,pressed(outlines.head,{low:-HEAD,high:HEAD,r:.016,draft:.05}),twin(1,cut(.006,pressed(outlines.head,{low:HEAD-.03,high:HEAD+.012,r:.012,draft:0}),pressed(inner,{low:HEAD-.05,high:HEAD+.1,r:.01,draft:0}))))),
      twin(1,pressed(outlines.ear,{low:GAP+.004,high:.162,r:.013,draft:.1,part:GAP})),
      twin(1,drum([PIN[0],0,PIN[1]],.05,{low:.13,high:.174,r:.008,draft:.12})),
      // The head narrows to the shank, with a horn on top that would strike the car's end before the shank could.
      spine([[-.2,.112,.12,0,-.01],[-.3,.1,.098,0,-.005],[-.4,.07,.086,0,0],[-.86,SHANK,.08,0,0]],.02),
      block([-.338,.1,0],[.024,.058,.066],.016)),
    // Pockets cored into the back of the guard arm leave ribs between them.
    ...[-.068,0,.068].map(y=>block([-.1,y,-.275],[.1,.022,.06],.012)),
    // The top is cored out over the lock, and the lifter comes up through the floor of the bottom.
    block([-.215,HEAD,-.03],[.062,.034,.03],.012),
    block([-.2,-HEAD,.005],[.045,.03,.034],.01),
    // A slot through the shank takes the draft key.
    block([-.7,0,0],[.075,.021,.3],.02),
    drum([PIN[0],0,PIN[1]],.0215,{low:-.3,high:.3}))
  return {knuckle,head}
})()

/** One coupler with its half of the air hose. */
export function coupler(){
  const b=batch(),shine=new T.Color(0x99907f),near=(v,a,c)=>{const t=Math.max(0,Math.min(1,(v-a)/(c-a)));return t*t*(3-2*t)}
  // Pulling and pushing keep the faces that bear on the other coupler bright.
  poured(b,rusty,FIELDS.knuckle,BOUNDS.knuckle,{tone:([x,y,z],n,c)=>{
    const pull=near(-n[0],.75,.97)*near(-Math.abs(x),-.012,-.003)*near(-Math.abs(z-.004),-.052,-.034),push=near(n[0],.35,.98)*near(x,.05,.09)*.7
    c.lerp(shine,Math.max(pull,push)*near(-Math.abs(y),-.128,-.1))
  },cell:.0095})
  poured(b,worn,FIELDS.head,BOUNDS.head,{cell:.0105,deep:.06})
  // The pin drops in from above and hangs by its head. A cotter keeps it there.
  turned(b,rod,[[0,-.215],[.0205,-.215],[.0205,.1745],[.036,.1745],[.036,.185],[.028,.193],[0,.193]],{axis:"y",at:[PIN[0],0,PIN[1]],around:24})
  bent(b,rod,.0032,[[PIN[0],-.203,PIN[1]-.032],[PIN[0],-.203,PIN[1]+.028],[PIN[0]+.012,-.214,PIN[1]+.034]],{ring:6,steps:2})
  // The lock's foot and the lifter that raises it, below the head.
  slab(b,dark,box(.062,.05,.008),.1,{at:[-.205,-.15,.01],turn:flat,bevel:.005})
  slab(b,rod,round([[-.23,-.2,.01],[-.18,-.2,.01],[-.17,-.262,.012],[-.196,-.292,.014],[-.226,-.262,.012]]),.022,{at:[0,0,.01],bevel:.004})
  turned(b,rod,[[0,-.03],[.0085,-.03],[.0085,.03],[0,.03]],{at:[-.198,-.27,.01],around:14})
  // Cast letters stand on the side of the shank's throat.
  for(let i=0;i<4;i++)slab(b,worn,box(.02,.034,.003),.006,{at:[-.45-.028*i,.0,.0845],bevel:.001})
  hose(b)
  return b.finish()
}
/**
 * A glad hand: a hollow palm that a hose or pipe opens into, with a gasket in its face. The guard on one side slides
 * under a ledge of the other's when the two are turned together, which presses their gaskets on each other. The face
 * is at `at` and looks along -z. `neck` is the pipe's end, `lug` the guard's outline and `r` the palm's radius.
 */
export function gladhand(b,color,{at:[x,y,z],r,neck,bore,lug}){
  const back=v=>z+r*v,edge=lug.map(([u,v])=>[u,v]),far=[...edge].sort((p,q)=>q[0]-p[0])[0],near=[...edge].sort((p,q)=>q[1]-p[1])[0]
  const field=cut(r*.1,join(r*.16,
    drum([x,y,0],r,{k:2,low:back(.035),high:back(.82),r:r*.2}),
    drum([x,y,0],r*.68,{k:2,low:back(.3),high:back(1.12),r:r*.24}),
    bar(neck,[x+(neck[0]-x)*.3,y+(neck[1]-y)*.3,back(.55)],bore,bore*1.2),
    // A rib carries the pull of the hose over the palm.
    bar([neck[0]+(x-neck[0])*.25,neck[1]+(y-neck[1])*.25,neck[2]+bore],[x,y,back(1.12)],r*.13),
    pressed(lug,{k:2,low:back(.15),high:back(.5),r:r*.09,draft:0}),
    // The guard's lip, turned up behind it.
    bar([near[0],near[1]-r*.14,back(.5)],[far[0]-r*.14,far[1],back(.5)],r*.15)),
    drum([x,y,0],r*.63,{k:2,low:back(-.2),high:back(.12),r:r*.02}))
  const ends=[neck,[x-r,y-r,z],[x+r,y+r,back(1.3)],...lug.map(([u,v])=>[u,v,z])]
  const box=[0,1].map(i=>[0,1,2].map(k=>Math[i?"max":"min"](...ends.map(e=>e[k]))+(i?1:-1)*bore*1.6))
  poured(b,color,field,box,{cell:r*.085,deep:r*.5,error:.0002})
  turned(b,0x24211f,[[r*.4,.0004],[r*.6,.0004],[r*.6,r*.11],[r*.4,r*.11]],{at:[x,y,z],flip:true,around:26})
}
/** Half of the brake pipe's hose. The two palms lock face to face under the coupling line. */
function hose(b){
  const z=.33,meet=[0,-.42,0]
  turned(b,rod,[[0,-.12],[.0235,-.12],[.0235,.02],[0,.02]],{axis:"x",at:[-.64,-.05,z],around:20})
  // Angle cock: the body, its key and the handle, which lies along the pipe when it is open.
  turned(b,worn,[[0,-.05],[.032,-.05],[.036,-.04],[.036,-.03],[.042,-.022],[.042,.028],[.036,.036],[.036,.046],[.03,.05],[0,.05]],{axis:"x",at:[-.572,-.05,z],around:26})
  turned(b,worn,[[0,0],[.026,0],[.026,.046],[.018,.054],[0,.054]],{axis:"y",at:[-.575,-.02,z],around:20})
  slab(b,0x8b2a1c,round([[-.592,z+.012],[-.45,z+.009],[-.44,z],[-.45,z-.009],[-.592,z-.012]],.006,3),.009,{at:[0,.04,0],turn:flat,bevel:.002})
  bent(b,worn,.0285,[[-.53,-.05,z],[-.498,-.056,z-.004],[-.476,-.082,z-.014],[-.462,-.115,z-.026]],{ring:14,steps:5})
  const run=[[-.464,-.108,z-.024],[-.438,-.185,z-.058],[-.385,-.29,z-.12],[-.3,-.378,z-.186],[-.196,-.424,z-.246],[-.105,-.432,z-.29]]
  bent(b,0x17181a,.0255,run,{ring:16,steps:8})
  for(const [p,q] of [[run[0],run[1]],[run.at(-1),run.at(-2)]]){
    const d=q.map((v,k)=>v-p[k]),l=Math.hypot(...d),along=t=>p.map((v,k)=>v+d[k]/l*t)
    // A clamp round the hose, drawn up by a bolt through its two ears. The hose's end closes on what is in it.
    const way=new T.Vector3(...d).normalize(),turn=new T.Euler().setFromQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0,0,1),way)).toArray().slice(0,3)
    const beside=(x,y,l)=>new T.Vector3(x,y,l).applyEuler(new T.Euler(...turn)).add(new T.Vector3(...p)).toArray()
    turned(b,rod,[[.0252,.012],[.029,.012],[.0298,.014],[.0298,.032],[.029,.034],[.0252,.034]],{at:p,turn,around:30})
    for(const k of sides)slab(b,rod,box(.02,.02,.004),.0045,{at:beside(.036,k*.0055,.023),turn:new T.Euler().setFromQuaternion(new T.Quaternion().setFromEuler(new T.Euler(...turn)).multiply(new T.Quaternion().setFromEuler(new T.Euler(Math.PI/2,0,0)))).toArray().slice(0,3),bevel:.001})
    bolt(b,beside(.038,.0078,.023),new T.Vector3(0,1,0).applyEuler(new T.Euler(...turn)).toArray(),.014)
    turned(b,0x17181a,[[.019,.003],[.024,0],[.0256,.002],[.0256,.006]],{at:p,turn,flip:false,around:26})
    if(p===run[0])bent(b,worn,.0215,[along(-.05),along(.004)],{ring:14,steps:1})
  }
  // The palm: a round chamber with a guard lug that slides under the other's.
  gladhand(b,worn,{at:[-.012,meet[1],0],r:.05,neck:[-.112,-.4315,.0445],bore:.0215,
    lug:round([[-.07,-.448,.012],[-.062,-.398,.02],[.04,-.374,.02],[.082,-.386,.012],[.08,-.41,.01],[.03,-.462,.03]])})
}

/**
 * Pulls a joined pair into one line between the two points they turn on, so that they bear squarely on each
 * other on a curve too. `a`'s rear coupler meets `b`'s front one. `closed` is how far each has moved up
 * beyond the pulling position.
 */
export function mate(a,b,closed=0,length=g=>g.length){
  const ends=[[a,-1,0],[b,1,1]],butts=ends.map(([g,s])=>new T.Vector3(s*(length(g)/2-PIVOT),.894,0).applyQuaternion(g.quaternion).add(g.position))
  const middle=butts[0].clone().lerp(butts[1],.5)
  ends.forEach(([g,sign,k],i)=>{
    const jaw=g.jaws[k],turn=g.quaternion.clone().invert(),along=middle.clone().sub(butts[i]).applyQuaternion(turn).normalize()
    jaw.position.copy(middle).sub(g.position).applyQuaternion(turn).addScaledVector(along,closed)
    // The one at the back already faces the other way. The shortest turn from there could roll it over.
    jaw.quaternion.setFromUnitVectors(new T.Vector3(sign,0,0),along)
    if(sign<0)jaw.rotateY(Math.PI)
  })
}

/** The end of the centre sill at `x`, whose outward side is `s`: a cast striker, and the iron the shank rests on. */
export function striker(b,x,s,swing=SWING.car){
  const at=k=>x-s*k,turn=[0,Math.PI/2,0],y=.894,w=opening(swing),W=w+.075
  // One casting: a plate against the sill, a bell that catches the coupler's horn, and gussets between them. Its
  // outlines are given as [up, across], and it looks along +x from the plane of the mouth.
  const outline=(low,high,half,r)=>plane(round([[low,-half,r],[high,-half,r],[high,half,r],[low,half,r]],0,3))
  poured(b,0x4a453f,cut(.014,join(.016,
    pressed(outline(-.2,.21,W,.04),{k:0,low:-.025,high:.018,r:.008,draft:0}),
    pressed(outline(-.156,.171,w+.046,.035),{k:0,low:-.02,high:.07,r:.012,draft:.12,part:-.02}),
    ...[-.085,.055].map(v=>twin(2,block([.026,v,w+.05],[.026,.009,.022],.004))),
    ...[-1,1].map(t=>block([.026,.185,t*w*.6],[.026,.02,.009],.004))),
    // The opening widens towards the coupler, so that a swinging shank never meets a sharp corner.
    pressed(outline(-.11,.125,w,.028),{k:0,low:-.3,high:.3,r:.002,draft:-.1,part:-.025})),
    [[-.045,-.225,-W-.02],[.09,.235,W+.02]],{cell:.0092,deep:.06,at:[at(MOUTH),y,0],turn:s<0?[0,Math.PI,0]:[0,0,0],shade:b.shade})
  // Behind it is the dark of the draft gear pocket.
  slab(b,0x0b0a09,box(2*w+.05,.3,.01),.01,{at:[at(.62),y,0],turn,bevel:0})
  slab(b,0x5f584e,box(2*w+.09,.034,.006),.12,{at:[at(.4),y-.128,0],turn,bevel:.005})
  slab(b,0x9b9384,box(2*w-.05,.01,.002),.1,{at:[at(.4),y-.107,0],turn,bevel:.001,mat:bare})
  for(const t of sides){
    for(const v of [-.15,-.015,.13])bolt(b,[at(MOUTH-.018),y+v,t*(W-.028)],[s,0,0],.034)
    bolt(b,[at(.4),y-.15,t*.12],[0,-1,0],.032)
  }
}
/** The lever a switchman lifts at the car's corner to raise the lock. `width` is the car's. */
export function cutLever(b,x,s,width,back=0){
  const at=k=>x-s*k,z=s*(width/2-.12),y=.894
  bent(b,rod,.0125,[[at(.2),y-.27,s*.012],[at(.2),y-.2,s*.03],[at(.32),y-.075,s*.21],[at(.345),y-.06,s*.32],...back?[[at(.35+back),y-.06,s*.43]]:[],[at(.35+back),y-.06,z-s*.09],[at(.34+back),y-.075,z],[at(.27+back),y-.23,z+s*.035],[at(.262+back),y-.28,z+s*.04]],{ring:10,steps:7})
  for(const k of [back?.46:.34,width/2-.26])slab(b,0x5f584e,round([[-.03,-.055],[-.03,.06],[.03,.06],[.03,-.055]],.018,3),.02,{at:[at(.36+back),y-.035,s*k],turn:[0,Math.PI/2,0],bevel:.003})
  b.box(ivory,at(.262+back),y-.262,z+s*.04,.028,.05,.028)
}
