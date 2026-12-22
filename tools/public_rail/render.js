// BDX-0089. Offline FrankenThreeD scene solver. Matrix banks are f64 until
// the last upload to the GPU. The train forest is separate because the
// renderer consumes its meshes as instances, outside their original parents.
import * as T from "three"
import {createWebGLRendererClass,probeWebGLHost} from "f3d-renderer"
import * as runtime from "f3d-package/f3d_runtime.js"
import binary from "f3d-package/f3d_runtime_bg.wasm"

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

async function graphics(canvas){
  const host=await probeWebGLHost()
  const Renderer=createWebGLRendererClass(T,{
    exactBackend:T.WebGLRenderer,gpu:host?.gpu??false,firstAdapter:host?.adapter,
    // A tile exchange retains the last submitted DEM, instanced corridor
    // and shadow buffers until the incoming scene is ready.
    scene:{maxGeometryBytes:384*1024*1024},
    loadRustCore:async()=>runtime
  })
  const renderer=new Renderer({canvas,antialias:true,alpha:false,logarithmicDepthBuffer:true})
  renderer.outputColorSpace=T.SRGBColorSpace
  renderer.toneMapping=T.ACESFilmicToneMapping
  renderer.toneMappingExposure=1.08
  renderer.shadowMap.enabled=true
  renderer.shadowMap.type=T.PCFShadowMap
  canvas.dataset.backend=renderer.info.f3d?.route??"exact-webgl"
  canvas.dataset.poses="FrankenThreeD Wasm"
  return renderer
}

// Structural changes (tiles, equipment, lighting) can compile new pipelines.
// Keep only the latest requested frame while one is being submitted.
export function display(stage,scene,camera,onError){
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
  let busy=false,dirty=false,closed=false,width,height,submission,cleanup
  function present(){
    if(closed)return
    dirty=true
    if(!busy)submission=submit()
    return submission
  }
  async function submit(){
    busy=true
    canvas.dataset.ready="false"
    try{
      const renderer=await device
      while(dirty&&!closed){
        dirty=false
        const w=stage.clientWidth,h=stage.clientHeight
        if(!w||!h)break
        if(w!==width||h!==height){
          // F3D charges both old and new 4x color/depth attachments on a
          // resize. Two 1080p banks at 32 B/px fit the 128 MiB limit.
          const ratio=Math.min(1.65,Math.max(1.25,window.devicePixelRatio),Math.sqrt(2073600/(w*h)))
          renderer.setDrawingBufferSize(w,h,ratio)
          width=w
          height=h
        }
        field.solve([scene])
        // Borrow the visible leaves, not the mutable parent arrays. The
        // scene owner retains parentage, the Wasm solver supplies worlds.
        // This list survives a concurrent UI rebuild during GPU preparation.
        frame.children.length=0
        scene.traverseVisible(o=>{
          if(o.isLight||o.isMesh||o.isLine||o.isPoints)frame.children.push(o)
        })
        frame.background=scene.background
        frame.fog=scene.fog
        eye.copy(camera,false)
        renderer.render(frame,eye)
        await renderer.waitForGPU?.()
        release()
        if(!closed)stage.classList.remove("starting")
      }
      canvas.dataset.ready="true"
    }catch(e){
      stage.classList.remove("starting")
      canvas.dataset.ready="failed"
      onError(e)
    }finally{busy=false;release()}
  }
  function dispose(){
    if(closed)return cleanup
    closed=true
    field.dispose()
    // A sheet can close while the first device or the last frame is in
    // flight. Drain that submission before retiring its resources. The F3D
    // WebGPU route exposes the WebGL method but has no GL context to lose.
    cleanup=Promise.all([device,submission]).then(async ([r])=>{
      await r.dispose()
      if(r instanceof T.WebGLRenderer)r.forceContextLoss()
    }).catch(onError)
    return cleanup
  }
  return {canvas,present,retire,dispose}
}
