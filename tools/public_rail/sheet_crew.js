// BDX-0104. A sheet is an observation of the Rust run. Check the posted
// amounts against its pinned terms, then expose only amounts in the file.
const service=["other_mandatory_service","operating","securement","administrative_handover"]
const activities=new Set([...service,"yard_or_local_work","deadhead_to_assignment","carrier_contact",
  "awaiting_relief","awaiting_transport","deadhead_toward_release","awaiting_accommodation","interim_release","rest"])
const hour=3600000n,maxCharge=(1n<<63n)-1n
// frr_core::key::EntityKey reserves the byte between kind and serial.
const maxEmployee=(1n<<48n)-1n
const pair=r=>[r.crew.engineer,r.crew.conductor]

function hourly(ms,rate,rounding){
  const num=ms*BigInt(rate),q=num/hour,left=num%hour
  if(rounding==="ceiling"&&left>0n)return q+1n
  if(rounding==="half_even"&&(left*2n>hour||left*2n===hour&&q%2n===1n))return q+1n
  return q
}

function verifyDuties(s,trains,events,{check,shape,list,count,wide,matches,digest}){
  check(matches(digest,s.crew_card_digest),"Missing crew card digest")
  const employees=new Set(),active=new Set(),rates=new Map(),identities=new Map()
  for(const r of trains.values()){
    check(r.crew&&r.crew.assignment===(r.dir==="East"?1:2)&&
      count(r.crew.assignment_version)===s.trains[0].crew.assignment_version,"Wrong crew assignment")
    for(const id of pair(r)){
      wide(id,0n,maxEmployee)
      employees.add(id)
    }
    r.duty={steps:[],checks:[],switches:0}
  }
  if(s.crew_pay!==null){
    shape(s.crew_pay,"digest rates")
    check(matches(digest,s.crew_pay.digest),"Missing rate digest")
    for(const rate of list(s.crew_pay.rates,4)){
      shape(rate,"employee id version start_cents rounding cents_per_hour")
      const {employee,id,version,rounding,cents_per_hour:terms}=rate
      check(employees.has(employee)&&!rates.has(employee),"Unexpected or duplicate crew rate")
      check(typeof id==="string"&&id&&id.trim()===id&&!/[\u0000-\u001f\u007f-\u009f]/.test(id)&&
        ["floor","ceiling","half_even"].includes(rounding),"Invalid rate identity or rounding")
      count(version,1)
      wide(rate.start_cents)
      check(terms&&typeof terms==="object"&&!Array.isArray(terms),"Invalid activity rates")
      for(const [name,n] of Object.entries(terms)){
        check(activities.has(name),"Unknown crew activity")
        wide(n)
      }
      const pin=JSON.stringify([id,version])
      const value=JSON.stringify([rate.start_cents,rounding,Object.keys(terms).sort().map(k=>[k,terms[k]])])
      check(!identities.has(pin)||identities.get(pin)===value,"Conflicting rate identity")
      identities.set(pin,value)
      rates.set(employee,rate)
    }
  }

  function release(item,employee,steps,end){
    shape(item,"employee components known_component_cents cost_cents")
    const {components}=item,rate=rates.get(employee)
    check(item.employee===employee&&components&&typeof components==="object"&&!Array.isArray(components),"Wrong employee or components")
    const expected=new Map()
    function checkAmount(kind,cents){
      if(cents>maxCharge)expected.set(kind,"overflow")
      else if(cents>0n)expected.set(kind,String(cents))
    }
    if(!rate)expected.set("duty","missing_rate")
    else {
      checkAmount("start",BigInt(rate.start_cents))
      for(const [i,e] of steps.entries()){
        const stage=e.action.stage,kind="activity:"+stage
        const cents=rate.cents_per_hour[stage]
        if(cents===undefined)expected.set(kind,"missing_activity_rate")
        else checkAmount(kind,hourly((steps[i+1]??end).t-e.t,cents,rate.rounding))
      }
    }
    check(Object.keys(components).length===expected.size,"Extra or missing crew component")
    let known=0n,gaps=0
    for(const [kind,value] of expected){
      check(components[kind]===value,"Crew component disagrees with release or rates")
      if(/^\d/.test(value))known+=BigInt(components[kind])
      else gaps++
    }
    check(item.known_component_cents===String(known)&&item.cost_cents===(gaps?null:String(known)),
      "Invalid crew amount or incomplete pricing")
  }

  let auditsPerPair
  for(const e of events){
    const a=e.action,r=trains.get(a.train)
    if(a.kind==="switch"){
      const n=3*r.route.length+r.duty.switches++
      check(e.key.oseq===String(n),"Wrong switch sequence")
    }
    if(a.kind!=="crew")continue
    shape(a,"kind train stage pay checks")
    check(r&&e.key.target===r.train,"Crew key names the wrong train")
    shape(a.checks,"count with_violation incomplete")
    const n=count(a.checks.count,2)
    auditsPerPair??=n
    check(n===auditsPerPair&&n%2===0,"Mismatched crew checks")
    count(a.checks.with_violation,0,n)
    count(a.checks.incomplete,0,n)
    const {steps,checks}=r.duty,prev=steps.at(-1),was=prev?.action.stage,stage=a.stage
    check(was!=="released"&&(!prev||e.t>prev.t),"Crew transition after release or empty interval")
    checks.push(e)
    list(a.pay,2)
    check(!a.pay.length||stage==="released"&&s.crew_pay,"Price before release or without rates")
    if(stage==="audit"){
      check(prev&&a.checks.with_violation&&e.t>prev.t,"Invalid open activity audit")
      continue
    }
    if(!prev)for(const id of pair(r)){
      check(!active.has(id),"Employee already on duty")
      active.add(id)
    }
    if(stage===service[0]){
      check(!prev&&(!r.spans.length||e.i<r.spans[0].enter),"Late or repeated preparation")
    }else if(stage==="operating"){
      const enter=events[r.spans[0]?.enter-1]
      check((!prev||was===service[0])&&enter&&enter.i<e.i&&enter.t===e.t,"Operating without first entry")
    }else if(stage==="securement"){
      const clear=events[r.spans[r.route.length-1]?.clear-1]
      check(was==="operating"&&clear&&clear.i<e.i&&clear.t===e.t,"Securement without final rear clearance")
    }else if(stage==="administrative_handover"){
      check(was==="securement","Handover before securement")
    }else {
      check(stage==="released"&&(was==="securement"||was==="administrative_handover"),"Unexpected crew transition or early release")
      check(a.pay.length===(s.crew_pay?2:0),"Missing employee pricing at release")
      for(const [j,id] of pair(r).entries()){
        active.delete(id)
        if(s.crew_pay)release(a.pay[j],id,steps,e)
      }
    }
    steps.push(e)
  }

  // Events of one phase can share a tick. Between the head entry or tail
  // clearance and its Crew key it is correct to retain the old open state.
  let pending=0
  const frontier=events.at(-1)
  for(const r of trains.values()){
    const {steps,checks,switches}=r.duty
    const first=r.spans[0],last=r.spans[r.route.length-1]
    const next=steps.at(-1)?.action.stage
    const min=next==="released"?0:next==="securement"||next==="administrative_handover"?1:next==="operating"?2:3
    pending+=min
    const due=last?.clear&&next==="operating"?last.clear:first&&min===3?first.enter:null
    if(due)check(frontier.t===events[due-1].t&&(frontier.key.phase<6||
      frontier.key.phase===6&&frontier.key.target<r.train),"Passed an uncommitted crew transition")
    // Switches are enqueued after route steps but before crew work. Even a
    // pre-departure prefix may already contain reports that follow their IDs.
    const base=3*r.route.length
    const origin=steps.length?Number(wide(steps[0].key.oseq,BigInt(base),BigInt(base+20000))):base+switches
    check(origin>=base+switches&&(!first||origin===base+switches),"Inconsistent number of switching events")
    pending+=origin-base-switches
    steps.forEach((e,i)=>check(e.key.oseq===String(origin+i),"Invalid crew event sequence"))
    // The kernel queues all fixed transitions before it schedules the first
    // alarm. Only handover may still be optional after an activity has opened.
    // Another alarm for this pair can be scheduled only after the first fires.
    const alarms=checks.filter(e=>e.action.stage==="audit")
    if(alarms.length){
      const lower=origin+steps.length+min
      const upper=["released","administrative_handover"].includes(next)?lower:lower+1
      const start=Number(wide(alarms[0].key.oseq,BigInt(lower),BigInt(upper)))
      pending+=start-lower
      for(const [i,e] of alarms.entries()){
        check(e.key.oseq===String(start+i)&&(!i||alarms[i-1].t<e.t)&&
          !steps.some(step=>step.t===e.t),"Invalid crew audit sequence")
      }
    }
  }
  return {pending,rates}
}

