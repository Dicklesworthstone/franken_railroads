// The ground beside the train: trees and shrubs by the rules in planting.js, grass, and loose rocks.
// Heights come from the caller. Metres, east +X, up +Y, south +Z.
import * as T from "three"
import {dice,forest} from "./flora.js"
import {plant,ripple} from "./planting.js"
import {bareness,dryness,smooth} from "./soil.js"
import {grass,rocks} from "./strewn.js"

const clamp=T.MathUtils.clamp
// Never infer track clearance from a bilinear blend of the 10 m DEM
// vertices. A line can pass directly through the middle of a grid cell.
function exclusion(path,step,side,west,north,most){
  const cells=new Map(),col=x=>Math.floor((x-west)/step),row=z=>Math.floor((z-north)/step)
  for(let n=1;n<path.length;n++){
    const [,x,z]=path[n-1],[,u,v]=path[n],dx=u-x,dz=v-z,len=dx*dx+dz*dz
    for(let j=Math.max(0,row(Math.min(z,v)-most));j<=Math.min(side-2,row(Math.max(z,v)+most));j++)
      for(let i=Math.max(0,col(Math.min(x,u)-most));i<=Math.min(side-2,col(Math.max(x,u)+most));i++){
        const key=i+j*side
        if(!cells.has(key))cells.set(key,[])
        cells.get(key).push([x,z,dx,dz,len])
      }
  }
  /** Metres from the nearest track, or `most` when it's farther than that. */
  return (x,z)=>{
    let best=most*most
    for(const [a,b,dx,dz,len] of cells.get(col(x)+row(z)*side)??[]){
      const t=len?clamp(((x-a)*dx+(z-b)*dz)/len,0,1):0
      best=Math.min(best,(x-a-t*dx)**2+(z-b-t*dz)**2)
    }
    return Math.sqrt(best)
  }
}
/**
 * Plants a height field. `path` holds [station, east, south, …] rows to keep clear of. `lift` is added
 * to the heights for choosing species, for callers whose heights don't start at sea level. Shrubs stand
 * within `brush` metres of the track, and grass within 45. `ground` gives the height beside the track, where
 * it's finer than the field, and `apart` how far a place is from anything else that nothing grows on.
 * @param {{lift?:number,brush?:number,ground?:(x:number,z:number)=>number,apart?:(x:number,z:number)=>number}} options
 */
export function meadow(parent,height,distance,step,side,west,north,path,{lift=0,brush=160,ground,apart}={}){
  const width=(side-1)*step,most=36,track=exclusion(path,step,side,west,north,most)
  const clear=apart?(x,z)=>Math.min(track(x,z),apart(x,z)):track
  const coarse=(x,z)=>{
    const u=(x-west)/step,v=(z-north)/step,i=Math.floor(u),j=Math.floor(v)
    if(i<0||i>=side-1||j<0||j>=side-1)return NaN
    const k=i+j*side,a=u-i,b=v-j
    return a+b<1?(1-a-b)*height[k]+a*height[k+1]+b*height[k+side]:
      (a+b-1)*height[k+1+side]+(1-a)*height[k+side]+(1-b)*height[k+1]
  }
  const value=ground?(x,z)=>clear(x,z)<most?ground(x,z):coarse(x,z):coarse
  const slope=(x,z)=>{
    const y=value(x,z),a=(value(x+3,z)-y)/3,b=(value(x,z+3)-y)/3,l=Math.hypot(a||0,1,b||0)
    return [-(a||0)/l,1/l,-(b||0)/l]
  }
  const off=(x,z)=>{
    let best=brush*brush
    for(let k=0;k<path.length;k+=3)best=Math.min(best,(path[k][1]-x)**2+(path[k][2]-z)**2)
    return Math.sqrt(best)
  }
  const {places,stones}=plant({value,slope,west,north,width,off,clear,lift,brush})
  // Grass is only drawn beside the railway, where the camera comes down to it.
  const cells=[]
  if(path.length>1)for(let j=0;j<side-1;j++)for(let i=0;i<side-1;i++){
    const k=i+j*side
    if(distance[k]<45&&Number.isFinite(height[k]))cells.push([west+i*step,north+j*step,height[k]])
  }
  grass(parent,cells,step,([a,b])=>{
    const r=dice(Math.imul(a,1412471)^Math.imul(b,541379)),dry=dryness(a),rows=[],up=slope(a+step/2,b+step/2)[1]
    for(let n=(330-215*dry)*step*step/100;n>0;n--){
      const x=a+r()*step,z=b+r()*step,near=clear(x,z),luck=r()
      // Weeds are sprayed near the ballast, and thin out into the field. Bare soil has a few.
      if(near<4.6||luck>smooth(near,4.4,8)*(1.06-.93*bareness(x,z,up)))continue
      const y=value(x,z),rank=clamp(.5+.6*ripple(x,z,.17,2),0,1),wide=.32+.4*r()
      if(Number.isFinite(y))rows.push([x,y-.01,z,wide,(.26+.34*rank+.2*r())*(1-.3*dry),r()*6.283,.72+.5*r()])
    }
    return rows
  })
  const trees=forest(parent,places,ground??value)
  rocks(parent,stones)
  return trees
}
