// The land the simulator's trains run through, which is the one on the website's stage: earthworks, tunnels,
// track and woods from web/src/stage, on the survey tiles embedded in this page.
import * as T from "three"
import tunnels from "../../web/data/stage/tunnels.json"
import far from "../../web/data/stage/far.bin"
import {haze} from "../../web/src/stage/haze.ts"
import {REAL} from "../../web/src/stage/look.ts"
import {clothe,grove,unpack} from "../../web/src/stage/relief.ts"
import {World} from "../../web/src/stage/world.ts"
import {lawn} from "./strewn.js"
import {leave,turn} from "./turns.js"
export {REAL,haze}

/** Ground is built this far out from the train, in metres. Beyond it is the coarser survey of the mountains. */
const REACH=1100
/** Reads heights out of the page: `at` gives a tile and the row of heights beyond each of its edges. */
function survey({tiles,size,step}){
  const n=size/step,read=new Map()
  const tile=key=>{
    if(!read.has(key)){
      const text=tiles[key]
      let heights=null
      if(text){
        const bytes=Uint8Array.from(atob(text),c=>c.charCodeAt(0)),values=new DataView(bytes.buffer)
        if(bytes.length!==2*(n+1)**2)throw Error("Incomplete DEM tile")
        heights=Float32Array.from({length:(n+1)**2},(_,k)=>{const dm=values.getInt16(2*k,true);return dm===-32768?NaN:dm/10})
      }
      read.set(key,heights)
    }
    return read.get(key)
  }
  return {known:new Set(Object.keys(tiles)),at(key){
    const [i,j]=key.split(",").map(Number),out=new Float32Array((n+3)**2)
    for(let y=-1,k=0;y<=n+1;y++)for(let x=-1;x<=n+1;x++,k++){
      const a=x<0?-1:x>n?1:0,b=y<0?-1:y>n?1:0,h=tile((i+a)+","+(j+b))
      out[k]=h?h[(y-b*n)*(n+1)+x-a*n]:NaN
    }
    return out
  }}
}
/** The same from one square of heights in decimetres around the middle, for a page that holds only the loop. */
function square({n,step,dm}){
  const size=1000,wide=size/step,half=(n-1)/2,known=new Set(),span=Math.ceil(half*step/size)
  for(let i=-span;i<span;i++)for(let j=-span;j<span;j++)known.add(i+","+j)
  return {known,at(key){
    const [i,j]=key.split(",").map(Number),out=new Float32Array((wide+3)**2)
    for(let y=-1,k=0;y<=wide+1;y++)for(let x=-1;x<=wide+1;x++,k++){
      const u=i*wide+x+half,v=j*wide+y+half
      out[k]=u<0||v<0||u>=n||v>=n?NaN:dm[v*n+u]/10
    }
    return out
  }}
}

/** Tunnels are where the corridor's survey has them. Other routes over the same ground go by their portals' places. */
function bores(line,path){
  const place=s=>{
    const k=Math.max(1,line.findIndex(p=>p[0]>=s)),a=line[k-1],b=line[k],f=(s-a[0])/(b[0]-a[0])
    return [a[1]+(b[1]-a[1])*f,a[2]+(b[2]-a[2])*f]
  }
  const station=([x,z])=>{
    let best=Infinity,found=0
    for(let i=1;i<path.length;i++){
      const [s,a,b]=path[i-1],[t,c,d]=path[i],u=c-a,v=d-b,l=u*u+v*v
      if(!l)continue
      const f=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/l)),off=Math.hypot(x-a-f*u,z-b-f*v)
      if(off<best){best=off;found=s+(t-s)*f}
    }
    return best<12?found:null
  }
  return tunnels.flatMap(({number,...t})=>{
    const ends=[t.from,t.to].map(s=>station(place(s)))
    return ends.includes(null)?[]:[{number,from:Math.min(...ends),to:Math.max(...ends)}]
  }).sort((a,b)=>a.from-b.from)
}
/** The mountains around Tehachapi as they were surveyed. */
export const mountains=()=>unpack(far)
/** The land of the Mojave line. `source` is the corridor with its tiles, or null for a page without one, and `loop` the Tehachapi Loop's own route. */
export function land({source,loop,...page}){
  return country({...page,heights:source?survey(source.terrain):square(loop),around:mountains(),bores:path=>source?bores(source.route.path,path):[]})
}
/**
 * Ground, track and plants in a scene. `heights` has the squares there are in `known` and gives one with `at`,
 * `around` is coming with what lies beyond them, and `bores` finds a route's tunnels. Nothing grows where `apart`
 * is small. `retire` gets what the renderer may still be using.
 */
