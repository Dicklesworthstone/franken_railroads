// The invented Shortline out of doors: the valley in vale.js with real track, plants, hills and sky on it. A
// view of it holds one station still at the scene's origin, with the rails along x at height 0, and the land
// goes by. Chainage is in metres from the west yard.
import * as T from "three"
import {daylight,footprint} from "./country.js"
import {lens} from "./flora.js"
import {REAL,country,haze,mountains} from "./land.js"
import {TIE,lay} from "./track.js"
import {SPARE,vale} from "./vale.js"

/** From yard to yard, in metres, and where the places on its branches are put, which the timetable doesn't say. */
export const LENGTH=26649.504
export const PLACES={1:0,2:LENGTH,3:6200,4:18900,5:12700}
/** Yards have a second track this far north of the first. */
export const SECOND=-7
/** Its own chainage is out of any train's way, so none is thought to stand on it. */
const ASIDE=60000,LOOSE=TIE*2e5

/**
 * Lights a scene and puts the land in it. `yards` are the ones that are built: {at, clear, siding, build}. `at` is
 * a chainage, and the rest goes by metres east of there: `clear` has the ground that nothing grows on, as [west,
 * east, north, south], and `siding` the ends of the second track. `build` makes what stands there, the first time
 * a view comes near. `redraw` is called when more of the land has come in.
 */
export function shortline({scene,gauge,retire,redraw,yards=[]}){
  let ground=null,moved=null
  const open=(async()=>{
    const land=vale(LENGTH,await mountains())
    if(ground===false)return
    ground=land
    route.path=land.path
  })()
  const route={path:null}
  const apart=(x,z)=>{
    let best=Infinity
    for(const y of yards){
      const u=x-(ground.path[0][1]+SPARE+y.at)
      for(const [west,east,north,south] of y.clear)best=Math.min(best,Math.hypot(Math.max(west-u,0,u-east),Math.max(north-z,0,z-south)))
    }
    return best
  }
  const hills=country({scene,gauge,retire,apart,around:open.then(()=>ground.around()),
    heights:{known:{has:key=>{const [i,j]=key.split(",").map(Number);return ground.squares(i,j)}},at:key=>ground.square(key)}})
  hills.awake=()=>redraw()
  const sun=new T.DirectionalLight(0xffffff,1),sky=new T.HemisphereLight(0xeaf6ff,0xd2b792,0)
  scene.add(sun,sky)
  const light=daylight(scene,sun,sky)
  scene.fog=haze()
  // The line is straight and level, so track is the same all along it. One length of it goes under the train where
  // the line's own isn't built yet: when a view opens, or when a replay runs faster than track can be laid.
  const loose=new T.Group()
  for(let x=-300;x<300;x+=200)lay(loose,{from:LOOSE+x,to:LOOSE+x+200,knots:[],at:c=>new T.Vector3(c-LOOSE,0,0),heading:()=>new T.Vector3(1,0,0),gauge})
  loose.traverse(o=>o.layers.set(REAL))
  scene.add(loose)
  const built=new Map()
  function put(y){
    const all=new T.Group(),[from,to]=y.siding
    for(let s=from;s<to;s+=200){
      const group=new T.Group(),end=Math.min(to,s+200)
      lay(group,{from:ASIDE+y.at+s,to:ASIDE+y.at+end,knots:[],at:c=>new T.Vector3(c-ASIDE-y.at,0,SECOND),heading:()=>new T.Vector3(1,0,0),gauge})
      all.add(group)
    }
    all.traverse(o=>o.layers.set(REAL))
    all.add(y.build())
    scene.add(all)
    built.set(y,all)
  }
  return {
    /** Holds chainage `s` at the origin, with a train standing from `tail` to `head`. */
    stand(s,tail,head){
      moved=[s,tail,head]
      // Its ties are where the line's own would be.
      loose.position.x=-((s+SPARE)%TIE)
      for(const y of yards){
        const near=Math.abs(y.at-s)<3000
        if(near&&!built.has(y))put(y)
        const all=built.get(y)
        if(!all)continue
        all.position.x=y.at-s
        all.visible=near
      }
    },
    /** Has to come before each picture. `eye` is moved out of the ground; `seen` is what it looks at. */
    prepare(eye,seen,zoom=1){
      hills.turn()
      lens.value=1/zoom
      // Lit the same way from the first picture on, or everything in it would have its shaders made twice.
      light("pass",seen,null,false,seen)
      if(!route.path||!moved)return
      const [s,tail,head]=moved
      hills.open(route)
      hills.stand(s+SPARE,Math.max(0,Math.min(tail,head)+SPARE),Math.max(tail,head)+SPARE)
      footprint(Math.min(tail,head)+SPARE,Math.max(tail,head)+SPARE)
      hills.show(true,true)
      loose.visible=!hills.laid(s+SPARE-90,s+SPARE+90)
      hills.keep(eye,seen,.35)
      hills.shade(false)
    },
    close(){
      ground??=false
      hills.leave()
    },
  }
}
