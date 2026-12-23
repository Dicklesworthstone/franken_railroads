// What the rolling stock is built with: paint and bare steel, the noise that weathers them, and a
// builder that joins solids into one mesh. Metres, +X forward, +Y up.
import * as T from "three"
import planes from "./surfaces.js"

export const red=0xad3925, wine=0x762119, ink=0x161d23, black=0x101214, gold=0xf5b740
export const frame=0x34393a, rust=0x634532, iron=0x555049, bright=0x96968c, ivory=0xf7edc9
export const sides=[-1,1], V=(...v)=>new T.Vector3(...v)
export const up=V(0,1,0)
export const unit=new T.BoxGeometry(), rod=new T.CylinderGeometry(1,1,1,8)
export const disc=new T.CylinderGeometry(1,1,1,24), dome=new T.SphereGeometry(1,32,16)
export const paint=new T.MeshStandardMaterial({vertexColors:true,roughness:.43,metalness:.14})
/** Glass. Its color is how much light gets through it. */
export const glass=new T.MeshStandardMaterial({vertexColors:true,metalness:0,roughness:.03,transparent:true,depthWrite:false})
export const lamps=new T.MeshBasicMaterial({vertexColors:true,toneMapped:false})
export const cached=new Map(), owned=new Set(), surfaces=new Set([paint,glass,lamps])
// Both faces of a pane reflect the sky and the ground, by Fresnel's law. What they let in, less what the
// glass takes out, shows what is behind it.
glass.onBeforeCompile=shader=>{
  shader.fragmentShader=shader.fragmentShader.replace("#include <opaque_fragment>",`
    float one=.04+.96*pow(1.-abs(dot(normal,normalize(vViewPosition))),5.),both=2.*one/(1.+one);
    diffuseColor.a=1.-(1.-both)*dot(diffuseColor.rgb,vec3(1./3.));
    outgoingLight=totalSpecular*2./(1.+one)/diffuseColor.a;
    #include <opaque_fragment>
  `)
}
// Tileable octave noise. Red carries the broad patina, green the fine
// surface roughness and blue the directional rain and rust streaks.
function patina(){
  const n=512,bytes=new Uint8Array(n*n*4)
  let seed=765
  const noise=Float32Array.from({length:n*n},()=>((seed=Math.imul(seed,48271)>>>0)/4294967296))
  const f=(x,y)=>noise[(x&511)+n*(y&511)]
  function blend(x,y,k,l=k){
    const u=x/k,v=y/l,i=Math.floor(u),j=Math.floor(v),a=u-i,b=v-j
    return (f(i*k,j*l)*(1-a)+f((i+1)*k,j*l)*a)*(1-b)+
      (f(i*k,(j+1)*l)*(1-a)+f((i+1)*k,(j+1)*l)*a)*b
  }
  for(let y=0;y<n;y++)for(let x=0;x<n;x++){
    const i=(x+y*n)*4
    bytes[i]=blend(x,y,64)*81+blend(x,y,16)*77+blend(x,y,4)*59+f(x,y)*38
    bytes[i+1]=f(x,y)*138+blend(x,y,4)*117
    bytes[i+2]=blend(x,y,2,128)*116+blend(x,y,8,64)*81+blend(x,y,1,16)*58
    bytes[i+3]=255
  }
  const t=new T.DataTexture(bytes,n,n)
  t.wrapS=t.wrapT=T.RepeatWrapping
  t.generateMipmaps=true
  t.minFilter=T.LinearMipmapLinearFilter
  t.magFilter=T.LinearFilter
  t.needsUpdate=true
  return t
}
export const oxidation=patina()
/**
 * Gives the vertex shader `own`, which vehicle a part belongs to. It's the part's place in the list, unless
 * only some of the vehicles are being drawn. Then instanceColor says which, and isn't a colour.
 */
