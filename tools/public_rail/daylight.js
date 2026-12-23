// Puts the sky worked out in sky.js into a three.js scene: the dome, the sun, the haze, and the light
// that reaches the shadows. The cirrus is drawn, not forecast. Metres, east +X, up +Y, south +Z.
import * as T from "three"
import {SUNS,air,chart,look} from "./sky.js"

const skies=new Map(),maps=[]
/** Where the sun is, whether it's evening, and where shadows are sharp, for materials that need to know. */
export const lighting={late:{value:0},toward:{value:new T.Vector3(0,1,0)},shadow:{value:new T.Matrix4()}}
const bright=c=>.2126*c[0]+.7152*c[1]+.0722*c[2]

function half(data,wide,high){
  const t=new T.DataTexture(Uint16Array.from(data,v=>T.DataUtils.toHalfFloat(Math.min(60000,v))),wide,high,T.RGBAFormat,T.HalfFloatType)
  t.minFilter=t.magFilter=T.LinearFilter
  t.needsUpdate=true
  maps.push(t)
  return t
}
/** Works out one state of the sky. The camera opens up for the evening, and is balanced for the afternoon. */
export function heaven(name){
  if(skies.has(name))return skies.get(name)
  const [x,y,z]=SUNS[name],toward=Math.atan2(z,x),day=air({elevation:Math.atan2(y,Math.hypot(x,z)),dust:.12}),seen=chart(day)
  const from=[0,0,0],n=24
  for(let i=0;i<n;i++)for(let j=0;j<n;j++){
    const up=(i+.5)/n,r=Math.sqrt(1-up*up),a=2*Math.PI*(j+.5)/n,c=look(seen,Math.cos(a)*r,up,Math.sin(a)*r,0)
    for(let k=0;k<3;k++)from[k]+=c[k]*up*2*Math.PI/n/n
  }
  const total=day.sun.map((v,k)=>v/2+from[k])
  const white=name==="late"?heaven("day").white:total.map(v=>(bright(total)/v)**.7)
  const gain=white.map(w=>w*(name==="late"?1.9:2.35)/bright(total))
  for(let i=0;i<seen.data.length;i++)if(i%4<3)seen.data[i]*=gain[i%4]
  // The same sky wrapped round the scene, for reflections and for shade.
  const W=256,H=128,around=new Float32Array(W*H*4)
  for(let j=0;j<H;j++)for(let i=0;i<W;i++){
    const el=((j+.5)/H-.5)*Math.PI,a=((i+.5)/W-.5)*2*Math.PI,r=Math.cos(el)
    around.set([...look(seen,Math.cos(a)*r,Math.sin(el),Math.sin(a)*r,toward),1],4*(j*W+i))
  }
  const environment=half(around,W,H)
  environment.mapping=T.EquirectangularReflectionMapping
  environment.wrapS=T.RepeatWrapping
  const it={toward,seen,white,sun:day.sun.map((v,k)=>v*gain[k]),aloft:day.aloft.map((v,k)=>v*gain[k]),below:day.below,whole:day.whole,picture:half(seen.data,seen.wide,seen.high),environment}
  skies.set(name,it)
  return it
}
export function disposeSky(){
  for(const t of maps)t.dispose()
  maps.length=0
  skies.clear()
}
/** three.js's own ACES curve, for the haze, which it mixes in after tone mapping. */
function shown([r,g,b],exposure){
  const k=exposure/.6
  r*=k;g*=k;b*=k
  const f=v=>(v*(v+.0245786)-.000090537)/(v*(.983729*v+.432951)+.238081)
  const x=f(.59719*r+.35458*g+.04823*b),y=f(.076*r+.90834*g+.01566*b),z=f(.0284*r+.13383*g+.83777*b)
  return [1.60475*x-.53108*y-.07367*z,-.10208*x+1.10813*y-.00605*z,-.00327*x-.07276*y+1.07602*z].map(v=>Math.min(1,Math.max(0,v)))
}

