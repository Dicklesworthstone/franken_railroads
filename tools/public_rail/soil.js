// The ground itself: dry grass over soil, stony in the desert, bare rock where it's steep. Colours are
// chosen by eye for late summer. Metres, east +X, up +Y, south +Z.
import * as T from "three"
import {lighting} from "./daylight.js"
import {dice} from "./pile.js"
import {dryness,smooth} from "./planting.js"
export {dryness,smooth}

const clamp=T.MathUtils.clamp
const kept=new Set()
export const keep=m=>{kept.add(m);return m}
export const meadowMaterial=m=>kept.has(m)
export function disposeMeadow(){
  for(const m of kept)m.dispose()
  for(const t of [grain,relief])t.dispose()
}

/* ---------- Two pictures: straw lying on the ground, and gravelly soil ---------- */
const N=512
/** Light and dark across 2.5 m, averaging 1/2. */
function painted(draw){
  const el=document.createElement("canvas")
  el.width=el.height=N
  const c=el.getContext("2d",{willReadFrequently:true})
  // Whatever crosses an edge is drawn again on the far side, so the tile has no seam.
  draw(c,(x,y,r,put)=>{
    for(const dx of x<r?[0,N]:x>N-r?[0,-N]:[0])for(const dy of y<r?[0,N]:y>N-r?[0,-N]:[0])put(x+dx,y+dy)
  })
  const d=c.getImageData(0,0,N,N).data,out=new Float32Array(N*N)
  let mean=0
  for(let i=0;i<N*N;i++)mean+=out[i]=d[i*4]/255
  mean/=N*N
  return out.map(v=>clamp(v*.5/mean,0,1))
}
const thatch=painted((c,wrap)=>{
  const r=dice(77)
  c.fillStyle="#3c3c3c"
  c.fillRect(0,0,N,N)
  for(let i=0;i<7600;i++){
    const long=16+62*r()**1.5,a=r()*6.283,v=60+Math.floor(170*(i/7600)**.7*(.6+.5*r())),bend=(r()-.5)*.7,w=.6+1.1*r()
    wrap(r()*N,r()*N,80,(x,y)=>{
      c.strokeStyle=`rgb(${v},${v},${v})`
      c.lineWidth=w
      c.beginPath();c.moveTo(x,y)
      c.quadraticCurveTo(x+Math.cos(a)*long/2,y+Math.sin(a)*long/2,x+Math.cos(a+bend)*long,y+Math.sin(a+bend)*long)
      c.stroke()
    })
  }
})
const grit=painted((c,wrap)=>{
  const r=dice(1913)
  c.fillStyle="#7d7d7d"
  c.fillRect(0,0,N,N)
  for(let i=0;i<21000;i++){
    const v=92+Math.floor(84*r()),s=.7+1.6*r()
    c.fillStyle=`rgb(${v},${v},${v})`
    c.fillRect(r()*N,r()*N,s,s)
  }
  for(let i=0;i<1300;i++){
    const s=1.4+7*r()**4,v=98+80*r(),turn=r()*3
    wrap(r()*N,r()*N,12,(x,y)=>{
      c.fillStyle="rgba(40,40,40,.55)"
      c.beginPath();c.ellipse(x+s*.35,y+s*.35,s,s*.75,turn,0,7);c.fill()
      const g=c.createRadialGradient(x-s*.3,y-s*.3,0,x,y,s*1.1)
      g.addColorStop(0,`rgb(${v+50|0},${v+50|0},${v+50|0})`);g.addColorStop(1,`rgb(${v-22|0},${v-22|0},${v-22|0})`)
      c.fillStyle=g
      c.beginPath();c.ellipse(x,y,s,s*.75,turn,0,7);c.fill()
    })
  }
})
function pack(write){
  const bytes=new Uint8Array(N*N*4)
  for(let y=0;y<N;y++)for(let x=0;x<N;x++)bytes.set(write(x,y),4*(y*N+x))
  const t=new T.DataTexture(bytes,N,N)
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.generateMipmaps=true
  t.minFilter=T.LinearMipmapLinearFilter
  t.magFilter=T.LinearFilter
  t.anisotropy=8
  t.needsUpdate=true
  return t
}
const dip=(f,x,y,k)=>[(f[y*N+(x+N-1)%N]-f[y*N+(x+1)%N])*k,(f[(y+N-1)%N*N+x]-f[(y+1)%N*N+x])*k].map(v=>127.5*(1+clamp(v,-1,1)))
export const grain=pack((x,y)=>[255*thatch[y*N+x],255*grit[y*N+x],0,255])
export const relief=pack((x,y)=>[...dip(thatch,x,y,1.4),...dip(grit,x,y,1.9)])

/* ---------- Noise, the same in the shader and here ---------- */
export const NOISE=`
  float hash21(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
  float noise21(vec2 p){
    vec2 i=floor(p),f=fract(p),u=f*f*(3.-2.*f);
    return mix(mix(hash21(i),hash21(i+vec2(1,0)),u.x),mix(hash21(i+vec2(0,1)),hash21(i+vec2(1,1)),u.x),u.y);
  }`
