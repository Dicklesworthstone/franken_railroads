// Procedural scenery only. No DEM, railroad geometry or weather is
// inferred from the operating day. Keep all vegetation clear of the rail.
import * as T from "three"
const v=(x,y,z)=>new T.Vector3(x,y,z)
function mountains(scene,dice){
  const mesh=new T.BufferGeometry(),points=[],tint=[],index=[]
  const rings=26,steps=336
  const dark=new T.Color(0x374e4e),light=new T.Color(0x6d7861)
  for(let j=0;j<rings;j++){
    const u=j/(rings-1),r=335+u*520
    for(let i=0;i<steps;i++){
      const a=2*Math.PI*i/steps,x=r*Math.cos(a),z=r*Math.sin(a)
      const high=71+32*Math.sin(x*.013+z*.011)+20*Math.cos(z*.037)+
        12*Math.sin((x-z)*.083)+9*Math.sin(x*.032+z*.064)+5*Math.sin(z*.156)
      const rise=Math.max(0,Math.min(1,(u-.056)*4.6))
      const y=-8+rise*(high*(.66+u*.85)+u*54+dice()*6)
      points.push(x,y,z)
      tint.push(...dark.clone().lerp(light,.31+dice()*.17+.23*Math.sin(a*9+j*.41)).toArray())
      if(j===0)continue
      const k=j*steps+i,l=j*steps+(i+1)%steps
      index.push(k-steps,l-steps,k,l-steps,l,k)
    }
  }
  const attribute=a=>new T.Float32BufferAttribute(a,3)
  mesh.setAttribute("position",attribute(points))
  mesh.setAttribute("color",attribute(tint))
  mesh.setIndex(index)
  mesh.computeVertexNormals()
  scene.add(new T.Mesh(mesh,new T.MeshStandardMaterial({vertexColors:true,roughness:1})))
}
// One blade has a tapered tip and a heavy base. The bend is independent
// of the clump rotation. The inner faces stay in shade.
function bunch(dice){
  const geo=new T.BufferGeometry(),positions=[],colors=[],indices=[]
  for(let i=0;i<16;i++){
    const r=dice()*.8,a=i*2.39996,h=.6+dice()*.57-r*.38
    const d=.043+dice()*.062,w=.23+r*.55
    const u=Math.cos(a),v=Math.sin(a),first=positions.length/3
    for(const [radius,y,side,shade] of [[r*.23,0,d,.29],[r*.23,0,-d,.29],
      [r*.31+w*.29,h*.56,d*.49,.77],[r*.31+w*.29,h*.56,-d*.49,.77],[r*.4+w,h,0,1]]){
      positions.push(u*radius-v*side,y,v*radius+u*side)
      colors.push(shade,shade,shade*.84)
    }
    for(const k of [0,1,2,2,1,3,2,3,4])indices.push(first+k)
  }
  geo.setAttribute("position",new T.Float32BufferAttribute(positions,3))
  geo.setAttribute("color",new T.Float32BufferAttribute(colors,3))
  geo.setIndex(indices)
  geo.computeVertexNormals()
  return geo
}
function bristles(scene,dice){
  const n=6700,up=v(0,1,0),bush=new T.InstancedMesh(bunch(dice),
    new T.MeshStandardMaterial({vertexColors:true,roughness:1,side:T.DoubleSide}),n)
  const rotate=new T.Quaternion(),m=new T.Matrix4()
  const colors=[0x8a7f51,0x74683e,0x908a53,0xa39059,0x95935e,0x686d44,0xc2ab74]
  let i=0
  while(i<n){
    const x=(dice()-.5)*(i<.7*n?208:622),side=dice()<.44?-1:1
    const z=3.6+dice()*(side===1?13:2)
    const reach=.26+.21*Math.sin(.093*x+.8*z)+.095*dice()
    const color=new T.Color(colors[Math.floor(dice()*colors.length)])
    const width=.52+dice()*.88
    const count=3+Math.floor(dice()*13)
    for(let j=0;j<count&&i<n;j++){
      const h=.115+(.31+dice()*.81)*reach
      const p=v(x+width*(dice()-.5)*3,-.738,side*(z+dice()*.69)+(side===1?0:-7))
      rotate.setFromAxisAngle(up,dice()*2*Math.PI)
      bush.setMatrixAt(i,m.compose(p,rotate,v(h*.74,h,h*.86)))
      bush.setColorAt(i,color.clone().multiplyScalar(.64+dice()*.53))
      i++
    }
  }
  bush.receiveShadow=true
  scene.add(bush)
}
function stands(b,dice){
  const {add,beam}=b
  const colors=[0x495c35,0x465741,0x545f2e,0x767837,0x525c2e,0x796e34,0x4f592f]
  for(let i=0;i<590;i++){
    const x=760*dice()-380,side=i%2?-1:1
    const z=side*((i%5?91:side===1?44:76)+dice()*112)
    const h=6+12*dice(),w=1.35+2.2*dice()
    add("pipe",0x4b3e2e,x,h*.21-1,z,.19,h*.54,.19)
    const base=colors[Math.floor(dice()*colors.length)]
    const tone=new T.Color(base)
    for(let k=0;k<7;k++){
      const a=2.4*k,s=dice()*w,r=1.47+dice()*.81
      const ox=Math.cos(a)*s,oz=Math.sin(a)*s
      const y=h*(.39+dice()*.43)
      if(k%2===0)beam(0x4f4530,.092,v(x,h*.22,z),v(x+ox,y,z+oz))
      add("leaf",tone.clone().multiplyScalar(.43+y/h*.65),x+ox,y,z+oz,
        w*.37+r*.55,h*(.17+dice()*.16),w*.49+r*.37)
    }
  }
  for(let i=0;i<1270;i++){
    const x=dice()*650-325,z=i%3?26+dice()*58:-(73+dice()*16)
    add("leaf",colors[i%colors.length],x,-.46,z,.8+dice()*3,1.1+dice()*3.8,.8+dice()*2.1)
  }
}
export function countryside(scene,b,dice){
  mountains(scene,dice)
  bristles(scene,dice)
  stands(b,dice)
}
