// Compare a new run-freight executable with the unmodified BDX-0106 archive.
// The historical workbook and its pinned generator keep their original meaning.
// Use --scope witness for the minimal failing day and a neighbouring success.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join,resolve}=require("node:path")
const {spawnSync}=require("node:child_process")
const {gzipSync}=require("node:zlib")
const {parseArgs}=require("node:util")
const {digest}=require("./work_windows.cjs")
const {extract,refusers}=require("./through_evidence.cjs")
const {data,book}=require("./test_through_freight.cjs")
const {horizon,grid}=require("./through_scenarios.js")
const {item,validate}=require("./through_book.js")
const {source,inputs,name,refusal}=require("./through_freight.cjs")

const archive=join(__dirname,"../../fixtures/shortline/through-freight.json")
const original="9fd3be1e12a0e9d6979874d03439844b6e6677c1601b72f88fdb305c6ea20cb8"
const witness="42-all-45-8-p1",control="42-all-45-8-p0"
const hashFile=file=>digest(fs.readFileSync(file))
const write=(file,bytes)=>fs.writeFileSync(file,bytes,{flag:"wx"})

function cases(scope){
  assert.equal(hashFile(archive),original,"Changed historical freight archive")
  for(const [key,value] of Object.entries(source()))assert.deepEqual(data()[key],value,key)
  const books=new Map(),seen=new Set(),selected=[]
  let refused=0
  for(const task of grid()){
    const id=name(task),{job,seed,mask}=task,site=job?.site??"central"
    assert(!seen.has(id),"Duplicate day "+id)
    seen.add(id)
    if(!books.has(site))books.set(site,book(site))
    const {entry,row}=item(books.get(site),seed,job?.start??null,job?.work??null,mask)
    if(entry.refusal){
      assert.equal(entry.refusal,"boarding",id)
      assert([...refusers].some(([message,kind])=>kind===entry.refusal&&digest(message)===entry.error),id)
      refused++
    }
    if(scope==="all"||scope==="refused"&&entry.refusal||scope==="witness"&&(id===witness||id===control)){
      const bytes=inputs(row.control,task)
      assert.equal(digest(bytes),entry.input,"Changed input "+id)
      if(id===witness)assert(bytes.equals(fs.readFileSync(join(__dirname,
        "../../fixtures/shortline/overlapping-misses.json"))),"Regression fixture differs from native input")
      selected.push({id,entry,row,task})
    }
  }
  assert.equal(seen.size,7712)
  assert.equal(refused,92)
  assert.equal(selected.length,({all:7712,refused:92,witness:2})[scope])
  return selected
}

function evaluate(binary,out,{id,entry,row,task}){
  const file=join(out,id),bytes=inputs(row.control,task)
  assert.equal(digest(bytes),entry.input,id)
  write(file+".json",bytes)
  const result=spawnSync(binary,["run-freight","--scenario",file+".json","--until-ms",String(horizon)],
    {maxBuffer:8*1024*1024})
  if(result.error)throw result.error
  const {status,signal,stdout,stderr}=result
  if(stdout.length)write(file+".report.json.gz",gzipSync(stdout,{level:1}))
  if(stderr.length){
    write(file+".stderr",stderr)
    process.stderr.write(id+" "+stderr.toString())
  }
  if(status!==0||stderr.length||!stdout.length){
    write(file+".exit",String(signal??status)+"\n")
    if(entry.refusal&&refusal(status,stderr.toString(),stdout.length)&&entry.error===digest(stderr)){
      return "stillRefused"
    }
    throw Error("Native failure, exit "+(signal??status)+", stdout bytes "+stdout.length)
  }
  const reportSha=digest(stdout),report=JSON.parse(stdout)
  const incoming=task.job?row.run:row.control
  const projected=extract({input:JSON.parse(bytes),inputSha:entry.input,report,reportSha},incoming,task.mask)
  validate(projected.state,task.mask,incoming)
  if(entry.refusal)return "recovered"
  if(entry.output!==reportSha){
    console.error(id,"observer SHA-256 changed",entry.output,reportSha)
    return "changed"
  }
  return "unchanged"
}

function compare(binary,out,scope){
  const selected=cases(scope),candidate=hashFile(binary)
  const counts={recovered:0,stillRefused:0,unchanged:0,changed:0,failedPriorSuccess:0,failedPriorRefusal:0}
  fs.mkdirSync(out)
  console.log({scope,candidate,original,selected:selected.length,unrun:7712-selected.length})
  for(const [index,test] of selected.entries()){
    try{
      const result=evaluate(binary,out,test)
      counts[result]++
      if(result==="recovered"||scope==="witness")console.log(test.id,result)
    }catch(error){
      counts[test.entry.refusal?"failedPriorRefusal":"failedPriorSuccess"]++
      console.error(test.id,error.message)
    }
    if((index+1)%250===0)console.log(index+1,"/",selected.length,counts)
  }
  console.log({scope,candidate,selected:selected.length,unrun:7712-selected.length,...counts})
  assert.equal(hashFile(binary),candidate,"Candidate executable changed during comparison")
  assert.equal(hashFile(archive),original,"Archive changed during comparison")
  const expected=selected.filter(test=>test.entry.refusal).length
  assert.equal(counts.unchanged,selected.length-expected,"Prior successes must be byte-identical")
  assert.equal(counts.recovered,expected,"Not all selected refusals produced valid observer reports")
}

const usage="node tools/public_rail/test_onward_recovery.cjs --xtask <candidate> --out <new directory> [--scope witness|refused|all]"
if(require.main===module){
  const str={type:"string"}
  const {values:v,tokens}=parseArgs({tokens:true,options:{xtask:str,out:str,scope:str,help:{type:"boolean"}}})
  if(v.help)console.log(usage)
  else{
    const scope=v.scope??"all"
    assert(v.xtask&&v.out&&tokens.length===Object.keys(v).length&&["all","witness","refused"].includes(scope),usage)
    compare(resolve(v.xtask),resolve(v.out),scope)
  }
}
