/** The x-ray's materials. Real objects are on one camera layer and their x-ray twins on another. */
import * as T from "three";

export const REAL = 1, XRAY = 2;
export const INK = 0x08090d;
/** The site's colours for pull, compression and heat, brighter than on paper because they are light. */
export const PULL = new T.Color("#5fb0ff"), PUSH = new T.Color("#ff7a33"), WARM = new T.Color("#ffb45c"), STEEL = new T.Color("#7fa6c4");

const kept = <M extends T.Material>(m: M): M => {
  m.userData.kept = true;
  return m;
};
/** Lights an outline: faint where a surface faces the camera, bright where it turns away. */
const ghostly = (colour: string, face: number, edge: number, power: number) =>
  kept(
    new T.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      blending: T.AdditiveBlending,
      side: T.FrontSide,
      uniforms: { tint: { value: new T.Color(colour) }, face: { value: face }, edge: { value: edge }, power: { value: power } },
      vertexShader: `
        varying vec3 vN; varying vec3 vE; varying vec3 vTint;
        uniform vec3 tint;
        void main(){
          vec4 p=vec4(position,1.); vec3 n=normal; vTint=tint;
          #ifdef USE_INSTANCING
            p=instanceMatrix*p; n=mat3(instanceMatrix)*n;
          #endif
          #ifdef USE_INSTANCING_COLOR
            vTint=tint*instanceColor;
          #endif
          vec4 e=modelViewMatrix*p;
          vN=normalMatrix*n; vE=e.xyz;
          gl_Position=projectionMatrix*e;
        }`,
      fragmentShader: `
        varying vec3 vN; varying vec3 vE; varying vec3 vTint;
        uniform float face; uniform float edge; uniform float power;
        void main(){
          float facing=abs(dot(normalize(vN),normalize(-vE)));
          // Up close hundreds of parts overlap, so each one is fainter.
          float far=exp(vE.z*.0016)*mix(.2,1.,smoothstep(8.,130.,-vE.z));
          gl_FragColor=vec4(vTint*(face+edge*pow(1.-facing,power))*far,1.);
          #include <colorspace_fragment>
        }`,
    }),
  );
export const ghost = {
  shell: ghostly("#5b95c4", 0.012, 0.3, 2.1),
  truck: ghostly("#8fc4ea", 0.05, 0.5, 1.7),
  tie: ghostly("#41566a", 0.035, 0.05, 1),
};
/** Solid parts that carry a reading: wheels, couplers, pistons and shoes. */
export const core = kept(
  new T.ShaderMaterial({
    vertexColors: true,
    vertexShader: ghost.shell.vertexShader
      .replace("uniform vec3 tint;", "uniform vec3 tint; varying float vMark;")
      .replace("vTint=tint;", "vTint=tint; vMark=smoothstep(.16,.42,color.r-color.b);"),
    uniforms: { tint: { value: new T.Color(1, 1, 1) } },
    fragmentShader: `
      varying vec3 vN; varying vec3 vE; varying vec3 vTint; varying float vMark;
      void main(){
        vec3 n=normalize(vN); if(!gl_FrontFacing) n=-n;
        float facing=abs(dot(n,normalize(-vE)));
        // Lit from over the camera's left shoulder. Painted marks, such as the stripe that shows a wheel turning, stay bright.
        float key=pow(max(0.,dot(n,normalize(vec3(-.62,.66,.42)))),1.4);
        vec3 c=vTint*(.05+.5*key+.1*facing+1.1*pow(1.-facing,3.));
        gl_FragColor=vec4(mix(c,vec3(1.3,.72,.16)*(.35+.65*facing),vMark),1.);
        #include <colorspace_fragment>
      }`,
  }),
);
/** Glows from far away. Up close it takes shape, with the running edge brightest. */
export const rail = kept(
  new T.ShaderMaterial({
    vertexShader: ghost.shell.vertexShader,
    uniforms: { tint: { value: new T.Color("#ff9c5c") } },
    fragmentShader: `
      varying vec3 vN; varying vec3 vE; varying vec3 vTint;
      void main(){
        vec3 n=normalize(vN);
        float facing=abs(dot(n,normalize(-vE)));
        float up=pow(max(0.,dot(n,normalize(vec3(viewMatrix[1])))),6.);
        vec3 shaped=vTint*(.05+.1*facing+.34*up+.7*pow(1.-facing,3.));
        gl_FragColor=vec4(mix(shaped,vTint*1.15,smoothstep(5.,60.,-vE.z)),1.);
        #include <colorspace_fragment>
      }`,
  }),
);
/** One pixel wide at any distance, so the line stays whole where the rails are too thin to draw. */
export const route = kept(new T.LineBasicMaterial({ color: 0xff9a5a, transparent: true, opacity: 0.8, toneMapped: false }));

