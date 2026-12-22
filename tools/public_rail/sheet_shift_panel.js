import journal from "./sheet_shift.js"
import sheet from "./sheet.js"
import {money,stages} from "./sheet_labor_panel.js"

const {clock}=sheet
const number=n=>n.toLocaleString("en-US")
const parts=[
  ["other_mandatory_service","Prep & wait","#c5b7ff"],
  ["rolling","Head in motion","#82e6cd"],
  ["waiting","Between sections","#f0bd68"],
  ["tail","Final rear","#8fb8ff"],
  ["securement","Securement","#e69a79"],
  ["administrative_handover","Handover","#92ce9a"]
]
const missing={unseen:"No activity yet",pending:"Awaiting release",open:"Activity open",
  unpriced:"No rate card",missing_rate:"No employee rate",missing_activity_rate:"No activity rate",
  overflow:"Outside ledger range"}

export function shiftPanel($,{node,duration,seek,stop}){
  const el=k=>$("shift"+k),put=(k,s)=>{el(k).textContent=s}
  const person=el("Person"),kind=el("Kind"),body=el("Parts")
  let plan,view,last
  const bars=[]
  for(const [name,label,color] of parts){
    const row=node("tr",""),title=node("th",label)
    title.scope="row"
    const cells=[0,1].map(()=>{
      const cell=node("td",""),value=node("span",""),track=node("div",""),bar=node("i","")
      bar.style.backgroundColor=color
      track.append(bar)
      cell.append(value,track)
      return {cell,value,bar}
    })
    row.append(title,...cells.map(c=>c.cell))
    body.append(row)
    bars.push({name,cells})
  }

  function prepare(next){
    view=last=null
    plan=next
    const previous=person.value
    person.replaceChildren()
    if(!next.model.duties)return
    for(const [i,t] of next.trains.entries()){
      for(const [role,title] of [["engineer","Engineer"],["conductor","Conductor"]]){
        person.append(new Option(t.r.dir+" · "+title+" "+t.r.crew[role],String(i*2+(role==="conductor"?1:0))))
      }
    }
    person.value=previous||"2"
  }

  function showKey(id,label,key){
    const b=el(id)
    b.hidden=!key
    b.textContent=key?label+" #"+key+" · "+clock(plan.model.events[key-1].t):""
    b.onclick=key?()=>seek(key):null
    b.setAttribute("aria-pressed",String(view.frame.index===key))
  }

  function post(s,employee){
    const rate=plan.model.duties.rates.get(employee.id)
    const c=journal.component(s,employee,rate,kind.value)
    showKey("From","Began",c.row?.opened)
    showKey("To","Closed",c.row?.closed)
    showKey("Earned","Released",s.duty.release)
    const missingRow=!s.duty.report?"Awaiting report":c.state==="unseen"&&s.duty.release?
      "No such activity":missing[c.state]
    put("Amount",c.cents===null?missingRow:money(c.cents))
    put("Basis",rate?rate.id+" v"+rate.version+" · "+rate.rounding.replace("_"," "):
      plan.model.source.crew_pay?"No employee rate":"Unpriced run")
    let detail
    if(c.cents===null){
      detail=!s.duty.report?"This person has no committed report.":
        c.state==="unseen"?"This activity has no recorded opening event.":
        !s.duty.release?"An interval can close before any price posts. Only the crew release can supply an amount.":
        c.state==="unpriced"?"The release has no pay terms. This is an unpriced run.":
          "The ledger recorded a pricing gap. This component cannot supply a complete cost."
    }else if(c.start!==undefined){
      detail=number(c.start)+" cents once for this assignment, earned at release."
    }else{
      const rule=c.rounding==="half_even"?"nearest cent, ties to even":c.rounding==="ceiling"?"round up":"round down"
      const tie=c.rounding==="half_even"&&c.remaining*2n===c.denominator?" · exact half-cent tie":""
      detail=number(c.row.ms)+" ms × "+number(c.hourly)+" cents/h ÷ "+number(c.denominator)+" ms/h\n"+
        number(c.whole)+" whole cents + "+number(c.remaining)+"/"+number(c.denominator)+" of a cent\n"+
        rule+tie+" → "+number(c.cents)+" cents"
    }
    if(c.state==="zero")detail+=" · Zero verified from the rate. No charge line."
    put("Math",detail)
    put("PayNote",employee.cost!==null?"All components · "+money(employee.cost)+" for this person":
      employee.gaps?money(employee.known)+" known · "+employee.gaps+" incomplete":s.duty.release?"No cost supplied":"No amount posted yet")
  }

  function paint(next){
    view=next
    const shifts=[0,1].map(j=>journal.shift(plan,view,j))
    const selected=Number(person.value),train=Math.floor(selected/2)
    const limit=shifts.reduce((n,s)=>s.elapsed>n?s.elapsed:n,1n)
    for(const [j,s] of shifts.entries()){
      const {dir,open,report}=s.duty
      put(dir,!report?"Not reported":duration(s.elapsed))
      put(dir+"State",!report?"Assigned":open?stages[open.activity]+" open · "+duration(s.open):
        "Released · "+clock(s.release))
      put(dir+"Running",duration(s.running))
      for(const {name,cells} of bars){
        const ms=s.parts[name],{bar,value}=cells[j]
        value.textContent=duration(ms)
        bar.style.width=Number(ms*1000000n/limit)/10000+"%"
      }
    }
    const s=shifts[train]
    const longest=s.stopped.reduce((a,b)=>a&&a.ms>=b.ms?a:b,null)
    el("Stop").hidden=!longest
    if(longest){
      put("At",s.duty.dir+" · longest boundary wait so far · section "+longest.unit+" · "+duration(longest.ms)+
        (longest.end?"":" · still waiting"))
      showKey("Out","Head out",longest.start)
      showKey("In","Next entry",longest.end)
    }
    const key=view.frame.index+"-"+selected+"-"+kind.value
    if(last!==key){
      last=key
      post(s,s.duty.people[selected%2])
    }
  }
  person.onchange=kind.onchange=()=>{stop();if(view)paint(view)}
  return {prepare,paint}
}
