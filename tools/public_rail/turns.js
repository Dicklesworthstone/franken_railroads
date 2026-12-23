// The shaders of the ground, the plants and the track read values that a page has once: where the hills are,
// the sun's direction, which stations the train covers. A page with several scenes gives each its own set,
// put back whenever that scene is about to be drawn.
import {lighting} from "./daylight.js"
import {lens,pictures} from "./flora.js"
import {distantLand,hills} from "./soil.js"
import {lawn} from "./strewn.js"
import {occupied} from "./track.js"

const values=[...Object.values(lighting),...Object.values(distantLand),...Object.values(pictures),hills.uHillBox,hills.uHillLate,occupied,lens,lawn]
const picture=hills.uHills.value
const blank=picture.image
const read=()=>({image:picture.image,rest:values.map(({value:v})=>v?.isVector2||v?.isVector3||v?.isVector4?v.toArray():v)})
const first=read()
function write({image,rest}){
  // The picture is the same object in every material, so what changes is what's in it.
  if(picture.image!==image){
    picture.dispose()
    picture.image=image
    picture.needsUpdate=true
  }
  values.forEach((o,i)=>{Array.isArray(rest[i])?o.value.fromArray(rest[i]):o.value=rest[i]})
}
let holder=null
const kept=new WeakMap()
/** Makes `scene` the one whose values the shaders have. It starts with none of its own. */
export function turn(scene){
  if(holder===scene)return
  if(holder)kept.set(holder,read())
  write(kept.get(scene)??{image:blank,rest:first.rest})
  holder=scene
}
/** Forgets a scene that is gone. */
export function leave(scene){
  kept.delete(scene)
  if(holder===scene)holder=null
}
