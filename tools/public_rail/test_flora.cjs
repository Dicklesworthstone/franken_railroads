// Checks that a tree seen from far off looks like the same tree close by.   node test_flora.cjs
// Beyond a few dozen metres a tree is drawn with fewer, larger cards, and beyond that as a picture. Each stand-in is
// drawn at the size it has where it's used, and measured against the whole tree drawn four times finer.
const assert=require("node:assert/strict")
const {execFileSync}=require("node:child_process")

/** In the page: how much of the picture each stand-in covers, its colour, how alike the outlines are and how fine its grain is. */
function measure(spoil){
  const {T,album,forest,lens,species,wind}=window.flora
  const FINER=4,PIXEL=2*Math.tan(19.5*Math.PI/180)/900
  wind.speed.value=0
  const renderer=new T.WebGLRenderer({antialias:true,preserveDrawingBuffer:true}),gl=renderer.getContext()
  renderer.toneMapping=T.ACESFilmicToneMapping
  renderer.setPixelRatio(1)
  document.body.append(renderer.domElement)
  const scene=new T.Scene(),sun=new T.DirectionalLight(0xfff0dc,3.4)
  sun.position.set(.6,.62,-.5)
  scene.add(sun,new T.HemisphereLight(0xbfd4ee,0x9a8a6a,1.6))
  scene.background=new T.Color()
  const shoot=(camera,side)=>{
    renderer.setSize(side,side)
    const seen=[0,1].map(white=>{
      scene.background.setScalar(white)
      renderer.render(scene,camera)
      const p=new Uint8Array(side*side*4)
      gl.readPixels(0,0,side,side,gl.RGBA,gl.UNSIGNED_BYTE,p)
      return p
    })
    return seen
  }
  // What's in front of black and of white differs by what shows through.
  const read=([black,white],side,by)=>{
    const n=side/by,out=new Float32Array(n*n*4),ground=white[0]-black[0]
    for(let y=0;y<n;y++)for(let x=0;x<n;x++)for(let j=0;j<by;j++)for(let i=0;i<by;i++){
      const at=4*((y*by+j)*side+x*by+i),o=4*(y*n+x)
      for(let k=0;k<3;k++)out[o+k]+=black[at+k]/by/by
      out[o+3]+=(1-(white[at+1]-black[at+1])/ground)/by/by
    }
    return {n,out}
  }
  const light=(o,i)=>.3*o[i]+.59*o[i+1]+.11*o[i+2]
  const sum=({n,out})=>{
    let covered=0,grain=0,pairs=0
    const colour=[0,0,0]
    for(let i=0;i<out.length;i+=4){
      covered+=out[i+3]
      for(let k=0;k<3;k++)colour[k]+=out[i+k]
      if((i/4)%n<n-1&&out[i+3]>.6&&out[i+7]>.6){grain+=(light(out,i)-light(out,i+4))**2;pairs++}
    }
    return {covered,colour:colour.map(c=>c/covered),grain:Math.sqrt(grain/pairs)}
  }
  const alike=(a,b)=>{
    // Outlines are compared in squares a sixteenth of the picture wide: a stand-in has other leaves, in the same places.
    const m=16,A=new Float32Array(m*m),B=new Float32Array(m*m)
    for(let y=0;y<a.n;y++)for(let x=0;x<a.n;x++){
      const c=Math.floor(y*m/a.n)*m+Math.floor(x*m/a.n)
      A[c]+=a.out[4*(y*a.n+x)+3];B[c]+=b.out[4*(y*a.n+x)+3]
    }
    let low=0,high=0
    A.forEach((v,i)=>{low+=Math.min(v,B[i]);high+=Math.max(v,B[i])})
    return low/high
  }
  const results=[]
  for(const [kind,list] of Object.entries(species())){
    const t=list[0]
    if(spoil&&kind!=="blueOak")continue
    const parent=new T.Group()
    scene.add(parent)
    const stand=forest(parent,[{kind,which:0,x:0,y:0,z:0,scale:1,turn:.4,tone:1,phase:.3,slope:[0,1,0]}])
    stand.shade.visible=false
    const wide=2.3*Math.max(t.wide,t.high/2)
    for(const step of [1,2,3]){
      const far=step<3?Math.sqrt(t.ends[step-1]*t.ends[step]):t.far*1.25,side=Math.ceil(wide/(PIXEL*far)),total={}
      for(const turn of [.2,1.9,4.1]){
        const camera=new T.PerspectiveCamera(2*Math.atan(side*PIXEL/2)*180/Math.PI,1,1,far*3),up=.27
        camera.position.set(Math.cos(turn)*Math.cos(up),Math.sin(up),Math.sin(turn)*Math.cos(up)).multiplyScalar(far)
        camera.position.y+=t.high/2
        camera.lookAt(0,t.high/2,0)
        camera.updateMatrixWorld()
        // The lens decides how much detail a distance calls for.
        lens.value=.5*t.ends[0]/far
        const real=read(shoot(camera,side*FINER),side*FINER,FINER)
        lens.value=1
        if(spoil)spoil(t,step,stand)
        const other=read(shoot(camera,side),side,1),a=sum(real),b=sum(other)
        const add=(name,v)=>total[name]=(total[name]??0)+v/3
        add("cover",b.covered/a.covered)
        a.colour.forEach((c,k)=>add("rgb"[k],b.colour[k]-c))
        add("shape",alike(real,other))
        add("grain",b.grain/a.grain)
      }
      results.push({kind,as:["","fewer cards","fewest cards","picture"][step],metres:Math.round(far),side,...total})
    }
    parent.removeFromParent()
  }
  album.drop(renderer)
  renderer.dispose()
  renderer.domElement.remove()
  return results
}

