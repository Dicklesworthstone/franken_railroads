// Playwright evaluates this predicate in the viewer. After a viewport
// change the previous frame can still be marked ready until ResizeObserver
// submits the new size. Require the current drawing buffer on both axes.
// A failed render wakes the caller so its error and data-ready checks fire.
module.exports=function stageReady(){
  const stage=document.getElementById("stage"),canvas=stage?.querySelector("canvas")
  if(!canvas)return false
  if(canvas.dataset.ready==="failed")return true
  const w=stage.clientWidth,h=stage.clientHeight
  if(!w||!h||canvas.dataset.ready!=="true")return false
  const ratio=Math.min(1.65,Math.max(1.25,devicePixelRatio),Math.sqrt(2073600/(w*h)))
  return canvas.width===Math.floor(w*ratio)&&canvas.height===Math.floor(h*ratio)
}
