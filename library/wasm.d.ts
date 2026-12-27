// Wrangler hands the Pages function a compiled module.
declare module "*.wasm" {
  const module: WebAssembly.Module;
  export default module;
}