function identify(shader){
  shader.vertexShader=shader.vertexShader.replace("#include <uv_vertex>",`
    float own=0.;
    #ifdef USE_INSTANCING_COLOR
      own=instanceColor.r;
    #elif defined(USE_INSTANCING)
      own=float(gl_InstanceID);
    #endif
    #include <uv_vertex>`).replace("#include <color_vertex>",`
    #include <color_vertex>
    #ifdef USE_INSTANCING_COLOR
      vColor=vec4(1.);
      #ifdef USE_COLOR
        vColor.rgb=color;
      #endif
    #endif`)
}
export function weather(shader){
  identify(shader)
  shader.uniforms.rustMap={value:oxidation}
  const field="varying vec3 steel;varying float unitSeed;\n"
  shader.vertexShader=field+shader.vertexShader.replace("#include <begin_vertex>",
    `#include <begin_vertex>
      steel=position;
      unitSeed=fract(own*.618034);
    `)
  shader.fragmentShader="uniform sampler2D rustMap;\n"+field+
    shader.fragmentShader.replace("#include <color_fragment>",`
    #include <color_fragment>
    #ifdef BUCKLED
      // At one metre for one, the nose's slanted sides would run along a line of the pattern.
      const float turned=2.1;
    #else
      const float turned=1.;
    #endif
    vec2 panel=vec2(steel.x+steel.z*turned,steel.y+steel.z*.13)+unitSeed*3.11;
    vec3 wash=texture2D(rustMap,panel*.267).rgb;
    vec3 grit=texture2D(rustMap,panel*.87).rgb;
    float rain=smoothstep(.52,.86,wash.b)*(.25+.75*grit.r);
    float dust=(1.-smoothstep(.24,2.35,steel.y))*(.18+.68*wash.r+.14*grit.g);
    float soot=smoothstep(.55,.81,wash.r)*(.4+.6*grit.r);
    diffuseColor.rgb*=(.82+.38*grit.r-.47*rain-.44*soot)*mix(vec3(1.),vec3(1.26,1.08,.89),unitSeed);
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.088,.069,.051),.41*dust);
    diffuseColor.rgb+=vec3(.042,.025,.012)*rain*grit.g;
    `).replace("#include <roughnessmap_fragment>",`
    #include <roughnessmap_fragment>
    roughnessFactor=clamp(roughnessFactor+.2*(grit.g-.5)+.6*dust,.2,.93);
    `).replace("#include <normal_fragment_maps>",`
    #include <normal_fragment_maps>
    #ifdef BUCKLED
      // Sheet steel draws in a degree or two between its welds, so a low sun never catches a whole panel at once.
      vec3 at=steel*vec3(6.1,7.3,6.7)+unitSeed*19.;
      vec3 bow=vec3(cos(at.y+1.3*sin(at.z*.6)),cos(at.x*.8+1.7*sin(at.y*.55)),cos(at.y*.9+1.1*sin(at.x*.7)))*.02;
      normal=normalize(normal+(viewMatrix*vec4(bow,0.)).xyz);
    #endif
    `).replace("#include <lights_physical_fragment>",`
    #include <lights_physical_fragment>
    #ifdef BUCKLED
      // Old enamel has chalked and carries a road film. Only what is left of its varnish shines.
      float varnish=clamp(.21-.3*(wash.r-.5)-.12*(grit.r-.5)-.14*rain-.25*dust,.05,.5);
      material.specularColor*=varnish;
      material.specularColorBlended*=varnish;
      material.specularF90*=varnish;
    #endif
    `).replace("#include <opaque_fragment>",`
    // Where there is no sky to reflect, broad sky and ground tones give curved tank shells and
    // painted cab shoulders different responses at grazing incidence.
    #ifndef USE_ENVMAP
    vec3 eye=normalize(vViewPosition);
    vec3 r=inverseTransformDirection(reflect(-eye,normal),viewMatrix);
    float horizon=smoothstep(-.08,.29,r.y);
    vec3 env=mix(vec3(.038,.03,.02),vec3(.11,.149,.204),horizon);
    float fres=pow(1.-clamp(dot(normal,eye),0.,1.),4.);
    outgoingLight+=env*(.028+.23*fres+.19*pow(max(0.,r.y),8.))*(1.12-roughnessFactor);
    #endif
    #include <opaque_fragment>
    `)
}
paint.onBeforeCompile=weather
paint.userData.own=true
function halo(){
  const c=document.createElement("canvas")
  c.width=c.height=128
  const ctx=c.getContext("2d"),gradient=ctx.createRadialGradient(64,64,4,64,64,63)
  for(const [r,a] of [[0,1],[.17,.61],[.41,.2],[.7,.066],[1,0]])gradient.addColorStop(r,"rgba(255,199,100,"+a+")")
  ctx.fillStyle=gradient
  ctx.fillRect(0,0,128,128)
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  const m=new T.MeshBasicMaterial({map,transparent:true,depthWrite:false,blending:T.AdditiveBlending,toneMapped:false})
  m.onBeforeCompile=shader=>{
    shader.vertexShader="varying float facing;\n"+shader.vertexShader.replace("#include <project_vertex>",`
      #include <project_vertex>
      vec3 dir=normal;
      #ifdef USE_INSTANCING
        dir=mat3(instanceMatrix)*dir;
      #endif
      facing=dot(normalize(normalMatrix*dir),normalize(-mvPosition.xyz));
    `)
    shader.fragmentShader="varying float facing;\n"+shader.fragmentShader.replace("#include <map_fragment>",`
      #include <map_fragment>
      diffuseColor.a*=smoothstep(.23,.91,facing)*.79;
    `)
  }
  surfaces.add(m)
  return m
}
export const glow=halo()

