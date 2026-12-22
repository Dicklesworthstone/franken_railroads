// Shared display conventions. Times are absolute milliseconds on day 0.
// Never parse a displayed value back into a decision or a replay position.
import sheet from "./sheet.js"
import spec from "./through_scenarios.js"
import work from "./work_book.js"
export const el=name=>document.getElementById("tf"+name)
export function text(name,value){
  const field=el(name)
  if(field.textContent!==String(value))field.textContent=value
}
export function node(tag,label,style){
  const e=document.createElement(tag)
  if(label!=null)e.textContent=label
  if(style)e.className=style
  return e
}
export function button(label,click,style){
  const b=node("button",label,style)
  b.type="button"
  b.onclick=click
  return b
}
export function press(b,on){
  b.setAttribute("aria-pressed",String(!!on))
}
export function option(name,items){
  el(name).replaceChildren(...items.map(([value,label])=>new Option(label??value,String(value))))
}
export function pair(a,b,style){
  const row=node("div",null,"tfPair")
  row.append(node("span",a),node("strong",b,style))
  return row
}
export function table(names,rows){
  const t=node("table"),header=t.createTHead().insertRow(),body=t.createTBody()
  for(const s of names){
    const th=node("th",s)
    th.scope="col"
    header.append(th)
  }
  for(const values of rows){
    const tr=body.insertRow()
    for(const v of values){
      const cell=tr.insertCell()
      cell.append(v instanceof Element?v:String(v))
    }
  }
  return t
}
export const clock=t=>sheet.clock(BigInt(t))
export const hm=t=>clock(t).slice(0,5)
export function duration(t){
  const n=Math.abs(t),m=Math.floor(n/work.minute),s=n%work.minute/1000
  return [(m?m+" min":""),(s||!m?s+" s":"")].filter(Boolean).join(" ")
}
export function amount(n){
  return n===null?"—":(n<0?"−":"")+"$"+(Math.abs(n)/100).toLocaleString("en-US",
    {minimumFractionDigits:2,maximumFractionDigits:2})
}
export const extra=n=>n===null?"—":(n>0?"+":"")+amount(n)
export const route=ids=>ids.map(spec.title).join(" → ")
export const changes=["Both yards ×2","First trains +12 min","Junction ×2","Late spaces +5"]
export const optionNotes=[
  "Run two teams instead of one at each receiving yard.",
  "Move the first E and W close and departure 12 min later. Keep promises and the Mill timetable fixed.",
  "Run a second team on the transfer to Mill locals.",
  "Add two places to E3, one to W3 and two to M3."
]
export const strategy=mask=>changes.filter((_,i)=>mask&(1<<i)).join(" · ")||"Standard"
export const color=c=>c.arrival===null?"tfBad":c.arrival>c.due?"tfLate":"tfGood"
export const outcome=c=>c.arrival===null?"No arrival":c.arrival>c.due?"Late":"On time"
export const whole=n=>n.toLocaleString("en-US")
export const displayName=c=>[c.site,"s"+c.seed,"m"+c.start,"job"+c.work,"p"+c.mask].join("-")
export async function sha256(bytes){
  const digest=await crypto.subtle.digest("SHA-256",bytes)
  return Array.from(new Uint8Array(digest),v=>v.toString(16).padStart(2,"0")).join("")
}
export function download(name,bytes){
  const a=node("a")
  a.href=URL.createObjectURL(new Blob([bytes],{type:"application/json"}))
  a.download=name+".json"
  a.click()
  setTimeout(()=>URL.revokeObjectURL(a.href),30000)
}
// Exact stdin bytes for one day and exact native stdout (or stderr) hash.
// The stored projection is intentionally insufficient to fake a response.
export function evidence(data){
  let ticket=0,current
  function clear(){
    ticket++
    current=null
    text("Verified","")
    el("Report").value=""
  }
  el("Source").onclick=async()=>{
    if(!current)return
    const {arm,name,job}=current,id=ticket
    try{
      const bytes=new TextEncoder().encode(JSON.stringify(
        spec.scenario(arm.row.control,job,arm.entry.mask))+"\n")
      work.expect(await sha256(bytes)===arm.entry.input,"The generated scenario differs from the recorded input.")
      if(id===ticket)download(name,bytes)
    }catch(e){
      if(id===ticket)text("Verified","Download refused. "+e.message)
    }
  }
  el("Verify").onclick=()=>el("Report").click()
  el("Report").onchange=async event=>{
    const f=event.target.files[0]
    event.target.value=""
    if(!f||!current)return
    const id=++ticket,{entry}=current.arm
    text("Verified","Reading saved bytes…")
    try{
      work.expect(f.size>0&&f.size<=8*1024*1024,"Expected an uncompressed file up to 8 MiB.")
      const sha=await sha256(await f.arrayBuffer())
      if(id!==ticket)return
      const ok=sha===(entry.error??entry.output)
      el("Verified").className=ok?"tfGood":"tfBad"
      text("Verified",ok?(entry.error?"Refusal":"Report")+" matches the recorded SHA-256 for this exact day.":
        "Different bytes. This file does not verify the selected day.")
    }catch(e){
      if(id===ticket)text("Verified","Could not verify. "+e.message)
    }
  }
  function show(choice,arm){
    clear()
    const {entry:e}=arm,block=data.blocks[choice.site],s=data.stats
    const name="shortline-"+(e.start===null?"control-s"+e.seed+"-p"+e.mask:displayName(choice))
    // Site is the containing block's key, not repeated in each row.
    const job=e.start===null?null:{site:choice.site,start:e.start,work:e.work}
    current={arm,name,job}
    text("Case",name)
    text("Verify",e.refusal?"Check refusal stderr":"Check native report")
    text("Command","target/debug/xtask run-freight --scenario "+name+".json --until-ms "+
      data.untilMs+(e.refusal?" 2> "+name+".stderr":" > "+name+".report.json"))
    text("Coverage",whole(s.attempts-s.controls)+" protected cases and "+s.controls+
      " no-work controls. "+whole(s.completed)+" completed and "+s.refusals+
      " refused. "+whole(s.repeated)+" independently rerun with the same binary. "+
      whole(s.handled)+" car handling jobs. "+whole(s.arrived)+" customer arrivals and "+
      whole(s.overdue)+" cars still overdue at "+hm(spec.horizon)+" across completed runs.")
    const labels=[["Runner SHA-256",data.xtaskSha256],["Scenario source SHA-256",data.scenarios],
      ["Decoded site SHA-256",block.sha256],["Incoming grid SHA-256",block.work],
      ["Incoming minute grid SHA-256",block.minutes],["Incoming sheet input",e.sheet],
      ["Scenario JSON SHA-256",e.input]]
    if(e.refusal)labels.push(["Refusal stderr SHA-256",e.error])
    else labels.push(["Native report SHA-256",e.output],["Native input digest",e.source],
      ["Onward movement trace",e.movement],["Checkpoint",e.checkpoint])
    text("Hashes",labels.map(([k,v])=>k+"\n"+v).join("\n\n"))
  }
  return {show,clear}
}
