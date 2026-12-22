// Execute the real xtask once per case. A run writes its original scenario
// and observer response under distinct, exclusive names. Packing and tests
// can read these later without a compiler, a network or a new simulation.
const fs=require("node:fs")
const {join,resolve}=require("node:path")
const {spawnSync}=require("node:child_process")
const {parseArgs,isDeepStrictEqual:equal}=require("node:util")
const {gzipSync,gunzipSync}=require("node:zlib")
const {digest,hashes}=require("./work_windows.cjs")
const sheet=require("./sheet.js")
const work=require("./work_book.js")
const {expect}=work
const spec=require("./through_scenarios.js")
const {refusers}=require("./through_evidence.cjs")
// xtask returns EXIT_USAGE for a rejected scenario. An IO failure (1),
// usage text, other diagnostics, and partial reports are never evidence.
function refusal(exit,stderr,output){
  return exit===2&&!output&&refusers.has(stderr)
}
const book=require("../../fixtures/shortline/work-windows.json")
const minutes=require("../../fixtures/shortline/work-starts.json")
const read=path=>fs.readFileSync(path)
const write=(path,value)=>fs.writeFileSync(path,value,{flag:"wx"})
const raw=x=>Buffer.from(JSON.stringify(x)+"\n")
const name=t=>spec.nameOf(t.seed,t.job,t.mask)
const source=()=>({schema:spec.schema,xtaskSha256:book.xtaskSha256,inputs:hashes(),
  scenarios:digest(read(join(__dirname,"through_scenarios.js"))),untilMs:spec.horizon})

