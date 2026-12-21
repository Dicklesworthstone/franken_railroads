// BDX-0096. Offline end-to-end test on the installed national edition.
const assert=require("node:assert/strict")
const {readFileSync}=require("node:fs")
const {join}=require("node:path")
const {pathToFileURL}=require("node:url")
const original=require("./legacy_page.cjs")
const {edition}=require("./formation.js")
const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
const root=process.env.FRR_LEGACY_ROOT
const names=["twin","twin-repeat","us-3d","us-3d-repeat","mojave","us-runs-repeat","us-runs"]
const url=folder=>pathToFileURL(join(root,folder,"index.html")).href

async function browser(){
  const b=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const current=url("current")
    const build=readFileSync(join(root,"current/index.html"),"utf8").match(/id="edition" data-build="([a-f0-9]{64})"/)[1]
    const page=await b.newPage({offline:true,viewport:{width:1150,height:800}})
    const errors=[]
    page.setDefaultTimeout(90000)
    page.on("request",r=>{if(!/^(file|blob|data):/.test(r.url()))errors.push(r.url())})
    page.on("pageerror",e=>errors.push(e.stack))
    for(const name of names){
      const archived=original(join(root,name))
      assert.match(archived,/archived-[a-f0-9]{64}\.html$/)
      assert.ok(readFileSync(archived,"utf8").includes('id="payload">'))
      await page.goto(url(name))
      await page.waitForURL(current+"#distributed")
      await page.waitForFunction(()=>document.querySelector("#stage canvas")?.dataset.ready==="true")
      assert.equal(await page.locator("#edition").textContent(),edition)
      assert.equal(await page.locator("#edition").getAttribute("data-build"),build)
      assert.ok(await page.locator("#demoRide").isVisible())
      assert.deepEqual(errors,[])
      console.log(name,edition,build)
    }
    // The current code still reads layers beside the retired us-runs page.
    await page.locator("#map").click()
    await page.locator("#filter").fill("316552")
    await page.waitForFunction(()=>document.querySelector("#onRail").textContent.includes("316552"))
    await page.locator("#onRail").click()
    assert.match(await page.locator("#title").textContent(),/316552/)
    assert.deepEqual(errors,[])
    console.log("7/7 forwarded, original digests verified, selected California arc in the national viewer, no network.")
  }finally{await b.close()}
}
browser().catch(e=>{console.error(e);process.exitCode=1})
