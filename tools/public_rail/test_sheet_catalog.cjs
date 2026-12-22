// The published sizes are read from the actual viewer. A supplied survey
// additionally checks every underlying product page, without network access.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const {join,basename}=require("node:path")
const {pathToFileURL}=require("node:url")
const {createHash}=require("node:crypto")
const catalog=require("./sheet_catalog.js")
const sheet=require("./sheet.js")
const line=require("./sheet_line.js")
const stock=require("./sheet_stock.js")
const {edition}=require("./formation.js")
const file=join(process.env.FRR_TWIN,"index.html")
const html=fs.readFileSync(file,"utf8")
const {models}=JSON.parse(html.split('id="payload">')[1].split("</script>")[0])
const cars=models.map(catalog.record)
const hopper="2900-open-top-hopper",well="53-husky-stack-car"
const find=id=>cars.find(c=>c.model.id===id)
const digest=p=>createHash("sha256").update(fs.readFileSync(p)).digest("hex")
const read=file=>fs.readFileSync(join(__dirname,"../../crates/frr-gen/cards",file+"-sl1-v1.toml"),"utf8")
const card=stock.cards(read("davis"),read("tedb"))

function sources(folder){
  const survey=JSON.parse(fs.readFileSync(join(folder,"survey.json"),"utf8"))
  assert.equal(survey.models.length,78)
  const byId=new Map(survey.models.filter(m=>m.dimensions).map(m=>[m.id,m]))
  assert.equal(byId.size,64)
  const paths=[join(folder,"../models"),join(folder,"../../railfan/railcars")]
  const hits=[0,0]
  for(const {size,...m} of models){
    assert.deepEqual(m,byId.get(m.id))
    const {source}=m
    assert.equal(basename(source.file),source.file)
    const matches=paths.map(p=>join(p,source.file)).map(p=>fs.existsSync(p)&&digest(p)===source.sha256)
    assert.equal(matches.filter(Boolean).length,1,m.id)
    hits[matches.indexOf(true)]++
  }
  assert.deepEqual(hits,[44,20])
  console.log("64 of 78 products with dimensions · 44 survey and 20 field guide HTML captures matched SHA-256 and all fields")
}

function exercise(s,expected){
  const plan=line.prepare(sheet.validate(s)),data=stock.bind(card,plan)
  const {events}=plan.model
  const pickup=events.find(e=>e.action.kind==="switch").i
  let pairs=0
  for(const [j,at,n,load,metres,kg,mmps] of [
    [0,pickup-1,8,720000,190,1140000,11080],
    [0,pickup,10,900000,232,1380000,11080],
    [1,events.length,9,0,211,450000,16000]
  ]){
    const {stock:actual}=stock.inspect(data,plan,line.project(plan,at),j)
    const base=catalog.assignment(actual,card.vehicles.empty.mass_kg,plan.trains[j].speed)
    assert.deepEqual([base.count,base.payload,base.mass,base.length,base.speed,base.ms],
      [n,load,kg,metres*1000,mmps,Math.ceil(metres*1e6/mmps)].map(BigInt))
    const distribution={}
    let short=0
    for(const c of cars){
      const d=c.model.dimensions
      const rating=Math.floor(d.limit_lb*.45359237)
      assert.equal(Number(c.capacity),rating)
      for(const minimum of [false,true]){
        const z=catalog.compare(base,c,minimum)
        const need=Math.ceil(load/rating)
        const count=minimum&&load?need:n,slack=count*rating-load
        assert.deepEqual([z.minimum,z.count,z.smallest,z.largest,z.slack],
          [need?BigInt(need):null,BigInt(count),BigInt(Math.floor(load/count)),BigInt(Math.ceil(load/count)),BigInt(slack)])
        const length=22000+count*d.length_mm
        assert.equal(z.length,BigInt(length))
        assert.equal(z.ms,BigInt(Math.ceil(length*1000/mmps)))
        assert.equal(z.ms-z.dt,base.ms)
        assert.equal(z.mass,slack<0?null:BigInt(180000+load+Math.round(count*d.light_lb*.45359237)))
        if(minimum&&load){
          assert.ok(z.largest<=c.capacity&&slack>=0&&slack<rating)
          distribution[count]=(distribution[count]??0)+1
        }
        if(slack<0)short++
        pairs++
      }
    }
    if(j){
      assert.equal(short,0)
      assert.deepEqual(distribution,{})
    }else{
      assert.equal(short,13)
      if(n===10){
        assert.deepEqual(distribution,{9:26,10:25,11:7,12:2,13:4})
        const more=catalog.compare(base,find(well),true),fewer=catalog.compare(base,find(hopper),true)
        assert.deepEqual([more.length,more.ms,more.slack],[302644n,27315n,19884n])
        assert.deepEqual([fewer.length,fewer.ms,fewer.slack],[145444n,13127n,59544n])
        for(const c of cars){
          const z=amount=>catalog.compare({...base,payload:amount},c,true)
          const exact=10n*c.capacity
          assert.equal(z(exact).count,10n)
          assert.equal(z(exact+1n).count,11n)
          assert.equal(z(exact-1n).slack,1n)
        }
      }
    }
  }
  assert.equal(pairs,384)
  assert.equal(events.length,expected)
  console.log(s.schema,expected,"commits · 384 weight and length comparisons before and after pickup and on the empty return")
}

