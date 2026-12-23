// Main-line track as it is built: 136RE rail canted 1 in 40 on double-shoulder plates, cut spikes and
// rail anchors, 9 by 7 inch creosoted ties 19 1/2 inches apart, and crushed granite filled in between
// them. Sizes are from the AREMA manual's sections for 136RE rail, 14 inch plates and 5/8 inch spikes;
// stones are its No. 3 and 4A gradings. Metres, +Y up, heights from the top of the rail.
import * as T from "three"
import {dice,lens} from "./flora.js"
import {RISE,broken,pictures} from "./pile.js"
import {NOISE,grain,keep} from "./soil.js"
import {Tended,kept} from "./strewn.js"

export const TIE=.4953
const HIGH=.18574,PLATE=.019,WOOD=[.2286,.1778,2.5908],SEAT=-HIGH-PLATE,CANT=1/40
/** How deep the ballast lies at each distance from the middle. Its last point meets the graded ground. */
const BED=[[0,-.224],[.55,-.226],[.75,-.236],[.95,-.228],[1.3,-.222],[1.56,-.229],[1.68,-.27],[2.2,-.53],[2.76,-.8],[3.05,-.84],[4.1,-.86]]
/** Where the ballast's foot is. */
export const FLOOR=BED.at(-1)[1]
function deep(offset){
  const x=Math.abs(offset)
  let i=1
  while(i<BED.length-1&&BED[i][0]<x)i++
  const [a,b]=BED[i-1],[c,d]=BED[i]
  return b+(d-b)*(x-a)/(c-a)
}

/* ---------- Under the train ---------- */
export const occupied={value:new T.Vector2()}
/** Says which stations the train covers, so the track below it is dark even beyond the shadow map. */
export function footprint(tail,head){occupied.value.set(tail,head)}
const SHELTER=`
  uniform vec2 occupied;
  float shelter(float s,float outer){
    float inside=min(occupied.y-s,s-occupied.x);
    return 1.-.7*smoothstep(0.,1.5,inside)*(1.-smoothstep(.9,2.6,outer));
  }
`
const SHADED=`#include <aomap_fragment>
  reflectedLight.indirectDiffuse*=hidden;reflectedLight.indirectSpecular*=hidden;
  reflectedLight.directDiffuse*=mix(1.,hidden,.55);reflectedLight.directSpecular*=mix(1.,hidden,.55);`

/* ---------- Crushed stone ---------- */
let stone=null,sent=null
/** Hands over the pile's pictures when a worker has made them, so that this thread needn't. */
export function deliver(made){sent=made}
function ballastPictures(size){
  if(stone)return stone
  const {n,look,shape}=sent??pictures(size)
  const made=(bytes,space)=>{
    const t=new T.DataTexture(bytes,n,n)
    t.wrapS=t.wrapT=T.RepeatWrapping
    t.generateMipmaps=true
    t.minFilter=T.LinearMipmapLinearFilter
    t.magFilter=T.LinearFilter
    t.anisotropy=8
    if(space)t.colorSpace=space
    t.needsUpdate=true
    return t
  }
  return stone={look:made(look,T.SRGBColorSpace),shape:made(shape)}
}
// Two looks at the same pile, one turned a quarter, are mixed so that the metre never shows.
const PILE=`
  uniform sampler2D uShape;
  float mixing(vec2 p){return noise21(p*1.35+17.)*.7+noise21(p*4.1)*.3;}
  float pileHeight(vec2 p,float mine,vec2 dx,vec2 dy){
    float a=textureGrad(map,p,dx,dy).a,b=textureGrad(map,vec2(p.y,-p.x)+.37,vec2(dx.y,-dx.x),vec2(dy.y,-dy.x)).a;
    return mix(a,b,smoothstep(.44,.56,mine+(b-a)*.12));
  }
`
const beds=new Map()
function bedding(fine){
  if(beds.has(fine))return beds.get(fine)
  const {look,shape}=ballastPictures(fine?1024:512)
  const m=keep(new T.MeshStandardMaterial({map:look,roughness:.95}))
  m.onBeforeCompile=s=>{
    Object.assign(s.uniforms,{occupied,uShape:{value:shape}})
    s.vertexShader="attribute float start;varying float vStart;\n"+s.vertexShader.replace("#include <begin_vertex>","#include <begin_vertex>\nvStart=start;")
    s.fragmentShader=s.fragmentShader
      .replace("#include <map_pars_fragment>",`#include <map_pars_fragment>\nvarying float vStart;${NOISE}${SHELTER}${PILE}`)
      .replace("#include <map_fragment>",`
        vec2 p=vMapUv,dx=dFdx(p),dy=dFdy(p);
        vec2 place=vec2(p.x,p.y+mod(vStart,4000.));
        float outer=abs(p.x),mine=mixing(place),range=length(vViewPosition);
        vec3 flat_=normalize(vNormal);
        // Metres on the bed for each metre on the screen, as three.js does for its own normal maps.
        vec3 across=cross(dFdy(vViewPosition),flat_),along=cross(flat_,dFdx(vViewPosition));
        vec3 tu=across*dx.x+along*dy.x,tv=across*dx.y+along*dy.y;
        float fit=inversesqrt(max(dot(tu,tu),dot(tv,tv)));
        mat3 frame=mat3(-tu*fit,-tv*fit,flat_);
        ${fine?`
        // Look down between the stones until the line of sight meets one.
        float carve=1.-smoothstep(16.,30.,range);
        if(carve>0.){
          vec3 toEye=normalize(vViewPosition)*frame;
          vec2 slide=-toEye.xy/max(toEye.z,.16)*${RISE.toFixed(4)}*carve;
          float depth=0.,last=0.,lastGap=1.,step_=1./14.;
          for(int i=0;i<14;i++){
            float gap=1.-depth-pileHeight(p+slide*(depth-.45),mine,dx,dy);
            if(gap<0.){depth=mix(last,depth,lastGap/(lastGap-gap));break;}
            last=depth;lastGap=gap;depth+=step_;
          }
          p+=slide*(depth-.45);
        }`:""}
        vec2 q=vec2(p.y,-p.x)+.37;
        vec4 one=textureGrad(map,p,dx,dy),two=textureGrad(map,q,vec2(dx.y,-dx.x),vec2(dy.y,-dy.x));
        float swap=smoothstep(.44,.56,mine+(two.a-one.a)*.12);
        vec4 rock=mix(one,two,swap);
        vec4 s1=textureGrad(uShape,p,dx,dy),s2=textureGrad(uShape,q,vec2(dx.y,-dx.x),vec2(dy.y,-dy.x));
        vec2 n1=s1.xy*2.-1.,n2=s2.xy*2.-1.;
        vec2 tip=mix(n1,vec2(-n2.y,n2.x),swap);
        float open=mix(s1.z,s2.z,swap);
        // The stones thin out down the slope into the graded earth, the largest last.
        float edge=2.75+.75*noise21(place*vec2(1.7,.55))+.35*noise21(place*3.7)+.4*rock.a;
        if(outer>edge)discard;
        diffuseColor.rgb*=rock.rgb;
        float dust=noise21(place*.7)*.6+noise21(place*2.9)*.4;
        // Oil and brake dust between the rails, rust beside them, blown soil down the slope.
        diffuseColor.rgb*=mix(vec3(.6,.55,.5),vec3(1.12,1.08,1.02),smoothstep(.45,1.45,outer+.25*(dust-.5)));
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.115,.068,.042),.42*exp(-pow((outer-.8)/.2,2.))*dust);
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.3,.235,.155),smoothstep(1.9,3.3,outer+.5*(dust-.5))*(.45+.5*(1.-rock.a)));
        float hidden=shelter(p.y+vStart,outer)*open;`)
      .replace("#include <normal_fragment_maps>","normal=normalize(frame*vec3(tip,sqrt(max(.04,1.-dot(tip,tip)))));")
      .replace("#include <aomap_fragment>",SHADED.replaceAll("mix(1.,hidden,.55)","mix(1.,hidden,.4)"))
  }
  beds.set(fine,m)
  return m
}

