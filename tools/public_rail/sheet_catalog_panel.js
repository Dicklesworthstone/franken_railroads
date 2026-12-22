import catalog from "./sheet_catalog.js"

const n=v=>v.toLocaleString("en-US")
const kg=v=>n(v)+" kg"
const decimal=v=>(Number(v)/1000).toFixed(3)
const metre=mm=>decimal(mm)+" m"
const delta=t=>(t>0n?"+":t<0n?"−":"")+decimal(t<0n?-t:t)+" s"
const mint="#8cdec7",gold="#ffc36b",peach="#ff987d",muted="#a9c2d2"

// Both train rows use one scale. Nominal lengths are from the published
// pulling-face / coupler basis. No model geometry is inferred from a photo.
function draw(svg,plot,base,result,entries,chosen){
  const w=Math.max(256,plot.clientWidth),a=37,b=w-13
  plot.setAttribute("viewBox","0 0 "+w+" 293")
  plot.replaceChildren()
  const text=(x,y,value,color=muted,anchor="start")=>svg(plot,"text",{x,y,fill:color,"text-anchor":anchor},value)
  const line=(x,y,x2,y2,stroke)=>svg(plot,"line",{x1:x,y1:y,x2,y2,stroke})
  const x=L=>a+(b-a)*(Number(L)-12000)/18000,y=m=>153-(Number(m)-70000)*.00325
  text(a,12,"Load limit · t")
  for(const t of [70,80,90,100,110]){
    line(a,y(t*1000),b,y(t*1000),"#314c5a")
    text(a-6,y(t*1000)+4,t,muted,"end")
  }
  for(const d of [12,18,24,30])text(x(d*1000),171,d+" m",muted,d===30?"end":"middle")
  if(base.payload){
    const threshold=y(base.payload/base.count)
    line(a,threshold,b,threshold,gold).setAttribute("stroke-dasharray","5 4")
  }
  const marks=[]
  for(const c of entries){
    const cx=x(c.length),cy=y(c.capacity)
    marks.push({cx,cy,car:c})
    svg(plot,"circle",{cx,cy,r:3.4,fill:c.capacity*base.count>=base.payload?mint:peach,opacity:.84})
  }
  svg(plot,"circle",{cx:x(chosen.length),cy:y(chosen.capacity),r:6.5,fill:"none",stroke:"#fff","stroke-width":1.75})
  const scale=(w-8)/Number(base.length>result.length?base.length:result.length)
  function strip(top,z,label,color){
    text(4,top,label,color)
    text(w-4,top,metre(z.length),color,"end")
    const lead=Number(base.engines)*scale,step=Number(z.length-base.engines)*scale/Number(z.count)
    svg(plot,"rect",{x:4,y:top+7,width:lead-1,height:13,rx:1.5,fill:"#eef2e5"})
    for(let i=0;i<Number(z.count);i++){
      const left=4+lead+step*i
      svg(plot,"rect",{x:left,y:top+8,width:step-1.5,height:12,rx:1.5,fill:color})
    }
  }
  strip(199,base,"Recorded · "+base.count+" cars",mint)
  strip(245,result,"Catalog · "+result.count+" cars",result.slack<0n?peach:gold)
  text(4,286,"White block · same locomotive")
  return marks
}