// One draw per car body series. Select the painted serial in the vertex
// shader so a long consist can retain individually lettered cars.
function stencils(){
  const c=document.createElement("canvas")
  c.width=c.height=2048
  const ctx=c.getContext("2d")
  for(let i=0;i<64;i++){
    ctx.save()
    ctx.translate((i%4)*512,Math.floor(i/4)*128)
    ctx.fillStyle="#f1ead8"
    ctx.font="bold 61px Arial"
    ctx.fillText("SPRX  "+(716128+i*7),7,58)
    ctx.font="bold 20px monospace"
    ctx.fillText("SIERRA PACIFIC    •    FREIGHT",8,91)
    ctx.fillText("SERVICE   /   CAR DEPARTMENT",8,115)
    ctx.restore()
  }
  const map=new T.CanvasTexture(c)
  map.colorSpace=T.SRGBColorSpace
  map.anisotropy=8
  // Blended, so that lettering fades with distance instead of breaking up.
  const mat=new T.MeshStandardMaterial({map,transparent:true,depthWrite:false,alphaTest:.03,roughness:.78,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2})
  mat.onBeforeCompile=shader=>{
    identify(shader)
    shader.vertexShader=shader.vertexShader.replace("#include <uv_vertex>",`
      #include <uv_vertex>
      vMapUv=(vMapUv+vec2(mod(own,4.),15.-floor(own/4.)))/vec2(4.,16.);
    `)
  }
  mat.userData.own=true
  surfaces.add(mat)
  return mat
}
export const serial=stencils()
/**
 * Joins parts into one mesh. `shade(x,y,z)` darkens places the sky doesn't reach. `plain` leaves flat faces
 * that share a plane as they are.
 */