/** Crushed stone on any surface, such as a load in a car. The surface's uv is its place from above, in metres. */
let load=null
export function crushed(){
  if(load)return load
  const {look,shape}=ballastPictures(1024)
  load=keep(new T.MeshStandardMaterial({map:look,roughness:.95,vertexColors:true}))
  // Its picture is of stones, not paint on something else.
  load.userData.solid=true
  load.onBeforeCompile=s=>{
    s.uniforms.uShape={value:shape}
    s.fragmentShader=s.fragmentShader
      .replace("#include <map_pars_fragment>",`#include <map_pars_fragment>\n${NOISE}${PILE}`)
      .replace("#include <map_fragment>",`
        vec2 p=vMapUv,dx=dFdx(p),dy=dFdy(p),q=vec2(p.y,-p.x)+.37,qx=vec2(dx.y,-dx.x),qy=vec2(dy.y,-dy.x);
        vec3 flat_=normalize(vNormal),across=cross(dFdy(vViewPosition),flat_),along=cross(flat_,dFdx(vViewPosition));
        vec3 tu=across*dx.x+along*dy.x,tv=across*dx.y+along*dy.y;
        float fit=inversesqrt(max(dot(tu,tu),dot(tv,tv)));
        mat3 frame=mat3(-tu*fit,-tv*fit,flat_);
        vec4 one=textureGrad(map,p,dx,dy),two=textureGrad(map,q,qx,qy);
        float swap=smoothstep(.44,.56,mixing(p)+(two.a-one.a)*.12);
        vec4 s1=textureGrad(uShape,p,dx,dy),s2=textureGrad(uShape,q,qx,qy);
        vec2 n2=s2.xy*2.-1.,tip=mix(s1.xy*2.-1.,vec2(-n2.y,n2.x),swap);
        float hidden=mix(s1.z,s2.z,swap);
        diffuseColor.rgb*=mix(one,two,swap).rgb;`)
      .replace("#include <normal_fragment_maps>","normal=normalize(frame*vec3(tip,sqrt(max(.04,1.-dot(tip,tip)))));")
      .replace("#include <aomap_fragment>",SHADED.replaceAll("mix(1.,hidden,.55)","mix(1.,hidden,.4)"))
  }
  return load
}

/* ---------- Steel and wood ---------- */
/** Half of a 136RE rail, from the middle of the head round to the middle of the base: millimetres out and down. */
const RAIL=[[0,0],[12,.35],[21,1.2],[26,2.2],[30.6,4.4],[34.2,7.7],[36.5,12],[37.2,17],[37.6,38.5],[37,40.8],[35.2,42.2],[23,45.4],[16.4,47.9],
  [12.2,51.8],[9.9,57.5],[8.75,66],[8.75,130],[9.9,140],[13,148],[18.6,154.6],[27,159.6],[48,166.4],[74.2,173.9],[76.2,176.2],[76.2,184.2],[74.8,185.7],[0,185.7]]