export function country({scene,heights,around:beyond,bores=()=>[],apart,gauge,retire}){
  let world=null,route=null,bald=false,mountain=null,lost=false,asked=null,around=null,dipped=null,filled=false,raised=false
  turn(scene)
  lawn.value=75
  beyond.then(clothe).then(v=>{mountain=v;awake()},e=>{lost=true;console.warn(e);awake()})
  let awake=()=>{}
  // Goes in before the land does. A renderer updates it first, and draws again while there is more to build.
  const builder=new T.Object3D()
  builder.isLOD=builder.autoUpdate=true
  builder.update=()=>{
    turn(scene)
    builder.more=false
    if(!world||!world.land.visible)return
    if(!raised)raise()
    // Until there's a whole picture, nobody is served by drawing the parts of it more often.
    const stop=performance.now()+(filled?24:180)
    do{
      // The ground and the track come before the woods in the distance.
      if(world.pump(Math.max(1,stop-performance.now())))continue
      if(!asked)break
      const {i,j,path}=asked
      asked=null
      world.wooded(grove(i,j,path,mountain))
    }while(performance.now()<stop)
    builder.more=world.waiting>0||asked!==null||!mountain&&!lost
    filled||=!builder.more
  }
  scene.add(builder)
  function raise(){
    raised=mountain!==null
    if(raised)world.surround(mountain,1,what=>{asked=what})
  }
  function close(){
    world?.clear()
    world=route=asked=around=dipped=null
    filled=false
  }
  /** Asks for ground and track again once either end of the train has gone far enough. */
  function want(tail,head){
    if(around&&Math.abs(tail-around[0])<=120&&Math.abs(head-around[1])<=120)return
    around=[tail,head]
    world.need(tail,head,REACH)
  }
  const pose=s=>world.at(s).sub(world.base)
  return {
    set awake(f){awake=f},
    /** Whether positions along this route come from here. */
    has:r=>world!==null&&route===r,
    at:pose,
    heading:s=>world.heading(s),
    /** Where a place in the survey's own metres is in the scene. */
    local:(x,y,z)=>new T.Vector3(x,y,z).sub(world.base),
    /** Opens a route, if it isn't the one that's open. */
    open(next){
      if(route===next)return
      close()
      const path=next.path.map(p=>p.slice(0,4))
      turn(scene)
      world=new World(scene,{path,end:path.at(-1)[0]},gauge,heights.at,heights.known,bores(path),{spikes:true,spend:retire,apart},bald)
      route=next
      raised=false
    },
    /**
     * Keeps ground and track around a train from station `tail` to `head`, and the scene's origin near it. Gives
     * back how far the origin moved. `dip` is the shape of the rails where a trial of the springs has one.
     */
    follow(tail,head,dip=null,origin=0){
      const before=world.base.clone(),moved=world.settle(world.at(head))
      const key=JSON.stringify([origin,dip])
      if(key!==dipped){
        world.setDip(origin,dip)
        dipped=key
        around=null
      }
      want(Math.max(0,tail),head)
      return moved?world.base.clone().sub(before):null
    },
    /** Holds the scene's origin at a station while the land goes by, and keeps ground and track there and from `tail` to `head`. */
    stand(s,tail,head){
      world.stand(world.at(s))
      // A view of a place may have its train kilometres away.
      if(s<tail-REACH||s>head+REACH)want(s,s)
      else want(Math.min(s,tail),Math.max(s,head))
    },
    /** Whether there is track from station `from` to `to` yet. */
    laid:(from,to)=>world?.laid(from,to)??false,
    /** Bare ground as surveyed, or the railroad's with everything on it. */
    strip(on){
      if(on===bald)return
      bald=on
      if(!world)return
      // The scene's origin stays where it is, and so does what the camera looks at.
      const now=route,base=world.base.clone()
      close()
      this.open(now)
      world.stand(base)
    },
    show(on,earth){
      if(!world)return
      world.land.visible=on
      world.earth.visible=earth
    },
    /** Takes the camera around hills and through tunnels. Gives back how much of the daylight reaches what it sees. */
    keep:(eye,seen,room)=>world.keep(eye,seen,room)[0],
    shade:late=>world?.shade(late),
    /** Has to come before anything else that a scene sets for its next picture. */
    turn:()=>turn(scene),
    close,
    leave(){close();leave(scene)},
  }
}
