// Builds things that stand on the ground: walls, silos, tanks, steelwork and folded sheet. A site is one mesh
// with one material, which knows how concrete, brick, sheet steel, timber and the rest look and weather from
// what each surface says it is made of. Metres, +Y up, from the ground.
import * as T from "three"
import {NOISE,keep} from "./soil.js"

export const PAINTED=0,CONCRETE=1,BRICK=2,SHEET=3,ROOFING=4,GRAVEL=5,TIMBER=6,PANE=7,RUBBER=8
const V=(...v)=>new T.Vector3(...v),TAU=2*Math.PI

let fabric=null
/** What all sites are made of. */
export function material(){
  if(fabric)return fabric
  const m=new T.MeshStandardMaterial({vertexColors:true,roughness:.8,metalness:0})
  m.onBeforeCompile=s=>{
    const passed="varying vec3 onSite,outward;varying float made;\n"
    s.vertexShader="attribute float stuff;\n"+passed+s.vertexShader.replace("#include <begin_vertex>","#include <begin_vertex>\nonSite=position;outward=normal;made=stuff;")
    s.fragmentShader=passed+NOISE+`
      // How far into a joint a place is, for joints every so many metres. It blurs away before it can shimmer.
      float joint(float at,float every,float wide,float soft){
        float d=abs(fract(at/every)-.5)*every;
        return smoothstep(.5*every-wide-soft,.5*every-wide*.3,d)*clamp(wide*2.5/max(soft,1e-5),0.,1.);
      }
      `+s.fragmentShader.replace("#include <color_fragment>",`
      #include <color_fragment>
      vec3 face=abs(normalize(outward));
      bool lying=face.y>.72;
      vec2 q=lying?onSite.xz:face.x>face.z?vec2(onSite.z,onSite.y):vec2(onSite.x,onSite.y);
      vec2 soft=fwidth(q);
      float scale=max(soft.x,soft.y);
      vec2 far=q+vec2(floor(onSite.z*.05)*3.7,0.);
      float broad=noise21(far*.31)*.6+noise21(far*.83+9.)*.4,mid=noise21(far*3.1+4.),grit=mix(noise21(q*23.)*.6+noise21(q*61.)*.4,.5,smoothstep(.01,.05,scale));
      // Rain runs down whatever stands up, and leaves its dirt in streaks.
      float runs=lying?0.:smoothstep(.45,.95,noise21(vec2(q.x*2.7,q.y*.09))*.65+noise21(vec2(q.x*9.+5.,q.y*.31))*.35);
      float splash=lying?0.:exp(-onSite.y*1.9)*(.55+.45*mid);
      float rough=.8,metal=0.,dip=0.;
      vec3 c=diffuseColor.rgb;
      if(made<.5){ // painted steel
        float worn=smoothstep(.62,.8,mid*.5+broad*.35+runs*.3);
        c*=.86+.2*broad-.22*runs;
        c=mix(c,vec3(.17,.075,.034)*(.6+.8*grit),worn*.55);
        rough=.46+.25*mid+.3*worn;metal=.1;
      }else if(made<1.5){ // concrete from forms that were jacked up as it set
        float lift=lying?0.:joint(q.y+.02*mid,1.22,.012,soft.y),pits=smoothstep(.72,.86,noise21(q*17.+2.))*(1.-smoothstep(.006,.03,scale));
        c*=(.8+.27*broad+.12*(mid-.5)+.12*(grit-.5))*(1.-.3*lift)*(1.-.45*pits)*(1.-.33*runs);
        c=mix(c,vec3(.13,.115,.09),.4*splash);
        rough=.93;dip=lift+pits;
      }else if(made<2.5){ // brick in common bond, a row of ends after every five of sides
        float course=q.y/.0677,row=floor(course),ends=step(4.5,mod(row,6.)),run=mix(.2032,.1016,ends),u=q.x/run+.5*mod(row,2.);
        float bed=joint(q.y+.0339,.0677,.0048,soft.y),head=joint((u+.5)*run,run,.0048,soft.x),mortar=max(bed,head);
        float each=fract(sin(dot(vec2(floor(u),row),vec2(12.9898,78.233)))*43758.5453),seen=1.-smoothstep(.03,.12,scale);
        c*=(.74+.3*broad)*mix(1.,.66+.62*each,seen)*(.9+.2*grit);
        c=mix(c,c*vec3(.55,.5,.52),step(.9,each)*seen*.7);
        c=mix(c,vec3(.36,.33,.28)*(.8+.3*grit),mortar*.85);
        c=mix(c,vec3(.32,.28,.21),.16*(1.-seen));
        c*=1.-.34*runs;
        c=mix(c,vec3(.12,.1,.08),.35*splash);
        rough=.9;dip=mortar;
      }else if(made<3.5){ // coated sheet steel
        float lap=lying?0.:joint(q.x,3.66,.004,soft.x);
        c*=(.88+.17*broad-.2*runs)*(1.-.35*lap);
        c=mix(c,vec3(.2,.1,.05),.35*smoothstep(.75,.95,runs)*smoothstep(.5,.8,mid));
        c=mix(c,vec3(.2,.165,.12),.42*splash);
        rough=.42+.22*mid+.2*runs;metal=.18;
      }else if(made<4.5){ // roofing felt under gravel
        c*=.78+.34*mid+.3*(grit-.5);
        c=mix(c,c*.6,smoothstep(.55,.8,broad)*.5);
        rough=.96;
      }else if(made<5.5){ // rolled gravel, worn by wheels
        float track=smoothstep(.35,.75,noise21(vec2(q.x*.05,q.y*.42)+3.))*smoothstep(.3,.7,broad);
        c*=.72+.34*broad+.34*(grit-.5)+.2*(mid-.5);
        c=mix(c,vec3(.14,.12,.1),.34*track);
        c=mix(c,vec3(.05,.045,.04),.6*smoothstep(.78,.9,noise21(q*.23+40.))*mid);
        rough=.97;dip=grit;
      }else if(made<6.5){ // timber
        float grain=mix(noise21(vec2(q.x*46.,q.y*1.7)),.5,smoothstep(.004,.02,scale)),check=smoothstep(.8,.93,noise21(vec2(q.x*31.+8.,q.y*.8)));
        c*=.66+.5*grain+.2*(broad-.5)-.4*check;
        rough=.92;dip=check;
      }else if(made<7.5){ // window glass, with the dark of a room behind it
        c=mix(vec3(.012,.016,.018),vec3(.1,.09,.07),.12*mid+.2*runs);
        rough=.05+.1*mid*broad;
      }else{ // rubber
        c*=.8+.3*mid;
        c=mix(c,vec3(.13,.11,.085),.35*broad);
        rough=.88;
      }
      diffuseColor.rgb=c;`)
      .replace("#include <roughnessmap_fragment>","float roughnessFactor=clamp(rough,.04,1.);")
      .replace("#include <metalnessmap_fragment>","float metalnessFactor=metal;")
      .replace("#include <normal_fragment_maps>",`
        vec3 sx=dFdx(-vViewPosition),sy=dFdy(-vViewPosition);
        float hx=dFdx(dip)*-.004,hy=dFdy(dip)*-.004;
        if(dip>0.){
          // Joints and pits are a few millimetres deep.
          vec3 r1=cross(sy,normal),r2=cross(normal,sx);
          float det=dot(sx,r1);
          vec3 bent=abs(det)*normal-sign(det)*(hx*r1+hy*r2);
          if(dot(bent,bent)>1e-12)normal=normalize(mix(normal,normalize(bent),1.-smoothstep(.01,.05,scale)));
        }
        else if(made>2.5&&made<3.5||made<.5){
          // Sheet draws in a little between its fixings.
          vec3 bow=vec3(sin(q.y*2.9+3.*mid),0.,cos(q.x*3.3+2.*broad))*.008;
          normal=normalize(normal+(viewMatrix*vec4(bow,0.)).xyz);
        }`)
  }
  m.customProgramCacheKey=()=>"site"
  return fabric=keep(m)
}