const fract=x=>x-Math.floor(x)
function hash(x,y){
  let a=fract(x*.1031),b=fract(y*.1031),c=a
  const d=a*(b+33.33)+b*(c+33.33)+c*(a+33.33)
  a+=d;b+=d;c+=d
  return fract((a+b)*c)
}
export function noise(x,y){
  const i=Math.floor(x),j=Math.floor(y),f=x-i,g=y-j,u=f*f*(3-2*f),v=g*g*(3-2*g)
  return (hash(i,j)*(1-u)+hash(i+1,j)*u)*(1-v)+(hash(i,j+1)*(1-u)+hash(i+1,j+1)*u)*v
}
/** How much soil shows between the grass, from 0 to 1. The shader below says the same. */
export function bareness(x,z,up){
  const broad=noise(x/230,z/230)*.6+noise(x/71+7.3,z/71+7.3)*.4,mid=noise(x/19,z/19)*.55+noise(x/6.1+3.7,z/6.1+3.7)*.45
  const desert=smooth(x+3200*(broad-.5),12500,19500)
  return smooth(.12+.68*desert+(mid-.5)*.95+(broad-.5)*.5+(1-up)*1.7,.36,.66)
}

/* ---------- Materials ---------- */
/**
 * The distant land as pictures: its shape, and the woods on it. `made` says what each square kilometre has:
 * finer ground of its own (1), trees standing on it (a half) or neither. Trees stand within `reach` metres.
 */
/**
 * Hills in front of the sun: a picture with the afternoon's sunlight in blue and the evening's in alpha, where
 * it lies in the scene, and which of the two it is. Until there is one, the sun is out everywhere. Every
 * material shares these, so copies of them are the things themselves.
 */
const shared=o=>Object.assign(o,{clone:()=>o})
export const hills={uHills:{value:shared(new T.DataTexture(new Uint8Array(4).fill(255),1,1))},uHillBox:{value:shared(new T.Vector4())},uHillLate:{value:shared(new T.Vector2())}}
hills.uHills.value.needsUpdate=true
export const HILLS=`
  uniform sampler2D uHills;uniform vec4 uHillBox;uniform vec2 uHillLate;
  float hillSun(vec2 at){vec2 sun=texture2D(uHills,(at-uHillBox.xy)*uHillBox.zw).ba;return mix(sun.x,sun.y,uHillLate.x);}`
