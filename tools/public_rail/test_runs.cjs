// BDX-0084. Run with FRR_TWIN pointing to an offline export.
const fs=require("node:fs")
const assert=require("node:assert/strict")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const {project,experiment,profile}=require("./link_run.js")
const dir=process.env.FRR_TWIN
const pageFile=require("./legacy_page.cjs")(dir)
const html=fs.readFileSync(pageFile,"utf8")
const layers=html.includes('href="../us-runs/layers.json"')?join(dir,"..","us-runs"):dir
const data=JSON.parse(html.split('id="payload">')[1].split("</script>")[0])
const m=data.models.find(v=>v.id==="28600-gallon-crude-oil-tank-car")
const defaults={cars:18,engines:2,load:.8,grade:0,rolling:.002,mph:18,efficiency:.33}
function measure(r,rev=false,options={}){
  return experiment(r,rev,data.engine,m,{...defaults,...options})
}
function cases(){
  const row=[1,"X","M","",1,1,2,3,[[[0,0,2000],[.01,0,0]]],"a".repeat(64)]
  const line=project(row)
  assert.ok(Math.abs(line.length-1113.19490793)<1e-6)
  const up=measure(line,false,{grade:.02}), down=measure(line,true,{grade:.02})
  assert.ok(up.total.gallons>0)
  assert.equal(down.total.gallons,null)
  assert.ok(down.k.brake>0)
  assert.equal(down.route.from,3)
  assert.equal(down.route.to,2)
  assert.equal(down.route.path[0][3],up.route.path[1][3])
  assert.ok(Math.abs(up.total.elapsed-(line.length*Math.hypot(1,.02)-up.k.length)/(.44704*18))<1e-7)
  assert.equal(measure(line,false,{mph:60,grade:.04}).total,null)
  const changed=(i,value)=>{const copy=[...row];copy[i]=value;return copy}
  assert.deepEqual(project(changed(8,[[[0,0],[0,0],[.01,0]]])),line)
  for(const v of [[],[[],[]],[[[0,0],[0,0]]],[[[0,0],[null,0]]],[[[0,0],[2,0]]]]){
    assert.throws(()=>project(changed(8,v)))
  }
  for(const [i,v] of [[6,null],[2,"F"],[9,null],[5,-1]])assert.throws(()=>project(changed(i,v)))
  assert.throws(()=>profile(line,false,NaN))
  assert.throws(()=>experiment(line,false,data.engine,{...m,dimensions:{...m.dimensions,light_lb:2}},defaults))
  const short=measure(project(changed(8,[[[0,0],[.0001,0]]])))
  assert.equal(short.fits,false)
  assert.equal(short.total,null)
  console.log("Ground independence, direction, SI distance and fuel, marine, invalid, short and contradictory cases.")
}
function census(){
  const classes={},reject={},ids=new Set()
  let min=Infinity,max=0
  const samples={}
  for(const [region,size] of Object.entries(data.rail.states)){
    const src=fs.readFileSync(join(layers,"lines-"+region+".js"),"utf8")
    const rows=JSON.parse(src.slice(src.indexOf("=")+1,-2))
    assert.equal(rows.length,size)
    for(const row of rows){
      assert.ok(!ids.has(row[0]))
      ids.add(row[0])
      const c=classes[row[2]]??={rows:0,single:0,standard:0}
      c.rows++
      let r
      try{r=project(row)}catch(e){
        reject[e.message]=(reject[e.message]||0)+1
        continue
      }
      min=Math.min(min,r.length)
      max=Math.max(max,r.length)
      const standard=measure(r),single=measure(r,false,{engines:1,cars:1})
      const reversed=measure(r,true)
      assert.equal(reversed.fits,standard.fits)
      assert.equal(reversed.total?.gallons,standard.total?.gallons)
      assert.equal(reversed.route.path.at(-1)[0],r.length)
      assert.ok(single.fits||!standard.fits)
      if(single.total)c.single++
      if(standard.total)c.standard++
      if(region==="CA"&&r.net==="M"){
        const key=standard.fits?"long":single.fits?"medium":"short"
        samples[key]??=[r.id,r.length]
      }
    }
  }
  console.log({classes,reject,min,max,samples})
  assert.equal(ids.size,235703)
  assert.deepEqual(reject,{"Marine connection":5})
  for(const [key,expected] of [["single",223174],["standard",128075]]){
    const total=Object.values(classes).reduce((n,c)=>n+c[key],0)
    console.log(key,total)
    assert.equal(total,expected)
  }
  assert.deepEqual(classes.M,{rows:81529,single:80064,standard:61998})
}
async function check(page){
  const errors=[]
  page.on("pageerror",e=>{errors.push(e.message);console.error(e.stack)})
  page.on("request",r=>{if(!/^(blob|file):/.test(r.url())) errors.push(r.url())})
  const loc=id=>page.locator("#"+id)
  async function checkAction(id){
    if(errors.length){
      const range=await loc("station").evaluate(t=>[t.min,t.value,t.max])
      assert.fail(id+" at "+JSON.stringify(range)+": "+errors.join(", "))
    }
  }
  const click=async id=>{await loc(id).click();await checkAction(id)}
  const fill=async(id,v)=>{await loc(id).fill(String(v));await checkAction(id+"="+v)}
  const text=id=>loc(id).textContent()
  const result=()=>page.evaluate(async()=>{
    const link=document.querySelector("#saveRun")
    if(!link.href.startsWith("blob:")) throw Error("No experiment")
    return (await fetch(link.href)).json()
  })
  async function select(id){
    await fill("filter",id)
    await page.waitForFunction(id=>document.querySelector("#onRail").textContent.includes(id),String(id))
    await click("onRail")
    assert.equal((await result()).arc,id)
  }
  await page.goto(pathToFileURL(pageFile).href)
  await click("map")
  await select(316552)
  const flat=await result()
  assert.equal(flat.assumed_travel_grade,0)
  assert.equal(flat.rail_elevation_m,null)
  assert.equal(flat.measured_grade,null)
  assert.ok(Math.abs(flat.horizontal_m-607.3017576)<.0001)
  assert.equal(flat.whole_train_run.start_m,flat.train_m)
  assert.ok(flat.whole_train_run.diesel_US_gal>0)
  await fill("grade",2)
  const climb=await result()
  assert.ok(climb.wheel_kw>flat.wheel_kw)
  assert.ok(climb.whole_train_run.diesel_US_gal>flat.whole_train_run.diesel_US_gal)
  await click("reverse")
  const downhill=await result()
  assert.equal(downhill.assumed_travel_grade,-.02)
  assert.deepEqual([downhill.from,downhill.to],[flat.to,flat.from])
  assert.equal(downhill.whole_train_run.diesel_US_gal,null)
  assert.ok(downhill.brake_required_N>0)
  await click("play")
  await page.waitForFunction(()=>document.querySelector("#trip").textContent.includes("Fuel use unavailable"))
  await click("play")
  assert.ok(Number(await loc("station").inputValue())>downhill.whole_train_run.start_m)
  await click("reverse")
  await fill("mph",60)
  assert.equal((await result()).whole_train_run,null)
  assert.ok(await loc("play").isDisabled())
  await fill("mph",18)
  await click("backMap")
  await select(323927)
  assert.ok(await loc("play").isDisabled())
  assert.equal((await result()).whole_train_run,null)
  await fill("cars",1)
  await fill("engines",1)
  assert.ok(await loc("play").isEnabled())
  await loc("rate").selectOption("20")
  await click("play")
  await page.waitForFunction(()=>document.querySelector("#play").textContent==="Run again")
  assert.ok(Math.abs(Number(await loc("station").inputValue())-(await result()).horizontal_m)<1e-6)
  await loc("rate").selectOption("1")
  await click("play")
  await page.waitForFunction(()=>document.querySelector("#trip").textContent.includes("estimated since start")&&
    Number(document.querySelector("#station").value)<100)
  await click("play")
  await click("backMap")
  await select(323994)
  assert.equal((await result()).fits,false)
  assert.equal((await result()).estimated_diesel_US_gal_h,null)
  assert.ok(await loc("play").isDisabled())
  await click("backMap")
  await loc("state").selectOption("WA")
  await fill("filter",323398)
  await page.waitForFunction(()=>document.querySelector("#onRail").textContent.includes("Marine"))
  assert.ok(await loc("onRail").isDisabled())
  await click("loop")
  assert.match(await text("title"),/Tehachapi/)
  assert.ok(await loc("lower").isVisible())
  assert.ok(await loc("play").isEnabled())
  await click("lower")
  assert.ok(Math.abs(Number(await loc("station").inputValue())-data.route.path[data.route.cross[0]][0])<.001)
  assert.deepEqual(errors,[])
  console.log("Offline playback, grade reversal, exported fuel and braking, force refusal, full endpoint, short, marine and Tehachapi return passed.")
}
async function browser(){
  const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const page=await b.newPage({viewport:{width:1350,height:900},offline:true})
    page.setDefaultTimeout(90000)
    await check(page)
  }finally{await b.close()}
}
cases()
if(process.argv.includes("--census")) census()
if(process.argv.includes("--browser")) browser().catch(e=>{console.error(e);process.exitCode=1})
