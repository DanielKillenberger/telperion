// Runs in the page and in front of every worker script. Records when things
// happen while a tree opens; changes nothing the page does.
(() => {
  const inWorker = typeof window === "undefined";
  const now = () => performance.timeOrigin + performance.now();
  const P = self.__open = { events: [], frames: [], notes: [] };
  const channel = new BroadcastChannel("__open");
  const event = (name, s, e, x) => {
    const item = { name, s, e, x };
    if (inWorker) channel.postMessage(item); else P.events.push(item);
  };
  if (!inWorker) channel.onmessage = (message) => P.events.push(message.data);

  // Every call into a wasm module of 2 ms or more, by its export's name.
  const wrap = (instance) => {
    const calls = {};
    for (const [key, value] of Object.entries(instance.exports)) {
      calls[key] = typeof value !== "function" ? value : function (...args) {
        const s = now();
        try { return value.apply(this, args); } finally { const e = now(); if (e - s >= 2) event("call " + key, s, e); }
      };
    }
    return Object.create(WebAssembly.Instance.prototype, { exports: { value: calls, enumerable: true } });
  };
  for (const key of ["instantiate", "instantiateStreaming"]) {
    const original = WebAssembly[key];
    WebAssembly[key] = async function (source, imports) {
      const s = now();
      const result = await original.call(WebAssembly, source, imports);
      event("wasm", s, now());
      if (result instanceof WebAssembly.Instance) return wrap(result);
      return { module: result.module, instance: wrap(result.instance) };
    };
  }
  if (inWorker || !self.GPU) return;

  const timed = (proto, key, name) => {
    const original = proto[key];
    proto[key] = function (...args) {
      const s = now();
      const result = original.apply(this, args);
      const label = args[0]?.label;
      if (result?.then) result.then(() => event(name, s, now(), label), () => event(name + " refused", s, now(), label));
      else event(name, s, now(), label);
      return result;
    };
  };
  timed(GPUAdapter.prototype, "requestDevice", "device");
  for (const kind of ["Render", "Compute"]) {
    timed(GPUDevice.prototype, `create${kind}Pipeline`, "program");
    timed(GPUDevice.prototype, `create${kind}PipelineAsync`, "program async");
  }
  let canvas = false;
  const texture = GPUCanvasContext.prototype.getCurrentTexture;
  GPUCanvasContext.prototype.getCurrentTexture = function () { canvas = true; return texture.call(this); };
  const submit = GPUQueue.prototype.submit;
  GPUQueue.prototype.submit = function (commands) {
    const frame = { sub: now(), done: null, canvas };
    canvas = false;
    const result = submit.call(this, commands);
    P.frames.push(frame);
    this.onSubmittedWorkDone().then(() => { frame.done = now(); });
    return result;
  };
  self.addEventListener("error", (e) => event("page error", now(), now(), e.message));

  const Original = self.Worker;
  self.Worker = class extends Original {
    constructor(url, options) {
      super(url, options);
      const name = String(url).split("/").pop().split(/[-.]w?a?s?m?[A-Za-z0-9_]{8}\./)[0];
      this.addEventListener("message", () => event("reply " + name, now(), now()));
      const post = this.postMessage.bind(this);
      this.postMessage = (...args) => { event("post " + name, now(), now()); return post(...args); };
    }
  };
  let last = null;
  new MutationObserver(() => {
    const note = document.querySelector("span.gd-note")?.textContent ?? "";
    const busy = !!document.querySelector(".progress");
    if (note + busy !== last) { last = note + busy; P.notes.push({ t: now(), note, busy }); }
  }).observe(document, { subtree: true, childList: true, characterData: true });
})();