export const distantLand={shape:{value:null},woods:{value:null},box:{value:new T.Vector4()},made:{value:null},tiles:{value:new T.Vector4()},reach:{value:0}}
function soil(woods){
  const m=keep(new T.MeshStandardMaterial({roughness:1,side:woods?T.DoubleSide:T.FrontSide}))
  m.onBeforeCompile=s=>{
    Object.assign(s.uniforms,{uGrain:{value:grain},uRelief:{value:relief},uShape:distantLand.shape,uBox:distantLand.box,uMade:distantLand.made,uTiles:distantLand.tiles,uWoods:distantLand.woods,uReach:distantLand.reach,uSun:lighting.toward})
    s.vertexShader="attribute vec2 place;varying vec2 vPlace,vLocal;varying vec3 vUpward;varying float vHigh;\n"+s.vertexShader
      .replace("#include <begin_vertex>","#include <begin_vertex>\nvPlace=place;vLocal=position.xz;vHigh=position.y;vUpward=normal;"+(woods?`
        // The Earth curves away, a little less than it would if air didn't bend light.
        vec2 off=(modelMatrix*vec4(position,1.)).xz-cameraPosition.xz;
        transformed.y-=dot(off,off)*6.7e-8;`:""))
    s.fragmentShader=`uniform sampler2D uGrain,uRelief,uShape,uMade,uWoods;uniform vec4 uBox,uTiles;uniform float uReach;uniform vec3 uSun;
      varying vec2 vPlace,vLocal;varying vec3 vUpward;varying float vHigh;${NOISE}\n`+s.fragmentShader
      .replace("#include <map_fragment>",`
        ${woods?`
        float made=texture2D(uMade,(floor(vPlace/1000.)-uTiles.xy+.5)/uTiles.zw).r;
        if(made>.75)discard;
        vec4 shape=texture2D(uShape,(vPlace-uBox.xy)/uBox.zw);
        vec2 leans=shape.xy*2.-1.;leans*=abs(leans);
        vec3 up=vec3(leans.x,sqrt(max(0.,1.-dot(leans,leans))),leans.y);`:"vec3 up=normalize(vUpward);"}
        float wideof=max(fwidth(vPlace.x),fwidth(vPlace.y)); // metres of ground to a pixel
        float broad=noise21(vPlace/230.)*.6+noise21(vPlace/71.+7.3)*.4;
        float mid=noise21(vPlace/19.)*.55+noise21(vPlace/6.1+3.7)*.45;
        float tufts=mix(noise21(vPlace/1.7+21.)*.55+noise21(vPlace/.73+5.)*.45,.5,smoothstep(.4,1.6,wideof));
        float steep=1.-up.y;
        float desert=smoothstep(12500.,19500.,vPlace.x+3200.*(broad-.5));
        float shaded=clamp(-up.z*1.6+.1,0.,1.); // slopes that face north keep their water
        // Two sizes of the same straw and stones, turned, so neither repeats in step.
        vec4 fine=texture2D(uGrain,vLocal/2.5),wide=texture2D(uGrain,vLocal.yx/6.25+.37);
        float straw=mix(fine.r,wide.r,.36+.3*(mid-.5))*2.,stony=mix(fine.g,wide.g,.4)*2.;
        float bare=smoothstep(.36,.66,.12+.68*desert+(mid-.5)*.95+(broad-.5)*.5+steep*1.7-(fine.r-.5)*.5);
        vec3 grass=mix(vec3(.36,.262,.118),vec3(.262,.196,.094),broad)*mix(.74,1.24,mid)*mix(.62,1.38,tufts);
        // Damp hollows and north slopes hold some green. Steep grazed hills are stepped by hooves.
        grass=mix(grass,vec3(.15,.148,.056)*mix(.7,1.3,tufts),(shaded*.55*(1.-desert)+smoothstep(420.,160.,vHigh)*.22)*smoothstep(.2,.7,broad+.4*mid));
        grass*=1.-.2*smoothstep(.07,.16,steep)*(1.-smoothstep(.3,1.,wideof))*smoothstep(.35,.9,sin(vHigh*5.2+7.*mid+4.*broad))*smoothstep(.4,.65,noise21(vPlace/27.+9.));
        grass=mix(grass,vec3(.3,.25,.15)*mix(.7,1.3,tufts),desert*.7);
        vec3 earth=mix(vec3(.25,.182,.118),vec3(.335,.255,.175),desert)*mix(.78,1.16,noise21(vPlace/43.+1.9))*mix(.86,1.14,tufts);
        vec3 ground=mix(grass*straw,earth*stony,bare);
        // Broken granite where it is too steep for soil.
        float crag=smoothstep(.24,.46,steep+(mid-.5)*.22);
        ground=mix(ground,vec3(.25,.2,.155)*(.55+.9*stony*mid),crag);
        ${woods?`
        // Past the last tree that stands: the woods as they look from here. Crowns have height, so the lower
        // the eye is, the more of the ground they hide, and the lower the sun, the more of it they shade.
        vec4 trees=texture2D(uWoods,(vPlace-uBox.xy)/uBox.zw);
        float many=-log(1.-min(.95,trees.a))*mix(.6,1.4,mid);
        vec3 eye=normalize((vec4(vViewPosition,0.)*viewMatrix).xyz);
        float rise=max(.12,dot(up,eye)),sunny=max(.12,dot(up,uSun));
        float hidden=1.-exp(-many*(1.+.9*sqrt(max(0.,1.-rise*rise))/rise));
        float shade=1.-exp(-many*(1.+.9*sqrt(max(0.,1.-sunny*sunny))/sunny));
        float painted=made>.25?smoothstep(uReach*.8,uReach,length(vViewPosition)):1.;
        ground=mix(ground,mix(ground*(1.-.6*shade),trees.rgb*trees.rgb,hidden),painted);`:""}
        diffuseColor.rgb=ground;`)
      .replace("#include <normal_fragment_maps>",`
        vec4 rough=texture2D(uRelief,vLocal/2.5)*2.-1.;
        vec2 lean=mix(rough.xy,rough.zw,bare)*.75;
        // Hummocks and gullies too small for the survey.
        vec2 bump=vec2(noise21(vPlace/13.+4.),noise21(vPlace/13.+31.))-.5;
        lean+=bump*(.1+steep*.9)*(1.-smoothstep(4.,12.,wideof));
        ${woods?"normal=(viewMatrix*vec4(up,0.)).xyz;lean+=(vec2(noise21(vPlace/90.+4.),noise21(vPlace/90.+31.))-.5)*steep*1.6;":""}
        normal=normalize(normal+(viewMatrix*vec4(lean.x,0.,lean.y,0.)).xyz);`)
  }
  m.customProgramCacheKey=()=>"soil"+woods
  return m
}
/** Ground near the train, for a mesh whose `place` gives each corner's east and south. */
export const turfed=soil(false)
/** Ground too far off to dress finely. Past the last tree that stands, it takes the colour of the woods. */
export const distantGround=soil(true)
/** Dresses a height field as ground. `west` and `north` place it, for the parts that vary over kilometres. */
export function turf(mesh,west,north,side,step){
  const place=new Float32Array(side*side*2)
  for(let i=0;i<side*side;i++)place.set([west+i%side*step,north+Math.floor(i/side)*step],i*2)
  mesh.geometry.setAttribute("place",new T.BufferAttribute(place,2))
  mesh.material=turfed
  mesh.receiveShadow=true
}
