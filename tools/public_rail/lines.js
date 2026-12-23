// What makes several locomotives work as one: three air hoses on each side of the coupler and a jumper cable with
// 27 conductors. Two units are joined by the hoses on one side and by one cable. The other hoses hang down in
// front of the plow, as they do in "NS 3673 (ET44AC) (27125022199).jpg" on Wikimedia Commons, from which their
// places, the cable's sag and its colour are scaled. Hose sizes and the 34 inches over all are PowerRail's
// (powerrail-locomotive-hoses-82023.pdf). Walls, weights and stiffnesses are estimates.
// Each end is drawn in its own frame: x out from the end plate, y up from the rail, z to its right hand side.
import * as T from "three"
import {batch,kit,sides} from "./forge.js"
import {bent,bolt,cast,round,slab,turned} from "./solids.js"
import {between,hang,hose,spans} from "./hose.js"
import {gladhand} from "./couplers.js"
import {plow} from "./locomotive.js"

const INCH=.0254,DOWN=-.35,OUT=.07,HIGH=.98
/** From the coupler outwards: for releasing every unit's brakes, the shared air supply, and applying them. */
export const HOSES=[
  {name:"actuating",z:.52,outer:.0167,inner:.375*INCH,hand:.7},
  {name:"main reservoir",z:.68,outer:.0222,inner:.5625*INCH,hand:.9},
  {name:"application and release",z:.84,outer:.0167,inner:.375*INCH,hand:.7}
]
export const CABLE={z:.62,high:1.28,out:.1,radius:.019,length:1.25,plug:.13}
const HAND=.13,REACH=.105,RUBBER=34*INCH-HAND-.034
/** From the end plate of a unit to its coupler's pulling face. */
const SETBACK=.55
const rubber=0x17181a,iron=0x55524c,plated=0x8f7b4e,jacket=0x7c2a20,grey=0x6c6f70,cap=0xa3231b
const tilt=[0,0,DOWN],cos=Math.cos(DOWN),sin=Math.sin(DOWN)
/** The plow's edge slants, so a round hose touches it a little sooner than an upright cut through its middle shows. */
const thick=h=>h.outer*1.04+.0004
/** What a hose may rest on: the plow in front of it, seen from its fitting. */
function face(z){
  const u=(z-.3)/1.14,edge=Array.from({length:13},(_,k)=>{const [x,y]=plow(u,1-k/12);return [x-OUT,y-HIGH]})
  return [[edge[0][0]-.02,edge[0][1]],...edge]
}
const parts=(h,reach)=>[{length:RUBBER,...hose(h.outer,h.inner)},{length:reach,weight:h.hand*9.81/reach,stiffness:300}]
const hung=new Map()
/** A hose hanging free. */
export function free(h){
  if(!hung.has(h))hung.set(h,hang({parts:parts(h,HAND),angle:DOWN,wall:face(h.z),radius:thick(h)}))
  return hung.get(h)
}
const tables=new Map()
/** A joined line's shapes for every distance two units can put between its fittings. */
export function joined(what){
  if(!tables.has(what)){
    const cable=what===CABLE,apart=2*(SETBACK-(cable?what.out+.04*cos:OUT)),play=.06+2*what.z*.1
    tables.set(what,spans(cable?
      {parts:[{length:what.plug,weight:60,stiffness:300},{length:what.length/2-what.plug,weight:19,stiffness:2.5}],angle:DOWN}:
      // On the sharpest curve a hose swings 3 cm towards the coupler, where the plow reaches further out.
      {parts:parts(what,REACH),angle:DOWN,wall:face(what.z-.035),radius:thick(what)},apart-play,apart+play))
  }
  return tables.get(what)
}