const COARSE=[0,3,6,8,10,13,15,16,18,20,23,25,26]
const section=pick=>{
  const half=pick?pick.map(i=>RAIL[i]):RAIL
  // Right side down, then the left side back up, less the middle points the two would share.
  return [...half,...half.slice(1,-1).reverse().map(([x,y])=>[-x,y])].map(([x,y])=>[x/1000,-y/1000])
}
const steel=keep(new T.MeshStandardMaterial({color:0xffffff,roughness:.85,metalness:0}))
steel.onBeforeCompile=s=>{
  Object.assign(s.uniforms,{occupied,uGrain:{value:grain}})
  s.vertexShader="attribute vec4 rail;attribute float start;varying vec4 vRail;varying float vStart;\n"+s.vertexShader
    .replace("#include <begin_vertex>","#include <begin_vertex>\nvRail=rail;vStart=start;")
  s.fragmentShader=`varying vec4 vRail;varying float vStart;uniform sampler2D uGrain;${NOISE}${SHELTER}\n`+s.fragmentShader
    .replace("#include <color_fragment>",`
      // x is towards the outside of the track, y the height below the running surface, z the station.
      float s=vRail.z,far=mod(vStart,4000.)+s,down=-vRail.y;
      float mottle=noise21(vec2(far*3.1,down*60.+vRail.x*40.)),fine_=texture2D(uGrain,vec2(s*1.3,vRail.x*2.+vRail.y*3.)).g;
      float streak=noise21(vec2(far*.6,vRail.x*900.));
      vec3 rust=mix(vec3(.105,.064,.044),vec3(.215,.125,.077),mottle)*(.62+.76*fine_);
      // Wind-blown dust and traction sand settle on the base and the lip under the head.
      float settle=smoothstep(.148,.17,down)*(1.-smoothstep(.176,.18,down));
      rust=mix(rust,vec3(.27,.205,.14),settle*(.35+.4*noise21(vec2(far*1.3,vRail.x*50.))));
      // Wheels keep a band of the head bright. It lies a little towards the inside, where they are coned to run.
      float band=(1.-smoothstep(.018,.0245,abs(vRail.x+.0045)+.0025*streak))*(1.-smoothstep(.0035,.006,down));
      float corner=(1.-smoothstep(.006,.016,down))*step(vRail.x,-.02);
      float worn=max(band,corner*.55);
      diffuseColor.rgb=mix(mix(rust,vec3(.085,.07,.06),1.-smoothstep(.01,.03,down)),vec3(.6,.585,.56)*(.86+.2*streak),worn);
      float hidden=shelter(vStart+s,.7)*mix(1.,.55,smoothstep(.05,.17,down)*(1.-settle*.6));`)
    .replace("#include <roughnessmap_fragment>","float roughnessFactor=mix(.86,.2+.2*streak,worn);")
    .replace("#include <metalnessmap_fragment>","float metalnessFactor=worn;")
    .replace("#include <aomap_fragment>",SHADED)
}
/** A tie's top and sides, four ties side by side. Light and dark is also its relief. */
function planks(){
  const wide=256,long=2048,el=document.createElement("canvas")
  el.width=wide*4;el.height=long
  const c=el.getContext("2d")
  for(let k=0;k<4;k++){
    const r=dice(311+k*17)
    c.save()
    c.beginPath();c.rect(k*wide,0,wide,long);c.clip()
    c.translate(k*wide,0)
    c.fillStyle=["#77695c","#6b5f55","#7e6f60","#665a50"][k]
    c.fillRect(0,0,wide,long)
    const swirl=[...Array(3)].map(()=>[r()*wide,r()*long,14+20*r()])
    // The grain runs the length of the tie and bends round its knots.
    const run=(x,y,far,put)=>{
      c.beginPath()
      for(let j=0;j<=26;j++){
        const v=y+j*far/26
        let u=x+4*Math.sin(v*.0031+k)+2.2*Math.sin(v*.011+x*.03)
        for(const [a,b,size] of swirl){const d=((v-b)/(size*3.2))**2;if(d<4)u+=(u<a?-1:1)*size*Math.exp(-d)*Math.exp(-Math.abs(u-a)/40)}
        if(j)c.lineTo(u,v);else c.moveTo(u,v)
      }
      put()
    }
    for(let i=0;i<1500;i++){
      const dark=r()<.55
      c.strokeStyle=dark?`rgba(34,25,20,${.08+.2*r()})`:`rgba(196,178,156,${.06+.16*r()})`
      c.lineWidth=.6+2.4*r()**3
      run(r()*wide,r()*long*1.2-long*.2,80+900*r(),()=>c.stroke())
    }
    for(const [a,b,size] of swirl){
      c.fillStyle="rgba(38,27,21,.75)"
      c.beginPath();c.ellipse(a,b,size*.42,size*.6,0,0,7);c.fill()
      c.strokeStyle="rgba(20,14,11,.6)";c.lineWidth=1.4
      for(let q=.25;q<1;q+=.22){c.beginPath();c.ellipse(a,b,size*q,size*q*1.7,0,0,7);c.stroke()}
    }
    // Splits opened by the sun, widest in the middle, some reaching the ends.
    for(let i=0;i<9;i++){
      const x=16+r()*(wide-32),end=i<4,far=end?180+620*r():160+700*r(),y=end?(i%2?long-far+30:-30):r()*(long-far),w=2+5.5*r()
      c.fillStyle="rgba(12,8,7,.92)"
      c.beginPath()
      const wander=v=>x+5*Math.sin(v*.012+i*2)+2*Math.sin(v*.05+i)
      for(let j=0;j<=30;j++)c.lineTo(wander(y+j*far/30)-w/2*Math.sin(Math.PI*j/30)**.6,y+j*far/30)
      for(let j=30;j>=0;j--)c.lineTo(wander(y+j*far/30)+w/2*Math.sin(Math.PI*j/30)**.6,y+j*far/30)
      c.fill()
    }
    // Creosote and grease beside the plates, a quarter of the way from each end.
    for(const at of [(1.2954-.7545)/2.5908,(1.2954+.7545)/2.5908]){
      const g=c.createLinearGradient(0,(at-.16)*long,0,(at+.16)*long)
      for(const [q,a] of [[0,0],[.35,.5],[.5,.62],[.65,.5],[1,0]])g.addColorStop(q,`rgba(24,16,12,${a})`)
      c.fillStyle=g
      c.fillRect(0,(at-.16)*long,wide,.32*long)
    }
    for(let i=0;i<260;i++){
      const s=1+4*r()**2
      c.fillStyle=r()<.6?"rgba(20,14,11,.5)":"rgba(186,172,154,.4)"
      c.beginPath();c.ellipse(r()*wide,r()*long,s,s*(1+r()),r()*3,0,7);c.fill()
    }
    c.restore()
  }
  const t=new T.CanvasTexture(el)
  t.colorSpace=T.SRGBColorSpace
  t.anisotropy=8
  return t
}
let plank=null
const timber=keep(new T.MeshStandardMaterial({roughness:.9}))
timber.onBeforeCompile=s=>{
  plank??=planks()
  Object.assign(s.uniforms,{occupied,uPlank:{value:plank}})
  // An instance's colour holds its tone, its station from the start of this length of track, and that start.
  s.vertexShader="varying vec3 vWhich;varying vec2 vWood;varying float vEnd;\n"+s.vertexShader
    .replace("#include <begin_vertex>",`#include <begin_vertex>
      vWhich=instanceColor;
      vWood=vec2((clamp(uv.x,.012,.988)+floor(fract(instanceColor.x*37.7)*4.))/4.,fract(instanceColor.x*91.3)<.5?uv.y:1.-uv.y);
      vEnd=position.y;`)
    .replace("#include <color_vertex>","")
  s.fragmentShader=`varying vec3 vWhich;varying vec2 vWood;varying float vEnd;uniform sampler2D uPlank;${SHELTER}\n`+s.fragmentShader
    .replace("#include <color_fragment>",`
      vec3 grainy=texture2D(uPlank,vWood).rgb;
      diffuseColor.rgb=grainy*mix(vec3(.62,.55,.49),vec3(1.02,1.,.97),vWhich.x)*mix(.42,1.,smoothstep(-.09,-.008,vEnd));
      float hidden=shelter(vWhich.y+vWhich.z*1000.,.9)*mix(.35,1.,smoothstep(-.06,-.004,vEnd));`)
    .replace("#include <normal_fragment_maps>",`
      {
        // The dark lines are cut into the wood.
        vec2 wx=dFdx(vWood),wy=dFdy(vWood);
        float h=dot(grainy,vec3(.33)),k=.03*(1.-smoothstep(9.,26.,length(vViewPosition)));
        float hx=dot(texture2D(uPlank,vWood+wx).rgb,vec3(.33))-h,hy=dot(texture2D(uPlank,vWood+wy).rgb,vec3(.33))-h;
        vec3 sx=dFdx(-vViewPosition),sy=dFdy(-vViewPosition),r1=cross(sy,normal),r2=cross(normal,sx);
        float det=dot(sx,r1);
        normal=normalize(abs(det)*normal-sign(det)*(hx*r1+hy*r2)*k);
      }`)
    .replace("#include <aomap_fragment>",SHADED)
}
/** One tie, a unit of real size: its top at y=0, its edges rounded by wear. No underside. */
function log(){
  const [w,h,l]=[WOOD[0]/2,WOOD[1],WOOD[2]/2],e=.011,g=new T.BufferGeometry(),pos=[],nor=[],uv=[],idx=[]
  const strip=[[-w,-h,-1,0],[-w,-e,-1,0],[-w+e,0,0,1],[w-e,0,0,1],[w,-e,1,0],[w,-h,1,0]]
  strip.forEach(([x,y,a,b],i)=>{
    for(const z of [-l,l]){
      pos.push(x,y,z);nor.push(a*.94+(b?Math.sign(x)*.3:0),b*.94+(b?0:.3*(y>-h?1:0)),0)
      uv.push([0,.07,.1,.9,.93,1][i],z<0?0:1)
    }
    if(i){const k=2*i;idx.push(k-2,k-1,k,k-1,k+1,k)}
  })
  for(const end of [-1,1]){
    const k=pos.length/3
    for(const [x,y] of strip){pos.push(x,y,end*l);nor.push(0,0,end);uv.push(.5+x*2,end<0?.004-y*.1:.996+y*.1)}
    for(let i=1;i<5;i++)idx.push(...(end>0?[k,k+i+1,k+i]:[k,k+i,k+i+1]))
  }
  g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  g.setAttribute("normal",new T.Float32BufferAttribute(nor,3))
  g.setAttribute("uv",new T.Float32BufferAttribute(uv,2))
  g.setIndex(idx)
  return kept(g)
}
let tieShape=null
/** The shape of a tie at its real size, its top at the origin. */
export const tieGeometry=()=>tieShape??=log()

