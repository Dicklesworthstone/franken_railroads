// Compact crew and price details for the exact train-sheet cursor.
import sheet from "./sheet.js"
const {clock,at}=sheet
export const stages={
  other_mandatory_service:"Prep & wait",operating:"Operating",securement:"Securement",
  administrative_handover:"Handover",released:"Crew released",audit:"Duty check"
}
const messages={
  other_mandatory_service:"The assigned pair reported. Preparation and any hold before entry share one open interval.",
  operating:"The operating interval begins at first entry. The crew stays on duty while the train waits for a meet.",
  securement:"The rear has cleared the route. Operating time is closed. The pair stays on duty to secure the train.",
  administrative_handover:"The train is secure. The crew is still on duty for handover.",
  released:"The last activity has closed. Both employees have been released.",
  audit:"An independent duty check committed during an open activity. The check adds no closed time."
}
const gap={missing_rate:"No employee rate",missing_activity_rate:"No hourly rate",overflow:"Amount out of range"}
export function money(n){
  const abs=n<0n?-n:n
  return (n<0n?"−$":"$")+(abs/100n).toLocaleString("en-US")+"."+String(abs%100n).padStart(2,"0")
}
export function difference(n){return (n>0n?"+":"")+money(n)}
export function priced(total){
  if(!total.priced)return "No rate card"
  if(!total.reported)return "No reports yet"
  if(total.cost!==null)return money(total.cost)
  if(total.gaps)return money(total.known)+" known · "+total.gaps+" gap"+(total.gaps===1?"":"s")
  return total.released?money(total.known)+" released · partial":"Pending release"
}

export function crewExplanation(a){
  const {count,with_violation:issues,incomplete}=a.checks
  let text=messages[a.stage]
  if(a.stage==="released"){
    text+=a.pay.length?" "+a.pay.map(p=>p.employee+" · "+(p.cost_cents===null?"incomplete":money(BigInt(p.cost_cents)))).join(" / ")+".":" No rates supplied."
  }
  return text+" "+count+" checks for this pair · "+issues+" with violations · "+incomplete+" with incomplete history."
}

