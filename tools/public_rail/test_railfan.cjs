// BDX-0081. Run offline with playwright-core and its installed Chromium.
// Set FRR_FIELD_GUIDE to the USB export directory, then node test_railfan.cjs.
const { chromium } = require(process.env.FRR_PLAYWRIGHT_CORE || "playwright-core")
const assert = require("node:assert/strict")
const { pathToFileURL } = require("node:url")
const { join } = require("node:path")

async function verify(page) {
  const errors = []
  page.on("pageerror", error => errors.push(error.message))
  page.on("request", request => {
    if (!/^(file|blob):/.test(request.url())) errors.push(request.url())
  })
  const get = selector => page.locator(selector)
  const text = selector => get(selector).textContent()
  const count = selector => get(selector).count()
  await page.goto(pathToFileURL(join(process.env.FRR_FIELD_GUIDE, "index.html")).href)
  assert.equal(await count("#products button"), 27)
  assert.match(await text("#fit"), /5 of 20 replay designs and 2 of 2/)
  await get("#payload").fill("80000")
  assert.match(await text("#fit"), /0 of 20 replay designs and 0 of 2/)
  await get("#payload").fill("90000")

  assert.match(await text("#match"), /BNSF · 0 owner entries, 4 rights/)
  const geo = await page.evaluate(async () => {
    const url = document.getElementById("geo").href
    if (!url.startsWith("blob:")) throw Error("expected local GeoJSON")
    return (await fetch(url)).json()
  })
  assert.equal(geo.features.length, 6)
  assert.equal(geo.features[0].properties.scope, "landmark search only")
  await get("#scanTitle").click()
  await get("#strip button").nth(3).click()
  // Jog immediately, even if the browser still reports NaN for duration.
  await get("#jog button").last().click()
  await page.waitForFunction(() => {
    const v = document.querySelector("video")
    return v.paused && v.currentTime >= 16 && v.readyState >= 2
  })
  assert.equal(await get("#review").isVisible(), false)
  await get("#play").click()
  await get("#mark").fill("pprx172023")
  await get("#mark").press("Enter")
  assert.match(await text("#weight"), /88,200/)
  await get("#mark").fill("172")
  await get("#mark").press("Enter")
  assert.match(await text("#lookupResult"), /2 results/)

  for (const [i, arcs, samples, cues] of [[0, 6, 114, 5], [1, 8, 109, 6]]) {
    await get("#sites button").nth(i).click()
    assert.equal(await count("#map path"), arcs)
    assert.equal(await count("#strip button"), samples)
    assert.equal(await count("#cues button"), cues)
    for (let j = 0; j < cues; j++) {
      await get("#cues button").nth(j).click()
      await page.waitForFunction(() =>
        [...document.querySelectorAll("#still,#zoom img")].every(im => im.complete && im.naturalWidth > 0))
    }
  }
  await get("#cues button").nth(3).click()
  assert.match(await text("#weight"), /88,400/)
  await get("#arc").selectOption("2")
  assert.match(await text("#props"), /THIRD/)
  await get("#related button").first().click()
  assert.equal(await count("#products button"), 6)
  await get("#family").selectOption("")
  await get("#ready").check()
  assert.equal(await count("#products button"), 20)
  await get("#find").fill("5202")
  assert.match(await text("#spec"), /16,002/)
  await get("#spec summary").click()
  assert.equal(await count("#spec details tr"), 6)
  await get("#play").click()
  await page.waitForFunction(() => {
    const v = document.querySelector("video")
    return !v.paused && v.currentTime >= 153.65 && v.readyState >= 2
  })
  await get("#play").click()
  await page.setViewportSize({ width: 390, height: 844 })
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390)
  assert.deepEqual(errors, [])
  console.log("Offline guide passed. Checked 2 videos, 11 cues, 223 samples, 14 links, GeoJSON, search, payload and R-1.")
}

async function main() {
  const browser = await chromium.launch({ executablePath: process.env.FRR_CHROMIUM })
  try {
    const page = await browser.newPage({ viewport: { width: 1340, height: 980 }, offline: true })
    await verify(page)
  } finally {
    await browser.close()
  }
}
main().catch(error => { console.error(error); process.exitCode = 1 })