/** What's wrong with a stand-in, if anything. */
function faults(r){
  const list=[],off=Math.max(...[r.r,r.g,r.b].map(Math.abs))
  if(Math.abs(r.cover-1)>.15)list.push(`it covers ${r.cover.toFixed(2)} times what the tree does`)
  if(off>10)list.push(`its colour is off by ${off.toFixed(1)} of 255`)
  // From far off a Joshua tree's few arms are seen from up to a sixteenth of a turn away from where they were photographed.
  if(r.shape<(r.kind==="joshua"&&r.as==="picture"?.55:.7))list.push(`its outline matches only ${r.shape.toFixed(2)}`)
  // One sample to a pixel is always rougher than sixteen. Smoother means the leaves have run together.
  if(r.grain<1.1||r.grain>2.2)list.push(`its grain is ${r.grain.toFixed(2)} of the tree's`)
  return list
}
/** Faults put in on purpose, which must be found. */
const PLANTED={
  "fewest cards":["cards a third too large",(t,step)=>{if(step===2&&!t.spoiled){t.spoiled=true;t.levels[2][1].scale(1.33,1.33,1.33)}}],
  "picture":["another tree's picture",(t,step,stand)=>{const {who}=stand.far.geometry.attributes;if(step===3&&who.array[0]===t.index){who.array[0]+=7;who.needsUpdate=true}}],
}

async function main(){
  const flags=JSON.parse(execFileSync("python3",["-B","-c","import json,twin;print(json.dumps(twin.render_flags(twin.THREE)))"],{cwd:__dirname,encoding:"utf8"}))
  const code=execFileSync("esbuild",flags,{cwd:__dirname,maxBuffer:16000000,encoding:"utf8",input:`
    import * as T from "three"
    import {album,forest,lens,species,wind} from "./flora.js"
    window.flora={T,album,forest,lens,species,wind}
    window.measure=${measure.toString()}
  `})
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await browser.newPage({offline:true,viewport:{width:900,height:700}}),errors=[]
    page.setDefaultTimeout(90000)
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    await page.setContent("<!doctype html><body></body>")
    await page.addScriptTag({content:code})
    const results=await page.evaluate(()=>window.measure())
    for(const r of results)console.log(r.kind.padEnd(9),r.as.padEnd(12),`${r.metres} m, ${r.side} px`.padEnd(14),`covers ${r.cover.toFixed(2)}, colour ${[r.r,r.g,r.b].map(v=>v.toFixed(1)).join(" ")}, outline ${r.shape.toFixed(2)}, grain ${r.grain.toFixed(2)}`)
    assert.equal(results.length,24)
    assert.deepEqual(results.flatMap(r=>faults(r).map(f=>`${r.kind}, ${r.as}: ${f}`)),[])
    for(const [as,[name,spoil]] of Object.entries(PLANTED)){
      const other=await browser.newPage({offline:true,viewport:{width:900,height:700}})
      await other.setContent("<!doctype html><body></body>")
      await other.addScriptTag({content:code})
      const r=(await other.evaluate(`window.measure(${spoil.toString()})`)).find(r=>r.as===as),found=faults(r)
      assert(found.length,`${name}: not noticed (covers ${r.cover.toFixed(2)}, colour ${r.g.toFixed(1)}, outline ${r.shape.toFixed(2)}, grain ${r.grain.toFixed(2)})`)
      console.log(`planted, ${name}: ${found.join("; ")}`)
      await other.close()
    }
    assert.deepEqual(errors,[])
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exit(1)})