function decode(input,site){
  const {gzip,sha256,bytes}=input.blocks[site]
  const b=gunzipSync(Buffer.from(gzip,"base64"))
  expect(b.length===bytes&&digest(b)===sha256,"Work grid changed")
  return JSON.parse(b)
}
function pages(site){
  const coarse=work.unpack(site,decode(book,site))
  const fine=work.unpack(site,decode(minutes,site),"minutes")
  return work.extend(coarse,fine,minutes.blocks[site].sha256)
}
function controls(){
  expect(equal(hashes(),book.inputs)&&equal(book.inputs,minutes.inputs)&&
    book.xtaskSha256===minutes.xtaskSha256,"Changed Shortline sources")
  return new Map(decode(book,"central").controls.map(s=>[s.seed,work.observation(sheet.validate(s))]))
}
function inputs(control,t){
  return raw(spec.scenario(control,t.job,t.mask))
}
function generate(binary,out,requested){
  const ix=controls(),initial=source()
  const check=()=>expect(equal(initial,source())&&digest(read(binary))===initial.xtaskSha256,
    "Executable or scenario sources differ from this sweep")
  check()
  expect(requested.length>0,"No matching trips")
  fs.mkdirSync(out)
  write(join(out,"source.json"),raw(initial))
  let count=0
  for(const t of requested){
    const id=name(t),path=join(out,id),input=path+".json"
    if(count%100===0){
      check()
      const {bavail,bsize}=fs.statfsSync(out)
      expect(bavail*bsize>4*1024**3,"Stopping on low free space. All earlier runs retained.")
    }
    const bytes=inputs(ix.get(t.seed),t)
    write(input,bytes)
    const args=["run-freight","--scenario",input,"--until-ms",String(spec.horizon)]
    const r=spawnSync(binary,args,{maxBuffer:8*1024**2})
    if(r.stderr?.length){
      process.stderr.write(r.stderr)
      write(path+".stderr",r.stderr)
    }
    if(r.stdout?.length)write(path+".report.json.gz",gzipSync(r.stdout,{level:6}))
    if(r.error)throw r.error
    expect(!r.signal&&read(input).equals(bytes),id+" interrupted or changed")
    if(r.status!==0){
      // Capture a single native error for review. The packer accepts only
      // individually recognized refusals and never ranks an incomplete plan.
      expect(refusal(r.status,r.stderr.toString(),r.stdout.length),
        id+" failed outside run-freight")
      write(path+".exit",String(r.status))
      console.log(++count+"/"+requested.length,id,"REFUSED")
      continue
    }
    const report=JSON.parse(r.stdout)
    expect(report.until_ms===spec.horizon&&report.terminal_service.cars.length===19&&
      report.onward.crews.coverage.length===11&&report.physical.terminal_completions.length===19&&
      report.onward.dispatch.length===9&&!r.stderr.length,id+" incomplete")
    if(++count%32===0||count===1||count===requested.length)
      console.log(count+"/"+requested.length,id,report.terminal_service.counts.arrived_on_time,"on time")
  }
  check()
}
function sample({job}){
  // Repeat both complete start groups containing any native refusal,
  // including alternatives that succeeded on those very same days.
  return !job||job.site==="central"&&[15,22].includes(job.start)||
    job.site!=="central"&&job.start===25&&job.work===18||
    job.site==="all"&&[45,50].includes(job.start)
}
function select({sample:subset,slice,only}){
  const tasks=spec.grid()
  if(only){
    expect(!subset&&!slice,"Select by name alone")
    const names=only.split(","),selected=tasks.filter(t=>names.includes(name(t)))
    expect(selected.length===names.length,"Duplicate or unknown trip name")
    return selected
  }
  const parts=slice?.match(/^(0|[1-9]\d*)\/([1-9]\d*)$/)
  const first=Number(parts?.[1]??0),step=Number(parts?.[2]??1)
  expect((!slice||parts)&&first<step&&step<=tasks.length,"Use a zero-based slice such as 0/2")
  return tasks.filter(t=>!subset||sample(t)).filter((_,i)=>i%step===first)
}
// Equal bytes are expected. Two paths to one response, or a continuation
// linked to its uninterrupted final report, cannot establish a rerun.
function separateOutputs(folders,seen){
  for(const dir of folders)for(const name of fs.readdirSync(dir)){
    if(!/\.(?:json\.gz|checkpoint|exit|stderr)$/i.test(name))continue
    const path=join(dir,name),info=fs.lstatSync(path,{bigint:true})
    expect(info.isFile(),"Expected a regular native output: "+path)
    const id=info.dev+"/"+info.ino
    expect(!seen.has(id),"Reused native output: "+path+" and "+seen.get(id))
    seen.set(id,path)
  }
}
function locate(folders){
  const files=new Map(),expected=source()
  for(const folder of folders){
    expect(equal(JSON.parse(read(join(folder,"source.json"))),expected),"Mismatched runner or source files")
    for(const file of fs.readdirSync(folder))if(file.endsWith(".report.json.gz")||file.endsWith(".exit")){
      const id=file.replace(/\.(report\.json\.gz|exit)$/,"")
      expect(!files.has(id),"Repeated trip: "+id)
      files.set(id,join(folder,id))
    }
  }
  return files
}
function report(files,t,control){
  const id=name(t),path=files.get(id)
  expect(path,"Missing native trip: "+id)
  const bytes=read(path+".json")
  expect(inputs(control,t).equals(bytes),"Altered scenario: "+id)
  if(fs.existsSync(path+".exit")){
    const error=read(path+".stderr")
    const exit=read(path+".exit").toString()
    expect(exit==="2"&&refusal(Number(exit),error.toString(),fs.existsSync(path+".report.json.gz")),
      "Ambiguous native refusal")
    return {input:JSON.parse(bytes),stderr:error.toString(),inputSha:digest(bytes),errorSha:digest(error)}
  }
  expect(!fs.existsSync(path+".stderr"),"Unexpected diagnostic next to a report")
  const result=gunzipSync(read(path+".report.json.gz"))
  return {input:JSON.parse(bytes),report:JSON.parse(result),inputSha:digest(bytes),reportSha:digest(result)}
}

module.exports={controls,pages,locate,report,inputs,sample,name,source,select,refusal,separateOutputs}
if(require.main===module){
  const usage="node through_freight.cjs --xtask <path> --out <new directory> [--sample] [--slice i/n | --only names]"
  try{
    const str={type:"string"},flag={type:"boolean"}
    const {values:v,tokens}=parseArgs({tokens:true,options:{xtask:str,out:str,sample:flag,slice:str,only:str,help:flag}})
    if(v.help)console.log(usage)
    else{
      expect(v.out&&v.xtask&&tokens.length===Object.keys(v).length,usage)
      generate(resolve(v.xtask),resolve(v.out),select(v))
    }
  }catch(error){
    console.error(error)
    process.exitCode=1
  }
}
