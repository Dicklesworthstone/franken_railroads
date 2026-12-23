// Which plants stand where. Where each one stands is invented, but the kinds follow the pass: blue oak
// and gray pine on the wet side, sagebrush and rabbitbrush over the top, Joshua tree, juniper and
// creosote on the desert side (USFS ecological subsection M261Es; NRCS ecological site F018XE201CA).
// Nothing here draws, so a worker can plant the hills far off. Metres, east +X, up +Y, south +Z.
import {dice} from "./pile.js"
import {SUNS} from "./sky.js"

const clamp=(v,a,b)=>Math.max(a,Math.min(b,v))
export const smooth=(x,a,b)=>{const t=clamp((x-a)/(b-a),0,1);return t*t*(3-2*t)}
/** Which side of the pass a place is on, from 0 on the wet side to 1 in the desert. */
export const dryness=east=>smooth(east,12500,19500)
/** Plants per hectare at an elevation and dryness; `north` is how far the slope faces north, `fold` how sheltered it is. */
export function stocking(high,dry,north,fold){
  const band=(a,b,c,d)=>smooth(high,a,b)*(1-smooth(high,c,d)),wet=1-dry
  return {
    blueOak:wet*34*band(380,640,1180,1380)*(.55+.9*north),
    grayPine:wet*11*band(430,700,1230,1400)*(1.15-.5*north),
    liveOak:wet*12*band(480,720,1500,1800)*(.2+1.1*north+1.2*fold),
    juniper:wet*5*band(980,1120,1700,1900)+dry*17*band(960,1130,1700,1900),
    joshua:dry*21*band(700,860,1290,1420)*(1.1-.5*north),
    sage:wet*70*band(900,1060,1900,2200)+dry*70*band(1000,1160,1900,2200),
    rabbit:wet*34*band(820,980,1700,1900)+dry*60*band(700,860,1500,1700),
    creosote:dry*150*band(200,420,1010,1130),
  }
}
const SHRUBS=new Set(["sage","rabbit","creosote"])
/** Uneven ground: waves of `k` radians a metre that never line up. */
export const ripple=(x,z,k,s)=>Math.sin(x*k+1.7*Math.sin(z*k*.61+s))*Math.sin(z*k*1.13+1.3*Math.sin(x*k*.73+s*2))
/** Trees gather in stands with open ground between them. */
const standing=(x,z)=>clamp(.62+.75*ripple(x,z,.0137,1)+.45*ripple(x,z,.041,4),0,2.1)
/** What stands in one place: plants per hectare of each kind, before the shrubs are thinned away from the track. */
function growing(x,z,high,n){
  const stand=standing(x,z),steep=1-n[1],faces=clamp(-n[2]*2.4+.2,0,1)
  return {stand,steep,per:stocking(high,dryness(x+900*ripple(x,z,.002,3)),faces,clamp(.5-stand*.4,0,1))}
}
/** Trees thin out where it's steep. */
const hold=steep=>steep>.3?.35:1
/** Metres to the top of a middling tree of each kind; shrubs are about one. */
export const TALL={blueOak:10.5,grayPine:16.5,liveOak:10.2,juniper:3.7,joshua:6.1}
const TOWARD=[SUNS.day,SUNS.late].map(s=>s.map(v=>v/Math.hypot(...s)))
/** A shadow this many times as long as the tree is high is too faint and ragged to draw. */
export const FARTHEST=12
/**
 * Where a tree's shadow lies: how far sunlight that passes a quarter, half, three quarters and all of the way up
 * goes before it meets the ground, by the afternoon's sun and then the evening's, in heights of the tree. A
 * negative number says that the shadow isn't drawn from the last height to this one, because it goes too far or
 * jumps over a hollow. `value` gives the ground's height. Off its edge the ground goes on level; without it, the
 * way it leans at the tree.
 */