function invalid(){
  const altered=[
    m=>m.source.accepted=false,m=>m.source.sha256="unknown",m=>m.dimensions.light_lb++,
    m=>m.dimensions.length_basis="Truck centers",m=>m.dimensions.length_mm++,
    m=>m.published["Gross Rail Load"]="286,001 lbs",m=>m.published["Load Limit"]="2,35050 lbs",
    m=>m.published["Load Limit/Capacity"]="1,000 lbs",
    m=>{m.published["Load Limit"]="235,051 lbs";m.dimensions.limit_lb++}
  ]
  for(const change of altered){
    const m=structuredClone(find(hopper).model)
    change(m)
    assert.throws(()=>catalog.record(m),/whole-car/,String(change))
  }
  console.log(altered.length,"mismatched records refused · mass balance, conflicting ratings, length, capture")
}

assert.equal(cars.length,64)
assert.equal(new Set(models.map(m=>m.id)).size,64)
assert.equal(new Set(models.map(m=>m.source.sha256)).size,64)
if(process.env.FRR_SURVEY)sources(process.env.FRR_SURVEY)
exercise(require("../../fixtures/shortline/train-sheet-example.json").protected,57)
if(!process.argv.includes("--track-only"))exercise(require("../../fixtures/shortline/crew-sheet-example.json").protected,67)
invalid()