const oxide=keep(new T.MeshStandardMaterial({roughness:.88,metalness:.08}))
oxide.onBeforeCompile=s=>{
  Object.assign(s.uniforms,{occupied,uGrain:{value:grain}})
  s.vertexShader="varying vec3 vWhich,vPart,vFace;\n"+s.vertexShader
    .replace("#include <begin_vertex>","#include <begin_vertex>\nvWhich=instanceColor;vPart=position;vFace=normal;")
    .replace("#include <color_vertex>","")
  s.fragmentShader=`varying vec3 vWhich,vPart,vFace;uniform sampler2D uGrain;${NOISE}${SHELTER}\n`+s.fragmentShader
    .replace("#include <color_fragment>",`
      vec2 on=vPart.xz+vPart.y*vec2(.7,1.3)+vWhich.x*9.;
      float mottle=noise21(on*31.),fine_=texture2D(uGrain,on*1.7).g;
      diffuseColor.rgb=mix(vec3(.085,.053,.037),vec3(.195,.113,.07),mottle)*(.6+.8*fine_);
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.25,.19,.13),.4*noise21(on*11.)*smoothstep(.6,.95,vFace.y));
      float hidden=shelter(vWhich.y+vWhich.z*1000.,.8)*mix(.45,1.,smoothstep(-.004,.03,vPart.y));`)
    .replace("#include <aomap_fragment>",SHADED)
}

