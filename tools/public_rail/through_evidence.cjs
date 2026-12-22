// Only this module reads complete run-freight reports. Check the joins
// against independent inputs before projecting the events used by the UI.
const {isDeepStrictEqual:equal}=require("node:util")
const {expect,minute,hour}=require("./work_book.js")
const {zero,horizon,engine,services,cars,tick}=require("./through_scenarios.js")
const {digest}=require("./work_windows.cjs")

const refusers=new Map([
  ["run-freight: onward continuation changed an earlier boarding outcome\n","boarding"]
])
const hex=(kind,n)=>kind.toString(16).padStart(2,"0")+n.toString(16).padStart(14,"0")
const sorted=ids=>ids.map(Number).sort((a,b)=>a-b)
const pos=(list,id)=>list.find(row=>Number(row.train)===id)
const car=(list,id)=>list.find(row=>Number(row.car)===id)
const count=(obj,k)=>{obj[k]=(obj[k]??0)+1}
function key(k,kind,id,phase,time,round=0){
  expect(k?.origin===hex(kind,id)&&k.target===k.origin&&k.phase===phase&&k.t===time&&
    k.round===round&&Number.isSafeInteger(k.oseq)&&k.oseq>=0,"Wrong event key")
  return k.oseq
}
function trace(d){
  expect(typeof d==="string"&&/^[0-9a-f]{64}$/.test(d),"Missing native digest")
  return d
}

