// Verify the site's actual static files, serve them through the local
// Bun server, and open every home-page simulator entry with Chromium.
const assert=require("node:assert/strict")
const fs=require("node:fs")
const path=require("node:path")
const {spawn}=require("node:child_process")
const {once}=require("node:events")
const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
const {edition}=require("./formation.js")
const web=path.resolve(__dirname,"../../web")
const out=path.resolve(web,process.env.OUT_DIR||"out")
const read=name=>fs.readFileSync(path.join(out,name))
function files(){
  const input=fs.readFileSync(process.env.SIMULATOR||path.join(web,"data/simulator.html"))
  const served=read("simulator/index.html"),at=input.indexOf("</title>")+8
  const added=served.length-input.length
  assert.ok(at>=8&&added>0)
  assert.ok(served.subarray(0,at).equals(input.subarray(0,at)))
  assert.ok(served.subarray(at+added).equals(input.subarray(at)))
  assert.match(served.toString("utf8",at,at+added),/og:image/)
  const home=read("index.html").toString()
  const client=home.match(/<script type="module" src="([^"]+)"/)?.[1]
  assert.ok(client)
  const stage=read(client).toString().match(/import\("\.\/(stage-[A-Za-z0-9_-]+\.js)"\)/)?.[1]
  assert.ok(stage,"Expected the home page to load the stage on demand")
  const line=read(path.join(path.dirname(client),stage)).toString().match(/\/assets\/line\.[A-Za-z0-9_-]+\.json/)?.[0]
  assert.ok(line)
  assert.equal(JSON.parse(read(line)).edition,edition)
  assert.ok(read(line).equals(fs.readFileSync(path.join(web,"data/stage/line.json"))))
  const links=new Set([...home.matchAll(/href="(\/simulator\/[^"]*)"/g)].map(x=>x[1]))
  assert.deepEqual(links,new Set(["/simulator/","/simulator/#suspension","/simulator/#crosslevel",
    "/simulator/#brakes","/simulator/#freight"]))
  console.log("Stage",line,edition,"and intact simulator bytes around",added,"bytes of share metadata")
  return links
}
async function browse(base,links){
  assert.equal(new URL(base).hostname,"127.0.0.1")
  const browser=await chromium.launch({executablePath:process.env.FRR_CHROMIUM,args:["--enable-unsafe-swiftshader"]})
  try{
    const errors=[]
    const context=await browser.newContext({reducedMotion:"reduce",viewport:{width:1410,height:1024}})
    await context.route(/^https?:/,async r=>{
      if(new URL(r.request().url()).origin===new URL(base).origin)return r.continue()
      errors.push("External URL "+r.request().url())
      await r.abort()
    })
    for(const link of links){
      const page=await context.newPage()
      page.setDefaultTimeout(60000)
      page.on("pageerror",e=>errors.push(e.message))
      page.on("response",r=>{if(r.status()>=400)errors.push(r.status()+" "+r.url())})
      if(link.endsWith("#freight")){
        await page.goto(new URL("/#desk",base).href)
        const target=page.locator('#desk a[href="/simulator/#freight"]')
        assert.match(await target.textContent(),/Follow car 7/)
        await target.click()
        await page.waitForURL(new URL(link,base).href)
        await page.locator("#freight[open] #tfClock").waitFor()
        assert.match(await page.locator("#tfCarHead").textContent(),/Car 7.*No arrival/)
        assert.equal(await page.locator("#tfError").textContent(),"")
        await page.locator('#tfChanges [data-bit="8"]').click()
        await page.locator('#tfChanges [data-bit="4"]').click()
        assert.match(await page.locator("#tfCarHead").textContent(),/11:15:58.997/)
      }else{
        await page.goto(new URL(link,base).href)
        const lens=page.locator("#lens")
        if(link.endsWith("#brakes"))assert.equal(await lens.inputValue(),"brake")
        if(/#(suspension|crosslevel)$/.test(link)){
          assert.equal(await lens.inputValue(),"ride")
          assert.equal(await page.locator("#rideDepth").inputValue(),link.endsWith("#crosslevel")?"8":"5")
        }
      }
      assert.equal(await page.locator("#edition").textContent(),edition)
      await page.evaluate(()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok))))
      assert.deepEqual(errors,[])
      console.log("Opened",link,edition)
      await page.close()
    }
  }finally{await browser.close()}
}
async function test(){
  const links=files()
  const server=spawn("bun",["src/serve.ts"],{cwd:web,env:{...process.env,PORT:"0",OUT_DIR:out},
    stdio:["ignore","pipe","inherit"]})
  const exit=once(server,"exit")
  console.log("Loopback server PID",server.pid)
  try{
    const base=await new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error("Local site did not start")),30000)
      server.once("error",reject)
      server.once("exit",()=>{clearTimeout(timer);reject(Error("Local site ended"))})
      let log=""
      server.stdout.on("data",bytes=>{
        log+=bytes
        const match=log.match(/http:\/\/127\.0\.0\.1:\d+\//)
        if(match){clearTimeout(timer);resolve(match[0])}
      })
    })
    await browse(base,links)
  }finally{
    if(server.pid&&server.exitCode===null&&server.signalCode===null)server.kill("SIGTERM")
    if(server.pid)await exit
  }
}
test().catch(e=>{console.error(e);process.exitCode=1})