/* ---------- Plates, spikes and anchors ---------- */
/** Joins flat-sided solids, each an outline in the plane across the track drawn out from x=a to x=b. */
function forged(solids){
  const pos=[],nor=[],idx=[]
  for(const {outline,a,b,round=0,place=[0,0,0],turn=0} of solids){
    const c=Math.cos(turn),s=Math.sin(turn),shape=outline.map(([z,y])=>new T.Vector2(z,y))
    if(T.ShapeUtils.area(shape)<0)shape.reverse()
    const put=(x,y,z,nx,ny,nz)=>{
      pos.push(x*c+z*s+place[0],y+place[1],-x*s+z*c+place[2])
      nor.push(nx*c+nz*s,ny,-nx*s+nz*c)
      return pos.length/3-1
    }
    // Hot-rolled and forged edges are rounded, which is what catches the light.
    const mid=shape.reduce((m,p)=>m.addScaledVector(p,1/shape.length),new T.Vector2()),inner=shape.map(p=>p.clone().sub(mid)).map(p=>p.multiplyScalar(1-Math.min(.5,round/Math.max(1e-6,p.length()))).add(mid))
    shape.forEach((p,i)=>{
      const q=shape[(i+1)%shape.length],pi=inner[i],qi=inner[(i+1)%shape.length],nz=q.y-p.y,ny=-(q.x-p.x),size=Math.hypot(nz,ny)||1
      const [u,v]=[nz/size,ny/size]
      const k=put(a+round,p.y,p.x,0,v,u);put(b-round,p.y,p.x,0,v,u);put(b-round,q.y,q.x,0,v,u);put(a+round,q.y,q.x,0,v,u)
      idx.push(k,k+1,k+2,k,k+2,k+3)
      if(round)for(const [end,x0,x1] of [[-1,a+round,a],[1,b-round,b]]){
        const e=put(x0,p.y,p.x,end*.7,v*.7,u*.7);put(x0,q.y,q.x,end*.7,v*.7,u*.7);put(x1,qi.y,qi.x,end*.7,v*.7,u*.7);put(x1,pi.y,pi.x,end*.7,v*.7,u*.7)
        idx.push(...(end<0?[e,e+1,e+2,e,e+2,e+3]:[e,e+2,e+1,e,e+3,e+2]))
      }
    })
    const face=round?inner:shape,tris=T.ShapeUtils.triangulateShape(face,[])
    for(const [end,x] of [[-1,a],[1,b]]){
      const k=pos.length/3
      for(const p of face)put(x,p.y,p.x,end,0,0)
      for(const [i,j,l] of tris)idx.push(...(end>0?[k+i,k+l,k+j]:[k+i,k+j,k+l]))
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  g.setAttribute("normal",new T.Float32BufferAttribute(nor,3))
  g.setIndex(idx)
  return kept(g)
}
// Seen along the track with the outside to the right, from the top of the tie under the middle of the rail.
const seat=z=>PLATE+z*CANT
const plateShape=[[-.166,0],[-.166,.0085],[-.098,.0155],[-.0935,.0265],[-.0825,.0265],[-.0795,seat(-.0795)],[.0795,seat(.0795)],[.0825,.0305],[.0935,.0305],[.1,.0185],[.19,.0095],[.19,0]]
// A cut spike's head from the side: its lip hooks over the rail's foot, its back rises for the claw bar.
const spikeShape=[[-.0085,-.02],[-.0085,.0005],[-.0245,.0035],[-.0255,.0105],[-.014,.0185],[.002,.0205],[.0125,.0165],[.0135,.004],[.0082,-.001],[.0082,-.02]]
const spike=(x,z,flip,y)=>({outline:spikeShape.map(([a,b])=>[a,b]),a:-.0145,b:.0145,round:.004,place:[x,y,z],turn:flip?Math.PI:0})
let hardware=null
function fittings(){
  if(hardware)return hardware
  const out=.0762+.0095,toe=.0112
  const plate=forged([{outline:plateShape,a:-.0984,b:.0984}])
  const spikes=forged([
    spike(-.055,out+.0046,false,seat(out)+toe),spike(.055,-out+.0046,true,seat(-out)+toe),
    // Two more hold the plate to the tie, and one doubles the inside.
    spike(.06,.146,false,.0165),spike(-.06,-.134,true,.0135),spike(-.05,-out+.0046,true,seat(-out)+toe),
  ])
  // An anchor springs across the underside of the rail and grips both edges of its foot, hard against the tie.
  const w=.0762+.0046,l=-.0762+.0046,b=z=>seat(z)-.0012
  const clip=[[l-.0125,b(l)+.021],[l+.013,b(l)+.0265],[l+.0165,b(l)+.0175],[l-.0015,b(l)+.0125],[l-.0015,b(l)],[w+.001,b(w)],[w+.001,b(w)+.0125],[w-.012,b(w)+.0165],[w-.009,b(w)+.0245],[w+.0125,b(w)+.0195],[w+.0145,b(w)-.0125],[0,b(0)-.0155],[l-.0145,b(l)-.0125]]
  const half=WOOD[0]/2
  const anchors=forged([-1,1].map(side=>({outline:clip,a:side<0?-half-.024:half+.002,b:side<0?-half-.002:half+.024,round:.002})))
  return hardware={plate,spikes,anchors}
}

/* ---------- Loose stones near the camera ---------- */
function solid(seed){
  const planes=broken(dice(seed)),pos=[],nor=[],v=new T.Vector3(),flat=planes.map(()=>[])
  const m=new T.Matrix3()
  for(let i=0;i<planes.length;i++)for(let j=i+1;j<planes.length;j++)for(let k=j+1;k<planes.length;k++){
    const [a,b,c]=[planes[i],planes[j],planes[k]]
    m.set(a[0],a[1],a[2],b[0],b[1],b[2],c[0],c[1],c[2])
    if(Math.abs(m.determinant())<1e-4)continue
    v.set(a[3],b[3],c[3]).applyMatrix3(m.invert())
    if(planes.some((f,q)=>q!==i&&q!==j&&q!==k&&f[0]*v.x+f[1]*v.y+f[2]*v.z>f[3]+1e-9))continue
    for(const q of [i,j,k])flat[q].push(v.clone())
  }
  flat.forEach((points,i)=>{
    if(points.length<3)return
    const n=new T.Vector3(...planes[i]),u=points[0].clone().sub(points[1]).normalize(),w=n.clone().cross(u)
    const mid=points.reduce((s,p)=>s.addScaledVector(p,1/points.length),new T.Vector3())
    points.sort((p,q)=>Math.atan2(p.clone().sub(mid).dot(w),p.clone().sub(mid).dot(u))-Math.atan2(q.clone().sub(mid).dot(w),q.clone().sub(mid).dot(u)))
    for(let k=1;k<points.length-1;k++)for(const p of [points[0],points[k],points[k+1]]){
      // The pile lies in x and y with z up; here y is up.
      pos.push(p.x,p.z,-p.y);nor.push(n.x,n.z,-n.y)
    }
  })
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  g.setAttribute("normal",new T.Float32BufferAttribute(nor,3))
  return kept(g)
}
let chips=null
const granite=keep(new T.MeshStandardMaterial({roughness:.93}))
granite.onBeforeCompile=s=>{
  Object.assign(s.uniforms,{occupied,uGrain:{value:grain}})
  s.vertexShader="varying vec3 vWhich,vPart;varying float vSunk,vOuter;\n"+s.vertexShader
    .replace("#include <begin_vertex>",`#include <begin_vertex>
      vWhich=instanceColor;vPart=position;
      vSunk=(mat3(instanceMatrix)*position).y/length(instanceMatrix[0].xyz);vOuter=fract(instanceColor.x*8.)*3.2;`)
    .replace("#include <color_vertex>","")
  s.fragmentShader=`varying vec3 vWhich,vPart;varying float vSunk,vOuter;uniform sampler2D uGrain;${NOISE}${SHELTER}\n`+s.fragmentShader
    .replace("#include <color_fragment>",`
      float t=floor(vWhich.x*8.)/8.+.06,speck=texture2D(uGrain,vPart.xz*.05+vPart.y*.03+t).g;
      float v=(t<.1?.1:.17+.15*fract(t*7.13))*(.6+.8*speck),warm=fract(t*13.7);
      diffuseColor.rgb=vec3(v*(1.+.1*warm),v,v*(1.-.1*warm))*mix(vec3(.62,.57,.52),vec3(1.12,1.08,1.02),smoothstep(.45,1.45,vOuter));
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.3,.235,.155),.55*smoothstep(1.9,3.2,vOuter));
      float hidden=shelter(vWhich.y+vWhich.z*1000.,vOuter)*mix(.3,1.,smoothstep(-.5,.35,vSunk));`)
    .replace("#include <aomap_fragment>",SHADED)
}

/* ---------- Laying it ---------- */
const UP=new T.Vector3(0,1,0)
/** The way the track lies at a point: along it, up, and out to the right, tipped by `slope`. */
function lie(d,slope){
  const x=d.clone().normalize(),z=new T.Vector3().crossVectors(x,UP).normalize()
  z.y+=slope;z.normalize()
  return new T.Matrix4().makeBasis(x,new T.Vector3().crossVectors(z,x),z)
}
/**
 * Lays track from station `from` to `to` in `parent`, which it moves to the middle of the length. `at(s)` is
 * the middle of the track at rail height and `heading(s)` the way it runs; `slope(s)` is how much the
 * right rail is higher, for each metre across; `knots` are the stations where the line bends. With `fine`,
 * spikes, anchors and loose stones appear near the camera. With `ends`, the ballast is cut off square at both
 * ends, for a length of track that stands by itself. Gives back the rails and the ties.
 */
export function lay(parent,{from,to,knots,at,heading,slope=()=>0,gauge,fine=true,ends=false}){
  const origin=at((from+to)/2),middle=(gauge+.0746)/2
  parent.position.copy(origin)
  const stations=[from,...knots.filter(s=>s>from+.01&&s<to-.01),to].map(s=>({s,p:at(s).sub(origin),lie:lie(heading(s),slope(s))}))
  const v=new T.Vector3()

  // The bed, wider at the bottom.
  const profile=[...BED.slice(1).reverse().map(([x,y])=>[-x,y]),...BED]
  const tilt=profile.map((_,i)=>{const a=profile[Math.max(0,i-1)],b=profile[Math.min(profile.length-1,i+1)],l=Math.hypot(b[0]-a[0],b[1]-a[1]);return [(a[1]-b[1])/l,(b[0]-a[0])/l]})
  const sweep=(points,normals,shift,write)=>{
    const pos=[],nor=[],idx=[],n=points.length
    stations.forEach(({s,p,lie},i)=>{
      points.forEach(([x,y],j)=>{
        v.set(0,y,x+shift).applyMatrix4(lie).add(p);pos.push(v.x,v.y,v.z)
        v.set(0,normals[j][1],normals[j][0]).applyMatrix4(lie);nor.push(v.x,v.y,v.z)
        write(x,y,s-from)
      })
      if(i)for(let j=0;j<n-1;j++){const k=i*n+j;idx.push(k-n,k-n+1,k,k,k-n+1,k+1)}
    })
    return {pos,nor,idx}
  }
  const built=({pos,nor,idx},extra)=>{
    const g=new T.BufferGeometry()
    g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
    g.setAttribute("normal",new T.Float32BufferAttribute(nor,3))
    for(const [name,data,size] of extra)g.setAttribute(name,new T.Float32BufferAttribute(data,size))
    g.setAttribute("start",new T.Float32BufferAttribute(new Float32Array(pos.length/3).fill(from),1))
    g.setIndex(idx)
    return g
  }
  const uv=[],bed=new T.Mesh(built(sweep(profile,tilt,0,(x,y,s)=>uv.push(x,s)),[["uv",uv,2]]),bedding(fine))
  bed.receiveShadow=true
  parent.add(bed)
  if(ends)for(const [i,out] of [[0,-1],[stations.length-1,1]]){
    const {s,p,lie}=stations[i],pos=[],nor=[],uv=[],idx=[]
    profile.forEach(([x,y],j)=>{
      for(const h of [y,FLOOR]){
        v.set(0,h,x).applyMatrix4(lie).add(p);pos.push(v.x,v.y,v.z)
        v.set(out,0,0).applyMatrix4(lie);nor.push(v.x,v.y,v.z)
        uv.push(x,s-from+out*(y-h))
      }
      if(j){const k=j*2;idx.push(...out>0?[k-2,k,k-1,k-1,k,k+1]:[k-2,k-1,k,k-1,k+1,k])}
    })
    const face=new T.Mesh(built({pos,nor,idx},[["uv",uv,2]]),bedding(fine))
    face.receiveShadow=true
    parent.add(face)
  }

  // The rails, leaning in. Each flat of the section keeps its own edge where the steel does.
  const ring=section(fine?null:COARSE),corners=[],facing=[]
  ring.forEach((p,i)=>{
    const q=ring[(i+1)%ring.length],l=Math.hypot(q[0]-p[0],q[1]-p[1])
    corners.push([p,q,[-(q[1]-p[1])/l,(q[0]-p[0])/l]])
  })
  const outline=[]
  corners.forEach(([p,q,n],i)=>{
    const before=corners[(i+corners.length-1)%corners.length][2],after=corners[(i+1)%corners.length][2]
    const soft=m=>m[0]*n[0]+m[1]*n[1]>.62?[(m[0]+n[0]),(m[1]+n[1])]:n
    for(const [at_,m] of [[p,soft(before)],[q,soft(after)]]){const l=Math.hypot(...m);outline.push(at_);facing.push([m[0]/l,m[1]/l])}
  })
  const rails=[],rail=[]
  for(const side of [-1,1]){
    const lean=side*CANT,pos=[],nor=[],idx=[],n=outline.length
    stations.forEach(({s,p,lie},i)=>{
      outline.forEach(([x,y],j)=>{
        const [a,b]=facing[j]
        v.set(0,y+x*lean,side*middle+x-y*lean).applyMatrix4(lie).add(p);pos.push(v.x,v.y,v.z)
        v.set(0,b+a*lean,a-b*lean).applyMatrix4(lie);nor.push(v.x,v.y,v.z)
        rail.push(x*side,y,s-from,side)
      })
      if(i)for(let j=0;j<n;j+=2){const k=i*n+j;idx.push(k-n,k-n+1,k,k,k-n+1,k+1)}
    })
    const g=built({pos,nor,idx},[["rail",rail.splice(0),4]])
    const mesh=new T.Mesh(g,steel)
    mesh.receiveShadow=mesh.castShadow=true
    rails.push(mesh)
    parent.add(mesh)
  }

  // Ties, each a little out of line.
  const first=Math.ceil(from/TIE),count=Math.ceil(to/TIE)-first,ties=new T.InstancedMesh(tieGeometry(),timber,count)
  const {plate,spikes,anchors}=fittings(),plates=new T.InstancedMesh(plate,oxide,count*2)
  const m=new T.Matrix4(),place=new T.Matrix4(),which=new T.Color(),turn=new T.Matrix4()
  const tag=(mesh,i,tone,s)=>mesh.setColorAt(i,which.setRGB(tone,s-from,from/1000))
  const spot=(s,skew)=>{
    const p=at(s).sub(origin)
    return m.copy(lie(heading(s),slope(s))).multiply(turn.makeRotationY(skew)).setPosition(p)
  }
  const wild=n=>{const r=Math.sin((first+n)*127.1)*43758.5453;return r-Math.floor(r)}
  for(let n=0;n<count;n++){
    const a=wild(n),b=wild(n+.31),c=wild(n+.77),s=(first+n)*TIE+(a-.5)*.03
    spot(Math.min(to,Math.max(from,s)),(b-.5)*.022)
    ties.setMatrixAt(n,place.makeTranslation(0,SEAT,(c-.5)*.05).premultiply(m))
    tag(ties,n,a,s)
    for(const side of [0,1]){
      place.makeRotationY(side?0:Math.PI).setPosition(0,SEAT,(side?1:-1)*(middle+HIGH*CANT)).premultiply(m)
      plates.setMatrixAt(n*2+side,place)
      tag(plates,n*2+side,side?b:c,s)
    }
  }
  ties.receiveShadow=plates.receiveShadow=true
  parent.add(ties,plates)
  if(fine)parent.add(close({count,first,from,to,plates,spikes,anchors,spot}))
  return {bed,rails,ties}
}

/** What is only drawn beside the camera: spikes and anchors for 45 m, and loose stones for 16. */
function close({count,first,from,to,plates,spikes,anchors,spot}){
  const reach=45,seats=Math.min(count*2,Math.ceil(reach*2/TIE)*2),most=5200,cells=new Map()
  let fixed=null,loose=null
  const pinned=(geo,n)=>{
    const o=new T.InstancedMesh(geo,oxide,n)
    o.instanceColor=new T.InstancedBufferAttribute(new Float32Array(n*3),3)
    o.frustumCulled=false
    o.receiveShadow=true
    o.layers.mask=field.layers.mask
    field.add(o)
    o.updateMatrixWorld(true)
    return o
  }
  /** One metre of track's loose stones, the ones worth keeping longest first. */
  const strew=cell=>{
    if(cells.has(cell))return cells.get(cell)
    const r=dice(cell*7919+13),n=170,at=new Float32Array(n*16),tag=new Float32Array(n*3),o=new T.Object3D(),q=new T.Matrix4()
    let k=0
    for(let t=0;t<n*2&&k<n;t++){
      const x=(r()*2-1)*(r()<.6?1.7:3.3),s=cell+r(),size=.0145+.0165*r()**1.6,outer=Math.abs(x)
      if(s<from||s>to||Math.abs(outer-.755)<.12)continue
      const past=((s/TIE+.5)%1-.5)*TIE,over=Math.abs(past)<WOOD[0]/2+.004&&outer<1.31
      // A few are left lying on the ties, but not on their plates.
      if(over&&(r()>.1||Math.abs(outer-.76)<.24))continue
      o.position.set(0,over?SEAT+size*.42:deep(x)+.012+size*(r()*.75-.35),x)
      o.rotation.set((r()-.5)*(over?.1:1.1),r()*6.283,(r()-.5)*(over?.1:1.1))
      o.scale.setScalar(size)
      o.updateMatrix()
      q.copy(spot(s,0)).multiply(o.matrix).toArray(at,k*16)
      tag.set([Math.floor(r()*8)/8+Math.min(.98,Math.max(.02,outer/3.2))/8,s-from,from/1000],k*3)
      k++
    }
    const made={at,tag,n:k}
    cells.set(cell,made)
    return made
  }
  const field=new Tended(1,(camera,eye)=>{
    // The nearest station, first roughly and then to the metre.
    let best=0,far=Infinity
    for(const step of [16,1])for(let n=step>1?0:Math.max(0,best-16),end=step>1?count:Math.min(count,best+16);n<end;n+=step){
      const i=n*2*16,a=plates.instanceMatrix.array,d=Math.hypot(a[i+12]-eye.x,a[i+13]-eye.y,a[i+14]-eye.z)
      if(d<far){far=d;best=n}
    }
    far*=Math.min(lens.ease,lens.value)
    const near=far<reach
    if(near&&!fixed)fixed=[pinned(spikes,seats),pinned(anchors,seats)]
    if(fixed){
      const a=Math.max(0,Math.min(count*2-seats,best*2-seats/2))
      fixed.forEach((o,k)=>{
        o.visible=near
        if(!near)return
        const mat=plates.instanceMatrix.array,tag=plates.instanceColor.array
        if(k===0){
          o.instanceMatrix.array.set(mat.subarray(a*16,(a+seats)*16))
          o.instanceColor.array.set(tag.subarray(a*3,(a+seats)*3))
          o.count=seats
        }else{
          // Every other tie is boxed in by anchors.
          let n=0
          for(let i=a-a%2;i<a+seats&&i<count*2;i++)if(((first+(i>>1))&1)===0){
            o.instanceMatrix.array.set(mat.subarray(i*16,i*16+16),n*16)
            o.instanceColor.array.set(tag.subarray(i*3,i*3+3),n*3)
            if(++n>=seats)break
          }
          o.count=n
        }
        o.instanceMatrix.needsUpdate=o.instanceColor.needsUpdate=true
      })
    }
    const about=far<16
    if(about&&!loose){
      chips??=[3,8,21].map(solid)
      loose=chips.map(g=>{const o=pinned(g,Math.ceil(most/3));o.material=granite;return o})
    }
    if(!loose)return false
    const full=[0,0,0]
    if(about){
      const here=Math.floor((first+best)*TIE),order=[]
      for(let d=0;d<=17;d++)for(const cell of d?[here-d,here+d]:[here])if(cell>=Math.floor(from)&&cell<to)order.push([cell,Math.hypot(d,far)])
      for(const [cell,d] of order){
        const {at,tag,n}=strew(cell),keepers=Math.floor(n*Math.max(0,Math.min(1,1.35-d/14)))
        for(let i=0;i<keepers;i++){
          const k=i%3,o=loose[k]
          if(full[k]>=o.instanceMatrix.count)continue
          o.instanceMatrix.array.set(at.subarray(i*16,i*16+16),full[k]*16)
          o.instanceColor.array.set(tag.subarray(i*3,i*3+3),full[k]++*3)
        }
      }
      if(cells.size>90)for(const cell of cells.keys())if(Math.abs(cell-here)>30)cells.delete(cell)
    }
    loose.forEach((o,k)=>{
      o.count=full[k]
      o.visible=full[k]>0
      o.instanceMatrix.needsUpdate=o.instanceColor.needsUpdate=true
    })
    return false
  })
  return field
}
/** Drops the pictures this module painted. The materials go with the ground's. */
export function disposeTrack(){
  stone?.look.dispose();stone?.shape.dispose();plank?.dispose()
  for(const g of [tieShape,...Object.values(hardware??{}),...(chips??[])])g?.dispose()
  stone=plank=tieShape=hardware=chips=load=null
  beds.clear()
}
