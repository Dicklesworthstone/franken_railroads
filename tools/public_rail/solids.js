// Castings, forgings, springs and turned parts for forge.js's builder, with rounded corners and broken
// edges. Every function adds to the batch `b` it is given. Metres.
import * as T from "three"
import {sawn,skin,thin} from "./casting.js"
import {V,frame,machined,oxidation,surfaces,tau,up} from "./forge.js"

/** Rough cast or forged steel: scale, grease, and dust where it can lie. */
export const cast=new T.MeshStandardMaterial({vertexColors:true,roughness:.7,metalness:.3})
/** The same for wheels, which rain does not streak because they turn. */
export const rolled=new T.MeshStandardMaterial({vertexColors:true,roughness:.7,metalness:.3,defines:{TURNS:1}})
/** The same for small castings that get wet and never see paint: rust in patches, not in streaks. */
export const scaled=new T.MeshStandardMaterial({vertexColors:true,roughness:.8,metalness:.25,defines:{PATCHY:1}})
surfaces.add(cast)
surfaces.add(rolled)
surfaces.add(scaled)
cast.onBeforeCompile=rolled.onBeforeCompile=scaled.onBeforeCompile=shader=>{
  shader.uniforms.scaleMap={value:oxidation}
  const field="varying vec3 onPart,partNormal;\n"
  shader.vertexShader=field+shader.vertexShader.replace("#include <begin_vertex>","#include <begin_vertex>\nonPart=position;partNormal=normal;")
  shader.fragmentShader="uniform sampler2D scaleMap;\n"+field+shader.fragmentShader.replace("#include <color_fragment>",`
      #include <color_fragment>
      vec3 facing_=pow(abs(normalize(partNormal)),vec3(4.));facing_/=facing_.x+facing_.y+facing_.z;
      #define SKIN(k,o) (texture2D(scaleMap,onPart.zy*k+o).rgb*facing_.x+texture2D(scaleMap,onPart.xz*k+o).rgb*facing_.y+texture2D(scaleMap,onPart.xy*k+o).rgb*facing_.z)
      vec3 broad=SKIN(.41,0.),tight=SKIN(2.3,0.);
      #ifdef TURNS
        // Oil creeps outwards and brake dust lands evenly all the way round.
        broad=texture2D(scaleMap,vec2(length(onPart.xy)*1.7,.37)).rgb*.7+broad*.3;
      #endif
      #ifdef PATCHY
        broad=SKIN(.9,.31).rrr*vec3(1.,1.,0.);tight=SKIN(1.7,.13);tight.r=mix(tight.r,SKIN(5.3,.57).g,.5);
      #endif
      float grime=smoothstep(.42,.8,broad.r),dusty=smoothstep(.35,.95,partNormal.y)*(.35+.65*tight.r);
      diffuseColor.rgb*=.66+.62*tight.r-.3*grime;
      #ifdef PATCHY
        diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*vec3(1.42,.99,.7),.6*smoothstep(.38,.66,SKIN(1.3,.77).r)*(1.-dusty));
      #endif
      diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*vec3(1.45,.94,.66),.55*smoothstep(.5,.78,broad.b)*(1.-dusty));
      #ifndef TURNS
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.2,.158,.112),.52*dusty);
      #endif
    `).replace("#include <roughnessmap_fragment>",`#include <roughnessmap_fragment>
      roughnessFactor=clamp(roughnessFactor+.3*(tight.g-.5)+.2*dusty-.22*grime,.3,.97);
    `).replace("#include <normal_fragment_maps>",`#include <normal_fragment_maps>
      {
        // Sand-cast skin: a shallow relief that fades before it could shimmer.
        float close_=1.-smoothstep(1.5,7.,length(vViewPosition));
        if(close_>0.){
          float h=SKIN(3.1,0.).g;
          normal=normalize(normal+vec3(SKIN(3.1,vec2(.004,0.)).g-h,SKIN(3.1,vec2(0.,.004)).g-h,0.)*.16*close_);
        }
      }`)
}

/**
 * Triangles as a flat list of corners, made into a part. Faces that meet at a shallow angle share their
 * shading, so round things look round and edges stay edges.
 */