async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  const s=require("../../fixtures/shortline/crew-sheet-example.json").protected
  const pickup=s.commits.findIndex(e=>e.action.kind==="switch")+1
  try{
    const page=await b.newPage({offline:true,hasTouch:true,viewport:{width:1440,height:1100}})
    const errors=[]
    page.on("pageerror",e=>errors.push(e.stack))
    page.on("request",r=>{if(!/^(file|data|blob):/.test(r.url()))errors.push(r.url())})
    const el=id=>page.locator("#"+id)
    const text=id=>el(id).textContent()
    const choose=(id,value)=>el(id).selectOption(String(value))
    const plot=el("catalogPlot"),panel=el("stockCatalog")
    const frame=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
    const checkLayout=async width=>{
      await page.setViewportSize({width,height:width<500?850:1100})
      await frame()
      assert.equal(await el("sheet").evaluate(e=>e.scrollWidth-e.clientWidth),0)
      assert.ok(await plot.evaluate(e=>[...e.querySelectorAll("text")].every(t=>{
        const b=t.getBBox()
        return b.x>=-1&&b.x+b.width<=e.viewBox.baseVal.width+1
      })))
      if(process.env.FRR_SHOTS){
        await plot.scrollIntoViewIfNeeded()
        fs.writeFileSync(join(process.env.FRR_SHOTS,"catalog-"+width+".png"),
          width>500?await panel.screenshot():await page.screenshot(),{flag:"wx"})
      }
    }
    const url=pathToFileURL(file).href+"#sheet"
    await page.goto(process.env.FRR_LAUNCH?pathToFileURL(process.env.FRR_LAUNCH).href+"#sheet":url)
    await page.waitForURL(url)
    assert.equal(await text("edition"),edition)
    await el("showStock").click()
    await panel.locator(":scope > summary").click()
    await el("catalogSample").filter({hasText:/51 of 64/}).waitFor()
    await frame()
    assert.equal(await el("catalogModel").inputValue(),hopper)
    assert.equal(await plot.locator("circle").count(),65)
    assert.equal(await text("catalogRating"),"106,616 kg per car")
    assert.equal(await text("catalogClock"),"14.365 s (−6.574 s)")
    assert.equal(await text("catalogMass"),"1,311,105 kg")
    const initial=await text("sheetCount"),pay=await text("dutyPay")
    await checkLayout(1440)
    // Verify every selectable model including the source pin and the
    // quantity a real user sees on each side of the threshold.
    let refused=0
    for(const c of cars){
      await choose("catalogModel",c.model.id)
      assert.ok((await text("catalogSource")).includes(c.model.source.sha256))
      assert.equal(await text("catalogRating"),c.capacity.toLocaleString("en-US")+" kg per car")
      if(await text("catalogMass")==="Over load limit")refused++
    }
    assert.equal(refused,13)
    await choose("catalogModel",well)
    assert.equal(await text("catalogLoad"),"133,430 kg short in total")
    await el("catalogFew").press("Enter")
    assert.equal(await text("catalogClock"),"27.315 s (+6.376 s)")
    assert.equal(await text("catalogCount"),"Minimum 12 cars")
    assert.equal(await text("catalogLoad"),"19,884 kg spare in total")
    assert.equal(await plot.locator("rect").count(),24)
    assert.equal(await text("sheetCount"),initial)
    assert.equal(await text("dutyPay"),pay)
    await checkLayout(320)
    await choose("catalogFamily","open hopper")
    assert.equal(await el("catalogModel").locator("option").count(),2)
    await choose("catalogModel","dura-max")
    const first=await el("catalogModel").locator("option").first().getAttribute("value")
    assert.equal(first,hopper)
    await plot.scrollIntoViewIfNeeded()
    const p=await plot.locator("circle").first().boundingBox()
    await page.touchscreen.tap(p.x+p.width/2,p.y+p.height/2)
    assert.equal(await el("catalogModel").inputValue(),hopper)
    await choose("sheetJump",pickup-1)
    assert.match(await text("catalogBase"),/^720,000 kg across 8 cars/)
    await choose("sheetJump",pickup)
    assert.match(await text("catalogBase"),/^900,000 kg across 10 cars/)
    await choose("stockTrain",1)
    assert.ok(await el("catalogFew").isDisabled())
    assert.equal(await el("catalogKeep").getAttribute("aria-pressed"),"true")
    assert.match(await text("catalogBase"),/^Empty return/)
    await el("lineEnd").click()
    assert.equal(await text("dutyPay"),"$319.97")
    const download=page.waitForEvent("download")
    await el("sheetSave").click()
    const chunks=[]
    for await(const row of await(await download).createReadStream())chunks.push(row)
    assert.deepEqual(JSON.parse(Buffer.concat(chunks)),s)
    await el("sheetFile").setInputFiles({name:"local.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(s))})
    await el("sheetStatus").filter({hasText:"Local file"}).waitFor()
    assert.ok(await panel.isHidden())
    assert.equal(await plot.locator("circle").count(),0)
    assert.deepEqual(errors,[])
    console.log("64 archived models, 13 shortfalls, original / minimum, pickup and empty reversal, intact native JSON, 320 and 1440 px")
  }finally{await b.close()}
}
if(process.argv.includes("--browser"))browser().catch(e=>{console.error(e);process.exitCode=1})