const DOME={
  vertexShader:`
    varying vec3 vRay;
    void main(){
      vRay=position;
      gl_Position=projectionMatrix*viewMatrix*vec4(cameraPosition+position*10.,1.);
      gl_Position.z=gl_Position.w;
    }`,
  fragmentShader:`
    varying vec3 vRay;
    uniform sampler2D picture;
    uniform vec3 sunDir,sunLight,aloft,below,whole;
    uniform float toward;
    const float HALF_TURN=3.14159265;
    float hash(vec2 p){
      vec3 q=fract(vec3(p.xyx)*.1031);
      q+=dot(q,q.yzx+33.33);
      return fract((q.x+q.y)*q.z);
    }
    float noise(vec2 p){
      vec2 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);
      return mix(mix(hash(i),hash(i+vec2(1,0)),u.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),u.x),u.y);
    }
    float layers(vec2 p){
      float v=0.,a=.5;
      for(int i=0;i<6;i++){v+=a*noise(p);p=mat2(1.62,1.18,-1.18,1.62)*p+vec2(17.1,9.7);a*=.5;}
      return v;
    }
    vec3 clear(vec3 ray){
      float el=asin(clamp(ray.y,-1.,1.));
      float turn=abs(mod(atan(ray.z,ray.x)-toward+HALF_TURN,2.*HALF_TURN)-HALF_TURN)/HALF_TURN;
      return texture2D(picture,vec2((turn*31.+.5)/32.,.5+.5*sign(el)*sqrt(abs(el)/1.5707963))).rgb;
    }
    void main(){
      vec3 ray=normalize(vRay),to=normalize(sunDir);
      vec3 sky=clear(ray);
      float along=dot(ray,to),disc=smoothstep(.99998,.999991,along);
      float ice=0.;
      if(ray.y>.012){
        // Cirrus eight kilometres up on a round Earth, combed out by the wind.
        float b=6369.*ray.y,far=sqrt(b*b+2.*6369.*8.1+65.6)-b;
        vec2 p=ray.xz*far*.045;
        p=vec2(p.x*.83+p.y*.56,-p.x*.56+p.y*.83);
        vec2 bend=vec2(layers(p*.6+3.1),layers(p*.6+8.4))-.5;
        float bank=smoothstep(.43,.72,layers(p*.42+bend*.8+1.7));
        float hair=layers(vec2(p.x*.7,p.y*4.6)+bend*3.4);
        ice=bank*smoothstep(.3,.86,hair)*.9;
      }
      float kept=exp(-ice);
      // Ice throws most light forward. The rest has bounced about in the cloud.
      float g=.72,forward=(1.-g*g)/(4.*HALF_TURN*pow(1.+g*g-2.*g*along,1.5));
      vec3 cloud=aloft*(.62*forward+.115)+clear(normalize(vec3(ray.x,1.,ray.z)))*.4;
      // The air in front of the cloud is lit as well, and near the horizon that is all there is to see.
      float deep=1./(max(0.,ray.y)+.025*exp(-11.*max(0.,ray.y)));
      vec3 through=exp(-below*deep),front=(1.-through)/(1.-exp(-whole*deep));
      sky=sky*(front+(1.-front)*kept)+cloud*through*(1.-kept);
      sky+=sunLight*disc*kept*30.;
      gl_FragColor=vec4(sky,1.);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
      gl_FragColor.rgb+=(hash(gl_FragCoord.xy)-.5)/255.;
    }`,
}
export function daylight(scene,sun,sky){
  sun.castShadow=true
  sun.shadow.mapSize.set(2048,2048)
  Object.assign(sun.shadow.camera,{near:2,far:230,left:-34,right:34,bottom:-34,top:34})
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.bias=-.00018
  sun.shadow.normalBias=.022
  sun.shadow.radius=1.45
  scene.add(sun.target)
  // A lamp for the workshop views only. Out of doors the sky does this.
  const rim=new T.DirectionalLight(0xcadfff,0)
  rim.position.set(14,32,-59)
  const beam=new T.SpotLight(0xffe1a2,0,105,.319,.83,1.62)
  const direction=new T.Vector3(),ahead=new T.Vector3()
  scene.add(rim,beam,beam.target)
  let now=null
  const uniforms={picture:{value:null},toward:{value:0},sunDir:{value:direction},sunLight:{value:new T.Vector3()},aloft:{value:new T.Vector3()},below:{value:new T.Vector3()},whole:{value:new T.Vector3()}}
  const dome=new T.Mesh(new T.SphereGeometry(1,32,24),new T.ShaderMaterial({side:T.BackSide,depthWrite:false,uniforms,...DOME}))
  dome.frustumCulled=false
  dome.renderOrder=-100
  // Haze is the sky at the horizon: all the way round for a scene that has room for that, or the way the
  // camera is looking.
  dome.onBeforeRender=(renderer,scene,camera)=>{
    if(!scene.fog||!now||scene.fog.ring)return
    camera.getWorldDirection(ahead)
    const level=look(now.seen,ahead.x,.012,ahead.z,now.toward)
    scene.fog.color.setRGB(...shown(level,renderer.toneMappingExposure))
  }
  scene.add(dome)
  return (view,target,lead,evening,focus)=>{
    dome.visible=view==="loop"||view==="pass"||view==="link"
    const late=dome.visible&&evening,name=view==="shop"?"shop":late?"late":"day"
    now=heaven(name)
    lighting.late.value=late?1:0
    direction.set(...SUNS[name])
    scene.environment=now.environment
    // The cirrus sends down some light as well, and isn't in the clear sky's sum.
    scene.environmentIntensity=1.25
    const most=Math.max(...now.sun)
    uniforms.picture.value=now.picture
    uniforms.toward.value=now.toward
    const ring=scene.fog?.ring
    if(ring){
      for(let i=0;i<32;i++)ring.set(look(now.seen,Math.cos(Math.PI*i/31),.012,Math.sin(Math.PI*i/31),0),3*i)
      ring[96]=now.toward
    }
    uniforms.sunLight.value.set(...now.sun)
    for(const k of ["aloft","below","whole"])uniforms[k].value.set(...now[k])
    sun.color.setRGB(...now.sun.map(v=>v/most))
    sun.intensity=most
    sky.intensity=0
    rim.intensity=dome.visible?0:1.1
    const center=focus.distanceToSquared(target)<90000?focus:target
    sun.target.position.copy(center)
    sun.position.copy(center).add(direction)
    lighting.toward.value.copy(direction).normalize()
    lighting.shadow.value=sun.shadow.matrix
    // The headlight is always on: 200,000 candela, to the sun's 100,000 lux. By day it shows only in tunnels.
    beam.intensity=!lead?0:late?885:dome.visible?2*most:0
    beam.decay=late?1.62:2
    if(beam.intensity){
      beam.position.set(11.5,2.72,0).applyQuaternion(lead.quaternion).add(target)
      beam.target.position.set(43,-1.2,0).applyQuaternion(lead.quaternion).add(target)
    }
  }
}
