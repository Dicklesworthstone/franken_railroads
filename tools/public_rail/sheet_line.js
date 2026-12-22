// Read-only dispatcher projection. A physical section lives until an actual
// rear-clear key. Interpolated positions never acquire or release anything.
const {at}=require("./sheet.js")
const clamp=(n,min,max)=>n<min?min:n>max?max:n

// Rightmost included event, including all phases at exactly t. The manual
// event cursor can also select a *proper prefix* of that same tick.
function indexAt(events,t){
  if(typeof t!=="bigint")throw Error("Expected an integer clock")
  let a=0,b=events.length
  while(a<b){
    const m=(a+b)>>>1
    if(events[m].t<=t)a=m+1
    else b=m
  }
  return a
}

// Orient each train's actual walk from left to right. Identity is the
// physical endpoint, never the step index. Keep the diverging path separate
// from the through route. Do not invent a linear diagram for a cyclic route.
function diagram(model){
  const [east,west]=model.trains.values()
  const eastward=east.endpoints,westward=west.endpoints.toReversed()
  if(eastward[0]!==westward[0]||eastward.at(-1)!==westward.at(-1))return null
  if(eastward.length+westward.length>66)return null
  const nodes=new Map(),links=new Map()
  const node=id=>{
    if(!nodes.has(id))nodes.set(id,{id,rank:0,after:[],before:0,lane:0})
    return nodes.get(id)
  }
  for(const [path,units,bit] of [[eastward,east.route,1],[westward,west.route.toReversed(),2]]){
    if(new Set(path).size!==path.length)return null
    for(const [i,u] of units.entries()){
      const start=node(path[i]),end=node(path[i+1])
      const link=links.get(u)
      if(link){
        if(link.start!==start||link.end!==end)return null
        link.traffic|=bit
      }else{
        links.set(u,{unit:u,start,end,traffic:bit})
        start.after.push(end)
        end.before++
      }
    }
  }
  const queue=[...nodes.values()].filter(a=>!a.before)
  for(const start of queue)for(const end of start.after){
    end.rank=Math.max(end.rank,start.rank+1)
    if(!--end.before)queue.push(end)
  }
  if(queue.length!==nodes.size)return null
  const main=new Set(westward)
  for(const id of eastward)if(!main.has(id))node(id).lane=-1
  return {nodes,links,columns:node(eastward.at(-1)).rank}
}

function prepare(model){
  const map=diagram(model)
  const sections=new Map([...model.units].map(([unit,u])=>[unit,{
    unit,length:BigInt(u.length_mm),events:[],visits:[],work:[],fuel:[]
  }]))
  const trains=[...model.trains.values()].map(r=>{
    let distance=0n
    const route=r.route.map((unit,j)=>{
      const entry=sections.get(unit)
      const step={unit,start:distance,length:entry.length,span:r.spans[j]}
      if(step.span)entry.visits.push(step.span)
      distance+=entry.length
      return step
    })
    return {r,route,distance,speed:BigInt(r.speed_mm_per_s),length:BigInt(r.length_mm),fuel:[]}
  })
  for(const p of model.work)if(p.granted)for(const n of p.units)sections.get(n).work.push(p)
  for(const e of model.events){
    const {action:a}=e
    const units=new Set(a.kind==="work"?a.units:a.unit?[a.unit]:[])
    for(const f of e.fuel)if(f.kind==="consumed"){
      const amount={index:e.i,ml:BigInt(f.millilitres),train:f.train,locomotive:f.locomotive}
      sections.get(f.unit).fuel.push(amount)
      trains.find(t=>t.r.train===f.train).fuel.push(amount)
      units.add(f.unit)
    }
    for(const unit of units)sections.get(unit).events.push(e)
  }
  return {model,map,sections,trains,start:model.events[0]?.t??0n,end:model.events.at(-1)?.t??0n}
}

function consumed(bills,index){
  let amount=0n
  for(const bill of bills){
    if(bill.index>index)break
    amount+=bill.ml
  }
  return amount
}

function trainAt(plan,train,frame,t){
  const {model}=plan,{index}=frame
  const {r,route,length,speed}=train
  const time=i=>model.events[i-1].t
  let last=null,head=null,distance=0n,rolling=0n,waiting=0n,halt=0n,out=0n
  const blocks=[],locks=[]
  for(const step of route){
    const {span,length,start,unit}=step
    if(!span||span.enter>index)break
    if(last)waiting+=time(span.enter)-time(last.exit)
    const exited=span.exit<=index
    const dt=(exited?time(span.exit):t)-time(span.enter)
    rolling+=dt
    // The kernel rounds a traversal UP to the next millisecond.
    const offset=exited?length:clamp(speed*dt/1000n,0n,length)
    distance=start+offset
    if(!exited)head={unit,offset,length}
    if(!(span.clear<=index)){
      blocks.push({unit,start,length,offset,rear:exited})
      if(exited&&route[span.step+1]?.span?.enter<=index)locks.push(r.endpoints[span.step+1])
    }
    last=span
  }
  const finished=!!last&&last.step===route.length-1&&last.clear<=index
  const terminal=!!last&&!head&&last.step===route.length-1
  if(last&&!head){
    const after=t-time(last.exit)
    if(terminal)out=finished?length:clamp(speed*after/1000n,0n,length)
    else{
      halt=after
      waiting+=halt
    }
  }
  const tail=distance+out-length
  for(const block of blocks)block.back=clamp(tail-block.start,0n,block.offset)
  return {dir:r.dir,distance,advance:distance+out,rolling,waiting,halt,head,blocks,locks,terminal,finished,
    boundary:last&&!head&&!terminal?{from:last.unit,to:route[last.step+1].unit}:null,
    fuel:consumed(train.fuel,index)}
}