export function batch({shade,plain}={}){
  const parts=new Map()
  function buffer(mat){
    if(!parts.has(mat))parts.set(mat,{pos:[],norm:[],rgb:[],uv:[],idx:[]})
    return parts.get(mat)
  }
  function part(geo,color,x,y,z,l,h,w,rotation,mat=paint){
    const {pos,norm,rgb,uv,idx}=buffer(mat)
    const index=pos.length/3,c=new T.Color(color)
    const q=rotation?.isQuaternion?rotation:new T.Quaternion().setFromEuler(new T.Euler(...(rotation||[])))
    const p=V(),n=V(),a=geo.attributes
    for(let i=0;i<a.position.count;i++){
      p.fromBufferAttribute(a.position,i).multiply(V(l,h,w)).applyQuaternion(q)
      n.fromBufferAttribute(a.normal,i).divide(V(l,h,w)).normalize().applyQuaternion(q)
      pos.push(p.x+x,p.y+y,p.z+z)
      norm.push(n.x,n.y,n.z)
      const ao=(.86+.14*a.uv.getY(i))*(shade?shade(p.x+x,p.y+y,p.z+z):1)
      rgb.push(c.r*ao,c.g*ao,c.b*ao)
      uv.push(a.uv.getX(i),a.uv.getY(i))
    }
    if(geo.index)for(const k of geo.index.array)idx.push(index+k)
    else for(let i=0;i<a.position.count;i++)idx.push(index+i)
  }
  const box=(...a)=>part(unit,...a)
  // XY outline extruded along local Z. Rounded steel edges catch light
  // on cast housings, drawgear and thin rubber window seals.
  function casting(color,outline,depth,bevel,position,rotation=[],mat=paint,curveSegments=4){
    const geo=new T.ExtrudeGeometry(outline,{depth,bevelEnabled:bevel>0,bevelThickness:bevel,
      bevelSize:bevel,bevelSegments:2,curveSegments})
    geo.translate(0,0,-depth/2)
    part(geo,color,...position,1,1,1,rotation,mat)
    geo.dispose()
  }
  const rounded=(w,h,r)=>{
    const a=w*.5,b=h*.5
    const shape=new T.Shape()
    shape.moveTo(-a+r,-b)
    shape.lineTo(a-r,-b);shape.quadraticCurveTo(a,-b,a,-b+r)
    shape.lineTo(a,b-r);shape.quadraticCurveTo(a,b,a-r,b)
    shape.lineTo(-a+r,b);shape.quadraticCurveTo(-a,b,-a,b-r)
    shape.lineTo(-a,-b+r);shape.quadraticCurveTo(-a,-b,-a+r,-b)
    return shape
  }
  function hose(color,radius,...points){
    const curve=new T.CatmullRomCurve3(points.map(p=>V(...p)))
    const geo=new T.TubeGeometry(curve,4*(points.length-1),radius,7,false)
    part(geo,color,0,0,0,1,1,1)
    geo.dispose()
  }
  function tube(c,r,a,b,mat=paint){
    const d=V(...b).sub(V(...a)),m=V(...a).addScaledVector(d,.5)
    part(r>.065?disc:rod,c,m.x,m.y,m.z,r,d.length(),r,new T.Quaternion().setFromUnitVectors(up,d.normalize()),mat)
  }
  function pipe(c,r,...nodes){
    for(let i=1;i<nodes.length;i++)tube(c,r,nodes[i-1],nodes[i])
  }
  function panel(c,points,mat=paint,rect=[0,0,1,1]){
    const {pos,norm,rgb,uv,idx}=buffer(mat),k=pos.length/3
    const [a,b,d]=points.map(p=>V(...p))
    const n=b.sub(a).cross(d.sub(a)).normalize(),col=new T.Color(c)
    const [u,v,w,h]=rect
    for(const p of points){
      pos.push(...p)
      norm.push(n.x,n.y,n.z)
      rgb.push(col.r,col.g,col.b)
    }
    uv.push(u,v,u+w,v,u+w,v+h,u,v+h)
    idx.push(k,k+1,k+2,k,k+2,k+3)
  }
  /** Adds a finished surface: positions, normals and colours in threes, uv in pairs, and its triangles. */
  function surface(mat,made){
    const v=buffer(mat),k=v.pos.length/3
    for(const key of ["pos","norm","rgb","uv"])for(const x of made[key])v[key].push(x)
    for(const i of made.idx)v.idx.push(k+i)
  }
  // Convex YZ cross-sections in counterclockwise order from the nose.
  function loft(c,rings){
    const lines=rings.map(([x,profile])=>profile.map(([y,z])=>[x,y,z]))
    for(let j=1;j<lines.length;j++){
      const a=lines[j-1],b=lines[j]
      for(let i=0;i<a.length;i++){
        const k=(i+1)%a.length
        panel(c,[a[i],a[k],b[k],b[i]])
      }
    }
    for(const line of [[...lines[0]].reverse(),lines.at(-1)]){
      const v=buffer(paint),k=v.pos.length/3,col=new T.Color(c)
      for(const p of line){
        v.pos.push(...p)
        v.norm.push(line[0][0]===lines[0][0][0]?-1:1,0,0)
        v.rgb.push(col.r,col.g,col.b)
        v.uv.push(0,0)
      }
      for(let i=2;i<line.length;i++)v.idx.push(k,k+i-1,k+i)
    }
  }
  function finish(){
    const root=new T.Group()
    for(const [mat,v] of parts){
      const trimmed=mat===paint&&!plain?planes.resolve(v):null
      const geo=new T.BufferGeometry()
      for(const [key,data,size] of [["position",v.pos,3],["normal",v.norm,3],["color",v.rgb,3],["uv",v.uv,2]]){
        geo.setAttribute(key,new T.Float32BufferAttribute(data,size))
      }
      geo.setIndex(v.idx)
      if(trimmed)geo.userData.trimmed=trimmed
      geo.computeBoundingSphere()
      const mesh=new T.Mesh(geo,mat)
      mesh.castShadow=mesh.receiveShadow=mat!==lamps&&mat!==glow&&mat!==glass
      root.add(mesh)
      owned.add(geo)
    }
    return root
  }
  return {shade,box,part,tube,pipe,panel,loft,casting,rounded,hose,surface,finish}
}


