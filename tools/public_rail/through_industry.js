// Five symbolic settings for the same straight measuring track. Materials,
// road vehicles and plant are scenery and never part of a consist.
import * as T from "three"
import spec from "./through_scenarios.js"
const v=(...a)=>new T.Vector3(...a)
const ash=0x474e4e,concrete=0x998e7b,brick=0x874934,glass=0x264249
function hopper(b,x,z){
  const {add,beam,box}=b
  const steel=0x686960
  // Receiving chute on four braced columns below the elevator pipe.
  for(const side of [-1,1]){
    for(const d of [-1,1]){
      box(concrete,x+side*1.65,-.37,z+d*1.7,.74,.74,.76)
      box(steel,x+side*1.65,4.4,z+d*1.7,.19,9.3,.19)
      beam(steel,.065,v(x+side*1.65,.45,z+d*1.7),v(x+side*1.65,5.6,z-d*1.7))
    }
    box(steel,x,8.5,z+side*1.7,3.5,.2,.21)
    box(steel,x+side*1.65,8.5,z,.17,.23,3.5)
  }
  add("drum",0xa8a494,x,8.15,z,1.73,2.7,1.73)
  add("cap",0x978a73,x,5.97,z,1.73,1.86,1.73,new T.Quaternion().setFromAxisAngle(v(1,0,0),Math.PI))
  add("pipe",steel,x,5,z,.39,.62,.39)
  box(0xc89345,x,4.64,z,.97,.26,.97)
  for(let h=0;h<16;h++){
    add("drum",0x727069,x,6.97+.164*h,z,1.75,.029,1.75)
  }
}
export function loader(b,x,z){
  for(const k of [-1,1])hopper(b,x+25*k,z+17)
  const {box,beam}=b
  const steel=0x646866
  for(const x0 of [x-6,x+6]){
    for(const d of [-1,1])box(steel,x0,12.45,z+d*1.08,.24,26.5,.24)
  }
  for(const sign of [-1,1]){
    for(let i=-9;i<=9;i++)box(steel,x+i*3,27.1,z+sign,.053,1,.06)
    for(let i=-9;i<9;i++){
      const point=(j,h)=>v(x+3*j,h,z+sign*1.09)
      beam(steel,.053,point(i,25.85),point(i+1,26.73))
      beam(steel,.053,point(i,26.73),point(i+1,25.85))
    }
  }
  for(let i=0;i<78;i++)box(steel,x-11.18,1+i*.32,z+8.51,.09,.042,.56)
  for(const d of [-1,1])box(steel,x-11.19,13.72,z+8.51+d*.3,.07,25.96,.062)
}
function water(b,x,z){
  const {box,beam,add}=b
  const wall=0x91a09b
  for(let k=0;k<8;k++){
    const node=(i,h)=>{
      const a=i*Math.PI/4
      return v(x+Math.cos(a)*(5.95-h*.107),h,z+Math.sin(a)*(5.95-h*.107))
    }
    const p=node(k,0)
    box(concrete,p.x,-.29,p.z,.97,1,.97)
    beam(ash,.14,p,node(k,17))
    for(let j=0;j<3;j++){
      beam(ash,.085,node(k,5.5*j),node(k+1,5.5*j))
      for(const d of [0,1])beam(ash,.04,node(k,5.5*(j+d)),node(k+1,5.5*(j+1-d)))
    }
  }
  add("pipe",ash,x,7.9,z,.48,17.5,.48)
  add("drum",wall,x,20,z,5.34,7.6,5.34)
  for(const y of [16.2,16.5,18.6,20.7,23,23.6])add("drum",0x60736e,x,y,z,5.41,.1,5.41)
  add("cap",0x565e5d,x,25,z,5.5,2.6,5.5)
  add("pipe",0x859897,x,26.46,z,.58,.84,.58)
}
function mill(scene,b,x,z,lettering){
  const {box,add,beam}=b
  box(concrete,x,.15,z,70,1.8,26)
  box(brick,x,9,z,68,16,25)
  box(0x413e39,x,17.06,z,69,.46,25.94)
  for(const offset of [-16,12]){
    const k=x+offset
    add("drum",brick,k,30,z-5,2.32,30,2.32)
    add("drum",0x58483e,k,44.88,z-5,2.47,.62,2.47)
    for(let i=0;i<16;i++)add("drum",ash,k,17.17+i*1.72,z-5,2.36,.103,2.36)
    for(const j of [1,3,5])add("drum",0xc2ad8b,k,44-j,z-5,2.34,.89,2.34)
    for(let n=-2;n<3;n++)box(0x6f766f,k+n*2.1,17.87,z+8,1.9,1.24,2.3)
  }
  for(let i=-6;i<=6;i++){
    const col=x+i*5.2
    for(const y of [4.6,9.1,13.6]){
      box(glass,col,y,z+12.54,3.9,3.05,.16)
      for(const d of [-1,0,1])box(0x949987,col+d*.97,y,z+12.66,.09,3.05,.07)
      box(0x949987,col,y+.54,z+12.66,3.94,.12,.07)
      box(0xb3a18a,col,y-1.57,z+12.71,4.17,.18,.49)
    }
    box(0x9a5944,col+2.59,9,z+12.73,.45,16,.6)
  }
  box(ash,x,2.88,z+20,65,6.8,15)
  for(let j=-30;j<=30;j++){
    box(0x838783,x+j*1.04,2.8,z+27.55,.095,6.55,.11)
    if(j%6===0){
      box(0x372f29,x+j*1.04,2.28,z+27.67,3.97,5.43,.17)
      box(0x977c5c,x+j*1.04,2.3,z+27.8,3.61,5.19,.15)
    }
  }
  box(0x828985,x,6.3,z+20,66,.32,15.83)
  for(const h of [7.4,8.27]){
    beam(ash,.24,v(x-35,h,z+25),v(x+35,h,z+25))
    for(const sign of [-1,1])beam(ash,.24,v(x+35*sign,h,z+25),v(x+35*sign,-.7,z+25))
    for(let k=-5;k<=5;k++)box(ash,x+6.4*k,6.97,z+25,.18,2.8,.68)
  }
  lettering(scene,"SHORTLINE    MILL",x,14,z+13.17,23,2.84,"#363c36","#ead3a2")
}
function trailer(b,x,z,cab){
  const {box,add}=b,tire=new T.Quaternion().setFromAxisAngle(v(1,0,0),Math.PI/2)
  for(const offset of [-5.84,-4.52,5.12,6.41,9.53]){
    for(const sign of [-1,1]){
      add("pipe",0x1d2122,x+offset,-.207,z+sign,.524,.54,.524,tire)
      add("pipe",0x97917d,x+offset,-.207,z+sign*1.24,.302,.11,.302,tire)
      add("pipe",0x695e4e,x+offset,-.207,z+sign*1.32,.099,.08,.099,tire)
    }
  }
  box(ash,x+2,.21,z,17.57,.42,1.47)
  box(0xbcb8ab,x,.56,z,14,.26,2.45)
  box(0xdeded0,x,2.04,z,13.88,2.72,2.43)
  for(const side of [-1,1]){
    for(let i=-16;i<=16;i++)box(0xaaa99e,x+i*.427,2.04,z+side*1.233,.039,2.7,.061)
    for(let i=-6;i<=6;i++)box(brick,x+i,.57,z+side*1.239,.53,.11,.067)
    box(0xadaba0,x+8.26,.5,z+side*.91,1.67,.51,.54)
    box(0xb8b8ab,x+8.81,1.98,z+side*1.37,.24,.55,.11)
  }
  box(cab,x+8.25,1.8,z,1.93,2.44,2.23)
  box(glass,x+8.46,2.27,z,1.6,.87,2.27)
  box(cab,x+9.96,1.19,z,1.58,.97,1.98)
  box(ash,x+10.79,1.18,z,.14,.91,1.39)
  box(0xbab6a9,x+10.9,.58,z,.22,.29,2.29)
  for(const d of [-1,1])box(0xe4dcb3,x+10.81,1.05,z+d*.93,.15,.27,.38)
}
function crates(b,x,z,count){
  const {box}=b,inks=[0x814434,0x285f63,0x905437,0x7d8f88,0x545d6a,0x96845e]
  for(let k=0;k<count;k++){
    const xx=x+12.9*k
    for(let j=0;j<(k%3?1:2);j++){
      const y=.61+j*2.68,tone=inks[(j*2+3*k+1)%inks.length]
      box(tone,xx,y,z,12.18,2.64,2.44)
      for(let p=-19;p<=19;p++)box(tone,xx+p*.29,y,z+1.26,.12,2.5,.11)
      for(const dy of [-1.24,1.25])box(ash,xx,y+dy,z+1.26,12.18,.135,.12)
      for(const dz of [-.83,-.39,.39,.83])box(0xb7ad93,xx+6.127,y,z+dz,.076,2.42,.043)
    }
  }
}
export function premises(scene,b,id,lettering,elevator,depot){
  const {box,add}=b
  // Distinct local backgrounds. The view from an eastbound locomotive
  // looks back toward negative x, a westbound one toward positive x.
  box(0x78756e,0,-.75,-40,396,.076,51)
  if(id===4){
    elevator(scene,b,-25,-43)
    depot(scene,b,44,-36,"BULK   •   RECEIVING")
    trailer(b,-26,-23,brick)
    crates(b,12,-20,3)
  }else if(id===5){
    mill(scene,b,-39,-57,lettering)
    water(b,22,-45)
    trailer(b,-22,-19,0x366c6c)
    crates(b,-62,-25,2)
    depot(scene,b,73,-30,"MILL   •   SHIPPING")
  }else{
    const side=id===2?-1:1
    depot(scene,b,side*41,-32,(id===3?"JUNCTION":spec.yardNames[id].toUpperCase())+"   •   TRANSFER")
    crates(b,id===2?7:-57,-31,4)
    trailer(b,side*32,-19,id===3?0x9f4827:0x427288)
    if(id===3)elevator(scene,b,-38,-55)
    else water(b,-side*17,-47)
    for(const k of [-1,1])crates(b,k*112,-32,5)
  }
  // Terminal nameboard on the far side of the second track.
  const x=id===1||id===3?11:-11
  for(const s of [-1,1])add("pipe",ash,x+s*2.8,1.6,-10.98,.065,4.75,.065)
  box(ash,x,3.57,-10.98,7.66,1.11,.19)
  lettering(scene,spec.yardNames[id].toUpperCase(),x,3.58,-10.87,7.49,.962,"#f3dfb9","#23403f")
  for(let k=-60;k<=60;k++){
    // Paint on the edge of the apron. Stay behind the utility poles.
    box(0xd3c29a,k*3,-.701,-15.5,1.31,.023,.081)
  }
}
