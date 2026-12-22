// Stringline of the observed Shortline. Rows are ordered control points,
// not mileposts. Station leads, branches and the siding have different
// lengths. Evaluate both ends in exact route millimeters before plotting.
const {expect}=require("./work_book.js")
const {title,tick,horizon,yardNames}=require("./through_scenarios.js")
const {crossing,motion}=require("./through_timeline.js")
const {zoom}=require("./through_chart.js")
const mainNames=["West yard","West lead","Jct. fork","Mill fork","Loop W","Load fork","Loop E","East lead","East yard"]

function topology(plan){
  const [east,west]=plan.routes,path=east.path
  const main=[path[0].from,...path.map(p=>p.to)]
  expect(main.length===mainNames.length&&new Set(main).size===main.length&&
    main[0]===plan.nodes[1]&&main.at(-1)===plan.nodes[2],"Wrong Shortline spine")
  const loop=west.path.find(p=>p.from===main[6]&&p.to===main[4])
  expect(loop&&path[4].unit!==loop.unit&&path[5].unit!==loop.unit,"Missing parallel route")
  const ordered=main.map((key,i)=>({key,name:mainNames[i]}))
  for(const [terminal,junction,after] of [[3,2,false],[5,3,true],[4,5,true]]){
    const key=plan.nodes[terminal],neighbor=main[junction]
    const edge=r=>r.path.some(p=>p.from===key&&p.to===neighbor||p.from===neighbor&&p.to===key)
    expect(key&&!main.includes(key)&&plan.routes.some(edge),"Detached industrial lead")
    ordered.splice(ordered.findIndex(v=>v.key===neighbor)+Number(after),0,{key,name:yardNames[terminal]})
  }
  const rows=new Map(ordered.map(({key},i)=>[key,i]))
  expect(rows.size===ordered.length,"Two terminals coincide")
  const edges=new Map()
  for(const r of plan.routes){
    const sign=Math.sign(rows.get(r.path.at(-1).to)-rows.get(r.path[0].from))
    for(const p of r.path){
      const a=rows.get(p.from),b=rows.get(p.to)
      expect(Number.isInteger(a)&&Number.isInteger(b)&&(b-a)*sign>0,"Unknown or reversed section")
      const limits=[Math.min(a,b),Math.max(a,b)],prev=edges.get(p.unit)
      expect(!prev||prev[0]===limits[0]&&prev[1]===limits[1],"Section endpoints changed")
      edges.set(p.unit,limits)
    }
  }
  // Both *trains* occupy different routes between the same two switches.
  // A projected crossing on the graph is never a test for conflict.
  const meet={a:[path[4].unit,path[5].unit],b:loop.unit,
    start:Math.max(path[4].enter,loop.enter),end:Math.min(path[5].clear,loop.clear),
    westMoves:west.path[west.path.indexOf(loop)+1].enter,westClears:loop.clear}
  meet.overlap=Math.max(0,meet.end-meet.start)
  return {rows,ordered,edges,meet}
}
function ordinate(layout,r,mm){
  const p=r.path.find(p=>p.end>=mm)??r.path.at(-1)
  const a=layout.rows.get(p.from),b=layout.rows.get(p.to)
  const fraction=Math.max(0,Math.min(1,(mm-p.start)/p.length))
  return a+(b-a)*fraction
}
function mark(layout,r,at){
  expect(Number.isSafeInteger(at)&&at>=r.t.go&&at<=r.t.tail,"Outside physical movement")
  const v=motion(r,at)
  return {at,head:ordinate(layout,r,v.advance),rear:ordinate(layout,r,v.tail),
    state:v.clear?"clear":v.paused?"waiting":!v.head?"drawing clear":"moving",
    units:v.blocks.map(b=>b.unit)}
}
function trace(layout,r){
  const ticks=new Set([r.t.go,r.t.tail,crossing(r,r.length)])
  const waits=[]
  for(const [i,p] of r.path.entries()){
    ticks.add(p.enter);ticks.add(p.exit);ticks.add(p.clear)
    if(i&&p.enter>r.path[i-1].exit){
      waits.push({at:r.path[i-1].exit,until:p.enter,point:layout.rows.get(p.from),next:p.unit})
    }
  }
  const knots=[...ticks].sort((a,b)=>a-b).map(t=>mark(layout,r,t))
  return {id:r.t.id,name:title(r.t.id),route:r,knots,waits}
}
function project(plan,id){
  const layout=topology(plan)
  const paths=plan.routes.map(r=>trace(layout,r))
  const {c}=plan.cards.get(id)
  const rides=c.visits.map(v=>paths[v.train-1]),stops=[]
  let at=tick(-15),node=plan.nodes[c.booked[0]===1?1:2]
  for(const {route:r} of rides){
    expect(r.t.consist.includes(id)&&r.path[0].from===node&&at<=r.t.go,"Disconnected car trip")
    stops.push({from:at,to:r.t.go,station:layout.rows.get(node)})
    at=r.t.tail
    node=r.path.at(-1).to
  }
  if(c.arrival===null)stops.push({from:at,to:horizon,station:layout.rows.get(node),pending:true})
  else expect(at===c.arrival&&node===plan.nodes[c.booked[0]===1?5:4],"Arrival on the wrong train")
  return {layout,paths,rides,stops,car:c,station:layout.rows.get(node),work:plan.work}
}
function clip(layout,path,view){
  const {route:r,knots}=path
  const from=Math.max(view.start,r.t.go),to=Math.min(view.end,r.t.tail)
  if(from>=to)return []
  return [mark(layout,r,from),...knots.filter(k=>k.at>from&&k.at<to),mark(layout,r,to)]
}
function windowFor(graph,selected,at,minutes){
  if(minutes!=="train")return zoom(at,Number(minutes))
  const {t}=graph.paths[selected-1].route
  const pad=Math.round((t.tail-t.go)/14)
  return {start:Math.max(tick(-15),t.go-pad),end:Math.min(horizon,t.tail+pad)}
}
// In a two-minute closeup, fit all the visible heads and rears. Include
// the reference if enabled, so clipping never implies it is absent.
function bounds(day,other,selected,view){
  const last=day.layout.ordered.length-1
  const full={start:0,end:last}
  if(view.end-view.start>120000)return full
  const ys=[]
  const add=(run,paths)=>{
    for(const p of paths)for(const k of clip(run.layout,p,view))ys.push(k.head,k.rear)
  }
  add(day,day.paths)
  if(other)add(other,selected?[other.paths[selected-1]]:other.rides)
  if(!ys.length)return full
  const start=Math.max(0,Math.min(last-3,Math.floor(Math.min(...ys))-1))
  return {start,end:Math.min(last,Math.max(start+3,Math.ceil(Math.max(...ys))+1))}
}
module.exports={topology,mark,ordinate,project,clip,windowFor,bounds}
