// Plans compare the same fixed demand and site, even when one world
// refuses a plan. No cost is divided by a smaller surviving population.
import pricing from "./through_plan.js"
import spec from "./through_scenarios.js"
import work from "./work_book.js"
import {el,text,node,button,press,table,pair,strategy,hm,clock,duration,amount,extra,outcome,
  changes,optionNotes,route} from "./through_dialog.js"
const key=p=>"P"+p.mask+" · minute "+p.start
const day=c=>"Seed "+c.arm.entry.seed+" · "+c.arm.entry.work+" min"
const reason=p=>p.reason??"Qualifies"
const decision=p=>key(p)+" · "+p.minOnTime+"/19 · "+extra(p.maxCost)
function solution(a,choice,api){
  const {best,here,feasible,choices,selected,ceiling,first}=a
  const box=el("Best"),line=node("div",null,"tfLine")
  line.append(node("span",feasible.length+" of "+choices.length+" plans qualify","kicker"),
    node("span",selected.cases.length+" days per plan · handback by "+hm(spec.tick(choice.terms.by))))
  box.replaceChildren(line)
  box.dataset.empty=!best
  if(!best){
    box.append(node("h3","No qualifying plan"))
    if(ceiling)box.append(node("p","With this deadline the highest attainable minimum is "+
      ceiling.minOnTime+" of 19, at "+key(ceiling)+"."))
    if(first)box.append(button("Allow handback by minute "+first.by,
      ()=>api.update({terms:{...choice.terms,by:first.by}})))
    else box.append(node("p","No complete plan reaches this target even with a later deadline."))
    return
  }
  box.append(node("h3",decision(best)+" worst change"),node("p",strategy(best.mask)+
    ". Lowest service on "+day(best.service)+". Highest extra cost on "+day(best.price)+"."))
  const actions=node("div",null,"tfActions")
  actions.append(button("Apply top plan",()=>api.update({start:best.start,mask:best.mask}),"tfPrimary"),
    button("Replay limiting day",()=>api.pick(pricing.limiting(best,choice.aim))))
  if(here&&here!==best)actions.append(button("Best at this start · "+decision(here),()=>api.update({mask:here.mask})))
  if(!here)actions.append(node("span","No eligible plan at minute "+choice.start+"."))
  box.append(actions)
}
function matrix(a,api){
  const box=el("Matrix"),money=el("Measure").value==="cost"
  const side=spec.starts.length
  const current=document.activeElement
  const hadFocus=box.contains(current)
  const state=[box.scrollLeft,box.scrollTop]
  const cells=a.choices.map(p=>{
    const yes=p===a.selected,score=money?p.maxCost:p.minOnTime
    const raw=score===null?(p.refused?"R":"×"):money?extra(score):String(score)
    const b=button(raw,()=>api.update({mask:p.mask,start:p.start}))
    b.dataset.mask=p.mask
    b.dataset.start=p.start
    b.className=!p.eligible?"tfOut":p===a.best?"tfOptimal":p.minOnTime===19?"tfFull":"tfSome"
    b.style.setProperty("--shade",(p.minOnTime??0)/19)
    b.title=key(p)+" · "+strategy(p.mask)+" · "+(p.refused?p.refused+" refused":p.minOnTime+
      "/19 on time · "+extra(p.maxCost))+" · "+reason(p)
    b.setAttribute("aria-label",b.title)
    press(b,yes)
    b.tabIndex=yes?0:-1
    b.onkeydown=e=>{
      const x=spec.starts.indexOf(p.start),y=p.mask
      const at={ArrowLeft:[x-1,y],ArrowRight:[x+1,y],ArrowUp:[x,y-1],ArrowDown:[x,y+1],
        Home:[0,y],End:[side-1,y]}
      if(!Object.hasOwn(at,e.key))return
      e.preventDefault()
      const [i,j]=at[e.key]
      if(i>=0&&i<side&&j>=0&&j<spec.variants.length)cells[i*spec.variants.length+j].focus()
    }
    return b
  })
  const rows=spec.variants.map(mask=>{
    const row=node("span","P"+mask)
    row.title=strategy(mask)
    return [row,...spec.starts.map((_,i)=>cells[i*spec.variants.length+mask])]
  })
  box.replaceChildren(table(["Start →",...spec.starts],rows))
  box.scrollTo(...state)
  if(hadFocus)cells[a.choices.indexOf(a.selected)].focus({preventScroll:true})
  text("LegendPlan","Each row is a service plan. Columns are start minutes. "+
    "Gold is selected, mint marks the top plan. Stripes exclude a plan. × means missing arrival, R means refusal. "+
    "Use arrow keys to move and Enter to select. "+key(a.selected)+" · "+strategy(a.selected.mask)+".")
}
function cases(a,api){
  const p=a.selected
  text("CaseHeading",key(p)+" · "+reason(p))
  const body=el("Cases")
  const rows=p.cases.map(c=>{
    const {seed,work}=c.arm.entry
    const view=button(day(c),()=>api.pick({seed,work}))
    view.dataset.case=seed+"-"+work
    press(view,c===a.result)
    return [view,c.release,c.onTime??"—",c.missing??"—",extra(c.extra),c.reason??"✓"]
  })
  const scroll=node("div",null,"tfScroll")
  scroll.append(table(["Replay day","Back","On time","Held","Change","Test"],rows))
  body.replaceChildren(scroll,node("p","Back is the handback minute. Costs change from standard, no work, same world.","tfHint"))
  const frontier=el("Frontier")
  frontier.replaceChildren()
  let service=-1
  for(const candidate of a.feasible.toSorted(pricing.compare("cost"))){
    if(service>=candidate.minOnTime)continue
    service=candidate.minOnTime
    const b=button("",()=>api.update({mask:candidate.mask,start:candidate.start}))
    b.append(node("b",decision(candidate)),node("span",strategy(candidate.mask)))
    press(b,candidate===a.selected)
    frontier.append(b)
  }
  frontier.append(node("p",service===-1?"No complete option within the limits.":
    "The cheapest plan at each higher service level. Cost and service use their own worst day.","tfHint"))
}
function costs(a,api){
  const {result:c,standard,control,baseline}=a
  text("One",day(c)+" · "+key(a.selected))
  const list=[baseline,control,standard,c]
  const row=(label,fn)=>[label,...list.map(x=>x.arm.state?fn(x):"Refused")]
  el("Costs").replaceChildren(table(["Same demand","Standard · no work","Selected · no work","Standard · work","Selected · work"],[
    row("On time / late / held",x=>[x.onTime,x.late,x.missing].join(" / ")),
    row("Cars missing a cutoff",x=>x.missedCars),row("Misses / rebookings",x=>x.misses+" / "+x.rebooked),
    row("Missed but arrived",x=>x.recovered),row("Total terminal queue",x=>duration(x.queue)),
    row("Latest customer job",x=>x.last===null?"Incomplete":clock(x.last)),
    row("Two roles per train",x=>amount(x.payroll)),row("Head fuel",x=>amount(x.diesel)),
    row("Extra teams",x=>amount(x.staff)),row("Extra places",x=>amount(x.reserve)),
    row("Late arrivals",x=>amount(x.penalty)),row("Estimated total",x=>amount(x.total)),
    row("Change",x=>extra(x.total===null?null:x.total-baseline.total))]))
  const target=el("Diff")
  target.replaceChildren()
  if(!c.arm.state)return
  const reference=c===standard?control:standard
  if(!reference.arm.state){
    target.append(node("p","No comparison by car. The standard plan was refused."))
    return
  }
  const buttons=node("div",null,"tfActions")
  for(const [i,j] of c.arm.state.journeys.entries()){
    const earlier=reference.arm.state.journeys[i]
    work.expect(earlier.id===j.id,"Cannot compare different cars")
    if(earlier.arrival===j.arrival)continue
    const at=entry=>entry.arrival===null?outcome(entry):clock(entry.arrival)
    const b=button("Car "+j.id+" · "+at(earlier)+" → "+at(j),()=>api.car(j.id))
    b.dataset.change=j.id
    b.title="Replay car "+j.id+" on the selected day"
    buttons.append(b)
  }
  target.append(pair(c===standard?"Same plan without work → selected":"Standard with work → selected",
    buttons.childElementCount+" changed arrivals"),buttons)
}
function changesHere(a,api,focus){
  const list=el("Levers"),start=a.result
  const selected=start.arm.entry.mask
  text("Match",day(start)+" · "+key(a.selected)+". Compare this repair day with one change at a time. "+
    "Cost changes are from this selection. A missed cutoff may be followed by another attempt. "+
    "Choose a change or a car to replay that alternative.")
  const inbound=x=>x.slice(0,2).reduce((m,n)=>m+n)
  const arrow=(x,y)=>x+" → "+y
  const arrival=c=>c.arrival===null?"No arrival":clock(c.arrival)
  list.replaceChildren()
  for(const [i,label] of changes.entries()){
    const bit=1<<i,mask=selected^bit
    const proposal=a.current(a.plans[mask]),pairing=pricing.contrast(start,proposal,bit)
    const box=node("div",null,"tfBox")
    const name=button((selected&bit?"Remove ":"Add ")+label+" · P"+mask,()=>api.pick({mask}))
    name.dataset.intervention=mask
    box.append(name,node("p",optionNotes[i],"tfHint"))
    list.append(box)
    if(!pairing){
      box.append(node("span","No comparison. "+(start.arm.state?"The alternative":"The selected day")+" was refused."))
      continue
    }
    const {changed,deltaCents,missedBefore:before,missedAfter:after}=pairing
    const find=(day,id=focus)=>day.arm.state.journeys.find(c=>c.id===id)
    const old=find(start),now=find(proposal)
    const path=c=>route(c.visits.map(v=>v.train))
    box.append(pair("Car "+focus,arrow(arrival(old),arrival(now))),
      pair("Actually carried",path(old)===path(now)?path(now):path(old)+" ⟶ "+path(now)),
      pair("Misses at receiving yards",arrow(inbound(before),inbound(after))),
      pair("Misses at Junction",arrow(before[2],after[2])),
      pair("On time out of 19",arrow(start.onTime,proposal.onTime)),
      pair("Cost change",deltaCents===null?"Incomplete":extra(deltaCents)))
    for(const [key,title] of [["restored","New arrivals"],["lost","Lost arrivals"],["earlier","Earlier"],["later","Later"]]){
      const ids=changed[key]
      if(!ids.length)continue
      const buttons=node("div",null,"tfActions")
      buttons.append(node("span",title))
      for(const id of ids){
        const go=button(id,()=>api.tryCar(mask,id))
        const from=find(start,id),to=find(proposal,id)
        const delta=from.arrival!==null&&to.arrival!==null?
          " · "+duration(to.arrival-from.arrival)+" "+title.toLowerCase():""
        go.title=arrival(from)+" → "+arrival(to)+delta
        go.setAttribute("aria-label","Replay car "+id+" with P"+mask+" · "+go.title)
        go.dataset.follow=id
        buttons.append(go)
      }
      box.append(buttons)
    }
    box.append(pair("Same arrival or both missing",changed.unchanged.length))
  }
}
export function comparison(api){
  let a,choice
  const fields={}
  function invalid(){
    return Object.entries(fields).find(([,input])=>!input.validity.valid)
  }
  function lock(){
    const bad=invalid()
    el("Ranked").hidden=!!bad
    text("Invalid",bad?"Enter a whole number from "+bad[1].min+" to "+bad[1].max+" for "+pricing.names[bad[0]]+".":"")
    api.disable(!!bad)
    return !bad
  }
  for(const [key,[,min,max]] of Object.entries(pricing.limits)){
    const label=node("label",pricing.names[key]),input=node("input")
    Object.assign(input,{type:"number",id:"tf-"+key,min,max,step:1,required:true})
    const guard=key==="by"||key==="minimum"
    el(guard?"Guardrails":"Rates").append(label)
    label.append(input)
    fields[key]=input
    input.oninput=()=>{
      if(lock())api.update({terms:Object.fromEntries(Object.entries(fields).map(([k,b])=>[k,b.valueAsNumber]))})
    }
  }
  el("Scope").onchange=()=>api.update({scope:el("Scope").value})
  el("Aim").onchange=()=>api.update({aim:el("Aim").value})
  el("Measure").onchange=()=>matrix(a,api)
  el("Defaults").onclick=()=>{
    for(const [k,v] of Object.entries(pricing.defaults))fields[k].value=v
    lock()
    api.update({terms:{...pricing.defaults}})
  }
  el("Terms").ontoggle=()=>{
    if(!el("Terms").open&&invalid()?.[1].closest("details"))el("Terms").open=true
  }
  function show(next,pick,focus){
    a=next
    choice=pick
    el("Scope").value=choice.scope
    el("Aim").value=choice.aim
    for(const [k,b] of Object.entries(fields))if(b.valueAsNumber!==choice.terms[k])b.value=choice.terms[k]
    lock()
    solution(a,choice,api)
    matrix(a,api)
    cases(a,api)
    costs(a,api)
    changesHere(a,api,focus)
  }
  return {show,invalid}
}
