// BDX-0104. Run the two timetables, then ask the native ledger to reprice
// each saved movement. The viewer and this command share the same reader.
const fs=require("node:fs")
const {join,resolve}=require("node:path")
const {execFileSync}=require("node:child_process")
const {parseArgs,isDeepStrictEqual}=require("node:util")
const {parse,at}=require("./sheet.js")
const {pairOf,effects}=require("./sheet_compare.js")

const root=resolve(__dirname,"../..")
const card=name=>join(root,"fixtures/shortline",name+".json")
const read=file=>fs.readFileSync(file,"utf8")
function json(file){
  try{return JSON.parse(read(file))}
  catch(error){throw Error("Cannot read "+file+" · "+error.message,{cause:error})}
}
const decimal=value=>value===null?null:String(value)
const change=(a,b)=>a===null||b===null?null:b-a

function compare(control,held,alternate){
  const between=(a,b)=>{
    const pair=pairOf(a,b)
    if(!pair.complete||!pair.sameRates)throw Error("Work comparison needs two completed runs at one rate card")
    const result=effects(pair)
    return {rates_digest:a.source.crew_pay.digest,control_cents:decimal(result.from),
      protected_cents:decimal(result.to),work_effect_cents:decimal(result.delta)}
  }
  const base=between(control,held)
  const end=m=>at(m,m.events.length)
  const a=end(control),b=end(held)
  const result={seed:control.source.seed,extra_employee_ms:String(b.crew.total.closed-a.crew.total.closed),
    extra_head_travel_ml:String(b.stock.consumed-a.stock.consumed),base}
  if(!alternate)return result
  const [otherControl,otherHeld]=alternate
  function reprice(before,after){
    const pair=pairOf(before,after)
    if(!pair.complete||!pair.sameEvents||!pair.sameTrace||
      before.source.input_digest!==after.source.input_digest||
      before.source.checkpoint_digest!==after.source.checkpoint_digest){
      throw Error("Repricing changed the saved movement")
    }
    return effects(pair).delta
  }
  const first=reprice(control,otherControl),second=reprice(held,otherHeld)
  result.alternate=between(otherControl,otherHeld)
  result.rate_effect_cents={control:decimal(first),protected:decimal(second)}
  // Difference of differences, including each native component's rounding.
  result.interaction_cents=decimal(change(first,second))
  result.combined_change_cents=decimal(change(a.crew.total.cost,end(otherHeld).crew.total.cost))
  return result
}

// Match committed releases to each person's authored deadline. A planned
// release alone cannot show that anyone actually completed the assignment.
function releaseTimes(control,held,report){
  const entry=(model,id)=>model.events.find(e=>e.action.train===id&&e.action.kind==="enter").t
  const {coverage}=report.crew.plan
  const {journals}=report.crew.actual
  if(coverage.length!==held.trains.size||new Set(coverage.map(c=>c.train)).size!==coverage.length){
    throw Error("Missing or repeated train assignment")
  }
  return coverage.map(c=>{
    const train=held.trains.get(c.train)
    const release=train?.duty.steps.find(e=>e.action.stage==="released")
    if(!release)throw Error("No committed crew release for "+c.train)
    const expected=new Set([train.crew.engineer,train.crew.conductor])
    const employees=c.deadlines.map(d=>{
      const j=journals.find(j=>j.employee===d.employee&&j.train===c.train)
      const key=j?.released_by
      if(!Number.isSafeInteger(key?.t)||!Number.isSafeInteger(key.oseq)||!Number.isSafeInteger(d.final_release)||
         !isDeepStrictEqual({...key,t:String(key.t),oseq:String(key.oseq)},release.key)){
        throw Error("No exact release and deadline for "+d.employee)
      }
      const employee=String(BigInt("0x"+d.employee)&((1n<<48n)-1n))
      if(!expected.delete(employee))throw Error("Unexpected or repeated employee deadline")
      return {employee,release_margin_ms:String(BigInt(d.final_release)-release.t)}
    })
    if(expected.size)throw Error("Missing employee deadline")
    return {direction:train.dir,entry_delay_ms:String(entry(held,c.train)-entry(control,c.train)),
      released_at_ms:String(release.t),employees}
  })
}

