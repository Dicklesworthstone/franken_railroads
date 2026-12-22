// Start times along the horizontal axis. Each vertical bar represents
// ALL allowed access delays at a single planned minute.
import windows from "./work_book.js"

export function timingPanel({el,text,node,svg,money,change,toggle}){
  const plot=el("FinePlot"),slider=el("Minute"),offset=el("Offset"),late=el("Late")
  let state
  for(let i=0;i<=windows.maxSlip;i++){
    late.append(new Option(i?i+" min late":"On time",i))
    offset.append(new Option(i?i+" min delay":"No delay",i))
  }
  el("Coarse").onclick=()=>toggle(false)
  el("MinuteMode").onclick=()=>toggle(true)
  el("Earlier").onclick=()=>change({start:Number(slider.value)-1})
  el("LaterStart").onclick=()=>change({start:Number(slider.value)+1})
  slider.oninput=()=>change({start:Number(slider.value)})
  offset.onchange=()=>change({timing:{late:Number(late.value),offset:Number(offset.value)}})
  late.onchange=()=>change({timing:{late:Number(late.value),offset:Math.min(Number(offset.value),Number(late.value))}})
  function draw(){
    const w=plot.clientWidth
    if(!w||!state?.choice.timing)return
    const {selected,ranking:{choices,best}}=state.analysis
    const max=Math.max(1,...choices.map(c=>c.maxCost))
    const nx=choices.length,step=(w-32)/nx,x=i=>16+step*(i+.5)
    const add=(tag,attrs,value)=>svg(plot,tag,attrs,value)
    plot.setAttribute("viewBox","0 0 "+w+" 100")
    plot.replaceChildren()
    add("title",{id:"wkFineTitle"},"Worst cost across all included cases by planned start")
    add("desc",{id:"wkFineDesc"},"Minutes 0 through 60. "+el("Decision").textContent+
      ". Selected minute "+selected.start+" costs up to "+money(selected.maxCost)+".")
    const hatch=svg(add("defs",{}),"pattern",{id:"wkExcluded",width:6,height:6,patternUnits:"userSpaceOnUse"})
    svg(hatch,"rect",{width:6,height:6,fill:"#33292c"})
    svg(hatch,"path",{d:"M0 6L6 0M-1 1L1 -1M5 7L7 5",stroke:"#785456"})
    for(const c of choices){
      const left=x(c.start)-step/2,active=c===selected
      const ink=active?"#ffcf7f":c===best?"#88f1d7":c.eligible?"#5f9bbb":"#ca978c"
      if(!c.eligible)add("rect",{x:left,width:step+.1,y:19,height:55,fill:"url(#wkExcluded)"})
      const h=2+c.maxCost/max*51
      const bar=add("rect",{x:left+Math.min(.8,step*.12),width:Math.max(1,step-Math.min(1.6,step*.24)),
        y:74-h,height:h,fill:ink,"data-minute":c.start})
      svg(bar,"title",{},"Minute "+c.start+" · "+money(c.maxCost)+(c.eligible?"":" · ineligible"))
      if(active)add("line",{x1:x(c.start),x2:x(c.start),y1:18,y2:76,stroke:ink,"stroke-width":1.5})
      if(c===best)add("text",{x:x(c.start),y:14,"text-anchor":"middle",fill:"#88f1d7","font-size":15},"★")
    }
    for(let t=0;t<=60;t+=w<535?10:5){
      add("text",{x:x(t),y:93,fill:"#c0cfda","text-anchor":"middle"},t)
    }
    plot.onclick=e=>{
      const left=plot.getBoundingClientRect().left
      change({start:Math.max(0,Math.min(nx-1,Math.floor((e.clientX-left-16)/step)))})
    }
  }
  function matrix(analysis,choice){
    const {result,selected}=analysis
    const actual=result.row.start
    const cases=selected.cases.filter(c=>c.row.start===actual)
    text("MatrixLabel","Compare "+cases.length+" cases at actual minute "+actual)
    const box=el("Cases")
    box.replaceChildren()
    for(const c of cases){
      const {seed,work}=c.row
      const button=node("button","")
      button.dataset.case=seed+"-"+work
      button.setAttribute("aria-pressed",c===result)
      button.append(node("b","Seed "+seed+" · "+work+" min · "+(c.total===null?"Unpriced":money(c.total))))
      if(c.total!==null){
        button.append(node("span","Handback "+c.release/windows.minute+" min · "+c.later+" cars later"))
      }
      if(c.reason){
        const why=node("span",c.reason)
        why.className="wkHot"
        button.append(why)
      }
      button.onclick=()=>{
        change({work,seed})
        box.querySelector('[data-case="'+seed+"-"+work+'"]')?.focus({preventScroll:true})
      }
      box.append(button)
    }
  }
  // Show only deadlines where the winning plan changes. A price gain
  // may involve more missed cars. Keep both worst cases visible.
  function alternatives({ranking:{frontier,best}},choice){
    const box=el("Deals")
    box.replaceChildren()
    el("Deadlines").hidden=frontier.length<2&&!!best||!frontier.length
    const next=frontier.find(v=>v.requiredBy>choice.policy.by)
    text("Bargain",!best&&next?"First feasible handback · minute "+next.requiredBy:
      next?"Compare deadlines · by minute "+next.requiredBy+" plan for "+next.start+" · "+money(next.maxCost)+" worst cost":
      "Compare earlier handback deadlines")
    for(const proposal of frontier){
      const {start,requiredBy,maxCost,maxLater,worst}=proposal
      const row=node("div",""),detail=node("div","")
      row.className="wkRow"
      detail.append(node("b","Hand back by "+requiredBy+" min · plan minute "+start),
        node("small",money(maxCost)+" worst cost · "+(maxLater?"up to "+maxLater+" cars leave later":"no extra missed departures")+
          (proposal===frontier[0]?" · earliest handback":"")+(proposal===best?" · best under current deadline":"")))
      const button=node("button","Test deadline "+requiredBy)
      button.dataset.by=requiredBy
      button.onclick=()=>{
        change({start,work:worst.row.work,seed:worst.row.seed,policy:{...choice.policy,by:requiredBy},
          ...(choice.timing?{timing:{...choice.timing,offset:worst.row.start-start}}:{})})
        box.querySelector('[data-by="'+requiredBy+'"]')?.focus({preventScroll:true})
      }
      row.append(detail,button)
      box.append(row)
    }
    box.append(node("small","Only deadlines that change the winning start are shown. Testing a deadline opens its most expensive case. A different case can delay more cars."))
  }
  const watch=new ResizeObserver(draw)
  watch.observe(plot)
  function render(analysis,choice){
    state={analysis,choice}
    const {start,timing,work}=choice
    const stress=work===400
    const fine=!!timing
    el("Coarse").setAttribute("aria-pressed",!fine)
    el("MinuteMode").setAttribute("aria-pressed",fine)
    el("MinuteMode").disabled=stress
    el("LateLabel").hidden=el("Fine").hidden=!fine
    el("Slots").hidden=fine
    text("TimingNote",stress?"The 400-minute stress test uses five-minute starts.":fine?
      (timing.late?"Each plan includes "+(timing.late+1)+" possible start times.":"Access begins at the planned minute."):
      "Use Every minute to test late access.")
    matrix(analysis,choice)
    alternatives(analysis,choice)
    if(!fine)return
    late.value=timing.late
    for(const o of offset.options)o.disabled=o.hidden=Number(o.value)>timing.late
    offset.value=timing.offset
    el("OffsetLabel").hidden=timing.late===0
    const actual=start+timing.offset
    text("FineLabel","Planned "+start+" min · actual "+actual+" min")
    slider.value=start
    slider.setAttribute("aria-valuetext","Minute "+start+", "+money(analysis.selected.maxCost)+
      " worst case, "+(analysis.selected.eligible?"eligible":"ineligible"))
    el("Earlier").disabled=start===0
    el("LaterStart").disabled=start===windows.minutes.at(-1)
    draw()
  }
  return {render,dispose:()=>watch.disconnect()}
}
