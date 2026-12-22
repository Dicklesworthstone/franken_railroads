// Offline work planner. Decode just one site on demand, then keep the
// matrix, service estimates and replay cursor on the same selected case.
import workbook from "../../fixtures/shortline/work-windows.json"
import boundaries from "../../fixtures/shortline/work-boundaries.json"
import fineStarts from "../../fixtures/shortline/work-starts.json"
import {timingPanel} from "./work_timing.js"
import {freightPanel} from "./through_panel.js"
import freightSource from "../../fixtures/shortline/through-freight.json"
import freight from "./through_scenarios.js"
import conflicts from "./work_conflicts.js"
import {edition} from "./formation.js"
import decisions from "./work_book.js"
import sheet from "./sheet.js"
import {workChart,terminalChart} from "./work_chart.js"
const {sites,starts,seeds,durations,minute,hour,limits,defaults,expect}=decisions
const money=cents=>"$"+(cents/100).toLocaleString("en-US",{minimumFractionDigits:2,maximumFractionDigits:2})
const clock=t=>sheet.clock(BigInt(t))
const count=n=>n.toLocaleString("en-US")
const hours=n=>(n/hour).toLocaleString("en-US",{maximumFractionDigits:2})
const terms={
  eastCut:"East cutoff · min",westCut:"West cutoff · min",turn:"Terminal work · min",queueMs:"Extra queue · ms",cycle:"Interval · min",
  eastSlots:"East first slots",westSlots:"West first slots",loaded:"Loaded · ¢/car-hour",empty:"Empty · ¢/car-hour",
  idle:"Idle · mL/h per unit",fuelPrice:"Diesel · ¢/L"
}
const exposure=s=>s===400?"400 min · stress test":s+" min"
async function block(source,site,mode){
  expect(source.schema===decisions.sweep(mode).type&&Object.hasOwn(source.blocks,site),"Unknown work site")
  return decisions.unpack(site,await unpackBlock(source.blocks[site],mode==="minutes"?9:4),mode)
}
async function unpackBlock({bytes,gzip,sha256},limit){
  expect(bytes>0&&bytes<limit*1024*1024&&typeof DecompressionStream==="function"&&globalThis.crypto?.subtle,
    "Open the offline page in a browser with gzip and SHA-256 support.")
  const compressed=Uint8Array.from(atob(gzip),ch=>ch.charCodeAt(0))
  const stream=new Blob([compressed]).stream().pipeThrough(new DecompressionStream("gzip"))
  const raw=await new Response(stream).arrayBuffer()
  expect(raw.byteLength===bytes,"Incorrect work data length")
  const digest=await crypto.subtle.digest("SHA-256",raw)
  expect(Array.from(new Uint8Array(digest),b=>b.toString(16).padStart(2,"0")).join("")===sha256,
    "Work data changed")
  return JSON.parse(new TextDecoder().decode(raw))
}
async function decode(site){
  const [book,edge]=await Promise.all([block(workbook,site,"grid"),block(boundaries,site,"boundaries")])
  for(const [seed,c] of book.controls){
    expect(JSON.stringify(c.model.source)===JSON.stringify(edge.controls.get(seed).model.source),
      "Boundary and schedule controls differ")
  }
  book.boundaries=edge
  return book
}

