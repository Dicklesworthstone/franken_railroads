// Run the actual Shortline kernel. Each cell retains its native files in a
// new directory. The offline viewer receives lossless, per-site gzip blocks.
const fs=require("node:fs")
const {join,resolve}=require("node:path")
const {createHash}=require("node:crypto")
const {spawnSync,execFileSync}=require("node:child_process")
const {parseArgs,isDeepStrictEqual:equal}=require("node:util")
const {gzipSync,gunzipSync}=require("node:zlib")
const sheet=require("./sheet.js")
const {sweep,seeds,sites,program,expect,observation,verifyWork,unpack}=require("./work_book.js")
const fuel=require("../../fixtures/shortline/replay-fuel.json")
const root=resolve(__dirname,"../..")
const pathFor=name=>join(root,"fixtures/shortline",name+".json")
const digest=data=>createHash("sha256").update(data).digest("hex")
const read=file=>fs.readFileSync(file,"utf8")
const write=(file,value)=>fs.writeFileSync(file,value,{flag:"wx"})
const same=(a,b,message)=>expect(equal(a,b),message)
const inputs={freight:"retimed-freight",equipment:"replay-equipment",power:"power-pool",
  fuel:"replay-fuel",crew:"replay-crews","crew-pay":"replay-crew-pay"}
