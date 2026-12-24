/** Keep dynamic sunlight, shadows, fog and the real surface textures during
 * boarding. Physically based specular reflections are opt-in on High/Ultra. */
import * as T from "three/webgpu";

/** Only fence the first frame. Never block the main thread in gl.finish()
 * or serialize the renderer on subsequent frames. */
export async function firstDraw(renderer: T.WebGPURenderer, signal: AbortSignal) {
  const backend = renderer.backend as {
    device?: { queue: { onSubmittedWorkDone(): Promise<void> } };
    gl?: WebGL2RenderingContext;
  };
  if (backend.device) return backend.device.queue.onSubmittedWorkDone();
  const gl = backend.gl;
  if (!gl) throw Error("No 3D drawing context");
  const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  if (!fence) throw Error("Could not check the first 3D picture");
  try {
    gl.flush();
    for (;;) {
      signal.throwIfAborted();
      const status = gl.clientWaitSync(fence, 0, 0);
      if (status === gl.WAIT_FAILED) throw Error("The graphics device stopped responding");
      if (status !== gl.TIMEOUT_EXPIRED) return;
      await new Promise(requestAnimationFrame);
    }
  } finally {
    gl.deleteSync(fence);
  }
}

export class SurfaceLighting {
  private readonly quick = new Map<T.Material, T.MeshLambertNodeMaterial | T.MeshPhongNodeMaterial>();
  private readonly full = new WeakMap<T.Material, T.Material>();

  set(root: T.Object3D, fast: boolean) {
    root.traverse((o) => {
      if (!(o instanceof T.Mesh)) return;
      const m = o.material;
      if (!fast) {
        if (this.full.has(m)) o.material = this.full.get(m)!;
        return;
      }
      if (!(m.isMeshStandardNodeMaterial || m.isMeshStandardMaterial)) return;
      let quick = this.quick.get(m);
      if (!quick) {
        if (m.roughness < .85 && !m.colorNode) {
          quick = new T.MeshPhongNodeMaterial();
          quick.shininess = m.transparent ? 126 : 39;
          quick.specular.setScalar(m.transparent ? .36 : .092);
        } else quick = new T.MeshLambertNodeMaterial();
        for (const key of ["map", "color", "alphaTest", "opacity", "side", "polygonOffset", "polygonOffsetUnits",
          "polygonOffsetFactor", "vertexColors", "transparent", "depthWrite", "colorNode", "aoNode"] as const)
          if (m[key] !== undefined) (quick as any)[key] = m[key];
        this.quick.set(m, quick);
        this.full.set(quick, m);
      }
      o.material = quick;
    });
  }

  dispose() {
    for (const m of this.quick.values()) m.dispose();
  }
}

/** Three compiles an entire scene serially. Submit just one visible example
 * of each shader layout against the same scene and lights. Compile separate
 * examples concurrently, bounded even for a hand-built fallback model. */
export async function startShaders(renderer: T.WebGPURenderer, scene: T.Scene, camera: T.Camera, signal: AbortSignal) {
  scene.updateMatrixWorld();
  const layouts = new Map<string, T.Mesh>();
  scene.traverseVisible((node) => {
    if (!(node instanceof T.Mesh) || !node.layers.test(camera.layers)) return;
    const m = node.material;
    if (Array.isArray(m)) return;
    const layout = [m.type, m.side, m.transparent, m.alphaTest, m.vertexColors, !!m.map, node instanceof T.InstancedMesh,
      node.geometry.attributes.color?.itemSize, m.colorNode?.id, m.aoNode?.id].join("/");
    if (!layouts.has(layout)) layouts.set(layout, node);
  });
  const next = layouts.values();
  const compile = async () => {
    for (const mesh of next) {
      signal.throwIfAborted();
      const cull = mesh.frustumCulled;
      try {
        // The first chunk with this layout may lie behind the camera.
        mesh.frustumCulled = false;
        await renderer.compileAsync(mesh, camera, scene);
      } finally {
        mesh.frustumCulled = cull;
      }
    }
  };
  await Promise.all(Array.from({ length: Math.min(8, layouts.size) }, compile));
}