export function workPanel($,{node,svg,duration,caption,prepare,replay,engine}){
  const box=$("work"),el=name=>$("wk"+name),text=(id,value)=>{el(id).textContent=value}
  const slider=el("Index"),fields={by:el("By")}
  let choice={seed:"42",start:15,work:8,scope:"normal",policy:{...defaults}}
  let book,current,cursor=1,mark,car=1,ticket=0,reading=false
  const error=message=>text("Error",message)
  const schedule=timingPanel({el,text,node,svg,money,change,toggle})
  const mins=t=>duration(BigInt(t))
  const signed=t=>mins(Math.abs(t))+(t<0?" late":" spare")
  function option(name,label,value){
    el(name).append(new Option(label,String(value)))
  }
  for(const [site,label] of Object.entries(sites))option("Site",label,site)
  for(const w of durations)option("Duration",exposure(w),w)
  for(const seed of seeds)option("Seed","Seed "+seed,seed)
  for(const [k,title] of Object.entries(terms)){
    const label=node("label",title),input=document.createElement("input")
    const [,min,max]=limits[k]
    Object.assign(input,{id:"wk-"+k,type:"number",min,max,step:1,required:true})
    label.append(input)
    el("Fields").append(label)
    fields[k]=input
  }
  const slots=starts.map(start=>{
    const b=node("button","")
    b.dataset.start=start
    b.onclick=()=>change({start})
    el("Slots").append(b)
    return b
  })
  function setControls(){
    el("Site").value=book.site
    el("Seed").value=choice.seed
    el("Scope").value=choice.scope
    el("Scope").options[0].disabled=choice.work===400
    el("Duration").value=String(choice.work)
    for(const [k,input] of Object.entries(fields))input.value=choice.policy[k]
    text("TermsNote","Inputs apply immediately. Select a start above to see its consequences.")
    el("TermsNote").dataset.error="false"
  }
  function blocked(){
    return Object.entries(fields).find(([,input])=>!input.validity.valid)
  }
  function pending(value){
    reading=value
    text("Loading",value?"Reading the native train sheets…":"")
    el("Save").disabled=value||!book||!!blocked()
    el("Open").disabled=value
    el("Body").inert=value
  }
  async function read(site,file,requested=choice,selected=car){
    const id=++ticket
    pending(true)
    error("")
    try{
      let saved
      if(file){
        if(file.size>65536){
          // A full solver trial can be tens of MB. Read only the header
          // for guidance. Never try to replay an oversized file as a plan.
          const prefix=await file.slice(0,512).text()
          if(prefix.includes("frr.axle-experiment/"))throw Error("Use Open trial below the 3D scene for a Mojave trial.")
          throw Error("Plan exceeds 64 KiB. Use Save plan for a work window.")
        }
        const raw=await file.text()
        saved=JSON.parse(raw)
        if(saved?.schema==="frr.through-plan/v1")throw Error("Use Through freight → Open plan.")
        if(typeof saved?.schema==="string"){
          if(saved.schema.startsWith("frr.train-sheet/"))throw Error("Open this train sheet with Train sheet → Open JSON.")
          if(saved.schema.startsWith("frr.axle-experiment/"))throw Error("Use Open trial below the 3D scene for a Mojave trial.")
        }
        expect(saved?.schema==="frr.work-plan/v1"&&JSON.stringify(saved)===raw.trim(),
          "Choose an original work plan JSON download.")
        expect(decisions.supportedEdition(saved.edition),"Different or missing edition. Use BDX-0105 or "+edition+".")
        site=saved.site
      }
      expect(typeof site==="string"&&Object.hasOwn(sites,site),"Unknown work site")
      if(id!==ticket)return
      let next=site===book?.site?book:await decode(site)
      if(id!==ticket)return
      if((saved?saved.choice?.timing:requested.timing)&&!next.minuteDigest){
        const extra=await block(fineStarts,site,"minutes")
        if(id!==ticket)return
        next=decisions.extend(next,extra,fineStarts.blocks[site].sha256)
      }
      const pick=saved?decisions.checkRecipe(saved,next,workbook.blocks[site]):requested
      const analysis=decisions.evaluate(next,pick)
      book=next
      car=selected
      choice=pick
      text("History",saved&&saved.edition!==edition?
        "Historical "+saved.edition+" plan · recomputed on "+edition+". Saving creates a current plan.":"")
      setControls()
      enableInputs(true)
      el("Body").hidden=false
      el("Terms").open=false
      el("Sources").open=false
      render(analysis,true)
      box.scrollTop=0
    }catch(e){
      if(id!==ticket)return
      if(book)el("Site").value=book.site
      error((file?"Plan refused. ":"Could not open this site. ")+e.message+(book?" Previous selection retained.":""))
    }finally{
      if(id===ticket)pending(false)
    }
  }
  function open(job,selected){
    if(box.open)return
    prepare()
    $("workEdition").textContent=$("sheetEdition").textContent
    box.showModal()
    if(job){
      const {site,seed,start,work}=job
      const fine=starts.includes(start)?{}:{timing:{late:0,offset:0}}
      read(site,null,{seed,start,work,scope:choice.scope,policy:choice.policy,...fine},selected)
    }else if(!book)read("central")
    else redraw()
  }
  $("workButton").onclick=$("sheetPlan").onclick=()=>open()
  $("workClose").onclick=()=>box.close()
  box.addEventListener("close",()=>{ticket++;pending(false)})
  el("Site").onchange=()=>read(el("Site").value)
  el("Open").onclick=()=>el("File").click()
  el("File").onchange=e=>{
    const file=e.target.files[0]
    e.target.value=""
    if(file)read(null,file)
  }
  el("Save").onclick=()=>{
    if(reading||!book||blocked())return
    const a=node("a",""),data=decisions.recipe(book,choice,workbook.blocks[book.site])
    a.href=URL.createObjectURL(new Blob([JSON.stringify(data)+"\n"],{type:"application/json"}))
    a.download=["shortline-plan",data.edition,book.site,"s"+choice.seed,"job"+choice.work,
      "plan"+choice.start,...(choice.timing?["late"+choice.timing.late,"actual"+data.actual_start_min]:[]),
      "by"+choice.policy.by,choice.scope].join("-")+".json"
    a.click()
    setTimeout(()=>URL.revokeObjectURL(a.href),30000)
  }
  function toggle(fine){
    if(reading||!book||blocked()||fine===!!choice.timing)return
    if(fine){
      if(choice.work===400)return
      const timing={late:0,offset:0}
      if(book.minuteDigest)change({timing})
      else read(book.site,null,{...choice,timing})
    }else change({timing:null})
  }
  function change(patch){
    if(reading||!book||blocked())return
    const next={...choice,...patch}
    if(next.work===400)next.scope="pair"
    if(next.work===400||next.timing===null){
      // Switching to the coarse search always selects a real five-minute
      // proposal. Preserve the previous plan's minute when it exists.
      const {seed,start,work,scope,policy}=next
      const coarse={seed,start:Math.round(start/5)*5,work,scope,policy}
      return select(coarse)
    }
    select(next)
  }
  function select(next){
    const result=decisions.evaluate(book,next)
    const moved=current?.row!==result.result.row
    choice=next
    text("History","")
    setControls()
    error("")
    render(result,moved)
  }
  el("Duration").onchange=()=>change({work:Number(el("Duration").value)})
  el("Seed").onchange=()=>change({seed:el("Seed").value})
  el("Scope").onchange=()=>change({scope:el("Scope").value})
  el("Edit").onclick=()=>{
    el("Terms").open=true
    fields.eastCut.focus()
    el("Terms").scrollIntoView({block:"nearest"})
  }
  function enableInputs(valid){
    el("Save").disabled=!valid
    for(const k of ["Site","Seed","Scope","Duration","Coarse","MinuteMode","Late"])el(k).disabled=!valid
    for(const k of ["Verdict","Slots","Fine","Matrix","Deadlines","Risk","Worst","Hold","Completed","Selected","When","Sources"]){
      el(k).hidden=!valid
    }
  }
  function edit(){
    const bad=blocked()
    enableInputs(!bad)
    if(bad){
      const [k,input]=bad
      const message=(terms[k]??"Handback")+" needs a whole number between "+input.min+" and "+input.max+"."
      el("TermsNote").dataset.error="true"
      text("TermsNote",message)
      error(message)
      return
    }
    const policy=Object.fromEntries(Object.entries(fields).map(([k,input])=>[k,input.valueAsNumber]))
    choice={...choice,policy}
    error("")
    el("TermsNote").dataset.error="false"
    text("TermsNote","Assumptions applied. The movement and native crew journals are unchanged.")
    render(decisions.evaluate(book,choice),false)
  }
  for(const input of Object.values(fields))input.oninput=edit
  el("Reset").onclick=()=>{
    for(const [k,input] of Object.entries(fields))input.value=defaults[k]
    edit()
  }
  function compare({ranking,selected}){
    const {best,choices,feasible}=ranking
    const n=selected.cases.length
    el("Verdict").dataset.empty=String(!best)
    el("Best").disabled=!best||best===selected
    text("Best",best===selected?"Best start selected":best?"Try minute "+best.start:"No eligible start")
    el("Best").onclick=()=>{if(best)change({start:best.start})}
    text("Decision",best?"Best start · minute "+best.start+" · "+money(best.maxCost)+" worst case":
      "No start satisfies all "+n+" cases")
    text("Reason",feasible.length+" of "+choices.length+" starts qualify. "+(best?
      (best.maxLater?"Up to "+best.maxLater+" cars leave later":"No extra missed departures")+
      " if planned for minute "+best.start+" across "+n+" cases.":
      "Check the crew holds and handback deadline."))
    const max=Math.max(1,...choices.map(x=>x.maxCost??0))
    if(!choice.timing)for(const [i,item] of choices.entries()){
      const b=slots[i]
      const sum=item.maxCost===null?"Hold":money(item.maxCost)
      b.dataset.best=String(item===best)
      b.dataset.out=String(!item.eligible)
      b.setAttribute("aria-pressed",item===selected)
      b.style.setProperty("--amount",(Math.max(0,item.maxCost??0)*100/max)+"%")
      const label="Start at minute "+item.start+", "+(item===best?"best, ":"")+
        (item.eligible?"eligible":[...new Set(item.failed.map(x=>x.reason))].join(", "))+
        (item.maxCost===null?", no full cost":", worst cost "+sum)
      b.setAttribute("aria-label",label)
      b.title=label
      const value=node("span",sum)
      if(sum.length>=9){
        value.dataset.wide="true"
        value.replaceChildren(sum.slice(0,-3),document.createElement("wbr"),sum.slice(-3))
      }
      b.replaceChildren(node("b",(item===best?"★ ":"")+item.start),value)
    }
    const worst=selected.failed.find(x=>x.total===null)??selected.worst
    const offset=worst.row.start-choice.start
    const reasons=selected.failed.length?" · "+selected.failed.length+" of "+n+" fail ("+
      [...new Set(selected.failed.map(x=>x.reason))].join(", ")+")":" · all "+n+" qualify"
    text("Risk","Selected minute "+selected.start+reasons+" · "+(selected.maxCost===null?"cost incomplete":"worst "+money(selected.maxCost))+
      " · limiting case "+worst.row.work+" min on seed "+worst.row.seed+(choice.timing?" at minute "+worst.row.start:""))
    el("Worst").disabled=worst.row.seed===choice.seed&&worst.row.work===choice.work&&offset===(choice.timing?.offset??0)
    el("Worst").onclick=()=>change({seed:worst.row.seed,work:worst.row.work,
      ...(choice.timing?{timing:{...choice.timing,offset}}:{})})
  }
  function bill(c){
    const {control,run}=c.row
    text("Total",money(c.total))
    text("Later",c.later+" of 19 cars later")
    const out=el("Costs")
    out.replaceChildren()
    function item(label,value,why){
      const row=node("div","")
      row.append(node("b",label),node("strong",money(value)),node("small",why))
      out.append(row)
    }
    item("Crew pay · Rust",c.crew,money(control.pay)+" → "+money(run.pay)+" for four people")
    item("Extra idle · estimate",c.idle,count(c.idleMl)+" mL over "+mins(c.trains[0].hold+c.trains[1].hold)+" of engine time")
    item("Connections · estimate",c.service,hours(c.loadedMs)+" loaded and "+hours(c.emptyMs)+" empty car-hours added")
    text("Fuel",count(run.headMl)+" mL in motion in both runs. The meter excludes idling.")
    text("Margin","Smallest crew margin at release · "+mins(c.margin))
  }
  function explain(c){
    const wrap=el("Proofs")
    wrap.replaceChildren()
    const titles=[]
    for(const [j,proof] of c.row.proofs.entries()){
      const {t,hold}=c.trains[j],panel=node("div","")
      const title=node("b",t.dir+" · "+mins(hold)+" at origin")
      title.className="wk"+t.dir
      panel.append(title)
      if(!proof.length)panel.append(node("p","The complete original path still fits."))
      const causes=[...new Set(proof.map(p=>p.blocker.who))]
      if(causes.length)titles.push(t.dir+" waits for "+causes.map(w=>w==="Work"?"work":w).join(" and "))
      for(const [k,{delay,next,use,blocker}] of proof.entries()){
        const detail=node("p",(k+1)+". At a delay of "+mins(delay)+", "+t.dir+" would need "+use.where+
          " from "+clock(use.start+delay)+" to "+clock(use.end+delay)+".")
        const required=node("div",blocker.who+" reserves it from "+clock(blocker.start)+" to "+clock(blocker.end)+
          ". The next possible delay is "+mins(next)+".")
        const jump=node("button","Inspect release #"+blocker.until)
        jump.dataset.commit=blocker.until
        jump.onclick=()=>{
          seek(blocker.until)
          slider.focus({preventScroll:true})
          el("Chart").scrollIntoView({block:"center"})
        }
        panel.append(detail,required,jump)
      }
      wrap.append(panel)
    }
    text("Explain","Trace the delay · "+(titles.join(" · ")||"both original paths fit"))
  }
  function edgeStudy(c){
    const {seed,work,control,site}=c.row
    el("EdgeStudy").hidden=work===400
    const wrap=el("Edges")
    wrap.replaceChildren()
    if(work===400)return
    const edge=conflicts.clearance(control,decisions.siteUnits(control.model,site),(work+2)*minute)
    text("EdgeIntro",edge.who+" frees "+edge.where+" at "+clock(edge.end)+
      " in the no-work run. This is the first gap long enough for "+(work+2)+
      " minutes of protection after a train has used the site.")
    for(const name of decisions.edges){
      const row=book.boundaries.rows.get(decisions.key(seed,name,work))
      const x=decisions.score(row,choice.policy)
      const panel=node("div",""),heading=node("div","")
      heading.className="wkRow"
      const label=name==="early"?"One millisecond early":"At clearance"
      const result=node("strong",money(x.total))
      result.className=x.total?"wkHot":"wkEast"
      heading.append(node("b",label),result)
      const open=node("button","Replay "+clock(x.grant)+" →")
      open.dataset.edge=name
      open.onclick=()=>{
        if(reading||blocked())return
        box.close()
        replay(row,row.run.model.work[0].granted)
      }
      panel.append(heading,node("div",x.trains.map(t=>t.t.dir+" held "+mins(t.hold)).join(" · ")),
        node("small",x.later+" cars later · handback "+clock(x.release)+(x.reason?" · "+x.reason:"")),open)
      wrap.append(panel)
    }
  }
  function showTerminal(train,id){
    const trip=decisions.itinerary(train,id,choice.policy)
    const {before,after,hold,change,delay,queueLimit}=trip
    text("JourneyTitle","Car "+id+" through the terminal · "+mins(after.slack)+" to spare")
    const dwell=change===0?"Terminal time stays the same.":
      change<0?"The shorter terminal wait absorbs "+mins(-change)+" of the delay.":
        "An extra "+mins(change)+" at the terminal adds to the train delay."
    text("DelaySum",(hold?"Arrival moves back "+mins(hold)+". ":"Arrival is unchanged. ")+dwell+
      (delay?" Departure moves back "+mins(delay)+".":" Departure is unchanged."))
    terminalChart(el("JourneyPlot"),el("JourneyKey"),svg,trip,id)
    el("Stops").replaceChildren()
    for(const [i,x] of [before,after].entries()){
      const column=node("div",""),fields=node("dl","")
      const heading=(i?"With work":"No work")+" · departure "+(x.cycle+1)
      for(const [label,at] of [
        ["Rear clears",x.arrival],["Handled",x.handled],["Ready",x.ready],
        ["Booked cutoff",x.cutoff],["Departs",x.depart]
      ])fields.append(node("dt",label),node("dd",clock(at)))
      fields.append(node("dt","In terminal"),node("dd",mins(x.dwell)))
      column.append(node("b",heading),fields)
      el("Stops").append(column)
    }
    const max=limits.queueMs[2]
    for(const [k,ms] of [["UseSlack",queueLimit],["PastSlack",queueLimit+1]]){
      el(k).disabled=ms>max||ms===choice.policy.queueMs
      el(k).onclick=()=>changePolicy(ms)
    }
    text("QueueLimit","Car "+id+" can still board departure "+(after.cycle+1)+" with a total queue of "+
      count(queueLimit)+" ms. "+(queueLimit>=max?"Testing beyond this cutoff exceeds the queue limit.":
        "These buttons change the shared queue for both terminals, including the control."))
  }
  function changePolicy(queueMs){
    if(queueMs<=limits.queueMs[2])change({policy:{...choice.policy,queueMs}})
  }
  function showCar(c,id){
    car=id
    const train=c.trains.find(x=>x.cars.some(v=>v.id===id))
    const data=train.cars.find(v=>v.id===id)
    const why=data.delay?"Work pushes this car onto a later departure.":
      !data.cycle?"It makes the first departure.":train.a.margin<0?"Already late without the repair.":
      "The first train lacks space for this car even without the repair."
    const detail=el("Car")
    detail.replaceChildren(node("b","Car "+id+" · "+(data.loaded?"loaded":"empty")+" · "+train.t.dir),
      node("div","Departure without work "+clock(data.original)+" → with work "+clock(data.departure)+
        (data.delay?" · "+mins(data.delay)+" later":" · unchanged")),node("small",why))
    const inspect=node("button","Inspect car "+id+" in 3D →")
    inspect.id="wkInspect"
    inspect.onclick=()=>{
      if(reading||blocked())return
      box.close()
      replay(c.row,train.t.tail,id)
    }
    detail.append(inspect)
    showTerminal(train,id)
    for(const button of el("Trains").querySelectorAll("[data-car]"))button.setAttribute("aria-pressed",Number(button.dataset.car)===id)
  }
  function service(c){
    const parent=el("Trains")
    parent.replaceChildren()
    for(const {t,hold,a,b,cars,later} of c.trains){
      const panel=node("div",""),title=node("b",t.dir+" · "+(t.dir==="East"?"loaded":"empty"))
      title.className="wk"+t.dir
      const group=node("div","")
      group.className="wkCars"
      for(const v of cars){
        const button=node("button","")
        const label=v.delay?"later due to work":!v.cycle?"first departure":a.margin<0?"already late":"capacity spill"
        button.setAttribute("aria-label","Car "+v.id+", "+label)
        button.dataset.car=v.id
        button.dataset.later=String(v.delay>0)
        button.append(node("b",String(v.id)),node("span",v.delay?"+":!v.cycle?"✓":a.margin<0?"○":"Ⅱ"))
        button.onclick=()=>showCar(c,v.id)
        group.append(button)
      }
      panel.append(title,node("span"," · "+later+"/"+cars.length+" later · held "+mins(hold)),group,
        node("div","Rear clear "+clock(t.tailMs)+" → ready "+clock(b.ready)),
        node("small","Cutoff "+clock(b.cutoff)+" · "+signed(b.margin)+" · "+b.slots+" first slots"))
      const limit=decisions.boundary(t,choice.policy)
      if(limit!==null){
        const actions=node("div","")
        actions.className="wkActions wkCutoff"
        for(const [add,title] of [[0,"At cutoff"],[1,"1 ms late"]]){
          const b=node("button",title)
          b.dataset.boundary=t.dir
          b.dataset.queue=limit+add
          b.setAttribute("aria-label",t.dir+" · "+title+" · set both queues to "+(limit+add)+" ms")
          b.setAttribute("aria-pressed",choice.policy.queueMs===limit+add)
          b.onclick=()=>{
            changePolicy(limit+add)
            el("Trains").querySelector('[data-boundary="'+t.dir+'"][data-queue="'+(limit+add)+'"]')?.focus({preventScroll:true})
          }
          actions.append(b)
        }
        panel.append(actions)
      }
      parent.append(panel)
    }
    const first=k=>c.trains.flatMap(x=>x[k].cars).filter(car=>car.cycle===0).length
    const before=first("a"),after=first("b")
    text("Boarded","First departures carry "+before+" of 19 cars without work and "+after+
      " with work. "+(19-before)+" would already wait. Only the additional delay is priced.")
    text("Queue","Extra terminal queue · "+count(choice.policy.queueMs)+
      " ms. A cutoff button changes the queue for both terminals in every case, including no work.")
    el("ClearQueue").disabled=!choice.policy.queueMs
    showCar(c,car)
  }
  el("ClearQueue").onclick=()=>changePolicy(0)
  function seek(i){
    const model=current.row.run.model
    cursor=Math.max(1,Math.min(model.events.length,i))
    const e=model.events[cursor-1]
    slider.value=cursor
    const label="#"+cursor+" · "+sheet.clock(e.t)+" · "+caption(model,e)
    text("Readout",label)
    slider.setAttribute("aria-valuetext",label)
    el("Before").disabled=cursor<=1
    el("After").disabled=cursor>=model.events.length
    for(const b of el("Jumps").children)b.setAttribute("aria-pressed",Number(b.dataset.index)===cursor)
    mark?.(cursor)
  }
  function redraw(){
    if(!current?.row.run||!box.open||el("Completed").hidden)return
    mark=workChart(el("Chart"),current,svg,seek)
    mark(cursor)
  }
  function plot(c,moved){
    const {model}=c.row.run,p=model.work[0]
    slider.max=model.events.length
    slider.min=1
    const jumps=el("Jumps")
    jumps.replaceChildren()
    for(const [title,i] of [["Grant",p.granted],["Handback",p.released],...c.trains.map(({t})=>[t.dir+" rear",t.tail])]){
      const b=node("button",title)
      b.dataset.index=i
      b.onclick=()=>seek(i)
      jumps.append(b)
    }
    mark=null
    seek(moved?p.released:cursor)
    redraw()
  }
  slider.oninput=()=>seek(Number(slider.value))
  el("Before").onclick=()=>seek(cursor-1)
  el("After").onclick=()=>seek(cursor+1)
  el("Replay").onclick=()=>{
    if(reading||blocked()||!current.row.run)return
    box.close()
    replay(current.row,cursor)
  }
  function render(analysis,moved){
    current=analysis.result
    const {site,work,seed,start,control,run,refused}=current.row
    const units=decisions.siteUnits(control.model,site)
    const where=sites[site]+(units.length===1?" · Section "+units[0]:" · "+units.length+" sections")
    text("Selected",where+" · Seed "+seed+" · "+work+" min of work")
    const linked=freight.starts.includes(start)&&decisions.normal.includes(work)
    el("Forward").disabled=!linked
    text("ForwardNote",linked?"Follow this car at minute "+start+
      " with finite teams, booked spaces and the original promises. Work window price assumptions stay here.":
      "Through freight uses 3, 8 or 18 minutes and starts every 5 minutes plus 21, 22 and 26. No matching run.")
    text("When",refused?"No movement committed":"Protection "+start+"–"+current.release/minute+" min · "+
      (current.overrun?mins(current.overrun)+" beyond window":"within window")+" · "+(current.reason??"qualifies"))
    compare(analysis)
    schedule.render(analysis,choice)
    el("Completed").hidden=!!refused
    el("Hold").hidden=!refused
    if(refused){
      const train=control.trains[refused.train-1]
      el("Hold").replaceChildren(node("h3",train.dir+" crew unavailable"),
        node("p","The synthetic tour limit of "+mins(refused.limit)+" would be exceeded at "+clock(refused.at)+
          ". The native replay refused this assignment before admitting the movement."),
        node("p","There is no arrival, fuel, service or price to compare. Choose a different start or shorten the work."))
    }else{
      bill(current)
      explain(current)
      edgeStudy(current)
      service(current)
      plot(current,moved)
    }
    const s=workbook.stats
    text("Coverage",s.completed+s.refused+" protected attempts across five sites, 13 starts, four durations and two seeds. "+
      s.completed+" completed, "+s.refused+" crew holds, plus "+s.controls+" no-work controls. "+
      "Every minute adds 1,740 protected runs, including ten minutes beyond the last planned start. "+
      "A separate 60 runs test 30 clearance boundaries across the same sites. Costs are synthetic USD.")
    text("Identity",["Native executable SHA-256 "+workbook.xtaskSha256,"Site data SHA-256 "+workbook.blocks[site].sha256,
      "Boundary data SHA-256 "+boundaries.blocks[site].sha256,
      ...(choice.timing?["Minute data SHA-256 "+book.minuteDigest]:[]),"Control input "+control.model.source.input_digest,
      refused?"Refusal SHA-256 "+refused.stderrSha256:"Protected input "+run.model.source.input_digest,
      "Rates "+control.model.source.crew_pay.digest].join("\n"))
  }
  const resize=new ResizeObserver(redraw)
  resize.observe(el("Chart").parentElement)
  const desk=freightPanel($,freightSource,{engine,svg,prepare,replay,back:open,
    async load(site){
      const data=freightSource.blocks[site]
      expect(freightSource.schema===freight.schema&&freightSource.xtaskSha256===workbook.xtaskSha256&&
        data.work===workbook.blocks[site].sha256&&data.minutes===fineStarts.blocks[site].sha256,
        "Different through-service or incoming evidence")
      const decoded=await unpackBlock(data,32)
      let grid=book?.site===site?book:await decode(site)
      if(!grid.minuteDigest){
        const fine=await block(fineStarts,site,"minutes")
        grid=decisions.extend(grid,fine,data.minutes)
      }
      return [decoded,grid]
    }})
  el("Forward").onclick=()=>{
    if(reading||blocked()||!current.row.run||el("Forward").disabled)return
    const {site,seed,start,work}=current.row
    box.close()
    desk.open({site,seed,start,work},car)
  }
  if(location.hash==="#work")open()
  return ()=>{ticket++;resize.disconnect();schedule.dispose();desk.dispose()}
}
