/**
 * The air between the camera and what it sees. Haze takes out blue light first, it's there before the camera
 * is, and it's brighter toward the sun. three.js mixes in one gray fog after the camera, by how far ahead a
 * thing is and not how far away. This has to be imported before anything is drawn.
 */
import * as T from "three";

/** How much green light a metre of this air takes out, on a clear day with some haze from the valley: 60 km of visibility. */
const HAZE = 6.5e-5;
/** The haze's own light for 32 directions, from the sun's round to opposite it, and then where the sun is. */
const ring = new Float32Array(33 * 3);
Object.assign(T.ShaderChunk, {
  tonemapping_fragment: `#ifdef FOG_EXP2
    gl_FragColor.rgb=mix(hazeHere(),gl_FragColor.rgb,exp(-fogDensity*length(vSeen)*vec3(.77,1.,1.46)));
  #endif
  ${T.ShaderChunk.tonemapping_fragment}`,
  fog_pars_vertex: `#ifdef USE_FOG
    varying vec3 vSeen;
  #endif`,
  fog_vertex: `#ifdef USE_FOG
    vSeen=mvPosition.xyz;
  #endif`,
  fog_pars_fragment: `#define CLEAR_AIR
  #ifdef FOG_EXP2
    varying vec3 vSeen;
    uniform float fogDensity;
    uniform vec3 uHaze[33];
    vec3 hazeHere(){
      vec3 ray=vSeen*mat3(viewMatrix);
      float turn=31.*abs(2.*fract((atan(ray.z,ray.x)-uHaze[32].x)/6.2831853+.5)-1.);
      int i=min(int(turn),30);
      return mix(uHaze[i],uHaze[i+1],turn-float(i));
    }
  #elif defined( USE_FOG )
    // A workshop's plain fade into its background.
    varying vec3 vSeen;
    uniform vec3 fogColor;
    uniform float fogNear,fogFar;
  #endif`,
  fog_fragment: `#if defined( USE_FOG ) && !defined( FOG_EXP2 )
    gl_FragColor.rgb=mix(gl_FragColor.rgb,fogColor,smoothstep(fogNear,fogFar,-vSeen.z));
  #endif`,
});
for (const { uniforms } of Object.values(T.ShaderLib) as { uniforms: Record<string, unknown> }[]) if (uniforms.fogColor) uniforms.uHaze = { value: ring };

/** A scene's fog. Whoever sets the daylight fills in the ring. */
export const haze = () => Object.assign(new T.FogExp2(0xc1c9cb, HAZE), { ring });
