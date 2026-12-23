// Builds a lead ET44AC in each railroad's livery and checks its paint and lettering.   node test_liveries.cjs
// Runs under node: "three" resolves to the checkout twin.py pins, and a stand-in canvas records what is drawn on it.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const path=require("node:path")
const {execFileSync}=require("node:child_process")
const {pathToFileURL,fileURLToPath}=require("node:url")
const module_=require("node:module")

const three=execFileSync("python3",["-B","-c","import twin;print(twin.THREE)"],{cwd:__dirname,encoding:"utf8"}).trim()
const THREE=pathToFileURL(path.join(three,"build","three.module.js")).href
module_.registerHooks({
  resolve:(s,context,next)=>s==="three"?{url:THREE,shortCircuit:true}:next(s,context),
  // Modules import JSON without saying so, as esbuild allows. CommonJS require reads it as it always has.
  load:(url,context,next)=>url.endsWith(".json")&&!context.conditions?.includes("require")?{format:"module",shortCircuit:true,source:"export default "+fs.readFileSync(fileURLToPath(url),"utf8")}:next(url,context)
})
/** A 2D canvas that keeps the text drawn on it and draws nothing. */
function canvas(){
  const texts=[],inks=[],state={font:"10px sans-serif"}
  const ctx=new Proxy({},{
    get(_,k){
      if(k==="measureText")return s=>({width:s.length*60})
      if(k==="fillText")return s=>{texts.push(s);inks.push(state.fillStyle)}
      if(k==="getImageData")return (x,y,w,h)=>({data:new Uint8ClampedArray(w*h*4).fill(128),width:w,height:h})
      if(k==="createRadialGradient"||k==="createLinearGradient")return ()=>({addColorStop(){}})
      if(k in state)return state[k]
      return ()=>{}
    },
    set(_,k,v){state[k]=v;return true}
  })
  return {width:300,height:150,style:{},texts,inks,getContext:()=>ctx}
}
globalThis.document={createElement:tag=>tag==="canvas"?canvas():{style:{},append(){}},body:{append(){}}}
globalThis.window=globalThis

const LOCO={l:(73*12+8.26)*.0254,w:122.8*.0254,h:193*.0254}
const ROADS=["BNSF","UP","CSXT","NS","CN","CPKC"]
const load=name=>import(pathToFileURL(path.join(__dirname,name)).href)
const meshes=root=>{const out=[];root.traverse(o=>{if(o.isMesh)out.push(o)});return out}
/** The engine's lettering: the one picture under `root` with text drawn on it. */
function lettered(root){
  const found=new Set(meshes(root).map(m=>m.material).filter(m=>m.map?.image?.texts?.length))
  assert.equal(found.size,1,"expected one lettered picture, found "+found.size)
  return [...found][0]
}
const triangles=root=>meshes(root).reduce((n,m)=>n+(m.geometry.index?m.geometry.index.count:m.geometry.attributes.position.count)/3,0)
function area(root){
  let sum=0
  for(const m of meshes(root)){
    const p=m.geometry.attributes.position.array,idx=m.geometry.index.array
    for(let t=0;t<idx.length;t+=3){
      const [a,b,c]=[idx[t],idx[t+1],idx[t+2]].map(i=>3*i)
      const u=[p[b]-p[a],p[b+1]-p[a+1],p[b+2]-p[a+2]],v=[p[c]-p[a],p[c+1]-p[a+1],p[c+2]-p[a+2]]
      sum+=Math.hypot(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])/2
    }
  }
  return sum
}
/** The distinct vertex colours under `root`, each as [r, g, b] in linear light. */
function colours(root){
  const seen=new Map()
  for(const m of meshes(root)){
    const c=m.geometry.attributes.color?.array
    if(c)for(let i=0;i<c.length;i+=3){const k=c[i]+","+c[i+1]+","+c[i+2];if(!seen.has(k))seen.set(k,[c[i],c[i+1],c[i+2]])}
  }
  return [...seen.values()]
}
/** Whether some vertex wears `hex`, shaded down by no more than the body's own shading does. */
function wears(found,T,hex){
  const c=new T.Color(hex),w=[c.r,c.g,c.b],ww=w.reduce((s,x)=>s+x*x,0)
  return found.some(v=>{
    const k=(v[0]*w[0]+v[1]*w[1]+v[2]*w[2])/ww
    return k>.4&&k<1.0001&&Math.hypot(v[0]-k*w[0],v[1]-k*w[1],v[2]-k*w[2])<1e-5*(1+Math.sqrt(ww))
  })
}