export function catalogPanel($,{models,svg,stop}){
  const el=id=>$("catalog"+id)
  const root=$("stockCatalog"),plot=el("Plot"),model=el("Model"),family=el("Family")
  const all=Array.isArray(models)?models.map(catalog.record):[]
  let base,byMass=false,marks=[],entries=[],chosen
  const put=(key,s)=>{el(key).textContent=s}
  const choice=()=> entries.find(c=>c.model.id===model.value)
  function paint(){
    if(!base||!root.open)return
    chosen=choice()
    const {model:m,capacity,length}=chosen
    const {dimensions:d,published,source}=m
    const result=catalog.compare(base,chosen,byMass)
    const {count,smallest,largest,slack,mass,ms,dt}=result
    const fitted=entries.filter(c=>c.capacity*base.count>=base.payload).length
    el("Keep").setAttribute("aria-pressed",String(!byMass))
    el("Few").setAttribute("aria-pressed",String(byMass))
    el("Few").disabled=!base.payload
    put("Keep","Keep "+base.count+" cars")
    put("Base",base.payload?kg(base.payload)+" across "+base.count+" cars · "+kg(base.payload/base.count)+
      " each, assuming the difference between loaded and empty mass is payload.":
      "Empty return · all "+base.count+" cars stay in the comparison. No payload to redistribute.")
    put("Sample",fitted+" of "+entries.length+" within the published load limit at the original car count."+
      (base.payload?" Dashed line · "+n(base.payload/base.count/1000n)+" t per car.":""))
    put("Rating",kg(capacity)+" per car")
    put("Limit","Published limit "+n(d.limit_lb)+" lb · whole kg rounded down")
    put("Length",metre(length))
    put("Basis",d.length_basis+" · "+published[d.length_basis])
    put("Load",slack<0n?kg(-slack)+" short in total":kg(slack)+" spare in total")
    el("Load").style.color=slack<0n?peach:mint
    const share=smallest===largest?kg(largest):n(smallest)+"–"+kg(largest)
    put("Share",(slack<0n?"Requested ":"")+share+" each · evenly distributed")
    put("Mass",mass===null?"Over load limit":kg(mass))
    put("Original","Gross train · recorded "+kg(base.mass))
    put("Clock",decimal(ms)+" s ("+delta(dt)+")")
    put("Speed","Length ÷ "+decimal(base.speed)+" m/s · recorded length takes "+decimal(base.ms)+" s")
    put("Count",result.minimum?"Minimum "+result.minimum+" cars":"Empty return")
    put("Proof",result.minimum?"By mass alone · "+kg(base.payload-(result.minimum-1n)*capacity)+" short with one fewer":"No minimum inferred")
    put("Source",m.maker+" · "+m.model+" · "+m.family+"\nLight "+n(d.light_lb)+" lb + load "+n(d.limit_lb)+
      " lb = gross "+n(d.gross_lb)+" lb\nCaptured "+source.fetched.slice(0,10)+" · "+source.url+"\nSHA-256 · "+source.sha256)
    put("Limits","Times assume constant speed past a fixed point. "+(slack<0n?"The requested weight exceeds this model’s rating. ":"")+
      "No check of cargo type, volume, availability, track limits or attainable speed. The recorded train, clearance, fuel and crew pay stay unchanged.")
    marks=draw(svg,plot,base,result,entries,chosen)
  }
  function filter(){
    const keep=model.value
    entries=all.filter(c=>!family.value||c.model.family===family.value)
    model.replaceChildren(...entries.map(c=>new Option(c.model.model,c.model.id)))
    if(entries.some(c=>c.model.id===keep))model.value=keep
    paint()
  }
  family.append(...[...new Set(all.map(c=>c.model.family))].sort().map(label=>new Option(label,label)))
  filter()
  if(all.some(c=>c.model.id==="2900-open-top-hopper"))model.value="2900-open-top-hopper"
  family.onchange=()=>{stop();filter()}
  model.onchange=()=>{stop();paint()}
  el("Keep").onclick=()=>{stop();byMass=false;paint()}
  el("Few").onclick=()=>{stop();byMass=true;paint()}
  plot.onclick=e=>{
    if(!base)return
    const p=new DOMPoint(e.clientX,e.clientY).matrixTransform(plot.getScreenCTM().inverse())
    const hit=marks.map(({cx,cy,car})=>({car,d:Math.hypot(cx-p.x,cy-p.y)})).filter(m=>m.d<12)
      .sort((u,v)=>u.d-v.d)
    if(!hit.length)return
    // Several products share exactly the same dimensions and rating.
    const near=hit.filter(m=>m.d-hit[0].d<1)
    const index=near.findIndex(m=>m.car===chosen)
    stop()
    model.value=near[(index+1)%near.length].car.model.id
    paint()
  }
  root.ontoggle=()=>{if(root.open){stop();paint()}}
  let lastWidth=0
  new ResizeObserver(()=>{
    if(lastWidth!==plot.clientWidth){lastWidth=plot.clientWidth;paint()}
  }).observe(plot)
  function set(consist,emptyKg,speed){
    base=consist&&all.length?catalog.assignment(consist,emptyKg,speed):null
    root.hidden=!base
    if(!base){
      root.open=false
      plot.replaceChildren()
      marks=[]
      return
    }
    if(!base.payload)byMass=false
    put("Size",all.length+" models · "+base.count+" cars in this train")
    paint()
  }
  return {set}
}
