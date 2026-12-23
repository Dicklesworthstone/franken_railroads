// The tread brakes on one side of a GE three-axle truck, worked out from their joints. No drawing in here.
//
// An air cylinder stands at each end of the side frame. Its rod turns a flat lever that lies across the top of the
// frame, and the lever's inner end pushes the top of an upright lever towards the wheel. The upright lever carries
// the shoe at its middle, and a strut holds its foot. At one end of the truck that strut is pinned to the frame.
// At the other it runs on to the foot of a second upright lever, which hangs from the frame by its top and carries
// the middle wheel's shoe. So two cylinders work three shoes, and equal levers give each shoe the same push.
//
// The arrangement follows photographs of GE trucks. The lengths are fitted to this model, not taken from drawings.
//
// Metres. Each wheel's joints are [towards the middle of the pair of wheels from the axle, up from the rail].

/** The wheels' running line, and the line of the cylinders outside the frame. */
export const WHEEL=.7545,ROD=1.28
/** The flat lever's pivot is halfway between its two pins, so it reverses the rod's push without changing it. */
export const PIVOT=(WHEEL+ROD)/2
/** How far a shoe stands off the tread when the brake is released. */
export const CLEAR=.006
/** How high the flat lever and the rod lie, and how thick the roller is that the lever's nose bears on. */
export const HIGH=1.01,ROLLER=.032,NOSE=.02
/** A shoe's head is pinned this far outside the tread, and hangs this many radians below the axle. */
export const HEAD={out:.097,tilt:.06}
// With the shoes pressed home: the upright lever's top and foot, and the pin the shoe's head hangs from.
const TOP=[.595,HIGH],FOOT=[.69,.25],HANGER=[.72,.9]
/** Where the short strut is pinned to the frame, and where the flat lever's pins and pivot line up with the brake on. */
export const ANCHOR=[1.1,.28],LEVER=TOP[0]+ROLLER+NOSE

const far=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1]),angle=(a,b)=>Math.atan2(b[1]-a[1],b[0]-a[0])
const turned=(from,length,a)=>[from[0]+length*Math.cos(a),from[1]+length*Math.sin(a)]
/** Where circles round `a` and `b` meet, on the left going from `a` to `b` when `side` is 1. */
function meet(a,ra,b,rb,side){
  const d=far(a,b),along=(ra*ra-rb*rb+d*d)/(2*d),off=Math.sqrt(ra*ra-along*along)*side,u=[(b[0]-a[0])/d,(b[1]-a[1])/d]
  return [a[0]+u[0]*along-u[1]*off,a[1]+u[1]*along+u[0]*off]
}

/**
 * The joints when the shoe of the wheel under the cylinder is `near` metres off its tread. `between` is how far
 * apart the axles are when the cylinder also works the middle wheel, whose shoe is then `middle` metres off.
 * `travel` is how far the rod still has to push out to press the shoes home.
 */
export function linkage(r,{near=CLEAR,middle=CLEAR,between=null}={}){
  const pin=[(r+HEAD.out)*Math.cos(HEAD.tilt),r-(r+HEAD.out)*Math.sin(HEAD.tilt)]
  const upper=far(TOP,pin),lower=far(pin,FOOT),bend=angle(pin,TOP)-angle(pin,FOOT)
  const across=([x,y])=>[between-x,y]
  let end=ANCHOR,held=ANCHOR,second=null
  if(between!==null){
    // The middle wheel's lever turns about its top.
    const x=pin[0]+middle,head=[x,TOP[1]-Math.sqrt(upper**2-(x-TOP[0])**2)],foot=turned(head,lower,angle(head,TOP)-bend)
    second={top:TOP,pin:head,foot}
    held=across(FOOT)
    end=across(foot)
  }
  const strut=far(FOOT,held),hang=far(HANGER,pin),x=pin[0]+near
  const head=[x,HANGER[1]-Math.sqrt(hang**2-(HANGER[0]-x)**2)]
  const foot=meet(head,lower,end,strut,-1),top=turned(head,upper,angle(head,foot)+bend)
  return {top,pin:head,foot,hanger:HANGER,strut:{from:foot,to:end,length:strut},second,home:pin,travel:top[0]-TOP[0]}
}
/**
 * How hard each shoe is pressed for each newton on the rod, from the work done: the rod's push times its travel is
 * the shoes' push times theirs. [Under the cylinder, middle wheel], or just the first.
 */
export function leverage(r,between=null){
  const h=1e-5,travel=o=>linkage(r,{near:0,middle:0,between,...o}).travel
  const push=k=>(travel({[k]:h})-travel({[k]:-h}))/(2*h)
  return between===null?[push("near")]:[push("near"),push("middle")]
}