/** What stays on the end of the unit: an elbow for every hose and a socket on each side for the cable. */
function fittings(){
  const b=batch()
  for(const t of sides){
    for(const h of HOSES){
      const z=t*h.z,r=h.outer
      turned(b,iron,[[0,-.004],[r+.018,-.004],[r+.018,.01],[r+.006,.016],[0,.016]],{axis:"x",at:[0,HIGH+.019,z],around:24})
      bent(b,iron,r,[[.008,HIGH+.019,z],[.034,HIGH+.012,z],[OUT-.012*cos,HIGH-.012*sin,z]],{ring:16,steps:5})
      turned(b,plated,[[0,-.016],[r+.004,-.016],[r+.0045,.03],[r-.001,.034]],{axis:"x",at:[OUT,HIGH,z],turn:tilt,around:22})
    }
    const z=t*CABLE.z
    slab(b,0x3d3f3f,round([[-.09,-.08],[-.09,.08],[.09,.08],[.09,-.08]],.018,3),CABLE.out,{at:[CABLE.out/2,CABLE.high,z],turn:[0,Math.PI/2,0],bevel:.008})
    for(const [y,k] of [[.06,-.068],[.06,.068],[-.06,-.068],[-.06,.068]])bolt(b,[CABLE.out,CABLE.high+y,z+k],[1,0,0],.022)
    turned(b,grey,[[0,-.03],[.05,-.03],[.05,.034],[.046,.04],[0,.04]],{axis:"x",at:[CABLE.out,CABLE.high,z],turn:tilt,around:32})
  }
  return b.finish()
}
/** The spring cover of a socket, shut or lifted out of a plug's way. The hinge is at the top of the socket. */
function cover(open){
  const b=batch(),swing=open?1.95:0,c=Math.cos(DOWN+swing),s=Math.sin(DOWN+swing)
  // From the hinge, which sits .058 above the socket's middle and .046 out from its foot.
  const hinge=[CABLE.out+.046*cos-.058*sin,CABLE.high+.046*sin+.058*cos,0],at=(x,y)=>[hinge[0]+x*c-y*s,hinge[1]+x*s+y*c,0]
  turned(b,cap,[[0,-.005],[.055,-.005],[.055,.006],[.046,.012],[0,.012]],{axis:"x",at:at(0,-.058),turn:[0,0,DOWN+swing],around:32})
  turned(b,iron,[[0,-.03],[.006,-.03],[.006,.03],[0,.03]],{at:hinge,around:12})
  return b.finish()
}
function plug(){
  const b=batch()
  turned(b,grey,[[0,.041],[.043,.041],[.043,.085],[.036,.098],[.029,.104],[.029,.15],[CABLE.radius-.001,.158]],{axis:"x",at:[CABLE.out,CABLE.high,0],turn:tilt,around:32})
  for(const t of sides)slab(b,iron,round([[.03,-.007],[.03,.007],[.082,.007],[.082,-.007]],.004,2),.005,{at:[CABLE.out,CABLE.high,t*.053],turn:tilt,bevel:.001})
  return b.finish()
}
/** A coupling: x runs out from the hose's end, and its face looks along -z, `FACE` to the side of the hose. */
const FACE=.026
function coupling(r){
  const b=batch(),z=-FACE
  turned(b,plated,[[r-.001,-.05],[r+.0045,-.046],[r+.004,.004],[.015,.012],[0,.012]],{axis:"x",around:22})
  gladhand(b,iron,{at:[REACH,0,z],r:.039,neck:[.01,0,0],bore:.0145,
    lug:round([[REACH-.045,-.026,.01],[REACH-.04,.03,.014],[REACH+.03,.045,.014],[REACH+.062,.034,.01],[REACH+.06,.014,.008],[REACH+.02,-.03,.02]])})
  return b.finish()
}
const hand=h=>kit("gladhand-"+h.outer,()=>coupling(h.outer))
/** The three hoses on one side, hanging free. */
function loose(t){
  const shapes=HOSES.map(h=>[h,free(h)]),root=kit("loose-hoses-"+t,()=>{
    const b=batch()
    for(const [h,{points}] of shapes)bent(b,rubber,h.outer,points.slice(0,-Math.round(HAND/.024)).map(([x,y])=>[OUT+x,HIGH+y,t*h.z]),{ring:14,steps:1})
    return b.finish()
  })
  for(const [h,{points,angles}] of shapes){
    const g=hand(h),[x,y]=points.at(-1-Math.round(HAND/.024))
    g.position.set(OUT+x,HIGH+y,t*h.z)
    // Turned so that the flat side of the coupling lies along the plow.
    g.quaternion.setFromEuler(new T.Euler(0,0,angles.at(-1))).multiply(new T.Quaternion().setFromAxisAngle(new T.Vector3(1,0,0),Math.PI/2))
    root.add(g)
  }
  return root
}
const show=(o,on)=>o.traverse(m=>{if(m.isMesh)m.visible=on})
/** The fittings, loose hoses and shut covers for the rear and the front of a unit, `front` from its middle. */
export function unitLines(front){
  const root=new T.Group()
  root.ends=sides.map(s=>{
    const end=new T.Group(),hoses={},covers={}
    end.position.x=s*front
    end.rotation.y=s<0?Math.PI:0
    end.add(kit("unit-fittings",fittings))
    // Keyed by the side of the unit. A rear end is turned round, so its own right is the unit's left.
    for(const t of sides){
      end.add(hoses[s*t]=loose(t),covers[s*t]=kit("socket-shut",()=>cover(false)))
      covers[s*t].position.z=t*CABLE.z
    }
    root.add(end)
    return {end,hoses,covers}
  })
  return root
}

