// BDX-0089. Offline FrankenThreeD scene solver. Matrix banks are f64 until
// the last upload to the GPU. The train forest is separate because the
// renderer consumes its meshes as instances, outside their original parents.
import * as T from "three"
import {createWebGLRendererClass,probeWebGLHost} from "f3d-renderer"
import * as runtime from "f3d-package/f3d_runtime.js"
import binary from "f3d-package/f3d_runtime_bg.wasm"
import {album} from "./flora.js"

runtime.initSync({module:binary})

export class Poses {
  dispose(){
    this.tree?.free()
    this.tree=null
    this.nodes=[]
  }
  solve(roots){
    let n=0, rebuild=!this.tree
    const nodes=this.nodes??[],parents=this.parents??[]
    // Walk even when counts match. Replacing a same-size vehicle or
    // reparenting a mesh must not publish the last vehicle's matrices.
    function collect(o,parent){
      if(nodes[n]!==o||parents[n]!==parent)rebuild=true
      nodes[n]=o
      parents[n]=parent
      const i=n++
      for(const c of o.children)collect(c,i)
    }
    for(const root of roots)collect(root,-1)
    if(!n){this.dispose();return}
    if(rebuild||n!==nodes.length){
      this.dispose()
      nodes.length=parents.length=n
      this.nodes=nodes
      this.parents=parents
      this.p=new Float64Array(3*n)
      this.q=new Float64Array(4*n)
      this.s=new Float64Array(3*n)
      this.ids=Uint32Array.from(nodes,(_,i)=>i)
    }
    for(let i=0;i<n;i++){
      const node=nodes[i]
      if(node.pivot||!node.matrixAutoUpdate)throw Error("Expected local position, orientation and scale")
      node.position.toArray(this.p,3*i)
      node.quaternion.toArray(this.q,4*i)
      node.scale.toArray(this.s,3*i)
    }
    const local=runtime.f3d_batch_compose_simd(this.p,this.q,this.s)
    if(!this.tree){
      this.tree=new runtime.F3dTransformHierarchy(Int32Array.from(parents),local,new Float64Array(),new Uint8Array())
    }else this.tree.setLocalMatrices(this.ids,local)
    const world=this.tree.worldMatrices(this.tree.solve())
    for(let i=0;i<n;i++){
      nodes[i].matrix.fromArray(local,i*16)
      nodes[i].matrixWorld.fromArray(world,i*16)
      nodes[i].matrixWorldNeedsUpdate=false
    }
  }
}

/** The exposure for sunlit ground. */
const EXPOSURE=1.08
async function graphics(canvas){
  const host=await probeWebGLHost()
  const Renderer=createWebGLRendererClass(T,{
    exactBackend:T.WebGLRenderer,gpu:host?.gpu??false,firstAdapter:host?.adapter,
    // A tile exchange retains the last submitted DEM, instanced corridor
    // and shadow buffers until the incoming scene is ready.
    scene:{maxGeometryBytes:384*1024*1024},
    loadRustCore:async()=>runtime
  })
  const renderer=new Renderer({canvas,antialias:true,alpha:false,stencil:true,logarithmicDepthBuffer:true})
  renderer.outputColorSpace=T.SRGBColorSpace
  renderer.toneMapping=T.ACESFilmicToneMapping
  renderer.toneMappingExposure=EXPOSURE
  renderer.shadowMap.enabled=true
  renderer.shadowMap.type=T.PCFShadowMap
  canvas.dataset.backend=renderer.info.f3d?.route??"exact-webgl"
  canvas.dataset.poses="FrankenThreeD Wasm"
  return renderer
}

// The shaders of the land read values that a page has once, and a renderer may still be reading them after it has
// been given a frame. So displays take turns, and each sets its own values at the start of its frame.
let floor=null
async function turn(){
  while(floor)await floor
  let next
  const mine=floor=new Promise(resolve=>{next=resolve})
  return ()=>{
    if(floor===mine)floor=null
    next()
  }
}
// Every display on the page, the newest last.
const views=[]
/**
 * Structural changes (tiles, equipment, lighting) can compile new pipelines. Keeps only the latest requested frame
 * while one is being submitted. `before` runs right before each frame. A view that opens over another is the only
 * one that draws; the one below catches up once it's gone.
 */