export function shadows(n,[x,y,z]=[0,0,0],tall=10,value){
  const laid=[]
  for(const [sx,sy,sz] of TOWARD){
    const flat=Math.hypot(sx,sz)
    let ground=y
    const under=t=>{
      const dx=-sx*t,dz=-sz*t,h=value?value(x+dx,z+dz):y-(n[0]*dx+n[2]*dz)/n[1]
      return Number.isFinite(h)?ground=h:ground
    }
    let t=0,was=0
    for(let k=1;k<=4;k++){
      const top=y+tall*k/4
      let lands=false
      // Light that passes higher up goes at least as far, so the search carries on from the last landing.
      for(let i=0;i<60&&t<=FARTHEST*tall;i++){
        const gap=top-sy*t-under(t)
        if(gap<.01*tall){lands=true;break}
        // As far as it can go without passing under ground that rises 35 degrees.
        t+=Math.max(.01*tall,gap/(sy+.7*flat))
      }
      if(!lands){
        for(;k<=4;k++)laid.push(-FARTHEST)
        break
      }
      let whole=true
      if(value)for(const f of [.3,.7]){
        const over=was+(t-was)*f,from=y+tall*(k-1)/4-sy*was,to=top-sy*t
        whole&&=from+(to-from)*f-under(over)<Math.max(.7,.07*tall)
      }
      laid.push((whole?1:-1)*Math.max(.001,t/tall))
      was=t
    }
  }
  return laid
}
/**
 * Plants a square of ground. `value` and `slope` give its height and which way it faces, `off` how far a
 * place is from the track and `clear` the same close to it. The dice are thrown afresh every ten metres, so
 * a place has the same plants whichever square it is planted in.
 */
export function plant({value,slope,west,north,width,off=()=>Infinity,clear=()=>Infinity,lift=0,brush=0}){
  const places=[],stones=[],cell=10
  for(let x=Math.floor(west/cell);x<(west+width)/cell;x++)for(let z=Math.floor(north/cell);z<(north+width)/cell;z++){
    const r=dice(Math.imul(x,15031097)^Math.imul(z,7797983)),X=(x+.5)*cell,Z=(z+.5)*cell,y=value(X,Z)
    if(!Number.isFinite(y))continue
    const n=slope(X,Z),thin=brush?1-smooth(off(X,Z),brush*.45,brush):0
    const {stand,steep,per}=growing(X,Z,y+lift,n)
    for(const kind in per){
      const shrub=SHRUBS.has(kind)
      let count=per[kind]*cell*cell/1e4*(shrub?(.75+.5*stand)*thin:stand)*hold(steep)
      while(count>0){
        if(r()>=count--)continue
        const u=(x+r())*cell,v=(z+r())*cell,h=value(u,v)
        if(!Number.isFinite(h)||clear(u,v)<(shrub?5.5:kind==="juniper"?9:12))continue
        places.push({kind,which:Math.floor(r()*12),x:u,y:h-(shrub?.03:.12),z:v,scale:(shrub?.6:.72)+(shrub?.75:.5)*r(),turn:r()*6.283,tone:.84+.32*r(),phase:r(),slope:n})
      }
    }
    if(r()<.03+steep*1.5){
      const many=1+Math.floor(r()**2*4)
      for(let i=0;i<many;i++){
        const u=(x+r())*cell,v=(z+r())*cell,h=value(u,v),size=.18+r()**4*(1.1+3*steep)
        if(Number.isFinite(h)&&clear(u,v)>6+size)stones.push([u,h,v,size,r()*6.283,r()-.5])
      }
    }
  }
  return {places,stones}
}
/** Metres across a middling crown, and its colour in strong light, for woods too far off to tell the trees apart. */
const CROWNS={blueOak:[8.6,.062,.068,.03],grayPine:[7,.07,.08,.045],liveOak:[8.6,.036,.05,.026],juniper:[4.6,.045,.056,.032],joshua:[4,.075,.08,.045]}
/** The share of the ground that crowns cover there, and their colour. */
export function cover(x,z,high,n){
  const {stand,steep,per}=growing(x,z,high,n),out=[0,0,0]
  let share=0
  for(const [kind,[wide,...colour]] of Object.entries(CROWNS)){
    const s=per[kind]*stand*hold(steep)*Math.PI/4*wide*wide/1e4
    share+=s
    colour.forEach((c,k)=>out[k]+=c*s)
  }
  // Crowns that stand over each other don't cover the ground twice.
  return [1-Math.exp(-share),...out.map(c=>share?c/share:0)]
}
