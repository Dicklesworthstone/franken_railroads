/**
 * What the final drive's teeth carry, by FrankenSim (web/machines) in the visitor's browser. tooth_solver.ts
 * works out the stress in three teeth of each gear for a unit push at places along the flank. Every frame,
 * FrankenSim shares the shaft's torque between the pairs of teeth in contact, and the fields are added up
 * with those loads. In the x-ray the gears are drawn from the solver's own mesh.
 */
import * as T from "three";
import { FINAL } from "../../../tools/public_rail/final_drive.js";
import { PUSH, STEEL, WARM, XRAY } from "./look";
import { CELLS, PLACES, pair, ready, type Field, type Fields } from "./tooth_solver";

export interface Contact {
  /** From the pinion's centre, towards the axle and up. */
  x: number;
  y: number;
  newtons: number;
}
const POISSON = 0.3;
/** Stress drawn as white-hot, in pascals. A hard pull puts about 180 MPa in the roots. */
export const FULL_STRESS = 200e6;

const vertexShader = `
  uniform sampler2D field;
  uniform vec4 loads[2];
  uniform float count,columns,rows;
  attribute vec2 cell;
  varying vec3 vStress,vN,vE;
  varying vec2 vCell;
  // One node's stress for a push at one place, in the axes of the tooth that is pushed.
  vec3 node(float tooth,float place,vec2 c){
    return texelFetch(field,ivec2(int((tooth+1.)*columns+c.x+.5),int(place*rows+c.y+.5)),0).xyz;
  }
  void main(){
    vStress=vec3(0.);
    for(int i=0;i<2;i++){
      vec4 load=loads[i];
      float away=float(gl_InstanceID)-load.x;
      away-=count*floor(away/count+.5);
      if(load.z==0.||abs(away)>1.5)continue;
      // A push on the other flank gives the mirror image.
      vec2 c=load.w>0.?cell:vec2(columns-1.-cell.x,cell.y);
      float k=min(floor(load.y),${PLACES - 2}.);
      vec3 s=mix(node(away*load.w,k,c),node(away*load.w,k+1.,c),load.y-k)*load.z;
      s.z*=load.w;
      // Turned from the pushed tooth's axes to this tooth's own.
      float a=2.*away*${2 * Math.PI}/count,mean=.5*(s.x+s.y),half_=.5*(s.x-s.y);
      vec2 r=vec2(half_*cos(a)+s.z*sin(a),s.z*cos(a)-half_*sin(a));
      vStress+=vec3(mean+r.x,mean-r.x,r.y);
    }
    vCell=cell;
    vec4 e=modelViewMatrix*instanceMatrix*vec4(position,1.);
    vN=normalMatrix*(mat3(instanceMatrix)*normal);
    vE=e.xyz;
    gl_Position=projectionMatrix*e;
  }`;
const fragmentShader = `
  uniform vec3 cold,warm,hot;
  varying vec3 vStress,vN,vE;
  varying vec2 vCell;
  void main(){
    float z=${POISSON}*(vStress.x+vStress.y);
    vec3 d=vec3(vStress.x-vStress.y,vStress.y-z,z-vStress.x);
    float f=min(1.,sqrt(.5*dot(d,d)+3.*vStress.z*vStress.z)/${FULL_STRESS.toFixed(1)});
    vec3 n=normalize(vN);
    float facing=abs(dot(n,normalize(-vE))),key=pow(max(0.,dot(n,normalize(vec3(-.62,.66,.42)))),1.4);
    vec3 c=mix(cold*.2,mix(warm,hot,smoothstep(.3,.8,f))*1.25,smoothstep(0.,.45,f));
    c=mix(c,vec3(1.5,1.3,1.),smoothstep(.75,1.,f)*.7)*(.45+.35*facing+.4*key*(1.-f));
    // The mesh the stress was solved on, once its cells are big enough to see.
    vec2 w=fwidth(vCell),line=mix(abs(fract(vCell-.5)-.5)/max(w,vec2(1e-4)),vec2(9.),step(w,vec2(1e-4)));
    c+=cold*.16*(1.-min(1.,min(line.x,line.y)))*(1.-smoothstep(.08,.22,max(w.x,w.y)));
    gl_FragColor=vec4(c,1.);
    #include <colorspace_fragment>
  }`;

