// Pack only a complete grid. Native reports remain byte-reproducible on
// disk. An equal state may be interned, never inferred from a nearby run.
const fs=require("node:fs")
const {resolve,delimiter}=require("node:path")
const {parseArgs,isDeepStrictEqual:equal}=require("node:util")
const {gzipSync,gunzipSync}=require("node:zlib")
const {digest}=require("./work_windows.cjs")
const work=require("./work_book.js")
const {expect}=work
const s=require("./through_scenarios.js")
const g=require("./through_freight.cjs")
const {extract}=require("./through_evidence.cjs")
const {collect}=require("./through_close.cjs")
const {validate,unpack}=require("./through_book.js")
const source=require("../../fixtures/shortline/work-windows.json")
const minutes=require("../../fixtures/shortline/work-starts.json")
function blockOf(site,grid,cases,assess){
  const unique=new Map(),states=[],rows=[]
  for(const t of cases){
    const {job,seed,mask}=t
    if(job&&job.site!==site)continue
    const control=grid.controls.get(seed)
    const incoming=job?grid.rows.get(work.key(seed,job.start,job.work)).run:control
    const {state,...facts}=assess(t,control,incoming)
    const entry={seed,start:job?.start??null,work:job?.work??null,mask,sheet:incoming.model.source.input_digest,...facts}
    if(state){
      const key=JSON.stringify(state)
      if(!unique.has(key)){
        unique.set(key,states.length)
        states.push(state)
      }
      entry.index=unique.get(key)
    }
    rows.push(entry)
  }
  const data={schema:s.schema,site,states,rows}
  const bytes=Buffer.from(JSON.stringify(data)),z=gzipSync(bytes,{level:9})
  const decoded=gunzipSync(z)
  expect(decoded.equals(bytes),"Freight projection did not round trip")
  unpack(site,JSON.parse(decoded),grid)
  console.log(site,rows.length,"operating days,",states.length,"distinct projections,",
    bytes.length,"bytes,",z.length,"compressed")
  return {bytes:bytes.length,sha256:digest(bytes),gzip:z.toString("base64"),
    work:source.blocks[site].sha256,minutes:minutes.blocks[site].sha256}
}
function index(records,tasks){
  const all=g.locate(records.split(delimiter))
  expect(all.size===tasks.length&&tasks.every(t=>all.has(g.name(t))),"Missing or additional native results")
  return all
}
function pack(runs,repeated,close,repeatClose){
  g.controls()
  expect(resolve(close)!==resolve(repeatClose)&&!runs.split(delimiter).map(s=>resolve(s))
    .some(dir=>repeated.split(delimiter).some(other=>resolve(other)===dir)),
    "Repeat and primary records must be separate captures")
  const outputs=new Map()
  g.separateOutputs([...runs.split(delimiter),...repeated.split(delimiter)],outputs)
  const cutoff=collect(close,outputs)
  expect(equal(cutoff,collect(repeatClose,outputs)),"Native cutoff repeat differed")
  const start=g.source(),tasks=s.grid(),samples=tasks.filter(g.sample)
  const files=index(runs,tasks),again=index(repeated,samples)
  const blocks={},stats={attempts:0,refusals:0,completed:0,controls:0,repeated:0,misses:0,
    replacements:0,arrived:0,overdue:0,handled:0}
  const controls=new Map()
  function assess(t,control,incoming){
    const id=g.name(t)
    if(!t.job&&controls.has(id))return controls.get(id)
    try{
      const raw=g.report(files,t,control)
      if(g.sample(t)){
        const copy=g.report(again,t,control)
        expect(equal(raw,copy),"Native repeat differed")
        stats.repeated++
      }
      const arm=extract(raw,incoming,t.mask)
      stats.attempts++
      if(!t.job){
        controls.set(id,arm)
        stats.controls++
      }
      if(arm.state){
        const state=validate(arm.state,t.mask,incoming)
        stats.completed++
        for(const c of state.journeys){
          stats.handled+=c.visits.length
          if(c.arrival===null)stats.overdue++
          else stats.arrived++
          for(const a of c.attempts)if(a.miss){
            stats.misses++
            if(a.miss.replace)stats.replacements++
          }
        }
      }else stats.refusals++
      return arm
    }catch(e){
      throw new Error(id+": "+e.message,{cause:e})
    }
  }
  for(const site of Object.keys(work.sites))blocks[site]=blockOf(site,g.pages(site),tasks,assess)
  expect(stats.controls===s.variants.length*work.seeds.length&&stats.completed+stats.refusals===tasks.length&&
    stats.attempts===tasks.length&&stats.repeated===samples.length&&
    stats.arrived+stats.overdue===stats.completed*s.cars.length&&equal(start,g.source()),
    "Incomplete coverage or changed inputs")
  return {...start,stats,cutoff,blocks}
}
module.exports={pack,blockOf,index}
if(require.main===module){
  const usage="node through_pack.cjs --runs <folders> --repeat <folders> --close <folder> --repeat-close <folder> --out <new file>"
  try{
    const str={type:"string"}
    const {values:v,tokens}=parseArgs({tokens:true,options:{runs:str,repeat:str,
      close:str,"repeat-close":str,out:str,help:{type:"boolean"}}})
    if(v.help)console.log(usage)
    else{
      expect(v.runs&&v.out&&v.repeat&&v.close&&v["repeat-close"]&&tokens.length===5,usage)
      const dataset=pack(v.runs,v.repeat,v.close,v["repeat-close"]),bytes=Buffer.from(JSON.stringify(dataset)+"\n")
      fs.writeFileSync(resolve(v.out),bytes,{flag:"wx"})
      console.log(JSON.stringify({...dataset.stats,bytes:bytes.length,sha256:digest(bytes)}))
    }
  }catch(e){
    console.error(e)
    process.exitCode=1
  }
}
