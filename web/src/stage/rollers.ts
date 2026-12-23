/** The rollers that hang the motor on the axle, in the x-ray, each coloured by the load FrankenSim gives it. */
import * as T from "three";
import { roller, rollerSeats } from "../../../tools/public_rail/drive.js";
import { roller_loads } from "../../machines/dist/machines.js";
import { Sharing, hang, type Motion } from "./hanger";
import { PUSH, STEEL, WARM, XRAY } from "./look";
import { ready } from "./tooth_solver";

/** Load drawn as white-hot, in newtons. */
export const FULL_ROLLER = 20_000;

export class Rollers {
  readonly mesh: T.InstancedMesh;
  /** The roller with the most on it, and where its middle is in the scene. */
  busiest = { newtons: 0, at: new T.Vector3() };
  private seats = rollerSeats() as { row: number; angle: number; matrix: T.Matrix4 }[];
  private load: T.InstancedBufferAttribute;

  static async make() {
    await ready();
    return new Rollers(new Sharing(roller_loads));
  }
  private constructor(private sharing: Sharing) {
    const geometry = (roller() as T.BufferGeometry).clone();
    this.load = new T.InstancedBufferAttribute(new Float32Array(this.seats.length), 1).setUsage(T.DynamicDrawUsage);
    geometry.setAttribute("load", this.load);
    const material = new T.ShaderMaterial({
      uniforms: { cold: { value: STEEL }, warm: { value: PUSH }, hot: { value: WARM } },
      vertexShader: `
        attribute float load;
        varying float vLoad;
        varying vec3 vN,vE;
        void main(){
          vec4 e=modelViewMatrix*instanceMatrix*vec4(position,1.);
          vLoad=load; vN=normalMatrix*(mat3(instanceMatrix)*normal); vE=e.xyz;
          gl_Position=projectionMatrix*e;
        }`,
      fragmentShader: `
        uniform vec3 cold,warm,hot;
        varying float vLoad;
        varying vec3 vN,vE;
        void main(){
          float f=min(1.,vLoad);
          vec3 n=normalize(vN),e=normalize(-vE);
          float facing=abs(dot(n,e)),key=pow(max(0.,dot(n,normalize(vec3(-.62,.66,.42)))),1.4);
          vec3 c=mix(cold*.34,mix(warm,hot,smoothstep(.35,.85,f))*1.3,smoothstep(0.,.3,f));
          c=mix(c,vec3(1.5,1.3,1.),smoothstep(.75,1.,f)*.7)*(.12+.75*facing*facing+.5*key*(1.-.7*f));
          gl_FragColor=vec4(c,1.);
          #include <colorspace_fragment>
        }`,
    });
    this.mesh = new T.InstancedMesh(geometry, material, this.seats.length);
    this.mesh.layers.set(XRAY);
    this.mesh.frustumCulled = false;
    this.mesh.matrixAutoUpdate = false;
    this.seats.forEach((s, i) => this.mesh.setMatrixAt(i, s.matrix));
  }

  /** `cage` holds the rollers and is already posed. */
  pose(cage: T.Object3D, visible: boolean, motion: Motion) {
    this.mesh.visible = visible;
    if (!visible) return;
    const rows = hang(motion).bearings.map(({ x, y }) => ({ line: Math.atan2(y, x), on: this.sharing.under(Math.hypot(x, y)) }));
    let most = -1, where = 0;
    this.seats.forEach(({ row, angle }, i) => {
      const { line, on } = rows[row]!, newtons = on(angle + cage.rotation.z - line);
      this.load.setX(i, newtons / FULL_ROLLER);
      if (newtons > most) [most, where] = [newtons, i];
    });
    this.load.needsUpdate = true;
    this.busiest.newtons = Math.max(0, most);
    this.busiest.at.setFromMatrixPosition(this.seats[where]!.matrix).applyMatrix4(cage.matrixWorld);
    this.mesh.matrix.copy(cage.matrixWorld);
    this.mesh.matrixWorldNeedsUpdate = true;
  }
  dispose() {
    this.mesh.removeFromParent();
    this.mesh.geometry.dispose();
    (this.mesh.material as T.Material).dispose();
    this.mesh.dispose();
  }
}
