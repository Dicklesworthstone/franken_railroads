const assert=require("node:assert/strict")
const {data,book,deny}=require("./test_through_freight.cjs")
const {item}=require("./through_book.js")
const {build,endTime,motion}=require("./through_timeline.js")
const spec=require("./through_scenarios.js")
const {sites}=require("./work_book.js")
const g=require("./through_graph.js")

function checkReference(grid){
  const plan=build(item(grid,"42",15,8,0)),x=g.project(plan,7)
  assert.deepEqual(x.layout.meet,{a:[3,10],b:7,start:28493667,end:28527794,
    westMoves:28514606,westClears:28527794,overlap:34127})
  assert.deepEqual(x.rides.map(p=>p.name),["East"])
  assert.equal(x.stops.at(-1).to,spec.horizon)
  assert.equal(x.stops.at(-1).pending,true)
  const m=x.layout.meet,west=x.paths[1].route
  assert.equal(g.mark(x.layout,west,m.westMoves-1).state,"waiting")
  assert.deepEqual(g.mark(x.layout,west,m.westMoves).units,[7,2])
  assert.deepEqual(g.mark(x.layout,west,m.westClears-1).units,[7,2])
  assert.deepEqual(g.mark(x.layout,west,m.westClears).units,[2])
  const y=g.project(build(item(grid,"42",15,8,12)),7)
  assert.deepEqual(y.rides.map(p=>p.name),["East","E3","M3"])
  assert.equal(y.car.arrival,40558997)
  assert.equal(y.stops.length,3)
  const alt=g.project(build(item(grid,"42",null,null,0)),7)
  const view=g.windowFor(x,0,m.start,"2"),bounds=g.bounds(x,alt,0,view)
  assert.ok(bounds.end-bounds.start<11)
  deny("before train",()=>g.mark(x.layout,west,west.t.go-1),/Outside/)
  deny("after train",()=>g.mark(x.layout,west,west.t.tail+1),/Outside/)
  const bad=f=>{
    const next=build(item(grid,"42",15,8,0))
    f(next)
    return g.project(next,7)
  }
  deny("detached mill",()=>bad(p=>p.nodes[5]="unknown"),/Detached/)
  deny("same loop track",()=>bad(p=>p.routes[1].path[2].unit=3),/parallel/)
  deny("backwards section",()=>bad(p=>p.routes[2].path[0].to=p.nodes[2]),/reversed/)
  deny("wrong train",()=>bad(p=>{
    const card=p.cards.get(7)
    p.cards.set(7,{...card,c:{...card.c,visits:[{train:2}]}})
  }),/Disconnected/)
  console.log("East and West share the loop area for 34.127 seconds. West takes 13.188 seconds to clear.")
}
function exhaust(keys){
  const counts={days:0,overlaps:0,separate:0,traces:0,sections:0,knots:0,clipped:0,stops:0}
  for(const [i,key] of keys.entries()){
    const grid=book(key)
    if(key==="central")checkReference(grid)
    for(const arm of grid.rows.values()){
      if(!arm.state||i&&arm.entry.start===null)continue
      const p=build(arm),id=spec.cars[counts.days%19],x=g.project(p,id)
      const {layout:l}=x
      assert.equal(l.ordered.length,12)
      assert.equal(l.edges.size,12)
      const w=p.routes[1],east=p.routes[0]
      const track=w.path.find(it=>!east.path.some(k=>k.unit===it.unit))
      const inEast=east.path.find(it=>it.from===track.to),outEast=east.path.find(it=>it.to===track.from)
      const overlap=Math.min(track.clear,outEast.clear)-Math.max(inEast.enter,track.enter)
      assert.equal(l.meet.overlap,Math.max(0,overlap))
      counts[overlap>0?"overlaps":"separate"]++
      counts.days++
      for(const a of x.paths){
        counts.traces++
        const r=a.route,{t}=r,first=a.knots[0],last=a.knots.at(-1)
        assert.equal(first.at,t.go)
        assert.equal(first.head,first.rear)
        assert.equal(last.at,t.tail)
        assert.equal(last.head,last.rear)
        const fit=g.windowFor(x,t.id,t.go,"train")
        assert.deepEqual(g.clip(l,a,fit),a.knots)
        assert.equal(g.clip(l,a,{start:t.tail,end:spec.horizon}).length,0)
        assert.equal(g.clip(l,a,{start:spec.tick(-15),end:t.go}).length,0)
        const direction=Math.sign(last.head-first.head)
        for(const [k,n] of a.knots.entries()){
          if(k)assert.ok(n.at>a.knots[k-1].at)
          assert.ok((n.head-n.rear)*direction>=0)
          counts.knots++
        }
        for(const s of r.path){
          assert.equal(g.mark(l,r,s.enter).head,l.rows.get(s.from))
          assert.equal(g.mark(l,r,s.exit).head,l.rows.get(s.to))
          // The first integer millisecond at or beyond a boundary may
          // overshoot it by up to one movement tick.
          const a=motion(r,s.clear-1),b=motion(r,s.clear)
          assert.ok(a.tail<s.end&&b.tail>=s.end)
          assert.ok((g.mark(l,r,s.clear).rear-l.rows.get(s.to))*direction>=0)
          assert.ok(g.mark(l,r,s.clear-1).units.includes(s.unit))
          assert.ok(!g.mark(l,r,s.clear).units.includes(s.unit))
          counts.sections++
        }
        const at=endTime(r)
        assert.ok(g.mark(l,r,at).state==="drawing clear")
        const view=g.windowFor(x,t.id,at,"2")
        const slice=g.clip(l,a,view)
        assert.equal(slice[0].at,Math.max(t.go,view.start))
        assert.equal(slice.at(-1).at,Math.min(t.tail,view.end))
        counts.clipped++
        for(const stop of a.waits){
          assert.equal(g.mark(l,r,stop.at).state,"waiting")
          assert.equal(g.mark(l,r,stop.until-1).head,stop.point)
          assert.equal(g.mark(l,r,stop.until).state,"moving")
          counts.stops++
        }
      }
      const view=g.windowFor(x,0,l.meet.start,"2"),bounds=g.bounds(x,null,0,view)
      for(const a of x.paths)for(const k of g.clip(l,a,view)){
        for(const u of [k.head,k.rear])assert.ok(u>=bounds.start&&u<=bounds.end)
      }
      assert.deepEqual(x.rides.map(p=>p.id),x.car.visits.map(v=>v.train))
      for(const [i,a] of x.rides.entries()){
        assert.equal(x.stops[i].to,a.route.t.go)
        assert.equal(x.stops[i].from,i?x.rides[i-1].route.t.tail:spec.tick(-15))
      }
    }
    console.log(key,"cumulative",counts)
  }
  return counts
}
if(require.main===module){
  const counts=exhaust(Object.keys(sites))
  assert.equal(counts.days,data().stats.completed)
  assert.equal(counts.traces,11*counts.days)
  assert.ok(counts.separate>0&&counts.overlaps>0)
}
