// A train graph in route order. X is a real clock. Y is schematic so both
// trains share physical junctions, including where the two paths diverge.
import lines from "./sheet_line.js"
import windows from "./work_book.js"
import sheet from "./sheet.js"

const {minute,time}=windows
const inks=["#87e3cf","#ffbf69"]

export function workChart(plot,c,svg,onSelect){
  const {control,run,site}=c.row,{model}=run
  const map=lines.prepare(model).map
  const w=Math.max(210,Math.floor(plot.getBoundingClientRect().width)),phone=w<460
  const h=phone?206:222,x0=phone?40:57,x1=w-12,y0=32,y1=h-34
  const right=Math.ceil(time(model,model.events.length)/(5*minute))*5
  const left=Number(model.events[0].t)/minute
  const x=t=>x0+(Number(t)/minute-left)*(x1-x0)/(right-left)
  const y=rank=>y1-rank*(y1-y0)/map.columns
  const ordinate=node=>y(map.nodes.get(node).rank)
  const add=(type,attrs,text)=>svg(plot,type,attrs,text)
  const path=(d,stroke,attrs={})=>add("path",{d,fill:"none",stroke,...attrs})
  const label=(x,y,s,fill="#abc0cc",anchor="start")=>add("text",{x,y,fill,"text-anchor":anchor},s)
  plot.replaceChildren()
  plot.setAttribute("viewBox","0 0 "+w+" "+h)
  add("title",{id:"wkChartTitle"},"Train paths and track protection")
  add("desc",{id:"wkChartDesc"},"Time increases rightward. Eastbound climbs and westbound descends. "+
    c.trains.map(a=>a.t.dir+" rear clears at "+sheet.clock(BigInt(a.t.tailMs))).join(". ")+
    ". Work releases at "+sheet.clock(BigInt(c.release))+".")
  for(let rank=0;rank<=map.columns;rank++){
    const yy=y(rank)
    path("M"+x0+" "+yy+"H"+x1,rank===0||rank===map.columns?"#536b76":"#293d48")
  }
  label(x0-6,y0+4,"East",inks[0],"end")
  label(x0-6,y1+4,"West",inks[1],"end")
  const rankAt=id=>map.nodes.get(id).rank
  const p=model.work[0],link=map.links.get(p.units[0])
  const u=site==="all"?y0:ordinate(link.end.id)
  const v=site==="all"?y1:ordinate(link.start.id)
  const grant=x(time(model,p.granted)),released=x(c.release)
  const hatch=add("defs",{})
  const pattern=svg(hatch,"pattern",{id:"wkHatch",width:6,height:6,patternUnits:"userSpaceOnUse"})
  svg(pattern,"path",{d:"M0 6L6 0M-1 1L1 -1M5 7L7 5",stroke:"#d1aeff","stroke-width":1})
  add("rect",{x:grant,y:u,width:Math.max(.7,released-grant),height:v-u,fill:"#bb93fa","fill-opacity":.33,
    stroke:"#d5b3fa"})
  const workStart=x(time(model,p.work_started)),workEnd=x(time(model,p.work_completed))
  add("rect",{x:workStart,y:u,width:workEnd-workStart,height:v-u,fill:"url(#wkHatch)"})
  label(x0-6,(u+v)/2+4,site==="all"?"All":"§"+p.units[0],"#d5b3fa","end")
  let last=-100
  const gap=[5,10,15,20,30,60,90,120,180].find(delta=>(x(delta*minute)-x(0))>(phone?38:54))??240
  for(let t=0;t<=right;t+=gap){
    const xx=x(t*minute)
    if(xx-last<25)continue
    path("M"+xx+" "+(y0-4)+"V"+(y1+5),t?"#39505d":"#6e858d",{"stroke-dasharray":"3 4"})
    label(xx,y1+20,t,"#adbfca","middle")
    last=xx
  }
  label(x0-6,y1+20,"min","#adbfca","end")
  // The strip at the top spans the entire possession, even on one track.
  path("M"+grant+" 22H"+released,"#c7a0f5",{"stroke-width":3})
  const mid=(grant+released)/2
  label(Math.min(x1-40,Math.max(x0+38,mid)),13,c.row.start+"–"+c.release/minute+" min","#d7bdff","middle")
  const active=[]
  for(const obs of [control,run]){
    const ghost=obs===control
    for(const [j,r] of [...obs.model.trains.values()].entries()){
      const at=i=>time(obs.model,i)
      const points=[]
      for(const s of r.spans){
        points.push([at(s.enter),rankAt(r.endpoints[s.step]),s.enter])
        points.push([at(s.exit),rankAt(r.endpoints[s.step+1]),s.exit])
      }
      const coords=points.map(([t,n])=>x(t)+" "+y(n)).join("L")
      const end=y(points.at(-1)[1]),rear=x(obs.trains[j].tailMs)
      if(!ghost){
        // Hold at origin and terminal clearance are distinct from travel.
        path("M"+x(0)+" "+y(points[0][1])+"H"+x(points[0][0]),inks[j],{"stroke-width":3,opacity:.65})
        active.push({points,j,rear,tail:obs.trains[j].tail})
      }
      path("M"+coords+"H"+rear,inks[j],ghost?
        {"stroke-dasharray":"5 4",opacity:.65,"stroke-width":1.6}:{"stroke-width":2.5})
      add("circle",{cx:rear,cy:end,r:ghost?3:4,fill:ghost?"#0d171e":inks[j],stroke:inks[j]})
    }
  }
  const bar=path("","#e4eef3",{"stroke-width":1.2})
  const dots=inks.map(color=>add("circle",{r:5.5,fill:color,stroke:"#09151e","stroke-width":2}))
  plot.onclick=event=>{
    const box=plot.getBoundingClientRect()
    const xx=(event.clientX-box.left)*w/box.width
    const at=Math.round((left+(xx-x0)*(right-left)/(x1-x0))*minute)
    onSelect(Math.max(1,lines.indexAt(model.events,BigInt(at))))
  }
  return index=>{
    const t=time(model,index),xx=x(t)
    bar.setAttribute("d","M"+xx+" 17V"+(y1+5))
    for(const {j,points,tail} of active){
      const dot=dots[j]
      if(index>=tail||t<0){
        dot.setAttribute("visibility","hidden")
        continue
      }
      dot.setAttribute("visibility","visible")
      const next=points.findIndex(p=>p[2]>index)
      const a=next<0?points.at(-1):points[Math.max(0,next-1)],b=points[next]
      const rank=b&&b[0]>a[0]?a[1]+(b[1]-a[1])*(t-a[0])/(b[0]-a[0]):a[1]
      dot.setAttribute("cx",xx)
      dot.setAttribute("cy",y(rank))
    }
  }
}