/** Collects surfaces and makes them one mesh. Positions are [x, y, z]; `k` is what a thing is made of and `c` its colour. */
export function site(){
  const pos=[],norm=[],rgb=[],kind=[],idx=[],tones=new Map()
  const tone=c=>{
    if(!tones.has(c))tones.set(c,new T.Color(c).toArray())
    return tones.get(c)
  }
  const put=(p,n,c,k)=>{pos.push(p[0],p[1],p[2]);norm.push(n[0],n[1],n[2]);rgb.push(c[0],c[1],c[2]);kind.push(k);return kind.length-1}
  /** A flat, convex face. Its corners run anticlockwise seen from outside. */
  function face(k,c,points){
    const [a,b,d]=points,u=V(b[0]-a[0],b[1]-a[1],b[2]-a[2]),n=u.cross(V(d[0]-a[0],d[1]-a[1],d[2]-a[2])).normalize().toArray(),col=tone(c)
    const first=kind.length
    for(const p of points)put(p,n,col,k)
    for(let i=2;i<points.length;i++)idx.push(first,first+i-1,first+i)
  }
  /** A box with its middle at `m`, along three directions that are at right angles, with half sizes `s`. */
  function block(k,c,m,[ax,ay,az],[l,h,w]){
    const at=(i,j,q)=>[0,1,2].map(t=>m[t]+ax[t]*l*i+ay[t]*h*j+az[t]*w*q)
    for(const f of [[[1,-1,1],[1,-1,-1],[1,1,-1],[1,1,1]],[[-1,-1,-1],[-1,-1,1],[-1,1,1],[-1,1,-1]],
      [[-1,1,1],[1,1,1],[1,1,-1],[-1,1,-1]],[[-1,-1,-1],[1,-1,-1],[1,-1,1],[-1,-1,1]],
      [[-1,-1,1],[1,-1,1],[1,1,1],[-1,1,1]],[[1,-1,-1],[-1,-1,-1],[-1,1,-1],[1,1,-1]]])face(k,c,f.map(p=>at(...p)))
  }
  /** An upright box: the middle of its foot, its length along x, height and width, turned `turn` about the vertical. */
  function box(k,c,x,y,z,l,h,w,turn=0){
    const u=Math.cos(turn),v=Math.sin(turn)
    block(k,c,[x,y+h/2,z],[[u,0,-v],[0,1,0],[v,0,u]],[l/2,h/2,w/2])
  }
  /** A straight bar from `a` to `b`, `h` deep and `w` wide. */
  function bar(k,c,a,b,h,w=h){
    const d=V(b[0]-a[0],b[1]-a[1],b[2]-a[2]),long=d.length()
    d.normalize()
    const across=Math.abs(d.y)>.999?V(0,0,1):V(-d.z,0,d.x).normalize(),over=across.clone().cross(d)
    block(k,c,[0,1,2].map(i=>(a[i]+b[i])/2),[d.toArray(),over.toArray(),across.toArray()],[long/2,h/2,w/2])
  }
  /**
   * Turns a profile round an axis through `at`. The profile's rows are [radius, distance along the axis], and its
   * outside is to the right of the way it runs. Rows whose third value is true are rounded over, not creased.
   */
  function turned(k,c,at,axis,profile,{n=24,from=0,sweep=TAU,flat=false}={}){
    const d=V(...axis).normalize(),u=Math.abs(d.y)>.9?V(1,0,0):V(-d.z,0,d.x).normalize(),v=d.clone().cross(u),col=tone(c)
    const slant=[]
    for(let i=1;i<profile.length;i++){
      const r=profile[i][0]-profile[i-1][0],s=profile[i][1]-profile[i-1][1],l=Math.hypot(r,s)||1
      slant.push([s/l,-r/l])
    }
    const lean=(i,own)=>{
      const row=profile[i]
      if(!row[2]||i===0||i===profile.length-1)return slant[own]
      const a=slant[i-1],b=slant[i],l=Math.hypot(a[0]+b[0],a[1]+b[1])||1
      return [(a[0]+b[0])/l,(a[1]+b[1])/l]
    }
    for(let i=1;i<profile.length;i++){
      const first=kind.length
      for(let j=0;j<=n;j++){
        for(const [q,[r,s]] of [[i-1,profile[i-1]],[i,profile[i]]]){
          const t=from+sweep*(flat?Math.floor(j)+.0:j)/n,cx=Math.cos(t),cy=Math.sin(t),[o,a]=lean(q,i-1)
          const p=[0,1,2].map(e=>at[e]+d.getComponent(e)*s+(u.getComponent(e)*cx+v.getComponent(e)*cy)*r)
          put(p,[0,1,2].map(e=>d.getComponent(e)*a+(u.getComponent(e)*cx+v.getComponent(e)*cy)*o),col,k)
        }
        if(j){const e=first+2*j;idx.push(e-2,e,e-1,e-1,e,e+1)}
      }
    }
  }
  /** A round bar or pipe from `a` to `b`. */
  function tube(k,c,a,b,r,n=8,r2=r){
    const d=[b[0]-a[0],b[1]-a[1],b[2]-a[2]]
    turned(k,c,a,d,[[0,0],[r,0],[r2,Math.hypot(...d)],[0,Math.hypot(...d)]],{n})
  }
  /**
   * Folded sheet: a profile of [along, out] points carried `rise` far. `along` crossed with the direction of
   * `rise` is the outside.
   */
  function fold(k,c,at,along,out,rise,profile){
    const col=tone(c),spot=([u,v],t)=>[0,1,2].map(e=>at[e]+along[e]*u+out[e]*v+rise[e]*t)
    for(let i=1;i<profile.length;i++){
      const [p,q]=[profile[i-1],profile[i]],l=Math.hypot(q[0]-p[0],q[1]-p[1])||1
      const n=[0,1,2].map(e=>(-along[e]*(q[1]-p[1])+out[e]*(q[0]-p[0]))/l),first=kind.length
      for(const [w,t] of [[p,0],[q,0],[q,1],[p,1]])put(spot(w,t),n,col,k)
      idx.push(first,first+1,first+2,first,first+2,first+3)
    }
  }
  /** Runs what `draw` adds through a quarter, half or other turn about the vertical, and moves it. */
  function placed([x,y,z],turn,draw){
    const first=kind.length
    draw()
    const u=Math.cos(turn),v=Math.sin(turn)
    for(let i=first;i<kind.length;i++)for(const [list,dx,dy,dz] of [[pos,x,y,z],[norm,0,0,0]]){
      const a=list[3*i],b=list[3*i+2]
      list[3*i]=a*u+b*v+dx
      list[3*i+1]+=dy
      list[3*i+2]=-a*v+b*u+dz
    }
  }
  function finish(){
    const g=new T.BufferGeometry()
    for(const [name,data,size] of [["position",pos,3],["normal",norm,3],["color",rgb,3],["stuff",kind,1]])g.setAttribute(name,new T.Float32BufferAttribute(data,size))
    g.setIndex(idx)
    g.computeBoundingSphere()
    const mesh=new T.Mesh(g,material())
    mesh.castShadow=mesh.receiveShadow=true
    return mesh
  }
  return {face,block,box,bar,turned,tube,fold,placed,finish}
}
/** The profile of folded sheet `wide` long with ribs: `one` is a rib's own [along, out] points, repeated every `pitch`. */
export function ribs(wide,pitch,one){
  const n=Math.max(1,Math.round(wide/pitch)),out=[],step=wide/n
  for(let i=0;i<n;i++)for(const [u,v] of one)out.push([-wide/2+i*step+u*step/pitch,v])
  out.push([wide/2,one[0][1]])
  return out
}
