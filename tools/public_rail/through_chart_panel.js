// The SVG is an overview. A lane selector, event selector and the normal
// replay controls expose every boundary without pointer precision.
import chart from "./through_chart.js"
import spec from "./through_scenarios.js"
import work from "./work_book.js"
import time from "./through_timeline.js"
const {minute}=work
import {el,node,text,button,pair,option,hm,clock,duration} from "./through_dialog.js"

const notes={
  sections:"Head entry through rear clearance. Main sections first, then the siding and spurs.",
  trains:"Thin lines join timetable endpoints. Diamonds mark the close. Dots mark actual rear clearance.",
  cars:"Crosses mark misses. Diamonds mark closes, stars the reports, white lines the promise and dots the actual arrival.",
  teams:"Each number is a car. The bars include work after customer arrival."
}
const tone={arrive:"#f0ffb6",miss:"#ff9679",cut:"#cadae6",due:"#ffffff",report:"#ffd177"}
const side=12,top=25
function axis(svg,view,rows,active,mode,focus){
  const plot=el("DiagramTime"),w=Math.floor(plot.getBoundingClientRect().width)
  if(w<60)return
  const tiny=w<520,line=tiny?21:24,x0=mode==="teams"?82:tiny?49:63,h=top+rows.length*line
  const span=view.end-view.start,space=w-x0-side
  const x=t=>x0+(t-view.start)*space/span
  const y=i=>top+i*line
  const cap=t=>Math.max(view.start,Math.min(view.end,t))
  const gap=[.5,1,2,5,10,15,30,60,90,120,180,240].map(m=>m*minute).find(g=>space*g/span>=57)
  const each=gap??240*minute
  plot.setAttribute("viewBox","0 0 "+w+" "+h)
  plot.setAttribute("height",h)
  plot.replaceChildren()
  const group=svg(plot,"g",{"font-size":tiny?11:12,"font-family":"ui-monospace,monospace",fill:"#aec6ce"})
  const rule=(x1,y1,x2,y2,stroke,width=1)=>svg(group,"line",{x1,y1,x2,y2,stroke,"stroke-width":width})
  svg(group,"rect",{x:0,y:y(active),width:w,height:line,fill:"#25444a"})
  for(let t=Math.ceil(view.start/each)*each;t<=view.end;t+=each){
    rule(x(t),top,x(t),h,"#3a4c55")
    if(x(t)>w-19)continue
    const label=each<minute?clock(t).slice(0,8):hm(t)
    svg(group,"text",{x:x(t),y:17,"text-anchor":"middle"},label)
  }
  for(const [i,row] of rows.entries()){
    const a=y(i),cy=a+line*.5
    const selected=i===active
    rule(0,a+line,w,a+line,"#283c47")
    const caption=svg(group,"text",{x:7,y:cy+4,fill:selected?"#a7f5df":"#c8dce5",
      "font-weight":selected?700:500},row.name)
    if(mode==="teams"&&tiny)caption.setAttribute("font-size",10)
    if(row.scheduled){
      const {start,end}=row.scheduled
      rule(x(cap(start)),a+2,x(cap(end)),a+2,"#f6d596",2)
    }
    for(const s of row.spans){
      const left=x(cap(s.start)),right=x(cap(s.end)),size=right-left
      if(size<=0)continue
      const mine=s.car===focus
      const r=svg(group,"rect",{x:left,y:a+5,width:size,height:line-9,
        fill:chart.keys[s.key][1],stroke:mine&&mode==="teams"?"#fff4c8":"none","stroke-width":1.8})
      svg(r,"title",{},s.detail+" · "+clock(s.start)+" – "+clock(s.end))
      if(s.short&&size>=8*s.short.length+4){
        svg(group,"text",{x:(left+right)/2,y:cy+4,"font-weight":650,"text-anchor":"middle",fill:"#0c2027"},s.short)
      }
    }
    for(const m of row.marks){
      if(m.at<view.start||m.at>view.end||m.type==="plan")continue
      const pos=x(m.at),ink=tone[m.type]
      if(m.type==="due")rule(pos,a+1,pos,a+line-1,ink,1.8)
      else if(m.type==="arrive")svg(group,"circle",{cx:pos,cy,r:4.1,stroke:"#183038",fill:ink,"stroke-width":1.15})
      else if(m.type==="cut")svg(group,"path",{d:"M"+pos+" "+(a+2)+"l4 4-4 4-4-4Z",fill:ink,stroke:"#16242e"})
      else svg(group,"text",{x:pos,y:cy+5,fill:ink,stroke:"#0d151f","stroke-width":2.2,
        "paint-order":"stroke","font-weight":800,"font-size":16,"text-anchor":"middle"},m.type==="miss"?"×":"*")
    }
  }
  const cursor=svg(plot,"g",{"pointer-events":"none"})
  svg(cursor,"line",{x1:0,y1:top-3,x2:0,y2:h,stroke:"#ffed96","stroke-width":1.6})
  svg(cursor,"path",{d:"M-5 19L0 26L5 19Z",fill:"#ffed96"})
  return {x,cursor,w,h,hit(u,v){
    const i=Math.max(0,Math.min(rows.length-1,Math.floor((v-top)/line)))
    return [i,u<x0?null:cap(Math.round(view.start+(u-x0)*span/space))]
  }}
}
function transit(row,paired,reference){
  const value=(s,k)=>s?duration(s.totals[k]??0):"—"
  const selected=row.transit,other=paired?.transit
  const box=el("Account")
  const result=t=>!t?"Unavailable":(t.arrived?"Arrived · ":"Observed · ")+duration(t.elapsed)
  const keys=chart.labels.cars.filter(k=>selected.totals[k]||other?.totals[k])
  const label=node("div",null,"tfElapsed")
  const append=(k,a,b)=>{
    label.append(node("span",k),node("strong",a),node("span",b))
  }
  append(row.name,"This run",reference)
  for(const k of keys)append(chart.keys[k][0],value(selected,k),value(other,k))
  append("Since 06:55",result(selected),result(other))
  box.replaceChildren(label,node("p","Stops at customer arrival. A held car is observed only to 13:40. Terminal time includes waiting for the next departure or report.","tfHint"))
}
export function chartPanel(api,svg,seek){
  let plan,analysis,focus,mode="sections",rows,index=0,view,draw,at,point,marker
  const plot=el("DiagramTime")
  option("Layer",Object.entries(chart.modes))
  function reset(){
    draw=axis(svg,view,rows,index,mode,focus)
    if(draw)draw.cursor.setAttribute("transform","translate("+draw.x(at)+" 0)")
  }
  function fit(){
    view=chart.zoom(at,Number(el("Zoom").value))
    text("ChartExtent",clock(view.start).slice(0,8)+" – "+clock(view.end).slice(0,8))
    reset()
  }
  const size=new ResizeObserver(()=>{
    if(rows&&draw&&Math.floor(plot.getBoundingClientRect().width)!==draw.w&&!el("Chart").hidden)reset()
  })
  size.observe(plot)
  function details(){
    const row=rows[index],s=chart.instant(row,at),m=row.marks.find(k=>k.at===at)
    if(point===s&&marker===m)return
    point=s
    marker=m
    const body=el("ChartRead"),when=s?clock(s.start)+" – "+clock(s.end):""
    const empty=mode==="cars"?"Arrived":mode==="trains"?"Off duty":"Free"
    body.replaceChildren(pair(row.full+" · "+(s?.detail??empty),when))
    for(const k of row.marks)if(k.at===at)body.append(pair(k.detail,clock(k.at)))
    const nav=node("div",null,"tfActions")
    if(s){
      const see=(title,t)=>button(title,()=>seek(t))
      nav.append(see("Start",s.start),see("Last ms",s.end-1),see("End",s.end))
      if(s.train)nav.append(button("Inspect "+spec.title(s.train),()=>api.inspect(s.train)))
      if(s.yard)nav.append(button("See yard",()=>api.stop(s.yard,at)))
      if(s.car&&s.car!==focus)nav.append(button("Follow car "+s.car,()=>api.car(s.car,at)))
    }else if(mode==="cars"&&focus!==row.id){
      nav.append(button("Follow car "+row.id,()=>api.car(row.id,at)))
    }
    body.append(nav)
  }
  function paint(t){
    at=t
    if(!draw||at<view.start||at>view.end)fit()
    else draw.cursor.setAttribute("transform","translate("+draw.x(at)+" 0)")
    details()
    const k=rows[index].ticks.indexOf(at)
    if(el("Boundary").selectedIndex!==k+1)el("Boundary").selectedIndex=k+1
  }
  function select(i){
    index=i
    point=marker=null
    const row=rows[index]
    el("Lane").value=row.id
    const items=row.ticks.map(t=>{
      const marks=row.marks.filter(m=>m.at===t).map(m=>m.detail)
      const begin=row.spans.find(s=>s.start===t)
      const end=row.spans.find(s=>s.end===t)
      const detail=begin?begin.detail:end?"End · "+end.detail:""
      return [t,clock(t)+" · "+[...marks,detail].filter(Boolean).join(" · ")]
    })
    option("Boundary",[["",items.length?"Go to event…":"No events"],...items])
    el("Boundary").disabled=!items.length
    el("AccountBox").hidden=!row.transit
    if(row.transit){
      const arm=analysis.control.arm
      const paired=arm.state&&chart.journey(time.build(arm),arm.state.journeys.find(c=>c.id===row.id))
      transit(row,paired,plan.entry.start===null?"With work":"No work")
    }
  }
  function layer(id){
    mode=el("Layer").value
    rows=chart.rows(plan,mode,focus)
    option("Lane",rows.map(r=>[r.id,r.full]))
    const preferred=id??(mode==="cars"?focus:mode==="sections"?plan.work?.units[0]:null)
    select(Math.max(0,rows.findIndex(r=>r.id===preferred)))
    const legend=el("ChartKey")
    legend.replaceChildren(...chart.labels[mode].map(k=>{
      const [name,ink]=chart.keys[k]
      const tag=node("span",mode==="sections"&&k==="movement"?"With car "+focus:
        mode==="trains"&&k==="movement"?"Moving":name)
      tag.style.setProperty("--ink",ink)
      return tag
    }))
    text("ChartNote",notes[mode]+" Choose a row or tap the chart. Use the event list for exact times.")
    fit()
  }
  function show(active,next,id,t){
    const keep=plan&&plan.entry.seed===next.entry.seed&&focus===id?rows[index].id:null
    analysis=active
    plan=next
    focus=id
    at=t
    layer(keep)
  }
  function choose(i,t){
    if(index!==i){
      select(i)
      reset()
    }
    seek(t??at)
  }
  el("Layer").onchange=()=>{layer();seek(at)}
  el("Zoom").onchange=()=>{fit();seek(at)}
  el("Center").onclick=()=>{fit();seek(at)}
  el("Lane").onchange=()=>choose(el("Lane").selectedIndex,at)
  el("Boundary").onchange=()=>{
    const v=el("Boundary").value
    seek(v?Number(v):at)
  }
  plot.onclick=e=>{
    if(!draw)return
    const rect=plot.getBoundingClientRect()
    if(!rect.width||!rect.height)return
    choose(...draw.hit((e.clientX-rect.left)*draw.w/rect.width,(e.clientY-rect.top)*draw.h/rect.height))
  }
  return {show,paint,ticks:()=>rows[index].ticks,
    clear(){analysis=plan=rows=draw=view=undefined},
    dispose(){size.disconnect()}
  }
}
