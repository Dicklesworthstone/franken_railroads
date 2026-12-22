// BDX-0104. Price four real cells per seed, including a rate change that
// changes the price of waiting, and feed every native cut to the viewer.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join}=require("node:path")
const {execFileSync,spawnSync}=require("node:child_process")
const {experiment,compare,releaseTimes}=require("./crew_meet.cjs")
const {parse}=require("./sheet.js")

const xtask=process.env.FRR_XTASK
if(!xtask)throw Error("Set FRR_XTASK to a native xtask executable")
const dir=fs.mkdtempSync(join(process.env.BUILD_SSD,"scratch","crew-meet-"))
const authored=require("../../fixtures/shortline/replay-crew-pay.json")
function terms(name,edit){
  const copy=structuredClone(authored)
  for(const rate of copy.rates)rate.version++
  edit(copy.rates)
  const file=join(dir,name+".json")
  fs.writeFileSync(file,JSON.stringify(copy),{flag:"wx"})
  return file
}
const hourly=terms("wait",rates=>{
  for(const r of rates)r.activities.find(a=>a.activity==="other_mandatory_service").cents_per_hour+=1200
})
const out=join(dir,"hourly")
const rows=experiment({xtask,out,alternate:hourly,allCuts:true})
assert.deepEqual(rows.map(r=>r.seed),["7","42"])
for(const row of rows){
  assert.equal(row.extra_employee_ms,"1200000")
  assert.equal(row.extra_head_travel_ml,"0")
  assert.equal(row.base.work_effect_cents,"1600")
  assert.equal(row.alternate.work_effect_cents,"2000")
  assert.notEqual(row.base.rates_digest,row.alternate.rates_digest)
  // Four employees at +1200 cents/h for 15 vs 20 minutes.
  assert.deepEqual(row.rate_effect_cents,{control:"1200",protected:"1600"})
  assert.equal(row.interaction_cents,"400")
  assert.equal(row.combined_change_cents,"3200")
}
console.log("Seeds 7 and 42 · +$12/h preparation increases the work effect from $16 to $20")
const file=name=>join(out,name+".sheet.json")
const model=name=>parse(fs.readFileSync(file(name),"utf8"))
const control=model("42-control"),held=model("42-protected")
const protectedReport=JSON.parse(fs.readFileSync(join(out,"42-protected.report.json"),"utf8"))
assert.deepEqual(releaseTimes(control,held,protectedReport),rows[1].protected_trains)
for(const field of ["oseq","phase","round","target","origin"]){
  const wrong=structuredClone(protectedReport)
  const key=wrong.crew.actual.journals[0].released_by
  key[field]=typeof key[field]==="string"?held.source.trains[1].train:key[field]+1
  assert.throws(()=>releaseTimes(control,held,wrong),/No exact release/,field)
}
const absent=structuredClone(protectedReport)
absent.crew.plan.coverage[1].deadlines.pop()
assert.throws(()=>releaseTimes(control,held,absent),/Missing employee deadline/)
const repeated=structuredClone(protectedReport)
repeated.crew.plan.coverage[0].deadlines[1]=repeated.crew.plan.coverage[0].deadlines[0]
assert.throws(()=>releaseTimes(control,held,repeated),/repeated employee deadline/)
console.log("Refused five incorrect same-time release keys and two broken deadline assignments")
assert.throws(()=>compare(control,held,[held,control]),/changed the saved movement/)
assert.throws(()=>compare(control,model("42-protected-alternate")),/one rate card/)
assert.throws(()=>compare(control,model("crew-cut-66")),/completed/)
const kept=fs.readFileSync(file("42-control"))
assert.throws(()=>experiment({xtask,out}),{code:"EEXIST"})
assert.deepEqual(fs.readFileSync(file("42-control")),kept)
console.log("Refused crossed movements, mixed rates, partial work and output reuse")

const fixed=terms("fixed",rates=>{
  for(const r of rates)r.start_cents+=5
})
const missing=terms("missing",rates=>{rates.pop()})
const free=terms("free",rates=>{
  for(const r of rates){
    r.start_cents=0
    for(const a of r.activities)a.cents_per_hour=0
  }
})
for(const [name,alternate,effect,interaction] of [
  ["fixed",fixed,"1600","0"],["missing",missing,null,null],["free",free,"0","-1600"]]){
  for(const row of experiment({xtask,out:join(dir,name),alternate})){
    assert.equal(row.alternate.work_effect_cents,effect)
    assert.equal(row.interaction_cents,interaction)
    if(name==="missing"){
      assert.deepEqual(row.rate_effect_cents,{control:null,protected:null})
      assert.equal(row.combined_change_cents,null)
    }else if(name==="fixed"){
      assert.deepEqual(row.rate_effect_cents,{control:"20",protected:"20"})
    }else assert.equal(row.combined_change_cents,String(-BigInt(row.base.control_cents)))
  }
}
console.log("Start fees cancel, missing terms withhold differences, genuine zero cancels the $16 effect")