function project(plan,index,when){
  const frame=at(plan.model,index)
  const t=when??frame.t??plan.start
  // Never advance past the next commit or extrapolate a truncated export.
  const crosses=t!==frame.t&&(index===0?t!==plan.start:plan.model.events[index]?.t<=t)
  if(typeof t!=="bigint"||t<(frame.t??plan.start)||t>plan.end||crosses)throw Error("Clock outside commit interval")
  const trains=plan.trains.map(train=>trainAt(plan,train,frame,t))
  return {t,frame,trains}
}

function atTime(plan,t){
  if(typeof t!=="bigint")throw Error("Expected an integer clock")
  if(t<plan.start)return project(plan,0)
  const time=clamp(t,plan.start,plan.end)
  return project(plan,indexAt(plan.model.events,time),time)
}

// Disjoint intervals from the section's OWN grant/entry through its release.
// Same-tick release before entry is a genuine zero-width gap. Active holds
// count only to the displayed clock and are explicitly marked as open.
function occupation(plan,view,unit){
  const section=plan.sections.get(unit)
  if(!section)throw Error("Unknown section")
  const {frame:{index,tracks},t}=view
  const time=i=>plan.model.events[i-1].t
  let head=0n,rear=0n,protection=0n,visits=0,cleared=0,open=null
  for(const span of section.visits){
    if(span.enter>index)continue
    visits++
    const exited=span.exit<=index
    head+=(exited?time(span.exit):t)-time(span.enter)
    if(exited)rear+=(span.clear<=index?time(span.clear):t)-time(span.exit)
    if(span.clear<=index)cleared++
    else open={since:time(span.enter),rearSince:exited?time(span.exit):null}
  }
  for(const p of section.work)if(p.granted<=index){
    protection+=(p.released<=index?time(p.released):t)-time(p.granted)
    if(!(p.released<=index))open={since:time(p.granted),rearSince:null}
  }
  return {head,rear,protection,visits,cleared,open,state:tracks.get(unit)??null,
    fuel:consumed(section.fuel,index),elapsed:index?t-plan.start:0n}
}

// Account for each head wait with the *observed* use of the following
// section. A gap on one track says nothing about overall route feasibility.
// Expose no counterpart entry, release or other key past the selected cursor.
function waits(plan,view){
  const {t,frame:{index}}=view,items=[]
  const time=i=>plan.model.events[i-1].t
  for(const {r} of plan.trains)for(const [j,span] of r.spans.entries()){
    if(!(span.exit<=index)||j+1===r.route.length)continue
    const following=r.spans[j+1],next=r.route[j+1]
    const start=time(span.exit),entry=following?.enter<=index?following.enter:null
    const end=entry?time(entry):t
    if(start===end&&entry)continue
    const rows=[],section=plan.sections.get(next)
    const add=(from,to,owner)=>{
      if(from>index)return
      const a=clamp(time(from),start,end),b=to<=index?clamp(time(to),start,end):end
      if(a<b)rows.push({owner,from:time(from)<start?null:from,to:to<=index&&time(to)<=end?to:null,a,b})
    }
    for(const visit of section.visits)add(visit.enter,visit.clear,visit.dir)
    for(const job of section.work)add(job.granted,job.released,"Work")
    rows.sort((a,b)=>a.a<b.a?-1:a.a>b.a?1:0)
    const intervals=[]
    let cursor=start,occupied=0n,work=0n
    for(const row of rows){
      if(row.a>cursor)intervals.push({owner:null,a:cursor,b:row.a})
      intervals.push(row)
      cursor=row.b
      if(row.owner==="Work")work+=row.b-row.a
      else occupied+=row.b-row.a
    }
    if(cursor<end)intervals.push({owner:null,a:cursor,b:end})
    const clear=span.clear<=index?span.clear:null
    const rear=entry?(clear?time(clear):t)-end:null
    items.push({dir:r.dir,unit:span.unit,next,exit:span.exit,start,entry,end,clear,
      rear:rear!==null&&rear>=0n?rear:null,dt:end-start,occupied,work,free:end-start-occupied-work,intervals})
  }
  return items
}

module.exports={indexAt,prepare,project,atTime,occupation,waits}