/** The ground as a map: height contours every 5 and 25 metres, drawn from the same tiles. */
export const contours = kept(
  new T.ShaderMaterial({
    side: T.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: 1,
    polygonOffsetUnits: 1,
    vertexShader: `
      varying vec3 vP; varying vec3 vE; varying vec3 vN;
      void main(){
        vP=position; vN=normal;
        vec4 e=modelViewMatrix*vec4(position,1.);
        vE=e.xyz;
        gl_Position=projectionMatrix*e;
      }`,
    fragmentShader: `
      varying vec3 vP; varying vec3 vE; varying vec3 vN;
      float line(float h,float step,float wide){
        float d=abs(fract(h/step-.5)-.5)*step;
        float w=max(fwidth(h),1e-4);
        return (1.-smoothstep(w*(wide-.5),w*(wide+.7),d))*clamp(step/w*.22,0.,1.);
      }
      void main(){
        float d=length(vE);
        float far=exp(-d*.00125);
        float slope=clamp(dot(normalize(vN),normalize(vec3(-.45,.6,.35))),0.,1.);
        vec3 c=vec3(.0036,.0046,.0072)+vec3(.0085,.0125,.0195)*slope*slope;
        c+=vec3(.05,.115,.17)*line(vP.y,5.,.5)*.6;
        c+=vec3(.10,.24,.36)*line(vP.y,25.,.9);
        vec2 g=abs(fract(vP.xz/100.-.5)-.5)*100./max(fwidth(vP.xz),vec2(1e-4));
        c+=vec3(.022,.03,.042)*(1.-min(min(g.x,g.y),1.));
        gl_FragColor=vec4(mix(vec3(.0024,.0027,.004),c,far),1.);
        #include <colorspace_fragment>
      }`,
  }),
);

/** Columns of light above the train. Each instance's colour is its reading; the top edge is brightest. */
export const beam = kept(
  new T.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    side: T.DoubleSide,
    blending: T.AdditiveBlending,
    vertexShader: `
      varying vec2 vUv; varying vec3 vTint; varying float vTall; varying float vFar;
      void main(){
        vUv=uv; vTint=vec3(1.);
        vec4 p=vec4(position,1.);
        #ifdef USE_INSTANCING
          vTall=length(instanceMatrix[1].xyz);
          p=instanceMatrix*p;
        #endif
        #ifdef USE_INSTANCING_COLOR
          vTint=instanceColor;
        #endif
        vec4 e=modelViewMatrix*p;
        vFar=-e.z;
        gl_Position=projectionMatrix*e;
      }`,
    fragmentShader: `
      varying vec2 vUv; varying vec3 vTint; varying float vTall; varying float vFar;
      void main(){
        float top=(1.-vUv.y)*vTall;
        float cap=1.-smoothstep(.12,.34,top);
        float body=.05+.34*pow(vUv.y,1.6);
        float side=smoothstep(0.,.05,vUv.x)*smoothstep(0.,.05,1.-vUv.x);
        gl_FragColor=vec4(vTint*(body*(.55+.45*side)+cap*1.35)*smoothstep(.02,.3,vTall)*smoothstep(12.,75.,vFar),1.);
        #include <colorspace_fragment>
      }`,
  }),
);
/** Blue for pull and orange for compression, from nearly dark at rest to white-hot at full scale. */
export function forceColour(n: number, full: number, out: T.Color) {
  const f = Math.min(1, Math.abs(n) / full);
  return out.copy(n >= 0 ? PULL : PUSH).multiplyScalar(0.18 + 1.1 * f).lerp(n >= 0 ? PALE : WHITE, f > 0.7 ? (f - 0.7) * 1.6 : 0);
}
const WHITE = new T.Color(1.5, 1.08, 0.62), PALE = new T.Color(0.95, 1.25, 1.5);
/** Dark steel, then orange, then pale gold as brake pressure builds. */
export function heatColour(f: number, out: T.Color) {
  const g = Math.min(1, Math.max(0, f));
  return out.copy(STEEL).multiplyScalar(0.28 * (1 - g)).add(TMP.copy(PUSH).lerp(WARM, g * g).multiplyScalar(1.25 * g));
}
const TMP = new T.Color();
