// The Shortline's valley. The railroad is invented, so the land is as well: a level floor of washed-down soil
// with its rails at one height from end to end. The hills around it have real shapes, which are those of the
// USGS survey of the mountains around Tehachapi, moved here and half buried in the floor.
// Nothing here draws. Metres, east +X, up +Y, south +Z.
import {ripple,smooth} from "./planting.js"

/** The floor's height above the sea, and the rails' above it, as earthworks have them on level ground. */
const LEVEL=430
export const RAIL=LEVEL+.81
/** Where the line's west end is, and how much more track there is beyond both of its ends. */
const WEST=-30000
export const SPARE=2500
/** What lies around the line, and which part of the survey it is taken from. */
const AROUND=12000,FROM=[18000,-20000],LOW=760

/** `length` is the line's, from yard to yard, and `survey` holds the mountains' heights. */
export function vale(length,survey){
  const start=WEST-SPARE,end=WEST+length+SPARE
  const surveyed=(p,q)=>{
    const i=Math.max(0,Math.min(survey.wide-1,p)),j=Math.max(0,Math.min(survey.high-1,q))
    return survey.heights[j*survey.wide+i]
  }
  // A smooth surface through the survey's heights, which are a hundred metres apart.
  const bend=(a,b,c,d,t)=>b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
  const mountain=(x,z)=>{
    const u=(x+FROM[0]-survey.west)/survey.step,v=(z+FROM[1]-survey.north)/survey.step,i=Math.floor(u),j=Math.floor(v),a=u-i,b=v-j
    const row=k=>bend(surveyed(i-1,j+k),surveyed(i,j+k),surveyed(i+1,j+k),surveyed(i+2,j+k),a)
    return bend(row(-1),row(0),row(1),row(2),b)
  }
  function height(x,z){
    const beside=Math.abs(z),beyond=Math.max(0,start-x,x-end)
    if(beside<70&&!beyond)return LEVEL
    const out=Math.max(smooth(beside*(1+.4*ripple(x,z,.0009,2)+.25*ripple(x,z,.0031,4)),240,2700),smooth(beyond,1500,8000))
    // What is lower than the floor is under it. The hills come out of the soil without an edge.
    const rock=(mountain(x,z)-LOW)*out-80*(1-out)
    const bare=rock>200?rock:16*Math.log1p(Math.exp(rock/16))
    const folds=(1.6*ripple(x,z,.021,5)+.55*ripple(x,z,.067,1))*smooth(bare,1,40)
    return LEVEL+(bare+folds)*smooth(Math.max(beside,beyond),70,260)
  }
  return {
    height,
    path:Array.from({length:Math.ceil((end-start)/400)+1},(_,k)=>{const s=Math.min(end-start,k*400);return [s,start+s,0,RAIL]}),
    /** One square kilometre, with a row more on every side. */
    square(key){
      const [i,j]=key.split(",").map(Number),out=new Float32Array(103*103)
      for(let y=-1,k=0;y<=101;y++)for(let x=-1;x<=101;x++,k++)out[k]=height(i*1000+x*10,j*1000+y*10)
      return out
    },
    /** Whether there is such a square kilometre. */
    squares:(i,j)=>i>=(start-4000)/1000&&i<=(end+3000)/1000&&j>=-4&&j<4,
    /** The same land as far as it goes, in the survey's own spacing. */
    around(){
      const step=100,west=Math.floor((start-AROUND)/1000)*1000,north=-AROUND
      const wide=Math.ceil((end+AROUND-west)/step)+1,high=2*AROUND/step+1,heights=new Int16Array(wide*high)
      for(let y=0,k=0;y<high;y++)for(let x=0;x<wide;x++,k++)heights[k]=Math.round(height(west+x*step,north+y*step))
      return {west,north,step,wide,high,heights}
    },
  }
}