const hashes=()=>Object.fromEntries(Object.values(inputs).map(name=>[name,digest(fs.readFileSync(pathFor(name)))]))
function commit(source,key,message){
  expect(Number.isSafeInteger(key?.t)&&Number.isSafeInteger(key?.oseq),message)
  same(source,{...key,t:String(key.t),oseq:String(key.oseq)},message)
}
function reconcileFuel(model,report,headMl){
  const rows=model.events.flatMap(e=>e.fuel.map(f=>[e,f]))
  const {events,tanks,pads,summary}=report
  expect(rows.length===events.length&&events.length===summary.event_count&&
    tanks.length===fuel.tanks.length&&pads.length===fuel.pads.length,"Fuel record count")
  const open=items=>new Map(items.map(v=>[v.id??String(v.locomotive),v.opening_ml]))
  const stock=open(fuel.tanks),supply=open(fuel.pads),remainders=new Map()
  for(const [i,[e,f]] of rows.entries()){
    const {committed_by,...native}=events[i],ml=Number(f.millilitres)
    commit(e.key,committed_by,"Fuel commit differs")
    if(f.kind==="consumed"){
      const units=Number(f.ml_per_hour)*(native.to_ms-native.from_ms)+(remainders.get(f.locomotive)??0)
      expect(Math.floor(units/3600000)===ml,"Head fuel rounding")
      remainders.set(f.locomotive,units%3600000)
      same(native,{...f,from_ms:Number(f.from_ms),to_ms:Number(f.to_ms),light_engine:false,
        rate_id:fuel.rates.id,rate_version:fuel.rates.version,train:String(BigInt("0x"+f.train)&((1n<<48n)-1n))},
        "Head fuel fields differ")
      stock.set(f.locomotive,stock.get(f.locomotive)-ml)
    }else{
      same(native,f,"Fuel transfer differs")
      const add=f.kind==="refuelled"
      supply.set(f.pad,supply.get(f.pad)+(add?-ml:ml))
      if(add)stock.set(f.locomotive,stock.get(f.locomotive)+ml)
    }
  }
  for(const {locomotive:id,millilitres,remainder} of tanks){
    expect(stock.get(id)===Number(millilitres)&&Number(remainder)===(remainders.get(id)??0),"Tank or carry differs")
    stock.delete(id)
  }
  for(const {id,millilitres} of pads){
    expect(supply.get(id)===Number(millilitres),"Pad differs")
    supply.delete(id)
  }
  expect(!stock.size&&!supply.size&&String(headMl)===summary.consumed_ml,"Unmatched fuel totals")
}
function reconcile(run,report,control,job){
  const {model,trains,pay,employeeMs,headMl}=run
  const {source,events}=model
  for(const k of ["card","seed","input_digest","topology_digest","trace","checkpoint_digest","events","pending","status"]){
    same(source[k],report[k],"Report disagrees on "+k)
  }
  const {actual,plan}=report.crew,{pricing,journals,summary}=actual
  expect(report.admission.operation===source.operation&&source.crew_card_digest===plan.card_digest&&
    report.trains.length===2&&plan.coverage.length===2&&journals.length===4&&
    report.car_arrivals.length===report.cars&&report.cars===19,"Wrong manifest, plan or coverage")
  expect(summary.released===4&&!summary.open&&!summary.checks_with_violation&&!summary.checks_with_incomplete_history&&
    summary.pay.rates_digest===source.crew_pay.digest&&summary.closed_employee_ms===String(employeeMs)&&
    summary.pay.complete_cost_cents===String(pay)&&summary.pay.known_component_cents===String(pay)&&
    !pricing.gaps.length&&!pricing.pending.length,"Incomplete native pay")
  const charges=new Set(pricing.charges)
  for(const [j,t] of trains.entries()){
    const assigned=plan.coverage.find(c=>c.train===t.id)
    const train=report.trains.find(r=>r.train===t.id)
    const r=model.trains.get(t.id),released=events[t.release-1]
    expect(train.planned_head_arrival_ms===t.headMs&&train.planned_tail_clear_ms===t.tailMs&&
      assigned.operate_from_ms===t.entryMs&&assigned.operate_until_ms===t.tailMs&&
      assigned.release_ms===t.releaseMs&&assigned.deadlines.length===2,"Schedule differs from movement")
    for(const c of t.cars){
      const arrival=report.car_arrivals.find(a=>a.car===String(c.id))
      expect(arrival?.train===t.id&&arrival.terminal_anchor===r.endpoints.at(-1)&&
        arrival.tick_ms===t.tailMs,"Car missing or arrival before rear clearance")
      commit(events[t.tail-1].key,arrival.committed_by,"Car arrival key")
    }
    for(const person of released.action.pay){
      const employee="08"+BigInt(person.employee).toString(16).padStart(14,"0")
      const journal=journals.find(c=>c.train===t.id&&c.employee===employee)
      const deadline=assigned.deadlines.find(c=>c.employee===employee)
      expect(deadline?.final_release===t.deadlineMs&&journal?.closed.length===r.duty.steps.length-1&&
        !journal.open,"No closed duty or deadline")
      commit(released.key,journal.released_by,"Crew release differs")
      for(const [k,span] of journal.closed.entries()){
        const from=r.duty.steps[k],until=r.duty.steps[k+1]
        commit(from.key,span.opened_by,"Duty start")
        commit(until.key,span.closed_by,"Duty end")
        same(span.record,{activity:from.action.stage,from:Number(from.t),to:Number(until.t)},"Duty interval")
      }
      for(const [kind,cents] of Object.entries(person.components)){
        const charge=pricing.charges.find(c=>c.duty.train===t.id&&c.duty.employee===employee&&c.kind===kind)
        expect(charges.delete(charge)&&String(charge.cents)===cents&&charge.earned_at===t.releaseMs,
          "Price differs from crew journal")
        commit(released.key,charge.earned_by,"Crew charge posted early")
      }
    }
    if(job){
      const base=control.trains[j],planned=report.maintenance.summary.plan.trains.find(c=>c.train===t.id)
      const times=x=>({entry_ms:x.entryMs,head_arrival_ms:x.headMs,tail_clear_ms:x.tailMs})
      same(planned,{train:t.id,original:times(base),hold_ms:t.entryMs-base.entryMs,...times(t)},"Phantom hold")
    }
  }
  expect(!charges.size,"Unclaimed crew component")
  reconcileFuel(model,report.fuel,headMl)
  if(!job){
    expect(!Object.hasOwn(report,"maintenance")&&!model.work.length,"Protected control")
    return
  }
  const p=job.possessions[0],stages=events.filter(e=>e.action.kind==="work")
  const work=report.maintenance
  expect(stages.length===work.events.length&&work.summary.released===1&&work.summary.active===0&&
    work.summary.plan.trains.length===2&&work.summary.plan.programs===1,"Maintenance report incomplete")
  for(const [i,e] of stages.entries()){
    const a=work.events[i]
    commit(e.key,a.committed_by,"Work commit")
    same(a.window,p.window,"Window mismatch")
    same(a.units,e.action.units,"Work scope")
    expect(a.id===p.id&&a.stage===e.action.stage&&a.grant_at_ms===p.window.start&&
      a.work_start_ms===p.window.start+p.setup_ms&&a.work_complete_ms===a.work_start_ms+p.work_ms&&
      a.release_at_ms===a.work_complete_ms+p.clearance_ms,"Work timing or identity")
  }
}
// A failed process is never a cheap case. Accept only the known, fully
// reported TourDuty crew refusal for the deliberately long stress case.
function refusal(result,work){
  const {status,signal,error,stderr,stdout}=result
  const train=/^run-physical: physical movement replay: crew dispatch: CrewHold \{ train: EntityKey\(14411518807585587([34])\), candidates: \[/.exec(stderr)
  const limits=[...stderr.matchAll(/fault: LimitExceeded \{ clause: TourDuty, at: Tick\((\d+)\), used_ms: (\d+), limit_ms: (\d+) \}/g)]
  const reasons=[...stderr.matchAll(/role: (Engineer|Conductor), reason: (\w+) \{/g)]
  const pending=train?.[1]==="3"?"WrongTerminal":"Reserved"
  const faults=["HosInRegime","MissingCertificate","MissingCertificate","HosInRegime",
    pending,"MissingCertificate","MissingCertificate",pending]
  expect(work===400&&!error&&!signal&&status===1&&!stdout&&train&&limits.length===2&&
    stderr.split("CandidateRejection {").length===9&&reasons.length===faults.length&&
    reasons.every((m,i)=>m[1]===(i%2?"Conductor":"Engineer")&&m[2]===faults[i])&&
    stderr.split("fault:").length===3&&stderr.split("reason:").length===9&&
    limits.every(m=>m[1]==="27900001"&&m[2]==="28800001"&&m[3]==="28800000")&&
    !stderr.trim().includes("\n")&&stderr.trim().endsWith("] }"),"Unexpected execution failure: "+(error??stderr))
  return {reason:"TourDuty",train:Number(train[1])-2,at:Number(limits[0][1]),used:Number(limits[0][2]),
    limit:Number(limits[0][3]),stderrSha256:digest(stderr)}
}
function encode(data){
  const bytes=Buffer.from(JSON.stringify(data))
  const packed=gzipSync(bytes,{level:9})
  expect(gunzipSync(packed).equals(bytes),"Lossy run archive")
  return {bytes:bytes.length,sha256:digest(bytes),gzip:packed.toString("base64")}
}
function generate({xtask,out,boundaries=false,minutes=false}){
  expect(!boundaries||!minutes,"Choose just one sweep at a time")
  const mode=boundaries?"boundaries":minutes?"minutes":"grid"
  const {type,times,jobs,name}=sweep(mode)
  const binary=fs.realpathSync(xtask),folder=resolve(out)
  const source=hashes(),xtaskSha256=digest(fs.readFileSync(binary))
  fs.mkdirSync(folder)
  const roster=join(folder,"meet-duties.json")
  write(roster,execFileSync("jq",["-cS",".execute_duties = true",pathFor(inputs.crew)]))
  const args=Object.entries(inputs).flatMap(([flag,name])=>["--"+flag,flag==="crew"?roster:pathFor(name)])
  const blocks={},controls=new Map()
  function execute(seed,name,job,work){
    const path=join(folder,name),file=path+".sheet.json",report=path+".report.json"
    const options=["run-physical","--card","shortline-mini/v1","--seed",seed,"--operation","haulage",...args,
      "--report",report,"--train-sheet",file]
    if(job){
      write(path+".work.json",JSON.stringify(job)+"\n")
      options.push("--possessions",path+".work.json")
    }
    const r=spawnSync(binary,options,{cwd:root,encoding:"utf8",timeout:30000})
    if(r.stderr)write(path+".stderr",r.stderr)
    if(r.status!==0){
      expect(!fs.existsSync(file)&&!fs.existsSync(report),"Partial success on failure")
      return {refused:refusal(r,work)}
    }
    if(r.stderr)process.stderr.write(r.stderr)
    const model=sheet.parse(read(file)),run=observation(model)
    expect(model.source.seed===seed,"Seed changed")
    reconcile(run,JSON.parse(read(report)),controls.get(seed),job)
    return {sheet:model.source}
  }
  for(const seed of seeds){
    const base=execute(seed,seed+"-control")
    controls.set(seed,observation(sheet.validate(base.sheet)))
  }
  const stats={completed:0,refused:0,controls:controls.size}
  for(const site of Object.keys(sites)){
    const data={schema:type,site,controls:[...controls.values()].map(c=>c.model.source),runs:[]}
    for(const seed of seeds)for(const start of times)for(const work of jobs){
      const control=controls.get(seed),job=program(control,site,start,work)
      const result=execute(seed,[seed,site,start,work].join("-"),job,work)
      if(result.sheet){
        verifyWork(control,observation(sheet.validate(result.sheet)),site,start,work)
        stats.completed++
      }else stats.refused++
      data.runs.push({seed,start,work,...result})
    }
    unpack(site,data,mode)
    blocks[site]=encode(data)
    console.log(site,data.runs.length,"decisions,",data.runs.filter(r=>r.refused).length,"native crew refusals")
  }
  same(hashes(),source,"Source changed during sweep")
  expect(xtaskSha256===digest(fs.readFileSync(binary)),"Executable changed during sweep")
  expect((mode==="grid"?stats.refused>0:stats.refused===0)&&stats.completed>0,"Unexpected completion coverage")
  const book={schema:type,xtaskSha256,inputs:source,crewSha256:digest(read(roster)),stats,blocks}
  const raw=JSON.stringify(book)+"\n"
  write(join(folder,name),raw)
  return {...stats,bytes:Buffer.byteLength(raw),sha256:digest(raw)}
}
if(require.main===module){
  const usage="node tools/public_rail/work_windows.cjs --xtask <executable> --out <new directory> [--boundaries | --minutes]"
  try{
    const {values,tokens}=parseArgs({tokens:true,options:{xtask:{type:"string"},out:{type:"string"},
      boundaries:{type:"boolean"},minutes:{type:"boolean"},help:{type:"boolean"}}})
    if(values.help)console.log(usage)
    else{
      expect(values.xtask&&values.out&&tokens.length===Object.keys(values).length,usage)
      console.log(JSON.stringify(generate(values)))
    }
  }catch(error){
    console.error(error)
    process.exitCode=1
  }
}
module.exports={reconcile,refusal,generate,hashes,digest}