/**
 * Where kit() may find a part already made and leave one it made. A page can point these at parts made from this
 * same code ahead of time, so it need not cast them again; `get` returns undefined for a part it doesn't have.
 */
export const kitStore={get:null,put:null}
export function kit(key,build){
  if(!cached.has(key)){
    const kept=kitStore.get?.(key)
    const made=kept??build()
    if(!kept)kitStore.put?.(key,made)
    cached.set(key,made)
  }
  return cached.get(key).clone()
}

/**
 * Steel cut on a lathe or a gear cutter, with a film of oil. The tool leaves fine rings round each part's own
 * axis, and they stretch its highlights across them. A part's uv is its place in x and y from that axis.
 */
export const machined=new T.MeshPhysicalMaterial({vertexColors:true,roughness:.33,metalness:.86,anisotropy:.62})
surfaces.add(machined)
machined.onBeforeCompile=shader=>{
  shader.uniforms.oilField={value:oxidation}
  const local="varying vec3 onPart,ringWay;varying vec2 fromAxis;\n"
  shader.vertexShader=local+shader.vertexShader.replace("#include <begin_vertex>",`#include <begin_vertex>
      onPart=position;fromAxis=uv;
      ringWay=vec3(-uv.y,uv.x,0.);
      #ifdef USE_INSTANCING
        ringWay=mat3(instanceMatrix)*ringWay;
      #endif
      ringWay=normalMatrix*ringWay;`)
  shader.fragmentShader="uniform sampler2D oilField;\n"+local+shader.fragmentShader.replace("#include <color_fragment>",`
      #include <color_fragment>
      vec2 face=onPart.xy+onPart.z*vec2(.37,.31);
      vec3 film=texture2D(oilField,face*1.72).rgb,grit=texture2D(oilField,face*8.3).rgb;
      // Each ring is one row of the picture, so the marks run true and blur away with distance.
      float along=length(fromAxis)+onPart.z,rings=texture2D(oilField,vec2(along*9.,.37)).g+texture2D(oilField,vec2(along*37.,.71)).g-1.;
      float stain=smoothstep(.5,.92,film.r*.8+grit.g*.2);
      diffuseColor.rgb*=.78+.2*film.r+.1*grit.g+.16*rings;
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.09,.066,.042),stain*.5);
    `).replace("#include <roughnessmap_fragment>",`
      #include <roughnessmap_fragment>
      roughnessFactor=clamp(roughnessFactor+.2*stain+.14*(grit.g-.5)-.12*rings,.2,.7);
    `).replace("#include <metalnessmap_fragment>",`
      #include <metalnessmap_fragment>
      metalnessFactor*=1.-.45*stain;
      #ifndef USE_ENVMAP
        // With no sky to reflect, bare metal would be black.
        metalnessFactor*=.4;
      #endif
    `).replace("#include <normal_fragment_maps>",`
      #include <normal_fragment_maps>
      {
        // Light spreads most at right angles to the grooves.
        vec3 across=cross(normal,ringWay);
        if(dot(across,across)>1e-10){
          tbn[0]=normalize(across);
          tbn[1]=cross(normal,tbn[0]);
          normal=normalize(normal+tbn[0]*rings*.09*(1.-smoothstep(1.,5.,length(vViewPosition))));
        }
      }
    `)
}
export const copper=0xd27137,steel=0xb7c5ca,blue=0x436070
export const tau=2*Math.PI