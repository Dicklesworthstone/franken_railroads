import spec from "./through_scenarios.js"
import work from "./work_book.js"
import source from "./through_book.js"
import plan from "./through_plan.js"
import time from "./through_timeline.js"
import {el,text,button,node,option,press,evidence,download,displayName,changes,optionNotes,hm} from "./through_dialog.js"
import {playback} from "./through_playback.js"
import {comparison} from "./through_compare.js"
import {experiment} from "./through_close_panel.js"
import {register} from "./through_register.js"
import {edition} from "./formation.js"

const panes=["Day","Compare","Trains","Test","Evidence"]
const {expect}=work
export function freightPanel($,data,{engine,svg,prepare,load,replay,back}){
  const box=$("freight"),records=evidence(data),test=experiment(data)
  let choice=plan.base,focus=7,book,analysis,active,run,tab="Day",train=1,control=false
  let reading=false,invalid=false,ticket=0
  const api={
    update,
    pick(patch){update(patch,true)},
    tryCar(mask,id){update({mask},true,id)},
    car(id,at){
      if(!run)return
      focus=id
      showCar(at,tab==="Day")
      view("Day")
    },
    other(bit){
      if(!bit)return active.control.arm
      return source.item(book,choice.seed,control?null:choice.start,control?null:choice.work,choice.mask^bit)
    },
    swap(bit){
      if(bit)update({mask:choice.mask^bit})
      else toggle(!control)
      box.scrollTop=0
      el("ViewDay").focus({preventScroll:true})
    },
    inspect(id){
      train=id
      view("Trains")
      el("Detail").scrollIntoView({block:"nearest"})
    },
    clock(at){view("Day");play.map(at)},
    stop(id,at){view("Day");play.terminal(id,at)},
    track(id,car){view("Day");play.track(id,car??focus)},
    disable(bad){
      invalid=bad
      el("Save").disabled=invalid||reading||!book
      for(const name of ["Site","Start","Duration","Seed","Aim","Scope","Reset","Work"])el(name).disabled=bad
      for(const b of el("Changes").children)b.disabled=bad
      for(const pane of panes)el("View"+pane).disabled=bad&&pane!=="Compare"
    }
  }
  const compare=comparison(api),play=playback(engine,api,svg)
  option("Site",Object.entries(work.sites))
  option("Start",spec.starts.map(m=>[m,m+" · "+hm(spec.tick(m))]))
  option("Duration",work.normal.map(w=>[w,w+" min"]))
  option("Seed",work.seeds.map(seed=>[seed,"Seed "+seed]))
  const toggles=changes.map((label,i)=>{
    const bit=1<<i,b=button(label,()=>update({mask:choice.mask^bit}))
    b.dataset.bit=bit
    b.title=optionNotes[i]
    el("Changes").append(b)
    return b
  })
  el("Site").onchange=()=>read({...choice,site:el("Site").value},focus,null,false)
  el("Start").onchange=()=>update({start:Number(el("Start").value)})
  el("Duration").onchange=()=>update({work:Number(el("Duration").value)})
  el("Seed").onchange=()=>update({seed:el("Seed").value})
  el("Reset").onclick=()=>update({mask:0})
  el("Edit").onclick=()=>el("Edit").setAttribute("aria-expanded",String(el("Edit").getAttribute("aria-expanded")!=="true"))
  function toggle(base){
    if(reading||!book||invalid||base===control)return
    switchRun(base,run?play.now():undefined,!!run)
    view(tab,false)
  }
  el("Protected").onclick=()=>toggle(false)
  el("Control").onclick=()=>toggle(true)
  for(const pane of panes)el("View"+pane).onclick=()=>view(pane)
  function context(){
    const {seed,mask,site,start,work:job}=choice
    text("Context",(control?"No work":work.sites[site]+" · "+hm(spec.tick(start))+"–"+
      hm(spec.tick(start+job+2)))+" · seed "+seed+" · P"+mask)
    text("DayLabel",control?"Reference only · same plan without repair":
      "Work protected for "+(job+2)+" min · "+(job+2>10?"overrun":"within 10 min window"))
    text("Edit",el("Context").textContent+(control?"":" · "+job+" min job"))
    box.dataset.control=control
    press(el("Control"),control)
    press(el("Protected"),!control)
    el("Save").disabled=control||reading||invalid||!book
    el("Save").title=control?"Return to With work to save the decision.":"Save the protected plan and car."
  }
  function view(pane,scroll=true){
    if(!book||invalid&&pane!=="Compare")return
    const previous=tab
    tab=pane
    if(pane==="Compare"&&control)switchRun(false)
    el("Body").dataset.view=pane
    el("Programs").hidden=pane==="Compare"||pane==="Test"
    el("Save").hidden=el("Work").hidden=pane==="Test"
    if(pane!=="Day")play.dispose()
    for(const p of panes){
      const unavailable=!run&&(p==="Day"||p==="Trains")
      el(p).hidden=p!==pane||unavailable
      press(el("View"+p),p===pane)
    }
    if(!run){
      const detail=el("Refusal")
      detail.hidden=pane==="Evidence"||pane==="Test"
      detail.replaceChildren(node("h3","No movement returned"),
        node("p",source.reasons[analysis.result.arm.entry.refusal]+" This day has no service result or price. "+
          "The entire plan is excluded from ranking."),
        button("Inspect native refusal",()=>view("Evidence")))
    }else{
      el("Refusal").hidden=true
      if(tab==="Trains")register(run,train,api)
      if(tab==="Day"&&previous!=="Day")play.map()
    }
    if(pane==="Test")test(book.grid.controls,choice.seed)
    if(pane==="Compare")compare.show(analysis,choice,focus)
    if(pane==="Evidence")records.show(choice,active.result.arm)
    if(scroll)box.scrollTop=0
  }
  function showCar(at,retain=false){
    play.show(active,run,focus,at,retain)
  }
  function switchRun(base,at,retain=false){
    control=base
    active=base?{...analysis,result:analysis.control,control:analysis.result,
      standard:analysis.baseline,here:null}:analysis
    run=active.result.arm.state?time.build(active.result.arm):null
    records.clear()
    context()
    if(run)showCar(at,retain)
    else play.dispose()
  }
  function render(next,pick,id,forward){
    const was=analysis?.result.arm
    const same=was===next.result.arm&&focus===id&&!forward
    const keep=!!run&&!forward&&tab==="Day"
    const at=same?play.now():undefined
    analysis=next
    choice=pick
    focus=id
    if(forward)tab="Day"
    for(const [name,key] of Object.entries({Site:"site",Seed:"seed",Duration:"work",Start:"start"})){
      el(name).value=pick[key]
    }
    for(const [i,b] of toggles.entries())press(b,pick.mask&(1<<i))
    text("Policy","Service plan P"+pick.mask)
    text("Error","")
    if(forward||!book)train=1
    switchRun(!forward&&control,at,keep)
    view(tab,forward)
  }
  function update(patch,forward=false,id=focus){
    if(!book||reading||invalid)return
    const pick={...choice,...patch}
    const next=plan.evaluate(book,pick)
    render(next,pick,id,forward)
  }
  function pending(value){
    reading=value
    play.stop()
    text("Loading",value?"Verifying operating days and incoming train sheets…":"")
    el("Body").hidden=value||!book
    el("Body").inert=value
    el("Open").disabled=value
    el("Save").disabled=value||!book||invalid||control
    el("Work").disabled=value||invalid
  }
  async function read(request,id=focus,file=null,forward=true){
    const t=++ticket
    pending(true)
    text("Error","")
    try{
      let saved,pick=request
      if(file){
        expect(file.size<=65536,"Export a Through freight plan up to 64 KiB.")
        const raw=await file.text()
        if(t!==ticket)return
        saved=JSON.parse(raw)
        if(saved?.schema==="frr.work-plan/v1")throw Error("Use Work windows → Open plan.")
        if(saved?.timetable&&saved?.physical)throw Error("Use the native scenario with run-freight.")
        expect(saved?.schema===plan.schema&&JSON.stringify(saved)===raw.trim(),
          "Choose an original Through freight plan JSON download.")
        pick=saved.choice
        id=saved.focus
      }
      plan.valid(pick)
      const {site}=pick
      expect(Object.hasOwn(data.blocks,site)&&spec.cars.includes(id),"No evidence for this site or car")
      const fresh=book?.site===site?book:source.unpack(site,...await load(site))
      if(t!==ticket||!box.open)return
      if(saved)plan.restore(fresh,saved,data.blocks[site].sha256)
      const next=plan.evaluate(fresh,pick)
      if(next.result.arm.state)time.build(next.result.arm)
      book=fresh
      api.disable(false)
      el("Body").hidden=false
      render(next,pick,id,forward)
    }catch(e){
      if(t!==ticket)return
      if(book)el("Site").value=book.site
      text("Error",(file?"Plan refused. ":"Unable to load operating day. ")+e.message+
        (book?" Previous selection retained.":""))
    }finally{
      if(t===ticket)pending(false)
    }
  }
  function open(job,id){
    if(box.open)return
    prepare()
    text("Edition",$("sheetEdition").textContent)
    box.showModal()
    if(job||!book)read({...choice,...job},id??focus)
    else if(tab==="Day"&&run)showCar(play.now())
    else if(tab==="Evidence")records.show(choice,active.result.arm)
  }
  function close(){
    ticket++
    if(book)el("Site").value=book.site
    play.dispose()
    records.clear()
    pending(false)
  }
  function visibility(){
    if(document.hidden)play.stop()
  }
  $("freightButton").onclick=()=>open()
  $("sheetFreight").onclick=()=>{
    // Return from the incoming movement without leaving a hidden modal
    // underneath the desk when the operator closes it.
    $("sheet").close()
    open()
  }
  el("Close").onclick=()=>box.close()
  el("Work").onclick=()=>{
    if(reading||invalid)return
    box.close()
    back(book?choice:null,focus)
  }
  el("Sheet").onclick=()=>{
    if(reading||!run)return
    const {row}=analysis.result.arm
    const incoming=run.cards.get(focus).c.booked[0]
    const index=(control?row.control:row.run).trains[incoming-1].tail
    box.close()
    replay(row,index,focus,control,true)
  }
  el("Open").onclick=()=>el("File").click()
  el("File").onchange=event=>{
    const f=event.target.files[0]
    event.target.value=""
    if(f)read(null,null,f)
  }
  el("Save").onclick=()=>{
    if(reading||!book||invalid||control)return
    const recipe=plan.recipe(book,choice,focus,data.blocks[book.site].sha256)
    download("through-plan-"+edition+"-"+displayName(choice)+"-car"+focus,JSON.stringify(recipe)+"\n")
  }
  box.addEventListener("close",close)
  document.addEventListener("visibilitychange",visibility)
  if(location.hash==="#freight")open()
  return {open,dispose(){
    close()
    play.close()
    document.removeEventListener("visibilitychange",visibility)
  }}
}