export function display(stage,scene,camera,onError,{before}={}){
  const canvas=document.createElement("canvas")
  stage.prepend(canvas)
  const device=graphics(canvas)
  const field=new Poses()
  const frame=new T.Scene(),eye=new T.PerspectiveCamera()
  frame.matrixWorldAutoUpdate=false
  const expired=new Set()
  function retire(resource){
    if(busy)expired.add(resource)
    else resource.dispose()
  }
  function release(){
    for(const resource of expired)resource.dispose()
    expired.clear()
  }
  let busy=false,dirty=false,closed=false,width,height,held=0,submission,cleanup
  function wake(){if(dirty&&!busy)submission=submit()}
  views.push(wake)
  function present(){
    if(closed)return
    dirty=true
    wake()
    return submission
  }
  async function submit(){
    let done=null
    busy=true
    canvas.dataset.ready="false"
    try{
      const renderer=await device
      while(dirty&&!closed&&views.at(-1)===wake){
        done=await turn()
        if(closed)break
        dirty=false
        const w=stage.clientWidth,h=stage.clientHeight
        if(!w||!h)break
        before?.()
        if(w!==width||h!==height){
          const ratio=Math.min(1.65,Math.max(1.25,window.devicePixelRatio),Math.sqrt(2073600/(w*h)))
          // F3D charges 48 bytes a pixel for 4x color, depth and stencil, and keeps the old ones until the GPU
          // is done with them. Its 128 MiB hold one 1080p bank but not two, so a large one goes first.
          const size=w*h*ratio**2
          if(renderer.waitForGPU&&(size+held)*48>2**27){
            renderer.setDrawingBufferSize(1,1,1)
            await renderer.waitForGPU()
          }
          renderer.setDrawingBufferSize(w,h,ratio)
          held=size
          width=w
          height=h
        }
        // Plants and stones gather around the camera. three.js does this for the levels of detail in a
        // scene it draws itself, but the frame below only borrows their meshes.
        camera.updateMatrixWorld()
        scene.traverseVisible(o=>{
          if(!o.isLOD||!o.autoUpdate)return
          o.updateWorldMatrix(true,false)
          o.update(camera)
          // Grass comes up a few squares at a time.
          if(o.more)dirty=true
        })
        field.solve([scene])
        // Borrow the visible leaves, not the mutable parent arrays. The
        // scene owner retains parentage, the Wasm solver supplies worlds.
        // This list survives a concurrent UI rebuild during GPU preparation.
        frame.children.length=0
        scene.traverseVisible(o=>{
          if((o.isLight||o.isMesh||o.isLine||o.isPoints)&&o.layers.test(camera.layers))frame.children.push(o)
        })
        if(frame.children.some(o=>o.userData.pictured))album.show(renderer)
        album.fresh=false
        frame.background=scene.background
        frame.fog=scene.fog
        frame.environment=scene.environment
        frame.environmentIntensity=scene.environmentIntensity
        eye.copy(camera,false)
        // A camera that has gone into a tunnel lets in more light.
        renderer.toneMappingExposure=EXPOSURE*(camera.userData.light??1)
        renderer.render(frame,eye)
        await renderer.waitForGPU?.()
        release()
        if(album.fresh){album.fresh=false;dirty=true}
        if(!closed)stage.classList.remove("starting")
        done()
        // Whatever a scene is still waiting for has to get a turn.
        if(dirty)await new Promise(next=>setTimeout(next))
      }
      if(!dirty)canvas.dataset.ready="true"
    }catch(e){
      stage.classList.remove("starting")
      canvas.dataset.ready="failed"
      onError(e)
    }finally{done?.();busy=false;release()}
  }
  function dispose(){
    if(closed)return cleanup
    closed=true
    views.splice(views.indexOf(wake),1)
    views.at(-1)?.()
    field.dispose()
    // A sheet can close while the first device or the last frame is in
    // flight. Drain that submission before retiring its resources. The F3D
    // WebGPU route exposes the WebGL method but has no GL context to lose.
    cleanup=Promise.all([device,submission]).then(async ([r])=>{
      album.drop(r)
      await r.dispose()
      if(r instanceof T.WebGLRenderer)r.forceContextLoss()
    }).catch(onError)
    return cleanup
  }
  return {canvas,present,retire,dispose}
}