export function solid(b,color,flat,{at=[0,0,0],turn=[],mat=cast,limit=.68}={}){
  const n=flat.length/9,face=new Float32Array(n*3),near=new Map(),key=new Array(n*3)
  for(let f=0;f<n;f++){
    const k=f*9
    const ax=flat[k+3]-flat[k],ay=flat[k+4]-flat[k+1],az=flat[k+5]-flat[k+2],bx=flat[k+6]-flat[k],by=flat[k+7]-flat[k+1],bz=flat[k+8]-flat[k+2]
    face.set([ay*bz-az*by,az*bx-ax*bz,ax*by-ay*bx],f*3)
    for(let c=0;c<3;c++){
      const id=Math.round(flat[k+c*3]*2e4)+","+Math.round(flat[k+c*3+1]*2e4)+","+Math.round(flat[k+c*3+2]*2e4)
      key[f*3+c]=id
      const list=near.get(id)
      if(list)list.push(f);else near.set(id,[f])
    }
  }
  const pos=[],nor=[],uv=[],idx=[],made=new Map(),cut=mat===machined
  for(let f=0;f<n;f++){
    const x=face[f*3],y=face[f*3+1],z=face[f*3+2],size=Math.hypot(x,y,z)
    if(size<1e-12)continue
    for(let c=0;c<3;c++){
      let u=0,v=0,w=0
      for(const g of near.get(key[f*3+c])){
        const p=face[g*3],q=face[g*3+1],r=face[g*3+2],l=Math.hypot(p,q,r)
        if(l>1e-12&&(p*x+q*y+r*z)/(l*size)>limit){u+=p;v+=q;w+=r}
      }
      const l=Math.hypot(u,v,w)||1
      u/=l;v/=l;w/=l
      const id=key[f*3+c]+"/"+Math.round(u*50)+","+Math.round(v*50)+","+Math.round(w*50)
      let i=made.get(id)
      if(i===undefined){
        i=pos.length/3
        made.set(id,i)
        pos.push(flat[f*9+c*3],flat[f*9+c*3+1],flat[f*9+c*3+2])
        nor.push(u,v,w)
        uv.push(cut?flat[f*9+c*3]:1,cut?flat[f*9+c*3+1]:1)
      }
      idx.push(i)
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(pos,3))
  g.setAttribute("normal",new T.Float32BufferAttribute(nor,3))
  g.setAttribute("uv",new T.Float32BufferAttribute(uv,2))
  g.setIndex(idx)
  b.part(g,color,...at,1,1,1,turn,mat)
  g.dispose()
}

/**
 * A casting: the skin of a distance field from casting.js, inside `box`. Hollows are as dark as the metal round them
 * makes them, measured from the field. `tone(p, normal, color)` may change the colour where the metal has worn.
 * Each `saw` [axis, place, side] cuts the casting off flat there and paints the cut. `at` and `turn` put it in its
 * place, and `shade` darkens it there as it does the batch's other parts.
 */
export function poured(b,color,field,box,{cell=.008,mat=scaled,deep=.05,tone,reach,error=.0004,saw=[],at,turn,shade}={}){
  const {pos,norm,idx}=skin(field,box,cell,reach),rgb=[],base=new T.Color(color),c=new T.Color()
  for(let i=0;i<pos.length;i+=3){
    const p=[pos[i],pos[i+1],pos[i+2]],n=[norm[i],norm[i+1],norm[i+2]]
    let open=1
    for(const [d,w] of [[deep*.3,.3],[deep,.45]])open-=w*(1-Math.max(0,Math.min(1,field(p.map((v,k)=>v+n[k]*d))/d)))
    c.copy(base)
    tone?.(p,n,c)
    rgb.push(c.r*open,c.g*open,c.b*open)
  }
  let made=thin({pos,norm,rgb,idx},error)
  const cuts=[]
  for(const [k,at,way] of saw){
    const {made:left,rings}=sawn(made,k,at,way),[u,v]=[(k+1)%3,(k+2)%3]
    made=left
    // The largest ring holding a smaller one is metal; the smaller one is a hole in it.
    const flats=rings.map(ring=>{const p=ring.map(q=>new T.Vector2(q[u],q[v]));return {p,size:T.ShapeUtils.area(p)}}).sort((a,b)=>Math.abs(b.size)-Math.abs(a.size))
    const metal=flats.filter(f=>f.size*flats[0].size>0),holes=flats.filter(f=>f.size*flats[0].size<0)
    const inside=(q,ring)=>ring.reduce((w,a,i)=>{const c=ring[(i+1)%ring.length];return a.y>q.y!==c.y>q.y&&q.x<a.x+(q.y-a.y)/(c.y-a.y)*(c.x-a.x)?!w:w},false)
    for(const f of metal){
      const own=holes.filter(h=>inside(h.p[0],f.p)).map(h=>h.p),all=[f.p,...own].flat()
      for(const tri of T.ShapeUtils.triangulateShape(f.p,own)){
        const [a,c,d]=tri.map(i=>all[i]),turn=(c.x-a.x)*(d.y-a.y)-(c.y-a.y)*(d.x-a.x)
        for(const q of turn*way>0?[a,c,d]:[a,d,c]){const w=[0,0,0];w[k]=at;w[u]=q.x;w[v]=q.y;cuts.push(...w)}
      }
    }
  }
  if(cuts.length)solid(b,CUT,cuts)
  if(at||turn){
    const q=new T.Quaternion().setFromEuler(new T.Euler(...turn??[])),v=new T.Vector3()
    for(let i=0;i<made.pos.length;i+=3){
      v.fromArray(made.pos,i).applyQuaternion(q).toArray(made.pos,i)
      for(let k=0;k<3;k++)made.pos[i+k]+=at?.[k]??0
      v.fromArray(made.norm,i).applyQuaternion(q).toArray(made.norm,i)
    }
  }
  if(shade)for(let i=0;i<made.pos.length;i+=3){
    const dim=shade(made.pos[i],made.pos[i+1],made.pos[i+2])
    for(let k=0;k<3;k++)made.rgb[i+k]*=dim
  }
  b.surface(mat,{...made,uv:new Array(made.pos.length/3*2).fill(1)})
}

/* ---------- Outlines ---------- */
/** A closed outline with its corners rounded. A point's third number is its own radius. */
export function round(points,r=0,steps=4){
  const out=[]
  points.forEach((p,i)=>{
    const a=points[(i+points.length-1)%points.length],c=points[(i+1)%points.length],own=p[2]??r
    const u=[a[0]-p[0],a[1]-p[1]],v=[c[0]-p[0],c[1]-p[1]],lu=Math.hypot(...u),lv=Math.hypot(...v)
    const cos=(u[0]*v[0]+u[1]*v[1])/(lu*lv),half=Math.acos(Math.max(-1,Math.min(1,cos)))/2
    if(!own||half>1.54){out.push([p[0],p[1]]);return}
    const back=Math.min(own/Math.tan(half),lu*.49,lv*.49)
    const s=[p[0]+u[0]/lu*back,p[1]+u[1]/lu*back],e=[p[0]+v[0]/lv*back,p[1]+v[1]/lv*back]
    for(let j=0;j<=steps;j++){
      const t=j/steps,m=1-t
      out.push([m*m*s[0]+2*m*t*p[0]+t*t*e[0],m*m*s[1]+2*m*t*p[1]+t*t*e[1]])
    }
  })
  return out
}
const area=p=>p.reduce((s,[x,y],i)=>{const [u,v]=p[(i+1)%p.length];return s+x*v-u*y},0)/2
/** Moves an outline outwards by `d`, or inwards when `d` is negative. */
export function grow(points,d){
  const way=area(points)<0?-1:1
  const facing=(p,q)=>{const l=Math.hypot(q[0]-p[0],q[1]-p[1])||1;return [(q[1]-p[1])/l*way,-(q[0]-p[0])/l*way]}
  return points.map((p,i)=>{
    const m=facing(points[(i+points.length-1)%points.length],p),k=facing(p,points[(i+1)%points.length])
    const f=d/Math.max(.5,1+m[0]*k[0]+m[1]*k[1])
    return [p[0]+(m[0]+k[0])*f,p[1]+(m[1]+k[1])*f]
  })
}
/** The right half of an outline, from top to bottom, with its left half added. */
export const mirror=points=>[...points,...points.filter(p=>Math.abs(p[0])>1e-9).reverse().map(([x,y,...r])=>[-x,y,...r])]
export const moved=(points,dx,dy)=>points.map(([x,y,...r])=>[x+dx,y+dy,...r])
export const circle=(r,x=0,y=0,n=32)=>Array.from({length:n},(_,i)=>[x+r*Math.cos(i*tau/n),y+r*Math.sin(i*tau/n)])
export const box=(w,h,r=.01)=>round([[w/2,h/2],[w/2,-h/2],[-w/2,-h/2],[-w/2,h/2]],r,3)

/* ---------- Solids ---------- */
/** An outline in x and y, `depth` thick about z=0, its edges broken by `bevel`. */
export function slab(b,color,points,depth,{holes=[],bevel=.004,limit,...where}={}){
  // three.js turns holes the right way round only for outlines that run anticlockwise.
  if(area(points)<0)points=[...points].reverse()
  const shape=new T.Shape(points.map(([x,y])=>new T.Vector2(x,y)))
  for(const h of holes)shape.holes.push(new T.Path(h.map(([x,y])=>new T.Vector2(x,y))))
  const g=new T.ExtrudeGeometry(shape,{depth:depth-2*bevel,bevelEnabled:bevel>0,bevelThickness:bevel,bevelSize:bevel,bevelOffset:-bevel,bevelSegments:1,curveSegments:1})
  g.translate(0,0,bevel-depth/2)
  const flat=(g.index?g.toNonIndexed():g).attributes.position.array
  solid(b,color,flat,{limit,...where})
  g.dispose()
}
/** A daub of paint, to see a wheel or a gear turn by: `long` in x and `wide` in y. Brushed on, so its edge isn't straight. */
export function daub(b,color,{at,long,wide,...where}){
  const edge=Array.from({length:26},(_,i)=>{
    const a=i*tau/26,wave=1+.03*Math.sin(3*a+1)+.015*Math.sin(5*a),square=Math.max(Math.abs(Math.cos(a)),Math.abs(Math.sin(a)))**-.72
    return [long/2*Math.cos(a)*square*wave,wide/2*Math.sin(a)*square*wave]
  })
  slab(b,color,edge,.0004,{at,bevel:0,...where})
}
/** A cast frame: a web with a thick lip round its outside and round each opening. */
export function framed(b,color,outline,openings,{web,lip,rim,bevel=.007,...where}){
  slab(b,color,outline,web,{holes:openings,bevel:.002,...where})
  slab(b,color,outline,lip,{holes:[grow(outline,-rim)],bevel,...where})
  for(const o of openings)slab(b,color,grow(o,rim*.8),lip*.94,{holes:[o],bevel,...where})
}
/** Where a machine is cut open to show its inside, the cut faces are painted, as on a museum's sectioned engine. */
export const CUT=0xb0341f
/**
 * A turned part, from [radius, length] pairs along `axis`. The profile runs up the axis, with the metal on
 * the side nearer the axis. `flip` points it the other way. `sweep` turns it only from one angle to another
 * and paints the two cut faces `cut`; the profile then has to be a closed ring.
 */
export function turned(b,color,profile,{axis="z",flip=false,around=48,limit=.8,sweep,cut=CUT,...where}={}){
  const flat=[],s=flip?-1:1,[start,stop]=sweep??[0,tau]
  const put=([r,l],a)=>{
    const u=r*Math.cos(a),v=r*Math.sin(a)
    return axis==="z"?[u,v,l*s]:axis==="y"?[v,l*s,u]:[l*s,u,v]
  }
  if(sweep){
    const tris=T.ShapeUtils.triangulateShape(profile.map(([r,l])=>new T.Vector2(r,l)),[]),caps=[]
    for(const [a,way] of [[start,1],[stop,-1]])for(const [i,j,k] of tris){
      const [p,q,m]=[profile[i],profile[j],profile[k]].map(o=>put(o,a)),turn=(profile[j][0]-profile[i][0])*(profile[k][1]-profile[i][1])-(profile[k][0]-profile[i][0])*(profile[j][1]-profile[i][1])
      caps.push(...((turn>0)===(way*s>0)?[p,q,m]:[p,m,q]).flat())
    }
    solid(b,cut,caps,{...where,limit})
    profile=[...profile,profile[0]]
  }
  for(let i=0;i<around;i++){
    const a=start+i/around*(stop-start),c=start+(i+1)/around*(stop-start)
    for(let j=1;j<profile.length;j++){
      const p=profile[j-1],q=profile[j],A=put(p,a),B=put(p,c),C=put(q,c),D=put(q,a)
      if(p[0]>1e-6)flat.push(...(s>0?[A,B,C]:[A,C,B]).flat())
      if(q[0]>1e-6)flat.push(...(s>0?[A,C,D]:[A,D,C]).flat())
    }
  }
  solid(b,color,flat,{limit,...where})
}
/** A coil spring standing on `at`, with closed ends ground flat. */
export function coil(b,color,{at,mean,bar,high,turns,mat=cast,hand=1,ring=8,per=16}){
  const all=turns+1.8,n=Math.round(all*per),rows=[],flat=[]
  // The end turns lie against their neighbours. The ones between share out the height.
  const low=bar*.5,first=bar*.92,end=.9
  const rise=t=>t<end?low+first*t/end:t>all-end?high-low-first*(all-t)/end:low+first+(high-2*low-2*first)*(t-end)/(all-2*end)
  for(let i=0;i<=n;i++){
    const t=i/per,a=t*tau*hand,slope=(rise(t+.001)-rise(t-.001))/.002/(tau*mean),l=Math.hypot(1,slope)
    const c=Math.cos(a),s=Math.sin(a),over=[slope*s*hand/l,1/l,-slope*c*hand/l]
    rows.push(Array.from({length:ring},(_,k)=>{
      const q=k/ring*tau,u=Math.cos(q)*bar/2,v=Math.sin(q)*bar/2
      return [(mean+u)*c+over[0]*v,Math.max(0,Math.min(high,rise(t)+over[1]*v)),(mean+u)*s+over[2]*v]
    }))
  }
  for(let i=0;i<n;i++)for(let k=0;k<ring;k++){
    const m=(k+1)%ring,p=rows[i][k],q=rows[i][m],r=rows[i+1][m],s=rows[i+1][k]
    flat.push(...(hand>0?[p,q,r,p,r,s]:[p,r,q,p,s,r]).flat())
  }
  solid(b,color,flat,{at,mat,limit:.5})
}
/** A round bar through `points`, bent to a smooth curve. */
export function bent(b,color,r,points,{mat=cast,ring=8,steps=6}={}){
  const g=new T.TubeGeometry(new T.CatmullRomCurve3(points.map(p=>V(...p)),false,"centripetal"),steps*(points.length-1),r,ring,false)
  b.part(g,color,0,0,0,1,1,1,[],mat)
  g.dispose()
}
/** A strip of quads between matching rows of points, closed round, facing outwards when the rows run up +Z anticlockwise. */
const wrapped=rows=>rows.slice(1).flatMap((q,j)=>q.flatMap((c,i)=>{const p=rows[j],k=(i+1)%q.length;return [p[i],p[k],q[k],p[i],q[k],c].flat()}))
/**
 * A hexagon nut standing on `at` and facing +Z: `across` its corners, `high`, with a hole of radius `bore`. Its
 * corners are turned off at 30 degrees, which leaves the curved edges a real one has.
 */
export function nut(b,color,{at,across,high,bore,mat}){
  const n=72,flat=across/2*Math.cos(tau/12),face=flat*.97,ring=(r,z)=>Array.from({length:n},(_,i)=>{const a=i*tau/n,q=r(a);return [q*Math.cos(a),q*Math.sin(a),z(q)]})
  const side=a=>flat/Math.cos((a+tau/12)%(tau/6)-tau/12),slope=q=>Math.max(0,q-face)*Math.tan(tau/12)
  solid(b,color,wrapped([ring(side,slope),ring(side,q=>high-slope(q)),ring(()=>face,()=>high),ring(()=>bore+.0015,()=>high),ring(()=>bore,()=>high-.0015),ring(()=>bore,()=>0)]),{at,mat,limit:.93})
}
/** The threaded end of a shaft of radius `r`, from `at` to `long` further along +Z: a real helix, `pitch` a turn. */
export function thread(b,color,{at,r,long,pitch,mat}){
  const n=40,rows=Math.round(long/pitch*8),deep=pitch*.55
  const ring=j=>Array.from({length:n},(_,i)=>{
    const a=i*tau/n,z=long*j/rows,turn=((z/pitch-i/n)%1+1)%1,tip=Math.min(1,(long-z)/(pitch*.8))
    const q=r-deep*(1-tip)-deep*Math.max(0,Math.min(1,(1-Math.abs(turn*2-1))*1.35-.15))*tip
    return [q*Math.cos(a),q*Math.sin(a),z]
  })
  const body=Array.from({length:rows+1},(_,j)=>ring(j)),end=body.at(-1)
  solid(b,color,[...wrapped(body),...end.flatMap((p,i)=>[p,end[(i+1)%n],[0,0,long]].flat())],{at,mat,limit:.8})
}
const hexagon=(()=>{
  const flat=[],p=[[0,1],[.84,1],[1,.86],[1,0]],q=(k,t)=>[p[k][0]*Math.cos(t),p[k][1],-p[k][0]*Math.sin(t)]
  for(let i=0;i<6;i++)for(let j=0;j<3;j++){
    const a=i*tau/6,c=(i+1)*tau/6
    if(j)flat.push(...q(j,a),...q(j+1,a),...q(j,c))
    flat.push(...q(j,c),...q(j+1,a),...q(j+1,c))
  }
  const g=new T.BufferGeometry()
  g.setAttribute("position",new T.Float32BufferAttribute(flat,3))
  g.computeVertexNormals()
  g.setAttribute("uv",new T.Float32BufferAttribute(new Float32Array(flat.length/3*2).fill(1),2))
  return g
})()
const washer=new T.CylinderGeometry(1,1,1,18)
/** A hexagon head on a washer, `size` across its corners, facing along `way`. */
export function bolt(b,[x,y,z],way,size,color=0x8b8172){
  const d=V(...way).normalize(),q=new T.Quaternion().setFromUnitVectors(up,d),w=size*.1
  b.part(washer,frame,x+d.x*w/2,y+d.y*w/2,z+d.z*w/2,size*.62,w,size*.62,q,cast)
  b.part(hexagon,color,x+d.x*w,y+d.y*w,z+d.z*w,size/2,size*.38,size/2,q,cast)
}

/* ---------- Cast lettering ---------- */
// Each figure as one stroke of a pattern maker's letters, on a grid two wide and four high.
const FIGURES={
  0:[[0,1],[0,3],[.5,4],[1.5,4],[2,3],[2,1],[1.5,0],[.5,0],[0,1]],1:[[.4,3.2],[1.1,4],[1.1,0]],2:[[0,3.1],[.5,4],[1.5,4],[2,3.1],[1.9,2.3],[0,0],[2,0]],
  3:[[0,4],[2,4],[.9,2.4],[1.7,2.1],[2,1.4],[1.9,.6],[1.3,0],[.5,0],[0,.6]],4:[[1.5,0],[1.5,4],[0,1.2],[2,1.2]],5:[[1.9,4],[.2,4],[0,2.2],[1.4,2.5],[2,1.7],[1.9,.7],[1.3,0],[.5,0],[0,.5]],
  6:[[1.7,4],[.5,2.7],[0,1.2],[.5,0],[1.5,0],[2,.9],[1.5,2.1],[.4,2.1]],7:[[0,4],[2,4],[.7,0]],8:[[1,2.2],[.2,2.8],[.4,4],[1.6,4],[1.8,2.8],[1,2.2],[0,1.2],[.4,0],[1.6,0],[2,1.2],[1,2.2]],
  9:[[1.6,1.9],[.5,1.9],[0,3],[.5,4],[1.5,4],[2,2.8],[1.5,1.3],[.4,0]],
}
/**
 * Figures standing `proud` of a casting's face that looks along +Z, rightwards from [x, y], their lower left corner.
 * Each stroke is seated on the skin of `field`, which lies somewhere between the two depths `within`.
 */
export function figures(b,color,text,{at:[x,y],field,within,high=.032,proud=.004,mat=cast}){
  const u=high/4,wide=high*.15
  for(const c of text){
    const line=FIGURES[c]??[]
    for(let i=1;i<line.length;i++){
      const [[p,q],[r,s]]=[line[i-1],line[i]],l=Math.hypot(r-p,s-q)*u
      const mx=x+(p+r)/2*u,my=y+(q+s)/2*u
      let [low,z]=within
      for(let k=0;k<12;k++){const m=(low+z)/2;if(field([mx,my,m])<0)low=m;else z=m}
      b.box(color,mx,my,z,l+wide*.7,wide,proud*2,[0,0,Math.atan2(s-q,r-p)],mat)
    }
    x+=(line.length?2.9:1.6)*u
  }
}
