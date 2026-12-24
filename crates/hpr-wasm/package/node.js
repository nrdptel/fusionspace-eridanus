// The package's entry in Node.js: loads the WebAssembly module from beside this file, so nothing
// needs awaiting. In a browser the entry is hpr.js, whose default export loads the module.
import { readFileSync } from "node:fs";
import init, { initSync } from "./hpr.js";

initSync({ module: readFileSync(new URL("./hpr_bg.wasm", import.meta.url)) });

export * from "./hpr.js";
export default init;