function crewAt(sheet,index){
  const total={closed:0n,reported:0,released:0,open:0,known:0n,gaps:0,cost:null,priced:!!sheet.source.crew_pay}
  const trains=[...sheet.trains.values()].map(r=>{
    const steps=r.duty.steps.filter(e=>e.i<=index)
    const last=steps.at(-1),released=last?.action.stage==="released"
    const closed=steps.slice(0,-1).map((e,i)=>({
      activity:e.action.stage,from:e.t,to:steps[i+1].t,ms:steps[i+1].t-e.t,opened:e.i,closed:steps[i+1].i
    }))
    const time=closed.reduce((n,item)=>n+item.ms,0n)
    const open=last&&!released?{activity:last.action.stage,from:last.t,opened:last.i}:null
    const checks={count:0,with_violation:0,incomplete:0}
    for(const e of r.duty.checks){
      if(e.i>index)break
      for(const k of Object.keys(checks))checks[k]+=e.action.checks[k]
    }
    const people=pair(r).map((id,j)=>{
      const pay=released?last.action.pay[j]:null
      const gaps=pay?Object.values(pay.components).filter(s=>!/^\d/.test(s)).length:0
      const known=pay?BigInt(pay.known_component_cents):null
      const cost=pay?.cost_cents!=null?BigInt(pay.cost_cents):null
      total.known+=known??0n
      total.gaps+=gaps
      return {id,known,cost,gaps,pay:pay??null}
    })
    total.closed+=2n*time
    if(last)total.reported+=2
    if(released)total.released+=2
    if(open)total.open+=2
    const cost=people.every(p=>p.cost!==null)?people[0].cost+people[1].cost:null
    return {dir:r.dir,closed,time,open,checks,people,cost,report:steps[0]?.i??null,release:released?last.i:null}
  })
  if(total.priced&&total.released===4&&!total.gaps)total.cost=total.known
  return {trains,total}
}

module.exports={verifyDuties,crewAt}