/** One pitch of a gear: both faces, the flanks, the tip and the floor of the gap. */
function pitchOf(f: Field) {
  const at: number[] = [], normal: number[] = [], cell: number[] = [], index: number[] = [];
  const half = FINAL.face_m / 2, id = (j: number, i: number) => j * f.columns + i;
  const add = (n: number, z: number, nx: number, ny: number, nz: number) => {
    at.push(f.nodes[2 * n]!, f.nodes[2 * n + 1]!, FINAL.z + z);
    normal.push(nx, ny, nz);
    cell.push(n % f.columns, Math.floor(n / f.columns));
    return at.length / 3 - 1;
  };
  for (const way of [1, -1]) {
    const from = at.length / 3;
    for (let n = 0; n < f.rows * f.columns; n++) add(n, way * half, 0, 0, way);
    for (let j = 0; j < f.rows - 1; j++)
      for (let i = 0; i < f.columns - 1; i++) {
        const [a, b, c, d] = [id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1)].map((n) => from + n) as [number, number, number, number];
        index.push(...(way > 0 ? [a, b, c, a, c, d] : [a, c, b, a, d, c]));
      }
  }
  // The outside runs up the clockwise flank, over the tip and down the other.
  const last = f.columns - 1, round: number[] = [];
  for (let j = f.floor; j < f.rows; j++) round.push(id(j, 0));
  for (let i = 1; i < last; i++) round.push(id(f.rows - 1, i));
  for (let j = f.rows - 1; j >= f.floor; j--) round.push(id(j, last));
  for (let k = 1; k < round.length; k++) {
    const [p, q] = [round[k - 1]!, round[k]!];
    const dx = f.nodes[2 * q]! - f.nodes[2 * p]!, dy = f.nodes[2 * q + 1]! - f.nodes[2 * p + 1]!, l = Math.hypot(dx, dy) || 1;
    const [a, b, c, d] = [[p, half], [q, half], [q, -half], [p, -half]].map(([n, z]) => add(n!, z!, dy / l, -dx / l, 0)) as [number, number, number, number];
    index.push(a, c, b, a, d, c);
  }
  const g = new T.BufferGeometry();
  g.setAttribute("position", new T.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new T.Float32BufferAttribute(normal, 3));
  g.setAttribute("cell", new T.Float32BufferAttribute(cell, 2));
  g.setIndex(index);
  return g;
}

class Gear {
  readonly mesh: T.InstancedMesh;
  readonly loads = [new T.Vector4(), new T.Vector4()];
  private picture: T.DataTexture;

  constructor(private f: Field, readonly count: number) {
    const wide = 3 * f.columns, high = PLACES * f.rows, data = new Float32Array(wide * high * 4);
    for (let k = 0; k < wide * high; k++) for (let c = 0; c < 3; c++) data[4 * k + c] = f.stress[3 * k + c]!;
    this.picture = new T.DataTexture(data, wide, high, T.RGBAFormat, T.FloatType);
    this.picture.needsUpdate = true;
    const material = new T.ShaderMaterial({
      vertexShader,
      fragmentShader,
      side: T.DoubleSide,
      uniforms: {
        field: { value: this.picture },
        loads: { value: this.loads },
        count: { value: count },
        columns: { value: f.columns },
        rows: { value: f.rows },
        cold: { value: STEEL },
        warm: { value: PUSH },
        hot: { value: WARM },
      },
    });
    this.mesh = new T.InstancedMesh(pitchOf(f), material, count);
    const turn = new T.Matrix4();
    for (let i = 0; i < count; i++) this.mesh.setMatrixAt(i, turn.makeRotationZ((i * 2 * Math.PI) / count));
    this.mesh.layers.set(XRAY);
    this.mesh.frustumCulled = false;
    this.mesh.matrixAutoUpdate = false;
  }

