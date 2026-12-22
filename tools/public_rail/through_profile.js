import {el,text,clock} from "./through_dialog.js"

// A scale drawing in distance behind the nose. Vehicle and axle offsets
// use millimetres before mapping to pixels. The gold line moves across
// this drawing even when the viewer has orbited away from the 3D post.
export function profile(svg,choose){
  const display=el("Passage")
  let selection,current,parts,ticks,line,scale
  function render(){
    if(!selection)return
    const {stock}=selection,w=display.clientWidth
    if(!w)return
    scale=(w-6)/stock.distance
    display.setAttribute("viewBox","0 0 "+w+" 46")
    display.replaceChildren()
    ticks=[]
    parts=stock.cars.map(({vehicle:v},i)=>{
      const part=svg(display,"g",{"data-segment":i})
      const x=3+v.offset*scale,width=v.length*scale
      const name=v.locomotive?"Engine":v.type==="empty"?"Empty car":"Loaded car"
      svg(part,"title",{},name+" "+v.id+" · "+v.length/1000+" m · "+v.axles.length+" axles")
      svg(part,"rect",{x:x+1,y:6,width:Math.max(.5,width-2),height:22,rx:3,fill:v.locomotive?"#753d34":
        v.type==="empty"?"#233340":"#365267",stroke:"#5c7988"})
      const size=Math.max(8,Math.min(12,(width-4)/(.68*v.id.length)))
      svg(part,"text",{x:x+width/2,y:21,"text-anchor":"middle","font-size":size,
        "font-family":"ui-monospace,monospace",fill:"#ecf6fb"},v.id)
      for(const mm of v.axles){
        const px=3+(v.offset+mm)*scale,r=Math.min(3.2,Math.max(.63,710*scale))
        ticks.push(svg(part,"rect",{x:px-r,y:32,width:2*r,height:7,rx:r*.76,fill:"#57707d",stroke:"none"}))
      }
      part.onclick=()=>choose(i)
      return part
    })
    line=svg(display,"path",{d:"M-4 0H4L0 5ZM0 5V43",fill:"#ffdb87",stroke:"#ffdb87","stroke-width":1.55,
      "pointer-events":"none"})
    if(current)paint(current)
  }
  function load(stock,route,focus,axles){
    selection={stock,axles}
    current=undefined
    parts=null
    const carried=route.t.consist.includes(focus)
    text("Aboard",stock.distance/1000+" m · "+stock.cars.length+" vehicles · Car "+focus+(carried?" aboard":" absent"))
    el("Aboard").className=carried?"tfGood":"tfLate"
    render()
  }
  function paint(p){
    current=p
    if(!parts)return
    const {stock,axles}=selection
    for(const [i,g] of parts.entries()){
      g.dataset.here=stock.cars[i].vehicle===p.vehicle
      g.dataset.focus=i===Number(el("Vehicle").value)
    }
    for(const [i,k] of ticks.entries())k.dataset.past=i<p.passed
    line.setAttribute("transform","translate("+(3+Math.max(0,p.nose)*scale)+" 0)")
    line.setAttribute("visibility",p.nose<0?"hidden":"visible")
    const next=axles[p.passed]
    text("Pulse",next===undefined?"Last axle "+clock(axles.at(-1)):"Next axle "+clock(next))
    display.setAttribute("aria-label","Nose at left. "+el("Aboard").textContent+". "+
      p.passed+" of "+p.axles+" axles clear. "+el("Pulse").textContent+".")
  }
  const observer=new ResizeObserver(render)
  observer.observe(display)
  return {load,paint,dispose(){observer.disconnect()}}
}
