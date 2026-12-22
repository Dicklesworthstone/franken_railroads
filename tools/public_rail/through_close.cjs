// Capture seven native observation horizons plus a checkpoint continuation.
// Keep the original bytes. Pack only if resumed and direct reports agree.
const fs=require("node:fs")
const {join,resolve}=require("node:path")
const {parseArgs,isDeepStrictEqual:equal}=require("node:util")
const {execFileSync}=require("node:child_process")
const {gzipSync,gunzipSync}=require("node:zlib")
const g=require("./through_freight.cjs")
const study=require("./through_close.js")
const {expect,seeds}=require("./work_book.js")
const spec=require("./through_scenarios.js")
const {digest}=require("./work_windows.cjs")
const write=(file,b)=>fs.writeFileSync(file,b,{flag:"wx"})
const read=fs.readFileSync
const bytes=obj=>Buffer.from(JSON.stringify(obj)+"\n")
const cases=()=>seeds.flatMap(seed=>study.offsets.map(offset=>({seed,offset,id:study.key(seed,offset)})))
const name=(dir,id)=>join(dir,id)
function capture(binary,out){
  const controls=g.controls(),initial=g.source()
  const check=()=>expect(equal(initial,g.source())&&digest(read(binary))===initial.xtaskSha256,
    "Different executable or input sources")
  check()
  fs.mkdirSync(out)
  write(join(out,"source.json"),bytes(initial))
  for(const {seed,offset,id} of cases()){
    const base=name(out,id),file=base+".json",cp=base+".checkpoint"
    const raw=bytes(study.one(controls.get(seed),offset))
    write(file,raw)
    const run=(tick,...args)=>execFileSync(binary,
      ["run-freight","--scenario",file,"--until-ms",String(tick),...args],
      {maxBuffer:8*1024**2,stdio:["ignore","pipe","inherit"]})
    const times=study.points(offset)
    for(const [i,t] of times.entries()){
      if(i===4)expect(!fs.existsSync(cp),"Checkpoint path already in use")
      const response=run(t,...(i===4?["--checkpoint",cp]:[]))
      write(base+"-"+i+".json.gz",gzipSync(response))
    }
    const resumed=run(spec.horizon,"--resume",cp)
    write(base+"-resumed.json.gz",gzipSync(resumed))
    expect(read(file).equals(raw),"Changed native cutoff input")
    console.log(id,"seven horizons and one continuation")
  }
  check()
}
function project(raw,tick){
  const v=JSON.parse(raw),find=rows=>rows.find(x=>x.car==="1")
  expect(v.schema==="frr.boarding-recovery/v2"&&v.until_ms===tick&&
    v.status===(tick===spec.horizon?"completed":"paused"),"Incomplete prefix")
  const job=find(v.physical.terminal_completions),ready=find(v.committed_readiness)?.event
  const decision=find(v.boarding_outcomes),report=find(v.delivered_reports)
  const active=find(v.active),arrival=find(v.onward.destination_arrivals)
  const schedule=spec.services(0),route=active.legs.map(l=>schedule.find(s=>s.name===l.name).train)
  const e1=v.onward.dispatch.find(d=>d.train==="3"&&d.status==="departed")
  const carried=v.onward.car_departures.find(d=>d.train==="3"&&d.car==="1")
  if(ready)expect(ready.round===1&&ready.phase===5&&job.finished_by.t===ready.t&&
    job.arrived_by.t===job.started_by.t&&job.queue_ms==="0","Wrong terminal completion")
  else expect(!job,"Finished handling without readiness")
  if(decision)expect(decision.close_event.round===0&&decision.close_event.phase===5&&
    decision.close_event.t===study.cut&&decision.run.symbol===13&&
    equal(decision.ready_event,decision.status==="eligible"?ready:null),"Incorrect close round")
  if(report)expect(report.ready_ms===ready.t&&report.observed_ms===Math.max(study.cut,ready.t)&&
    report.delivered_ms===find(v.events).at_ms,"Backdated report")
  if(e1)expect(e1.departure_event.t===study.depart,"Departure was held")
  if(carried)expect(equal(carried.committed_by,e1?.departure_event),"Inconsistent E1 departure")
  return {at:tick,output:digest(raw),checkpoint:v.checkpoint_digest,ready:ready?.t??null,
    start:job?.started_by.t??null,close:decision?.status??null,report:report?.delivered_ms??null,
    revision:active.revision,route,departed:!!e1,carried:!!carried,
    arrival:arrival?.arrived_ms??null,status:find(v.terminal_service.cars).status}
}
function collect(dir,outputs=new Map()){
  g.separateOutputs([dir],outputs)
  const controls=g.controls()
  expect(equal(JSON.parse(read(join(dir,"source.json"))),g.source()),"Wrong cutoff source")
  const entries=cases().map(({id,offset,seed})=>{
    const base=name(dir,id),input=read(base+".json"),prefix=read(base+".checkpoint")
    expect(input.equals(bytes(study.one(controls.get(seed),offset))),"Changed cutoff demand or job")
    const times=study.points(offset)
    const readShot=i=>gunzipSync(read(base+"-"+i+".json.gz"))
    const shots=times.map((t,i)=>project(readShot(i),t)),end=readShot("resumed")
    expect(end.equals(readShot(times.length-1))&&JSON.parse(prefix).until_ms===times[4],
      "Changed prefix or replay")
    const native=execFileSync("b3sum",["--no-names"],{input:prefix,encoding:"utf8"}).trim()
    expect(native===shots[4].checkpoint,"Unrelated resume checkpoint")
    return {seed,offset,input:digest(input),prefix:digest(prefix),shots,resume:digest(end)}
  })
  study.validate(entries,controls)
  return entries
}
module.exports={capture,collect,project}
if(require.main===module){
  const str={type:"string"}
  const {values:v}=parseArgs({options:{xtask:str,out:str,check:str}})
  if(v.xtask&&v.out&&!v.check)capture(resolve(v.xtask),resolve(v.out))
  else expect(v.check&&!v.xtask&&!v.out,"Use --xtask PATH --out NEW_DIRECTORY or --check DIRECTORY")
  console.log(collect(resolve(v.check??v.out)).length,"verified cutoff groups")
}