  /** Stress at one node of one tooth, von Mises, as the shader adds it up. */
  private stress(tooth: number, row: number, column: number) {
    const { columns, rows, stress } = this.f;
    let [x, y, s] = [0, 0, 0];
    for (const l of this.loads) {
      let away = tooth - l.x;
      away -= this.count * Math.floor(away / this.count + 0.5);
      if (!l.z || Math.abs(away) > 1) continue;
      const k = Math.min(Math.floor(l.y), PLACES - 2), c = l.w > 0 ? column : columns - 1 - column;
      const read = (part: number) => {
        const at = (place: number) => stress[3 * (((place * rows + row) * 3 + away * l.w + 1) * columns + c) + part]!;
        return (at(k) + (at(k + 1) - at(k)) * (l.y - k)) * l.z;
      };
      const xx = read(0), yy = read(1), xy = read(2) * l.w, a = (4 * Math.PI * away) / this.count;
      const mean = (xx + yy) / 2, half = (xx - yy) / 2, r = half * Math.cos(a) + xy * Math.sin(a);
      x += mean + r;
      y += mean - r;
      s += xy * Math.cos(a) - half * Math.sin(a);
    }
    const z = POISSON * (x + y);
    return Math.sqrt(((x - y) ** 2 + (y - z) ** 2 + (z - x) ** 2) / 2 + 3 * s * s);
  }
  /** The most stress in the fillets at the roots of the loaded teeth, in pascals. */
  root() {
    let most = 0;
    for (const l of this.loads)
      if (l.z) for (let row = this.f.floor + 1; row <= this.f.floor + CELLS[1]! + 1; row++)
        for (const column of [0, this.f.columns - 1]) most = Math.max(most, this.stress(l.x, row, column));
    return most;
  }
  dispose() {
    this.mesh.geometry.dispose();
    (this.mesh.material as T.Material).dispose();
    this.picture.dispose();
    this.mesh.dispose();
  }
}

export class Teeth {
  readonly group = new T.Group();
  contacts: Contact[] = [];
  /** The most stress at the root of any tooth, in pascals. */
  root = 0;
  private pinion: Gear;
  private bull: Gear;

  static async of(fields: Fields, play: number) {
    await ready();
    return new Teeth(pair(play), fields);
  }
  private constructor(private pair: ReturnType<typeof import("./tooth_solver").pair>, fields: Fields) {
    this.pinion = new Gear(fields.pinion, FINAL.teeth.pinion);
    this.bull = new Gear(fields.bull, FINAL.teeth.bull);
    this.group.add(this.pinion.mesh, this.bull.mesh);
  }

  /** `drive` is the open gears of the train, already posed. `axle_Nm` is the torque they pass, positive forwards. */
  pose(drive: any, axle_Nm: number) {
    const { pinion, bull } = this, side = Math.sign(axle_Nm), torque = (axle_Nm * FINAL.teeth.pinion) / FINAL.teeth.bull;
    this.group.visible = drive.exposed;
    if (!drive.exposed) return;
    const found = this.pair.contacts(drive.pinion.rotation.z, torque);
    this.contacts = [];
    for (const g of [pinion, bull]) for (const l of g.loads) l.set(0, 0, 0, 1);
    for (let i = 0; i < Math.min(2, found.length / 5); i++) {
      const [x, y, newtons, through, tooth] = found.subarray(5 * i, 5 * i + 5) as unknown as [number, number, number, number, number];
      const place = Math.min(1, Math.max(0, through)) * (PLACES - 1), each = newtons / FINAL.face_m;
      pinion.loads[i]!.set(((tooth % pinion.count) + pinion.count) % pinion.count, place, each, side);
      const round = (Math.atan2(y, x - FINAL.centers_m) - drive.bull.rotation.z) / (2 * Math.PI);
      bull.loads[i]!.set((((Math.round(round * bull.count) % bull.count) + bull.count) % bull.count), place, each, side);
      this.contacts.push({ x, y, newtons });
    }
    this.root = Math.max(pinion.root(), bull.root());
    for (const [g, at] of [[pinion, drive.pinion], [bull, drive.bull]] as const) {
      g.mesh.matrix.copy(at.matrixWorld);
      g.mesh.matrixWorldNeedsUpdate = true;
    }
  }
  dispose() {
    this.group.removeFromParent();
    this.pinion.dispose();
    this.bull.dispose();
    this.pair.free();
  }
}