const RING=14
/**
 * Joins the rear of unit `a` to the front of unit `b`: the hoses on the right, and a cable on the left. Call
 * `follow` whenever either has moved. Both have to be made by `stock`, and what is in `added` becomes part of `a`.
 */
export function unite(a,b){
  const home=a.shell??a,away=b.shell??b,rear=home.lines.ends[0],front=away.lines.ends[1],root=new T.Group()
  for(const e of [rear,front]){show(e.hoses[1],false);show(e.covers[-1],false)}
  const added=[root]
  for(const [e,s] of [[rear,-1],[front,1]]){
    const o=new T.Group()
    o.add(kit("socket-open",()=>cover(true)),kit("jumper-plug",plug))
    o.position.z=-s*CABLE.z
    e.end.add(o)
    if(s<0)added.push(o)
  }
  // Rows of corners round every line: two hoses for each pipe, then the cable in one piece.
  const runs=[],grip=Math.round(REACH/.024)
  for(const what of HOSES){
    const n=joined(what).table[0].points.length,hands=[hand(what),hand(what)]
    root.add(...hands)
    runs.push({what,n,rows:2*(n-grip),radius:what.outer,hands,half:[],out:OUT,high:HIGH})
  }
  const n=joined(CABLE).table[0].points.length
  runs.push({what:CABLE,n,rows:2*n-1,radius:CABLE.radius,half:[],out:CABLE.out+.04*cos,high:CABLE.high+.04*sin})
  const count=runs.reduce((sum,r)=>sum+r.rows,0)*RING,at=new Float32Array(count*3),normal=new Float32Array(count*3),colour=new Float32Array(count*3),index=[]
  let from=0
  for(const run of runs){
    run.from=from
    const c=new T.Color(run.hands?rubber:jacket)
    for(let i=0;i<run.rows*RING;i++)c.toArray(colour,(from+i)*3)
    for(let i=0;i+1<run.rows;i++)if(!(run.hands&&i+1===run.rows/2))for(let k=0;k<RING;k++){
      const p=from+i*RING+k,q=from+i*RING+(k+1)%RING
      index.push(p,q,p+RING,q,q+RING,p+RING)
    }
    from+=run.rows*RING
  }
  const geometry=new T.BufferGeometry()
  for(const [key,data,size] of [["position",at,3],["normal",normal,3],["color",colour,3],["uv",new Float32Array(count*2).fill(1),2]])geometry.setAttribute(key,new T.BufferAttribute(data,size))
  geometry.setIndex(index)
  geometry.userData.flexes=true
  const flex=new T.Mesh(geometry,cast)
  flex.castShadow=flex.receiveShadow=true
  flex.frustumCulled=false
  root.add(flex)
  home.add(root)

  const M=new T.Matrix4(),N=new T.Matrix4(),A=new T.Vector3(),B=new T.Vector3(),ex=new T.Vector3(),up=new T.Vector3(),side=new T.Vector3(),way=new T.Vector3(),u=new T.Vector3(),v=new T.Vector3(),basis=new T.Matrix4()
  const line=[],P=k=>line[k]??=new T.Vector3()
  /** Where the origin of a unit's body is, in the units' common frame. */
  const place=(g,into)=>{
    g.updateMatrix()
    into.copy(g.matrix)
    if(g.shell){g.shell.updateMatrix();into.multiply(g.shell.matrix)}
    return into
  }
  function follow(){
    place(b,N)
    M.copy(place(a,M)).invert().multiply(N)
    for(const run of runs){
      const {what,n,rows,radius,hands,half,out:x,high:y}=run,cable=!hands,z=cable?-what.z:what.z
      A.set(rear.end.position.x-x,y,z)
      B.set(front.end.position.x+x,y,z).applyMatrix4(M)
      ex.copy(B).sub(A)
      const span=ex.length()
      ex.divideScalar(span)
      up.set(0,1,0).addScaledVector(ex,-ex.y).normalize()
      side.crossVectors(ex,up)
      between(joined(what),span,half)
      for(const e of [0,1]){
        // On a curve the fittings aren't quite in line. A line leaves along its fitting and turns within a hand's breadth.
        way.set(e?1:-1,0,0)
        if(e)way.transformDirection(M)
        const lean=way.dot(side)/Math.abs(way.dot(ex))
        let s=0
        for(let k=0;k<n;k++){
          if(k)s+=Math.hypot(half[k][0]-half[k-1][0],half[k][1]-half[k-1][1])
          // The faces of two couplings meet between the hoses, so each hose ends to its own side of the middle.
          const off=lean*s*Math.exp(-s/.1)+(cable?0:(e?-1:1)*FACE*Math.min(1,s/RUBBER)**2)
          P(e?2*n-1-k:k).copy(e?B:A).addScaledVector(ex,(e?-1:1)*half[k][0]).addScaledVector(up,half[k][1]).addScaledVector(side,off)
        }
      }
      if(cable)line.splice(n,1)
      const last=cable?2*n-2:2*n-1
      for(let i=0;i<rows;i++){
        const k=cable||i<rows/2?i:i+2*grip,p=line[k],split=!cable&&(k===n-1||k===n)
        way.copy(line[Math.min(last,split&&k===n-1?k:k+1)]).sub(line[Math.max(0,split&&k===n?k:k-1)]).normalize()
        u.copy(side).addScaledVector(way,-side.dot(way)).normalize()
        v.crossVectors(way,u)
        for(let j=0;j<RING;j++){
          const q=j/RING*2*Math.PI,c=Math.cos(q),d=Math.sin(q),o=(run.from+i*RING+j)*3
          for(const [m,f] of [[0,"x"],[1,"y"],[2,"z"]]){
            normal[o+m]=c*u[f]+d*v[f]
            at[o+m]=p[f]+radius*normal[o+m]
          }
        }
      }
      hands?.forEach((g,e)=>{
        const k=e?n+grip:n-1-grip
        way.copy(line[e?n:n-1]).sub(line[k]).normalize()
        // Its z points away from the other coupling.
        u.copy(side).multiplyScalar(e?-1:1).addScaledVector(way,-(e?-1:1)*side.dot(way)).normalize()
        v.crossVectors(u,way)
        g.position.copy(line[k])
        g.quaternion.setFromRotationMatrix(basis.makeBasis(way,v,u))
      })
    }
    geometry.attributes.position.needsUpdate=geometry.attributes.normal.needsUpdate=true
  }
  return {added,flex,runs,follow,dispose(){geometry.dispose()}}
}
