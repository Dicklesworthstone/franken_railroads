// BDX-0096. Offline end-to-end test on the installed national edition.
const assert=require("node:assert/strict")
const {readFileSync,lstatSync,readdirSync}=require("node:fs")
const {join,dirname}=require("node:path")
const {createHash}=require("node:crypto")
const {pathToFileURL}=require("node:url")
const original=require("./legacy_page.cjs")
const {edition}=require("./formation.js")
const {chromium}=require(process.env.FRR_PLAYWRIGHT_CORE||"playwright-core")
const root=process.env.FRR_LEGACY_ROOT
const names=["twin","twin-repeat","us-3d","us-3d-repeat","mojave","us-runs-repeat","us-runs"]
const url=folder=>pathToFileURL(join(root,folder,"index.html")).href

// Verify the visible index inventory before exercising it. Merely finding
// the forwarders misses a forgotten full page or a missing older bookmark.
function inventory(folder,national){
  const digest=data=>createHash("sha256").update(data).digest("hex")
  function regular(path){
    assert.ok(lstatSync(path).isFile(),"Expected regular file at "+path)
    return readFileSync(path)
  }
  // The seven legacy checks below first establish that the Mojave
  // forwarder agrees with publish.launcher and that its source is intact.
  const redirect=regular(join(root,"mojave/index.html"))
  const live=regular(join(folder,"current/index.html"))
  const text=live.toString("utf8")
  const stamp=/<span id="edition" data-build="([a-f0-9]{64})">(BDX-\d+)<\/span>/
  const match=text.match(stamp)
  assert.ok(match&&match[2]===edition&&text.includes('id="relief">'))
  assert.equal(text.split('id="edition"').length,2)
  const build=digest(text.replace(stamp,'<span id="edition">$2</span>'))
  assert.equal(match[1],build)
  // A same-edition preview can have a different build. Verify every
  // displaced page in current, including its exact byte-addressed name.
  const archived=[],history=join(folder,"current")
  for(const filename of readdirSync(history).sort()){
    if(filename.startsWith(".")||filename==="index.html"||!/[.]html?$/i.test(filename))continue
    const path=join(history,filename),bytes=regular(path)
    assert.equal(filename,"archived-"+digest(bytes)+".html",path)
    const source=bytes.toString("utf8"),prior=source.match(stamp)
    assert.ok(prior,"Missing archived edition in "+path)
    assert.equal(prior[1],digest(source.replace(stamp,'<span id="edition">$2</span>')),path)
    archived.push({path,version:prior[2],id:prior[1]})
  }
  const forwarded=[],copies=[]
  for(const name of readdirSync(folder).sort()){
    if(name.startsWith(".")||name==="current")continue
    const dir=join(folder,name),index=join(dir,"index.html")
    if(!lstatSync(dir).isDirectory()){
      assert.ok(!lstatSync(dir).isSymbolicLink(),"Unexpected link "+dir)
      continue
    }
    if(!lstatSync(index,{throwIfNoEntry:false}))continue
    const data=regular(index)
    if(data.equals(live)){copies.push(name);continue}
    assert.ok(data.equals(redirect),"Unexpected active edition at "+index)
    const archives=readdirSync(dir).filter(f=>f.startsWith("archived-")&&f.endsWith(".html"))
    assert.equal(archives.length,1,dir)
    assert.equal(archives[0],"archived-"+digest(regular(join(dir,archives[0])))+".html")
    forwarded.push(name)
  }
  const repeats=n=>["a","b"].map(s=>"verification-"+n+"-final-"+s)
  assert.deepEqual(copies,[],"Verification pages belong outside the installation")
  const both=["axles","coupled","f3d","sierra"]
  const historical=national?[...names,"mojave-repeat","mojave-pass","mojave-preview",
    ...both.flatMap(s=>["mojave-"+s,"mojave-"+s+"-repeat"]),
    ...["0091","0092","0093","0094","0095","0097","0098","0099","0103","0104"].flatMap(repeats)]:
    [...both,"motion"].map(s=>"mojave-"+s)
  for(const name of historical)assert.ok(forwarded.includes(name),"Missing "+name)
  return {build,forwarded,archived}
}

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
    if(process.argv.includes("--all")){
      const ssd=dirname(dirname(process.env.FRR_STANDALONE))
      for(const folder of [root,ssd]){
        const national=folder===root
        const {forwarded,build:expected,archived}=inventory(folder,national)
        // The archive label was introduced in BDX-0104. Earlier pages
        // can only be identified by their path and historical build.
        const labelled=archived.filter(a=>Number(a.version.slice(4))>=104)
        for(const {path,version,id} of labelled){
          const work=Number(version.slice(4))>=105
          await page.goto(pathToFileURL(path).href+(work?"#work":"#sheet"))
          const label="Archive · use Start.html"
          await page.locator(work?"#workEdition":"#sheetEdition").waitFor()
          assert.equal(await page.title(),"FrankenRailroads · "+label+" · "+version)
          assert.equal(await page.locator("#editionSource").textContent(),label)
          assert.equal(await page.locator("#edition").getAttribute("data-build"),id)
          assert.equal(await page.locator("#sheetEdition").textContent(),version+" · "+label)
          if(work)assert.equal(await page.locator("#workEdition").textContent(),version+" · "+label)
          assert.deepEqual(errors,[])
        }
        console.log(folder,archived.length,"archived builds verified,",labelled.length,"opened with archive labels")
        const target=pathToFileURL(join(folder,"current","index.html")).href+"#distributed"
        const home=national?dirname(dirname(folder)):folder
        let checked=0
        for(const path of [join(home,"Start.html"),...forwarded.map(name=>join(folder,name,"index.html"))]){
          await page.goto(pathToFileURL(path).href)
          await page.waitForURL(target)
          await page.waitForFunction(()=>document.querySelector("#stage canvas")?.dataset.ready==="true")
          assert.equal(await page.locator("#edition").textContent(),edition)
          assert.equal(await page.locator("#edition").getAttribute("data-build"),expected)
          assert.equal(await page.locator("#editionSource").textContent(),national?"National":"Standalone")
          assert.ok(await page.locator("#demoSeparation").isVisible())
          assert.ok(await page.locator("#sheetButton").isVisible())
          assert.deepEqual(errors,[])
          checked++
        }
        console.log(folder,"Start.html and",checked-1+"/"+forwarded.length,"bookmarks",edition,expected)
        const start=pathToFileURL(join(home,"Start.html")).href
        for(const mode of ["sheet","work","freight","separation","not-a-mode"]){
          await page.goto(start+"#"+mode)
          await page.waitForURL(target.replace("#distributed","#"+(mode==="not-a-mode"?"distributed":mode)))
          await page.waitForFunction(()=>document.querySelector("#stage canvas")?.dataset.ready==="true")
          assert.equal(await page.locator("#edition").getAttribute("data-build"),expected)
          assert.equal(await page.locator("#sheet").isVisible(),mode==="sheet")
          if(mode==="sheet"){
            assert.equal(await page.locator("#sheetEdition").textContent(),edition+" · "+(national?"National":"Standalone"))
            assert.ok(await page.locator("#sheetEdition").isVisible())
            assert.match(await page.locator("#sheetText").textContent(),/24 min 9.901 s/)
            assert.equal(await page.locator("#sheetCrew").getAttribute("aria-pressed"),"true")
            assert.ok(await page.locator("#linePanel").isVisible())
            await page.locator("#lineEnd").click()
            assert.match(await page.locator("#sheetComparison").textContent(),/\+\$16\.00/)
            assert.equal(await page.locator("#dutyStatus").textContent(),"0 open · 4 released")
            await page.locator("#sheetTrack").click()
            assert.match(await page.locator("#sheetText").textContent(),/24 min 9.901 s/)
          }
          assert.equal(await page.locator("#work").isVisible(),mode==="work")
          if(mode==="work"){
            await page.locator("#wkTotal").waitFor()
            assert.equal(await page.locator("#workEdition").textContent(),edition+" · "+(national?"National":"Standalone"))
            assert.equal(await page.locator("#wkTotal").textContent(),"$110.49")
          }
          assert.equal(await page.locator("#freight").isVisible(),mode==="freight")
          if(mode==="freight"){
            await page.locator("#tfBody").waitFor()
            assert.equal(await page.locator("#tfEdition").textContent(),edition+" · "+(national?"National":"Standalone"))
            assert.match(await page.locator("#tfContext").textContent(),/Central main.*seed 42.*P0/)
            assert.match(await page.locator("#tfCarHead").textContent(),/Car 7.*No arrival/)
          }
          if(mode==="separation")assert.ok(await page.locator("#gapReload").isVisible())
          assert.deepEqual(errors,[])
        }
        console.log(folder,"direct sheet, work, freight and separation, unknown mode returned to distributed")
        const scratch=process.env[national?"FRR_CHECK_ROOT":"FRR_STANDALONE_CHECK_ROOT"]
        assert.ok(scratch,"Set both verification roots to check the two builds away from current")
        function fileKey(path){
          const info=lstatSync(path,{bigint:true})
          assert.ok(info.isFile(),"Expected a regular build file at "+path)
          return info.dev+"/"+info.ino
        }
        const visited=new Set([fileKey(join(folder,"current/index.html"))])
        for(const suffix of ["a","b"]){
          const check=join(scratch,"verification-"+edition.slice(4)+"-final-"+suffix,"index.html")
          const id=fileKey(check)
          assert.ok(!visited.has(id),"Builds share a file at "+check)
          visited.add(id)
          assert.deepEqual(readFileSync(check),readFileSync(join(folder,"current/index.html")))
          const path=pathToFileURL(check).href
          await page.goto(path+"#sheet")
          await page.locator("#sheetEdition").waitFor()
          assert.equal(await page.locator("#edition").getAttribute("data-build"),expected)
          assert.equal(await page.locator("#sheetEdition").textContent(),edition+" · Verification copy")
          assert.deepEqual(errors,[])
        }
      }
    }
  }finally{await b.close()}
}
browser().catch(e=>{console.error(e);process.exitCode=1})
