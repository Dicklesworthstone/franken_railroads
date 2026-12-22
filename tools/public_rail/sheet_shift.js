// Break a committed crew journal down by what the train was doing. All
// boundaries below come from the active export up to the selected key.
// Elapsed time inside an open interval is not closed time or a new charge.
function shift(plan,view,j){
  if(!view.frame.crew)return null
  const {events}=plan.model
  const duty=view.frame.crew.trains[j],position=view.trains[j]
  const time=i=>events[i-1].t
  const open=duty.open?view.t-duty.open.from:0n
  const stages=[...duty.closed]
  if(duty.open)stages.push({...duty.open,closed:null,to:null,ms:open})
  const amount=stage=>stages.find(s=>s.activity===stage)?.ms??0n
  const running=amount("operating")
  const {rolling,waiting}=position
  // Count only the last head exit through the final clearance. Earlier
  // rear holds overlap the next traversal and must not be counted twice.
  const last=plan.trains[j].route.at(-1).span
  let tail=0n
  if(last?.exit<=view.frame.index){
    const end=last.clear<=view.frame.index?time(last.clear):view.t
    tail=end-time(last.exit)
  }
  const stopped=[]
  let prior
  for(const {span} of plan.trains[j].route){
    if(!span||span.enter>view.frame.index)break
    if(prior){
      const ms=time(span.enter)-time(prior.exit)
      if(ms)stopped.push({unit:prior.unit,start:prior.exit,end:span.enter,ms})
    }
    prior=span
  }
  if(position.halt)stopped.push({unit:prior.unit,start:prior.exit,end:null,ms:position.halt})
  const parts={other_mandatory_service:amount("other_mandatory_service"),rolling,waiting,tail,
    securement:amount("securement"),administrative_handover:amount("administrative_handover")}
  const elapsed=duty.time+open
  const start=duty.report?time(duty.report):null
  const release=duty.release?time(duty.release):null
  if(running!==rolling+waiting+tail||waiting!==stopped.reduce((n,row)=>n+row.ms,0n)||
    Object.values(parts).reduce((n,ms)=>n+ms,0n)!==elapsed||
    start!==null&&(release??view.t)-start!==elapsed)throw Error("Movement and crew clocks disagree")
  return {duty,parts,start,release,elapsed,open,stages,stopped,running}
}

// Read an amount only after release. For an hourly charge, expose the
// integer division behind the posted cents, without substituting a price.
function component(shift,employee,rate,kind){
  const row=shift.stages.find(s=>s.activity===kind)
  const fee=kind==="start"
  const key=fee?"start":"activity:"+kind
  const name=fee?"start":kind
  const paid=employee.pay
  const amount={kind:name,row:row??null,cents:null}
  if(!fee&&!row)return {...amount,state:"unseen"}
  if(!shift.duty.release)return {...amount,state:row&&!row.closed?"open":"pending"}
  if(!paid)return {...amount,state:"unpriced"}
  const token=paid.components.duty??paid.components[key]
  if(token!==undefined&&!/^\d+$/.test(token))return {...amount,state:token}
  // The exporter elides zero amounts. The sheet reader has already
  // checked every absent component against the rate and duration.
  const cents=BigInt(token??"0")
  const visible={...amount,state:token===undefined?"zero":"posted",cents}
  if(fee)return {...visible,start:BigInt(rate.start_cents)}
  const hourly=BigInt(rate.cents_per_hour[kind]),num=row.ms*hourly
  const denominator=3600000n
  return {...visible,hourly,num,denominator,whole:num/denominator,remaining:num%denominator,rounding:rate.rounding}
}
module.exports={shift,component}
