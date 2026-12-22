/** One engine thread. It gets the compiled module once, then runs a command for each message. */
import { run, type Files } from "./wasi";

let module: WebAssembly.Module;
onmessage = ({ data }: MessageEvent<{ module?: WebAssembly.Module; id: number; args: string[]; files: Files }>) => {
  if (data.module) {
    module = data.module;
    return;
  }
  try {
    postMessage({ id: data.id, run: run(module, data.args, data.files) });
  } catch (error) {
    postMessage({ id: data.id, error: String(error) });
  }
};