function invoke(seed,work){
  const dest=join(dir,seed+"-work-"+work)
  const child=spawnSync(process.execPath,[join(__dirname,"crew_meet.cjs"),"--xtask",xtask,"--out",dest,
    "--seed",seed,"--work-ms",String(work)],{encoding:"utf8"})
  assert.ifError(child.error)
  return {dest,...child}
}
function single(seed,work){
  const run=invoke(seed,work)
  assert.equal(run.status,0,run.stderr)
  const data=JSON.parse(run.stdout)
  assert.equal(data.length,1)
  assert.equal(data[0].seed,seed)
  return data[0]
}
assert.equal(single("18446744073709551615",180000).extra_employee_ms,"1200000")
for(const [seed,ms] of [["18446744073709551616",180000],["42",0],["42",1.5],["42","9007199254740993"]]){
  const bad=invoke(seed,ms)
  assert.equal(bad.status,1)
  assert.equal(bad.stdout,"")
  assert.match(bad.stderr,/Expected an unsigned 64-bit seed|Expected a positive whole number/)
  assert.equal(fs.existsSync(bad.dest),false)
}
console.log("Preserved maximum u64 seed and refused invalid seed and work inputs before export")
for(const [seed,boundary] of [["7",23756164],["42",23763878]]){
  // 60 s setup + 105 s of work + 60 s clearing meets the deadline exactly.
  const onTime=single(seed,105000),late=single(seed,105001)
  assert.equal(onTime.overruns,0)
  assert.equal(late.overruns,1)
  assert.deepEqual(onTime.protected_trains.map(t=>t.entry_delay_ms),["225000","225000"])
  assert.deepEqual(late.protected_trains.map(t=>t.entry_delay_ms),["225001","225001"])
  assert.equal(onTime.base.work_effect_cents,"1200")
  assert.equal(late.base.work_effect_cents,"1202")
  const margins=data=>data.protected_trains.find(t=>t.direction==="West").employees
  for(const step of [-1,0]){
    const atLimit=single(seed,boundary+step)
    assert.deepEqual(margins(atLimit),["201","202"].map(employee=>({employee,release_margin_ms:String(-step)})))
    assert.equal(atLimit.extra_employee_ms,String(4*(boundary+step+120000)))
    assert.equal(atLimit.protected_trains.find(t=>t.direction==="West").released_at_ms,String(27900000+step))
  }
  const refused=invoke(seed,boundary+1)
  assert.equal(refused.status,1)
  assert.equal(refused.stdout,"")
  assert.match(refused.stderr,/CrewHold.*LimitExceeded.*TourDuty.*used_ms: 28800001, limit_ms: 28800000/)
  assert.ok(!fs.readdirSync(refused.dest).some(name=>name.includes("protected")))
  console.log("Seed",seed,"· overrun +2 cents, final work duration",boundary,"ms, next millisecond refused")
}
const env={...process.env,FRR_SHEETS:join(out,"track-commits.jsonl"),FRR_DUTY_SHEETS:join(out,"commits.jsonl")}
for(const test of ["sheet","sheet_crew","sheet_line","sheet_shift"]){
  execFileSync(process.execPath,[join(__dirname,"test_"+test+".cjs")],{env,stdio:"inherit"})
}
console.log("Native sheets, checkpoints and reports in",dir)

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const {pathToFileURL}=require("node:url")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({offline:true,reducedMotion:"reduce"})
    const errors=[]
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("console",e=>{if(e.type()==="error")errors.push(e.text())})
    const current=join(process.env.FRR_TWIN,"index.html")
    await page.goto(pathToFileURL(process.env.FRR_LAUNCH||current).href+"#sheet")
    await page.waitForURL(pathToFileURL(current).href+"#sheet")
    const el=id=>page.locator("#"+id)
    const totals=()=>el("sheetAmounts").locator("tr").last().locator("td").allTextContents()
    for(const width of [1280,320]){
      await page.setViewportSize({width,height:900})
      await el("sheetFile").setInputFiles(file("42-protected-alternate"))
      await el("sheetStatus").filter({hasText:/Local file.*67 commits/}).waitFor()
      await el("sheetReference").waitFor({state:"hidden"})
      for(const [reference,identity,from,delta] of [
        [file("42-control-alternate"),/different records · same rate input/,"$315.97","+$20.00"],
        [file("42-protected"),/same non-pay records · different rate inputs/,"$319.97","+$16.00"],
        [file("42-control"),/different records · different rate inputs/,"$303.97","+$32.00"],
        [join(dir,"missing","42-protected-alternate.sheet.json"),/same non-pay records · different rate inputs/,"—","—"],
        [join(dir,"free","42-protected-alternate.sheet.json"),/same non-pay records · different rate inputs/,"$0.00","+$335.97"]]){
        await el("sheetRefFile").setInputFiles(reference)
        await el("sheetRefLabel").filter({hasText:identity}).waitFor()
        const digest=JSON.parse(fs.readFileSync(reference,"utf8")).crew_pay.digest
        await el("sheetRefSource").filter({hasText:digest}).waitFor({state:"attached"})
        assert.deepEqual(await totals(),[from,"$335.97",delta])
        assert.equal(await el("sheet").evaluate(e=>e.scrollWidth-e.clientWidth),0)
        if(delta==="+$20.00"&&process.env.FRR_SHOTS){
          fs.writeFileSync(join(process.env.FRR_SHOTS,"alternate-"+width+".png"),
            await el("sheetDifference").screenshot(),{flag:"wx"})
        }
      }
    }
    assert.deepEqual(errors,[])
    console.log("10 offline comparisons · separate time, rates, both, missing and zero · 1280 and 320 px")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