function experiment({xtask,out,alternate,allCuts=false,seed,workMs}){
  if(seed!==undefined&&(!/^(0|[1-9]\d{0,19})$/.test(seed)||BigInt(seed)>=(1n<<64n))){
    throw Error("Expected an unsigned 64-bit seed")
  }
  if(workMs!==undefined&&(!/^[1-9]\d*$/.test(workMs)||!Number.isSafeInteger(Number(workMs)))){
    throw Error("Expected a positive whole number of work milliseconds within the safe integer range")
  }
  if(allCuts&&(seed!==undefined||workMs!==undefined)){
    throw Error("--all-cuts reproduces the bundled viewer cases and requires the default seeds and work card")
  }
  if(alternate==="")throw Error("Expected a path for --compare-pay")
  const directory=resolve(out),binary=fs.realpathSync(xtask)
  const pay=card("replay-crew-pay"),roster=join(directory,"meet-duties.json")
  const source=card("replay-crews")
  // Use the same canonical bytes as the README. The kernel binds these bytes.
  const crew=execFileSync("jq",["-cS",".execute_duties = true",source])
  fs.mkdirSync(directory)
  fs.writeFileSync(roster,crew,{flag:"wx"})
  let possessions=card("replay-work")
  if(workMs!==undefined){
    const program=json(possessions)
    program.possessions[0].work_ms=Number(workMs)
    possessions=join(directory,"work.json")
    fs.writeFileSync(possessions,JSON.stringify(program)+"\n",{flag:"wx"})
  }
  const records=[],pins=new Map()
  function run(name,seed,work,{rates=pay,track=false,save=false,resume,limit}={}){
    const path=join(directory,name)
    const report=path+".report.json",sheet=path+".sheet.json",checkpoint=path+".cp"
    const args=["run-physical","--card","shortline-mini/v1","--seed",String(seed),
      "--operation","haulage","--freight",card("retimed-freight"),"--equipment",card("replay-equipment"),
      "--power",card("power-pool"),"--fuel",card("replay-fuel"),"--crew",track?source:roster,
      "--report",report,"--train-sheet",sheet]
    if(!track)args.push("--crew-pay",resolve(rates))
    if(work)args.push("--possessions",possessions)
    if(save)args.push("--checkpoint",checkpoint)
    if(resume)args.push("--resume",resume)
    if(limit!==undefined)args.push("--max-events",String(limit))
    execFileSync(binary,args,{cwd:root,stdio:["ignore","inherit","inherit"]})
    const raw=read(sheet).trimEnd(),model=parse(raw),summary=json(report)
    if(model.source.seed!==String(seed)||model.source.schema!==(track?"frr.train-sheet/v1":"frr.train-sheet/v2")){
      throw Error(name+" returned the wrong seed or sheet format")
    }
    for(const key of ["seed","input_digest","trace","checkpoint_digest","events","pending","status"]){
      if(model.source[key]!==summary[key])throw Error(name+" disagrees with its report on "+key)
    }
    if(!track){
      const actual=summary.crew.actual.summary,t=at(model,model.events.length).crew.total
      const digest=model.source.crew_pay.digest
      if(pins.has(rates)&&pins.get(rates)!==digest)throw Error("Rate card changed during the experiment")
      pins.set(rates,digest)
      if(model.source.crew_pay.digest!==actual.pay.rates_digest||String(t.closed)!==actual.closed_employee_ms||
         String(t.known)!==actual.pay.known_component_cents||decimal(t.cost)!==actual.pay.complete_cost_cents||
         t.gaps!==actual.pay.pricing_gaps||t.open!==actual.open||t.released!==actual.released){
        throw Error(name+" disagrees with the native crew journal")
      }
    }
    return {model,raw,report,checkpoint}
  }
  const results=[]
  const seeds=seed===undefined?["7","42"]:[seed]
  for(const seed of seeds){
    const pair=[],other=[]
    for(const work of [false,true]){
      const name=seed+(work?"-protected":"-control")
      const original=run(name,seed,work,{save:true})
      records.push(original)
      pair.push(original.model)
      if(alternate)other.push(run(name+"-alternate",seed,work,
        {resume:original.checkpoint,rates:alternate}).model)
    }
    const row=compare(...pair,alternate?other:null)
    row.overruns=pair[1].events.filter(e=>e.action.kind==="work"&&e.action.stage==="overrun").length
    row.protected_trains=releaseTimes(...pair,json(records.at(-1).report))
    results.push(row)
  }
  if(allCuts){
    const track=[run("track-control",42,false,{track:true}),run("track-protected",42,true,{track:true})]
    function cuts(group,legacy){
      const full=group.at(-1),events=full.model.source.commits
      const prefix=legacy?"track":"crew"
      for(let n=0;n<=events.length;n++){
        const cut=run(prefix+"-cut-"+n,42,true,{track:legacy,save:true,limit:n})
        if(cut.model.source.input_digest!==full.model.source.input_digest||cut.model.source.pending!==events.length-n||
          !isDeepStrictEqual(cut.model.source.commits,events.slice(0,n)))throw Error(prefix+" changed at cut "+n)
        group.push(cut)
        const boundary=[events[n-1],events[n]].some(e=>e?.action.kind==="crew")
        if(legacy?[0,10,12,13,21,57].includes(n):n===12||boundary){
          const resumed=run(prefix+"-resumed-"+n,42,true,{track:legacy,resume:cut.checkpoint})
          if(resumed.raw!==full.raw||read(resumed.report)!==read(full.report))throw Error(prefix+" changed on resume from "+n)
          group.push(resumed)
        }
      }
    }
    cuts(records,false)
    cuts(track,true)
    for(const [name,group] of [["commits",records],["track-commits",track]]){
      fs.writeFileSync(join(directory,name+".jsonl"),group.map(x=>x.raw+"\n").join(""),{flag:"wx"})
    }
  }
  return results
}

if(require.main===module){
  const usage="node crew_meet.cjs --xtask <executable> --out <new-directory> [--compare-pay <card>] [--all-cuts | --seed <u64> --work-ms <ms>]"
  try{
    const {values,tokens}=parseArgs({tokens:true,options:{xtask:{type:"string"},out:{type:"string"},
      "compare-pay":{type:"string"},"all-cuts":{type:"boolean"},seed:{type:"string"},
      "work-ms":{type:"string"},help:{type:"boolean"}}})
    if(values.help)console.log(usage)
    else{
      if(!values.out||!values.xtask||tokens.length!==Object.keys(values).length)throw Error(usage)
      const rows=experiment({xtask:values.xtask,out:values.out,alternate:values["compare-pay"],
        allCuts:values["all-cuts"],seed:values.seed,workMs:values["work-ms"]})
      console.log(JSON.stringify(rows,null,2))
    }
  }catch(error){
    console.error("crew_meet · "+error.message)
    process.exitCode=1
  }
}
module.exports={experiment,compare,releaseTimes}