export function laborPanel($,{node,jump,duration}){
  function prepare(model){
    const show=!!model.duties
    for(const name of ["Summary","Legend","Ledger"])$("duty"+name).hidden=!show
    if(!show)return
    const jumps=$("dutyJumps")
    jumps.replaceChildren()
    const first=stage=>model.events.find(e=>e.action.kind==="crew"&&e.action.stage===stage)
    const firstClear=model.events.find(e=>e.action.kind==="rear_clear"&&e.action.step===model.trains.get(e.action.train).route.length-1)
    for(const [name,event] of [["Report",first("other_mandatory_service")??first("operating")],["Duty check",first("audit")],
      ["Rear clear",firstClear],["Handover",first("administrative_handover")],["Release",first("released")]]){
      if(event)jump(jumps,name,event.i)
    }
    for(const dir of ["East","West"]){
      const root=$("duty"+dir),detail=node("details","")
      detail.append(node("summary","Time and cost by activity"),node("div",""))
      root.replaceChildren(node("div",""),detail)
    }
  }

  function compare(el,pair,frame){
    if(frame.crew.total.released!==4){
      el.append(node("span","Step to the last crew release to compare final labor costs."))
      return
    }
    const end=m=>at(m,m.events.length).crew
    const base=end(pair.control),held=end(pair.protected)
    const delta=held.total.closed-base.total.closed
    const text=held.total.cost!==null&&base.total.cost!==null?
      money(base.total.cost)+" → "+money(held.total.cost)+" ("+difference(held.total.cost-base.total.cost)+")":"Incomplete pricing"
    el.append(node("span","Both crews · "+(delta>=0n?"+":"−")+duration(delta<0n?-delta:delta)+" of employee time"),
      node("span","Final labor · "+text))
  }

  function paint(model,frame){
    if(!frame.crew)return
    const {total,trains}=frame.crew
    $("dutyTime").textContent=duration(total.closed)
    $("dutyStatus").textContent=total.open+" open · "+total.released+" released"+
      (total.reported<4?" · "+(4-total.reported)+" unreported":"")
    $("dutyPay").textContent=priced(total)
    for(const b of $("dutyJumps").children)b.setAttribute("aria-pressed",Number(b.dataset.jump)===frame.index)
    for(const [i,t] of trains.entries()){
      const root=$("duty"+t.dir),summary=root.firstElementChild,detail=root.lastElementChild.lastElementChild
      const focused=detail.contains(document.activeElement)?document.activeElement.dataset.jump:null
      const crew=model.source.trains[i].crew
      const status=t.open?stages[t.open.activity]+" open since "+clock(t.open.from):
        t.release?"Released at "+clock(model.events[t.release-1].t):"Assigned · no report yet"
      const heading=node("div","")
      heading.append(node("b",t.dir+" · "+duration(2n*t.time)+" closed"),
        node("strong",t.cost!==null?money(t.cost):t.release&&total.priced?"Incomplete":total.priced?"Pending":"Unpriced"))
      summary.replaceChildren(heading,node("p",status))
      detail.replaceChildren()
      const eventLine=(label,index,amount)=>{
        const row=node("div","")
        jump(row,label,index)
        row.append(node("span",amount))
        detail.append(row)
      }
      const figures=(p,name)=>{
        if(!p.pay)return "—"
        const c=p.pay.components
        if(c.duty)return gap[c.duty]
        if(!Object.hasOwn(c,name))return money(0n)
        return gap[c[name]]??money(BigInt(c[name]))
      }
      for(const [j,p] of t.people.entries()){
        const row=node("div","")
        const price=p.cost!==null?money(p.cost):p.gaps?money(p.known)+" known · "+p.gaps+" gap"+(p.gaps>1?"s":""):
          !total.priced?"No rates":t.report?"Pending":"—"
        row.append(node("span",(j?"Conductor ":"Engineer ")+p.id+" · "+duration(t.time)),node("b",price))
        summary.append(row)
      }
      detail.append(node("p","Assignment "+crew.assignment+" v"+crew.assignment_version+" · "+t.checks.count+
        " checks · "+t.checks.with_violation+" with violations · "+t.checks.incomplete+" with incomplete history"))
      if(!t.report)detail.append(node("p","No committed time for these employees."))
      if(t.report){
        detail.append(node("small","Amounts in engineer / conductor order. Select a time to inspect its closing event."))
        for(const a of t.closed){
          eventLine(stages[a.activity]+" · "+duration(a.ms),a.closed,
            t.people.map(p=>figures(p,"activity:"+a.activity)).join(" / "))
        }
        if(t.open)eventLine(stages[t.open.activity]+" · open",t.open.opened,"No end recorded")
        if(t.release)eventLine("Release · start fees",t.release,t.people.map(p=>figures(p,"start")).join(" / "))
      }
      for(const p of t.people){
        const rate=model.duties.rates.get(p.id)
        if(rate){
          detail.append(node("small",p.id+" · "+rate.id+" v"+rate.version+" · "+rate.rounding.replace("_"," ")+
            " · "+money(BigInt(rate.start_cents))+" start · "+Object.entries(rate.cents_per_hour)
              .filter(([name])=>stages[name]).map(([name,cents])=>stages[name]+" "+money(BigInt(cents))+"/h").join(" · ")))
        }else if(total.priced)detail.append(node("small",p.id+" · No rate supplied"))
      }
      if(focused){
        const match=[...detail.querySelectorAll("button")].find(b=>b.dataset.jump===focused)
        ;(match??root.querySelector("summary")).focus({preventScroll:true})
      }
    }
  }
  return {prepare,paint,compare}
}