function protection(report,input){
  const {physical,onward}=report
  expect(equal(physical.maintenance,onward.maintenance),"Maintenance changed between stages")
  const plan=input.physical.possessions?.[0]
  if(!plan){
    expect(!physical.maintenance,"Control contains track protection")
    return
  }
  const {window,tracks}=plan,from=window.start,clear=from+minute+plan.work_ms
  const stages=[["proposed",from],["granted",from],["work_started",from+minute],
    ["work_completed",clear],["released",clear+minute]]
  if(clear+minute>window.end)stages.splice(3,0,["overrun",window.end])
  const {events}=physical.maintenance
  expect(events.length===stages.length,"Missing protection event")
  for(const [i,e] of events.entries()){
    const [stage,t]=stages[i]
    expect(e.id===17&&e.stage===stage&&equal(e.window,window)&&e.committed_by.t===t&&
      e.release_at_ms===clear+minute&&e.grant_at_ms===from&&e.work_start_ms===from+minute&&
      e.work_complete_ms===clear&&
      (tracks==="all"?e.units.length===12:equal(e.units,tracks)),"Different protection or stage")
  }
}
function duties(crews,trains){
  expect(crews.actual_duties.length===22&&crews.actual_duty_audits.length===22&&
    crews.committed_duty_audits.length>=22,"Incomplete crew records")
  for(const audit of [...crews.committed_duty_audits,...crews.actual_duty_audits]){
    expect(audit.report.employee===audit.employee&&!audit.report.incomplete_history.length&&
      !audit.report.violations.length&&equal(audit.report.start,{Ok:null}),"Unresolved crew audit")
  }
  const seen=new Set()
  for(const j of crews.actual_duties){
    const t=trains.find(t=>hex(2,t.id)===j.train),crew=t?.people.find(id=>hex(8,id)===j.employee)
    const audit=crews.actual_duty_audits.find(a=>a.employee===j.employee&&a.train===j.train)
    expect(crew&&!seen.has(crew)&&!j.open&&j.closed.length===4&&audit?.report.through===t.release&&
      j.released_by.t===t.release&&j.reported_by.t===t.report,"Incorrect crew release")
    seen.add(crew)
    const times=[t.report,t.go,t.tail,t.tail+10*minute,t.release]
    const kinds=["other_mandatory_service","operating","securement","administrative_handover"]
    for(const [i,item] of j.closed.entries()){
      const {record,opened_by,closed_by}=item
      expect(record.activity===kinds[i]&&opened_by.t===record.from&&closed_by.t===record.to&&
        record.from===times[i]&&record.to===times[i+1]&&
        equal(opened_by,i?j.closed[i-1].closed_by:j.reported_by),"Gapped or mismatched work interval")
    }
    expect(equal(j.closed.at(-1).closed_by,j.released_by),"Crew release key differs from duty")
  }
}
// Fuel is metered over head movements. Reconcile the fractional carry over
// locomotives, including the two which turn onto the first outgoing trains.
function meter(report,input){
  const {onward:o,fuel}=report
  expect(equal(o.fuel,fuel)&&!fuel.pending&&!fuel.pads.length&&fuel.tanks.length===9,"Incomplete fuel view")
  const stock=new Map(input.physical.fuel.tanks.map(t=>[t.locomotive,
    {ml:t.opening_ml,carry:0,until:0}]))
  let total=0
  for(const e of fuel.events){
    const s=stock.get(Number(e.locomotive)),n=Number(e.millilitres)
    const work=s.carry+(e.to_ms-e.from_ms)*300001
    expect(e.kind==="consumed"&&e.notch===8&&e.ml_per_hour==="300001"&&
      e.rate_id===input.physical.fuel.rates.id&&e.committed_by.t===e.to_ms&&
      s.until<=e.from_ms&&s.ml>=n&&e.to_ms>e.from_ms&&Math.floor(work/hour)===n,
      "Broken fuel interval, tank or fractional carry")
    s.carry=work%hour
    s.ml-=n
    s.until=e.to_ms
    total+=n
  }
  for(const row of fuel.tanks){
    const id=Number(row.locomotive),s=stock.get(id)
    expect(s&&s.ml===Number(row.millilitres)&&s.carry===Number(row.remainder)&&
      row.remainder_denominator===hour,"Unbalanced tank")
    stock.delete(id)
  }
  expect(!stock.size&&Number(fuel.consumed_ml)===total,"Unbalanced fuel total")
  return total
}
function trainsOf(report,services,incoming){
  const {onward:o}=report
  const {coverage}=o.crews
  expect(coverage.length===11&&o.power.fleet.length===9&&o.equipment.trains.length===11&&
    o.operating.length===9&&o.dispatch.length===9,"Incomplete native fleet")
  const movements=services.map(({train:id,depart})=>{
    const c=pos(coverage,id),stock=pos(o.equipment.trains,id),dispatch=pos(o.dispatch,id)
    const {operate_from_ms:go,operate_until_ms:tail,actual_report_ms:report,release_ms:release}=c
    expect(c.status==="released"&&c.operating_carrier===1&&c.requested_departure_ms===depart&&
      c.called_ms===report-hour&&c.report_ms===report&&report===depart-15*minute&&
      c.report_event.t===report&&c.release_event.t===release&&c.departure_event.t===go&&
      release===tail+15*minute&&release-report<=8*hour,"Unexpected crew times")
    key(c.departure_event,2,id,3,go)
    const tailSeq=key(c.clearance_event,2,id,2,tail)
    if(id>2){
      const operating=pos(o.operating,id)
      expect(dispatch?.status==="departed"&&dispatch.kind==="freight"&&
        equal(c.departure_event,dispatch.departure_event)&&equal(c.departure_event,operating.departure_event)&&
        operating.right_kind==="owner"&&operating.commercial_carrier===1&&operating.operating_carrier===1&&
        ["power_wait_ms","crew_wait_ms","traffic_wait_ms","requested_departure_ms"].every(k=>c[k]===dispatch[k]),
        "Dispatch and executed departure disagree")
      const manifest=o.car_departures.filter(a=>Number(a.train)===id)
      expect(equal(sorted(manifest.map(m=>m.car)),sorted(stock.cars))&&
        manifest.every(m=>equal(m.committed_by,c.departure_event)),"Car missing from physical departure")
    }
    const spans=o.fuel.events.filter(e=>Number(e.train)===id)
    expect(stock.entered_spans===spans.length&&stock.entries.length===spans.length&&
      stock.locomotive_ids.join()===String(engine(id))&&stock.consist_revision===1,
      "Missing equipment, power or metering")
    const path=spans.map((e,i)=>{
      const entry=stock.entries[i]
      expect(entry.step===i&&entry.rating_revision===1&&entry.restriction_revision===1&&
        Number(e.locomotive)===engine(id)&&(i?e.from_ms>=spans[i-1].to_ms:e.from_ms===go)&&
        key(entry.committed_by,2,id,3,e.from_ms)===3*i&&
        key(e.committed_by,2,id,3,e.to_ms)===3*i+1,"Span, engine or fuel entry differs")
      return [e.unit,e.from_ms,e.to_ms,Number(e.millilitres)]
    })
    if(id<=2){
      const here=incoming.trains[id-1],base=incoming.model.trains.get(here.id)
      expect(go===here.entryMs+zero&&tail===here.tailMs+zero&&release===here.releaseMs+zero&&
        equal(stock.cars.map(Number),here.cars.map(k=>k.id))&&here.engine===String(engine(id))&&
        base.spans.length===path.length&&base.spans.every((s,i)=>s.unit===path[i][0]&&
          Number(incoming.model.events[s.enter-1].t)+zero===path[i][1]&&
          Number(incoming.model.events[s.exit-1].t)+zero===path[i][2]),
        "Incoming clock, cars, engine or route differ from the native train sheet")
    }
    return {id,people:[Number(c.engineer),Number(c.conductor)],report,go,tail,tailSeq,release,
      power:Number(c.power_wait_ms),crew:Number(c.crew_wait_ms),traffic:Number(c.traffic_wait_ms),
      speed:stock.speed_mm_s,consist:stock.cars.map(Number),path}
  })
  const seen=new Set()
  for(const unit of o.power.fleet){
    const id=Number(unit.locomotive),t=movements.find(t=>t.id===Number(unit.last_train))
    expect(!seen.has(id)&&t&&id===engine(t.id)&&unit.status==="available"&&unit.serviceable&&
      unit.available_ms===t.tail+10*minute,"Power turnaround or location changed")
    seen.add(id)
  }
  duties(o.crews,movements)
  return movements
}
function routeOf(trip,service,demand){
  expect(trip.car===String(demand.release.car)&&trip.shipment===String(demand.release.shipment)&&
    trip.promise===String(demand.release.promise)&&trip.promised_delivery_ms===demand.promised_delivery_ms&&
    trip.planned_delivery_ms===trip.legs.at(-1).arrive_ms,"Promise or planned arrival changed")
  return trip.legs.map(l=>{
    const t=service.find(s=>s.name===l.name)
    expect(t&&t.symbol===l.run.symbol&&t.from===l.from&&t.to===l.to&&t.cut===l.cutoff_ms&&
      t.depart===l.depart_ms&&t.arrive===l.arrive_ms&&l.carrier===1&&l.run.service_day===0&&
      l.run.section===1&&l.block===t.symbol+30,"Mismatched booked train")
    return t.train
  })
}
function carOf(report,input,service,trains,incoming,id){
  const {physical:p,onward:o,events}=report
  const c=String(id),rows=list=>list.filter(r=>r.car===c)
  const arrival=car(p.car_arrivals,id),end=car(report.terminal_service.cars,id)
  const actual=car(o.destination_arrivals,id)
  const orig=car(events[0].bookings,id),demand=input.batches[0].requests.find(r=>r.release.car===id)
  expect(orig.status==="booked"&&orig.trip.revision===0&&orig.trip.built_at_ms===events[0].at_ms&&
    end.released_ms===events[0].at_ms&&end.promise===orig.trip.promise&&end.shipment===orig.trip.shipment&&
    end.destination_yard===demand.release.destination&&end.promised_delivery_ms===demand.promised_delivery_ms&&
    end.original_planned_delivery_ms===orig.trip.planned_delivery_ms,"Missing initial booking or changed demand")
  const booked=routeOf(orig.trip,service,demand),first=trains[booked[0]-1]
  expect(arrival.train===String(first.id)&&arrival.terminal_anchor===
    incoming.model.trains.get(incoming.trains[first.id-1].id).endpoints.at(-1)&&
    arrival.committed_by.oseq===first.tailSeq,"Arrival at a different terminal or on a different train")
  key(arrival.committed_by,2,first.id,2,first.tail)
  const close=car(report.boarding_outcomes,id),ready=car(report.committed_readiness,id)
  const target=parseInt(ready.event.origin.slice(2),16)
  const initial=service[booked[1]-1]
  const closeSeq=key(close.close_event,1,target,5,initial.cut)
  const readySeq=key(ready.event,1,target,5,ready.event.t,1)
  const eligible=ready.event.t<initial.cut
  expect(initial.symbol===close.run.symbol&&equal(close.run,ready.run)&&
    close.status===(eligible?"eligible":"missed")&&equal(close.ready_event,eligible?ready.event:null),
    "Initial readiness was backdated or mislabeled")

  const attempts=[],revisions=rows(events),reports=rows(report.delivered_reports)
  const jobs=[...rows(p.terminal_completions),...rows(o.terminal_completions)]
  const history=rows(report.history)
  const carried=[first.id]
  let route=booked,active=orig.trip,leg=1,misses=0
  const executions=rows(o.executions).sort((a,b)=>a.revision-b.revision||a.leg-b.leg)
  for(const e of executions){
    const train=Number(e.train),t=trains[train-1],inbound=carried.at(-1)
    const done=pos(jobs,inbound)
    expect(e.leg===leg&&train===route[leg]&&e.activated_ms===active.built_at_ms&&
      e.revision===active.revision&&e.itinerary_digest===active.itinerary_digest&&
      service[train-1].symbol===e.run.symbol&&done,"Execution does not follow the active booking")
    const a={train,revision:e.revision,leg,miss:null}
    attempts.push(a)
    if(e.made_connection){
      expect(e.status==="arrived"&&t.consist.includes(id)&&
        key(e.departure_event,2,train,3,t.go)===0&&key(e.arrival_event,2,train,2,t.tail)===t.tailSeq,
        "A booking was counted as carriage")
      leg++
      carried.push(train)
      continue
    }
    expect(e.status==="missed"&&e.arrival_event===null&&e.departure_event===null&&!t.consist.includes(id),
      "Missed car shown as aboard")
    const r=reports[misses],d=revisions[misses++]
    expect(r&&d&&r.id===d.report_id&&d.kind==="miss_report"&&!d.repeated&&
      r.location===service[inbound-1].to&&r.arrived_ms===trains[inbound-1].tail&&r.missed_leg===leg&&
      r.ready_ms>=done.finished_by.t&&r.observed_ms===Math.max(r.ready_ms,service[train-1].cut)&&
      r.delivered_ms===r.observed_ms+8*minute&&r.delivered_ms===d.at_ms,"Incorrect report, clock or delivery")
    const miss={ready:r.ready_ms,at:d.at_ms,order:events.indexOf(d),replace:null,blocked:null}
    a.miss=miss
    if(d.status==="replaced"){
      expect(d.previous_itinerary_digest===active.itinerary_digest&&equal(history[active.revision],active)&&
        d.trip.revision===active.revision+1&&d.trip.built_at_ms===d.at_ms,"Unauthenticated revision")
      active=d.trip
      route=routeOf(active,service,demand)
      miss.replace=route
      leg=0
    }else{
      expect(d.status==="unchanged"&&d.active_itinerary_digest===active.itinerary_digest,
        "Unexpected revision when a booking fails")
      if(d.reason.status==="no_itinerary"){
        const gap=d.reason.first_gap
        expect(!d.reason.reachable_movements&&gap.reason==="missed_boarding"&&
          gap.run.symbol===e.run.symbol&&gap.cutoff_ms===service[train-1].cut&&
          gap.cutoff_ms<d.at_ms,"Unexpected itinerary gap")
        miss.blocked={train,owners:[]}
        continue
      }
      expect(d.reason.status==="capacity_exhausted"&&d.reservation_owners.length,
        "Unrecognized non-replacement")
      const full=service.find(s=>s.name===d.reason.full_section.service)
      expect(full&&full.symbol===d.reason.full_section.run.symbol&&
        d.reservation_owners.length===full.slots,"Unexplained lack of space")
      miss.blocked={train:full.train,owners:sorted(d.reservation_owners.map(x=>x.car))}
    }
  }
  expect(misses===reports.length&&misses===revisions.length&&history.length===active.revision&&
    equal(active,car(report.active,id))&&active.revision===end.current_revision&&
    active.planned_delivery_ms===end.current_planned_delivery_ms,"Missing miss, journey or revision")

  const transfers=o.committed_transfers.filter(x=>x.set_out.includes(c)||x.pick_up.includes(c))
  const visits=carried.map((train,i)=>{
    const row=pos(jobs,train),yard=service[train-1].to,t=trains[train-1]
    expect(row,"Missing committed terminal job")
    const start=row.started_by.t,done=row.finished_by.t
    expect(row.yard===yard&&key(row.arrived_by,2,train,2,t.tail)===t.tailSeq&&
      Number(row.queue_ms)===start-t.tail&&Number(row.work_ms)===done-start&&
      key(row.started_by,1,yard,5,start)+1===key(row.finished_by,1,yard,5,done),
      "Wrong handling queue, arrival or work event")
    function move(which,expected){
      const op=transfers.find(x=>x[which].includes(c)&&Number(x.train)===expected)
      if(!op)return null
      expect(op.custodian===1&&op.committed_by.t===op.at_ms,"Missing committed switch")
      return [op.at_ms,key(op.committed_by,2,expected,5,op.at_ms)]
    }
    const out=move("set_out",train),pickup=move("pick_up",carried[i+1])
    const anchor=o.power.fleet.find(r=>Number(r.last_train)===train)?.at_anchor??arrival.terminal_anchor
    for(const op of transfers.filter(x=>Number(x.train)===(x.set_out.includes(c)?train:carried[i+1]))){
      expect(op.terminal_anchor===anchor,"Car switched at the wrong terminal")
    }
    return {train,server:row.server,start,done,sequence:row.started_by.oseq,out,pickup}
  })
  expect(visits.length===jobs.length&&transfers.length===visits.reduce((n,s)=>n+!!s.out+!!s.pickup,0)&&
    eligible===!attempts[0].miss&&visits[0].done===ready.event.t,"Missing transfer or completion")
  const last=carried.at(-1),dest=actual?.arrived_ms??null
  const location=car(o.car_locations,id).location
  if(actual){
    expect(actual.shipment===end.shipment&&actual.promise===end.promise&&actual.revision===active.revision&&
      actual.arrived_ms===trains[last-1].tail&&actual.committed_by.oseq===trains[last-1].tailSeq&&
      equal(end.arrival_event,actual.committed_by)&&location.train===String(last)&&
      actual.terminal_anchor===o.power.fleet.find(r=>Number(r.last_train)===last)?.at_anchor&&
      Number(actual.arrival_lateness_ms)===Math.max(0,dest-end.promised_delivery_ms)&&
      end.actual_lateness_ms===actual.arrival_lateness_ms&&end.overdue_as_of_ms===null,
      "Wrong destination or arrival event")
    key(actual.committed_by,2,last,2,dest)
  }else{
    expect(end.arrival_event===null&&end.actual_lateness_ms===null&&
      Number(end.overdue_as_of_ms)===horizon-end.promised_delivery_ms&&location.external_custodian===1,
      "Car with no arrival lost its custody or overdue status")
  }
  return {id,booked,visits,attempts,status:end.status,due:end.promised_delivery_ms,arrival:dest,
    readiness:[ready.event.t,target,readySeq,closeSeq]}
}
function extract(raw,incoming,mask){
  const {input,report:v,stderr,inputSha,reportSha,errorSha}=raw
  if(stderr){
    const refusal=refusers.get(stderr)
    expect(refusal&&!v&&errorSha===digest(stderr),"Unreviewed native refusal: "+stderr)
    return {input:trace(inputSha),error:trace(errorSha),refusal}
  }
  const {physical:p,onward:o}=v
  expect(v.status==="completed"&&v.schema==="frr.boarding-recovery/v2"&&v.reality==="no-claim"&&
    v.until_ms===horizon&&!v.pending_planning_events&&!v.pending_boarding_events&&
    !p.pending_movement_events&&!p.pending_terminal_events&&!o.pending_terminal_events&&
    p.seed===String(input.physical.seed)&&p.seed===incoming.model.source.seed&&
    p.topology_digest===incoming.model.source.topology_digest&&p.card===incoming.model.source.card,
    "Incomplete or different native day")
  protection(v,input)
  const table=services(mask),fuel=meter(v,input),trains=trainsOf(v,table,incoming)
  const service=v.terminal_service
  expect(v.events[0].kind==="release_batch"&&v.events[0].at_ms===tick(-15)&&service.released_cars===19&&
    [service.cars,v.active,v.events[0].bookings,v.committed_readiness,v.boarding_outcomes,
      p.terminal_completions,p.car_arrivals,o.car_locations].every(rows=>equal(sorted(rows.map(x=>x.car)),sorted(cars))),
    "Missing or duplicated cars in the operating day")
  const journeys=cars.map(id=>carOf(v,input,table,trains,incoming,id))
  const statuses={arrived_late:0,arrived_on_time:0,overdue_without_arrival:0,awaiting_arrival:0,outside_execution:0}
  for(const j of journeys)count(statuses,j.status)
  const attempts=journeys.flatMap(j=>j.attempts),missed=attempts.filter(a=>a.miss)
  const made=attempts.length-missed.length
  expect(equal(service.counts,statuses)&&statuses.arrived_late+statuses.arrived_on_time===o.destination_arrivals.length&&
    v.missed===missed.length&&v.missed===o.missed&&v.missed===v.delivered_reports.length&&
    v.events.length===v.missed+1&&v.history.length===v.replacements&&
    v.replacements===missed.filter(x=>x.miss.replace).length&&v.connections_made===made&&v.boarded===made&&
    o.connections_made===made&&o.executions.length===attempts.length&&o.terminal_completions.length===made&&
    o.car_departures.length===made+9&&v.eligible_at_cutoff===journeys.filter(j=>!j.attempts[0].miss).length,
    "Unreconciled service or planning totals")
  const reserved=table.map(t=>{
    const r=v.utilization.find(u=>u.service===t.name)
    expect(r.run.symbol===t.symbol&&r.capacity_cars===t.slots&&
      r.available_cars+r.booked_cars===t.slots&&r.available_cars>=0,"Wrong capacity")
    return r.booked_cars
  })
  return {input:trace(inputSha),output:trace(reportSha),source:trace(v.input_digest),
    movement:trace(o.movement_trace),checkpoint:trace(v.checkpoint_digest),
    state:{trains,journeys,reserved,fuel}}
}
module.exports={extract,refusers}