// Terminal segments are all time intervals in milliseconds. Use a single
// horizontal scale so equal departures line up even if the dwell differs.
export function terminalChart(plot,key,svg,trip,id){
  const {before,after}=trip
  const segments=[
    ["arrival","handled","Terminal work","#70bdcc"],
    ["handled","ready","Queue","#cfacfa"],
    ["ready","cutoff","Spare time","#7ad4bb"],
    ["cutoff","depart","Until departure","#ffbf69"]
  ]
  const first=before.arrival,last=after.depart
  const x=ms=>1000*(ms-first)/(last-first)
  plot.setAttribute("viewBox","0 0 1000 56")
  plot.setAttribute("preserveAspectRatio","none")
  plot.replaceChildren()
  key.replaceChildren()
  svg(plot,"title",{id:"wkTripTitle"},"Car "+id+" terminal time")
  svg(plot,"desc",{id:"wkTripDesc"},"From rear clearance through departure. "+
    "Departure changes by "+trip.delay+" milliseconds. The table gives all times.")
  for(const [,,label,paint] of segments){
    const item=document.createElement("span")
    item.style.setProperty("--part",paint)
    item.textContent=label
    key.append(item)
  }
  for(const [i,v] of [before,after].entries()){
    const y=4+i*27
    svg(plot,"rect",{x:0,y,width:1000,height:20,fill:"#253846"})
    for(const [a,b,label,paint] of segments){
      const bar=svg(plot,"rect",{x:x(v[a]),y,width:x(v[b])-x(v[a]),height:20,fill:paint,"data-part":b})
      svg(bar,"title",{},label+" · "+(v[b]-v[a]).toLocaleString("en-US")+" ms")
    }
  }
}