async function main(){
  const T=await import("three")
  const {stock}=await load("iron.js")
  const {LIVERIES,engineShell}=await load("locomotive.js")
  assert.deepEqual(Object.keys(LIVERIES),ROADS)
  const plain=engineShell(LOCO,"red"),plainArea=area(plain)
  const built={}
  for(const road of ROADS){
    const livery=LIVERIES[road],unit=stock(null,LOCO,true,0,false,road),found=colours(unit)
    built[road]=found
    // Every colour of the scheme is on the engine.
    for(const [name,hex] of Object.entries(livery.colours))assert.ok(wears(found,T,hex),`${road} has no ${name} (${hex.toString(16)}) anywhere`)
    // No face is left in the stand-in colours the shell is built in: full red, no green.
    const shell=engineShell(LOCO,road),left=colours(shell).filter(([r,g])=>g===0&&r>0)
    assert.equal(left.length,0,`${road} keeps ${left.length} unpainted colours`)
    // Cutting faces where colours meet neither adds nor loses steel.
    assert.ok(Math.abs(area(shell)-plainArea)<1e-6*plainArea,`${road} shell has ${area(shell)} m² of faces, the red one ${plainArea}`)
    for(const m of meshes(shell))assert.ok(m.geometry.attributes.position.array.every(Number.isFinite))
    // The road name and unit number are lettered, and nothing of the made-up railroad.
    const letters=lettered(unit)
    const texts=letters.map.image.texts,number=String(livery.first)
    assert.ok(texts.includes(number),`${road} lacks its number ${number}: ${texts}`)
    // In the order they are drawn: the long hood, the cab sides and the nose.
    let at=-1
    for(const t of [...livery.side??[],...livery.cab,...livery.nose??[]]){
      const s=t.text.replace("#",number)
      at=texts.indexOf(s,at+1)
      assert.ok(at>=0,`${road} lacks "${s}"`)
      assert.equal(letters.map.image.inks[at],t.color,`${road} letters "${s}" in ${letters.map.image.inks[at]}`)
    }
    assert.ok(!texts.some(t=>/SIERRA|SHORTLINE|SP|SL/.test(t)),`${road} wears made-up lettering: ${texts}`)
    assert.equal(letters.userData.marks,livery.marks)
    const second=lettered(stock(null,LOCO,true,1,false,road))
    assert.ok(second.map.image.texts.includes(String(livery.first+1)),`${road}'s second unit isn't ${livery.first+1}`)
    const shellTris=triangles(shell),unitTris=triangles(unit)
    console.log(`${road.padEnd(5)} ${String(livery.first).padEnd(5)} shell ${shellTris} triangles (red coat ${triangles(plain)}), lead unit ${unitTris}, lettered ${JSON.stringify(texts.filter((t,i,a)=>a.indexOf(t)===i))}`)
  }
  // A road's own colour is on no other road's engine.
  for(const [road,name] of [["BNSF","orange"],["UP","yellow"],["CSXT","blue"],["CSXT","yellow"],["CN","red"],["CPKC","red"],["CPKC","gold"]])
    for(const other of ROADS)if(other!==road)assert.ok(!wears(built[other],T,LIVERIES[road].colours[name]),`${other} wears ${road} ${name}`)
  // Without a road, engines keep the made-up railroad's coats and lettering.
  for(const [index,coat] of [[0,"SIERRA  PACIFIC"],[1,"SIERRA  PACIFIC"]]){
    const letters=lettered(stock(null,LOCO,true,index))
    assert.ok(letters.map.image.texts.includes(coat)&&letters.map.image.texts.includes(String(6712+index)))
    assert.equal(letters.userData.marks,undefined)
  }
  assert.throws(()=>stock(null,LOCO,true,0,false,"ATSF"),/no livery/)
  console.log("liveries: "+ROADS.length+" roads painted in their own colours, every face repainted and none lost, plain lettering, made-up coats untouched")
}
main().catch(e=>{console.error(e);process.exit(1)})
