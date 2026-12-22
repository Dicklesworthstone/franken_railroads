import compare from "./sheet_compare.js"
import {money,difference} from "./sheet_labor_panel.js"
import sheet from "./sheet.js"

const amount=n=>n===null?"—":money(n)
const change=n=>n===null?"—":difference(n)
const signed=(dt,duration)=>dt===0n?"0 s":(dt>0n?"+":"−")+duration(dt>0n?dt:-dt)
const fuel=f=>f.stock.consumed.toLocaleString("en-US")+" mL"

export function comparePanel($,{node,duration}){
  const root=$("sheetDifference"),picker=$("sheetComponent"),list=$("sheetAmounts")
  let pair,local=false,shown=false,whole=false
  function draw(){
    list.replaceChildren()
    const changeSet=compare.effects(pair,picker.value)
    if(!changeSet)return
    const {rows,from,to,dt,delta}=changeSet
    const tr=(values,header=false)=>{
      const row=node("tr","")
      for(const [i,value] of values.entries()){
        const cell=node(header||!i?"th":"td",value)
        if(!i||header)cell.scope=header?"col":"row"
        row.append(cell)
      }
      list.append(row)
    }
    tr(["Employee",local?"Reference":"No work",local?"Active":"With work","Change"],true)
    for(const r of rows){
      tr([r.dir+" · "+r.id,amount(r.a.cents),amount(r.b.cents),change(r.delta)])
      list.lastElementChild.firstElementChild.append(node("small",r.role+" · "+signed(r.dt,duration)))
    }
    tr(["Total",amount(from),amount(to),change(delta)])
    $("sheetDifferenceNote").textContent="Employee time change "+signed(dt,duration)+
      ". Amounts are synthetic USD posted at release. A dash means a rate or price is missing. Changes use the right amount minus the left."
  }
  picker.onchange=draw
  function install(data,custom){
    pair=data
    local=custom
    shown=false
    whole=false
    root.hidden=true
    picker.value=""
    list.replaceChildren()
    $("sheetReference").hidden=!custom
    $("sheetRefLabel").textContent=""
    $("sheetRefSource").textContent=""
    if(!custom)return
    const s=data.left.source
    const rates=data.sameRates?"same rate input":"different rate inputs"
    $("sheetRefLabel").textContent="Reference · "+s.events+" commits · "+s.status+" · "+
      (data.sameEvents?"same non-pay records":"different records")+(data.left.duties?" · "+rates:"")
    $("sheetRefSource").textContent=["Reference input · "+s.input_digest,"Trace · "+s.trace,"Checkpoint · "+s.checkpoint_digest,
      ...(data.left.duties?["Crew card · "+s.crew_card_digest,"Rate card · "+(s.crew_pay?.digest??"None supplied")]:[])].join("\n")
  }
  function paint(frame){
    const settled=!!pair?.complete&&frame.index===active.events.length
    const display=settled&&!!frame.crew
    if(shown!==display){
      root.hidden=!display
      if(display)draw()
      else list.replaceChildren()
      shown=display
    }
    if(!local||whole===settled)return
    whole=settled
    if(!settled){$("sheetRefEnd").textContent="";return}
    const {leftEnd:a,rightEnd:b}=pair
    $("sheetRefEnd").textContent="Final commit · "+sheet.clock(a.t)+" → "+sheet.clock(b.t)+
      (pair.left.source.fuel_enabled?" · Used "+fuel(a)+" → "+fuel(b):"")
  }
  let active
  function set(model,data,custom){
    active=model
    $("sheetRefEnd").textContent=""
    install(data,custom)
  }
  return {set,paint}
}
