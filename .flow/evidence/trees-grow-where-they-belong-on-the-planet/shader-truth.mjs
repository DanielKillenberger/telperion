// Asks mote's own shaders for the ground and its fields at twelve places, so
// the port can be held against them. Runs in Chrome's software WebGPU, on the
// processor alone. Playwright is taken from the checkout named in PLAYWRIGHT.
//
//   PLAYWRIGHT=/path/to/telperion node shader-truth.mjs MOTE_SHADERS QUESTIONS OUT
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const [shaders, questions, out] = process.argv.slice(2);
const { chromium } = createRequire(`${process.env.PLAYWRIGHT}/package.json`)('playwright');
const text = (...files) => files.map((f) => readFileSync(`${shaders}/${f}.wgsl`, 'utf8')).join('\n');
const asked = readFileSync(questions, 'utf8').trim().split('\n').map((l) => l.split(' '));
const of = (kind) => asked.filter((l) => l[0] === kind).map((l) => l.slice(1).map(Number));

const FIELDS = `
@group(0) @binding(0) var<storage, read> spots : array<vec4i>;
@group(0) @binding(1) var<storage, read_write> told : array<f32>;
@compute @workgroup_size(1) fn ask(@builtin(global_invocation_id) id: vec3u) {
    let spot = Spot(spots[id.x].xyz, vec3f(0.0));
    let relief = relief_at(spot);
    let up = normalize(metres(spot));
    told[id.x * 5u] = relief;
    told[id.x * 5u + 1u] = arid_at(spot);
    told[id.x * 5u + 2u] = rockiness(spot, relief);
    told[id.x * 5u + 3u] = up.y;
    told[id.x * 5u + 4u] = snow_on(up, 1234.0);
}`;

async function inPage({ fields, refine, spots, bricks }) {
  const adapter = await navigator.gpu.requestAdapter();
  const device = await adapter.requestDevice();
  const store = (size, data) => {
    const buffer = device.createBuffer({ size, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST });
    if (data) device.queue.writeBuffer(buffer, 0, data);
    return buffer;
  };
  const program = async (code, entryPoint) => {
    const module = device.createShaderModule({ code });
    const wrong = (await module.getCompilationInfo()).messages.filter((m) => m.type === 'error');
    if (wrong.length) throw new Error(wrong.map((m) => `${m.lineNum}: ${m.message}`).join('\n'));
    return device.createComputePipelineAsync({ layout: 'auto', compute: { module, entryPoint } });
  };
  const run = (pipeline, buffers, count) => {
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginComputePass();
    pass.setPipeline(pipeline);
    const entries = buffers.map((buffer, binding) => ({ binding, resource: { buffer } }));
    pass.setBindGroup(0, device.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries }));
    pass.dispatchWorkgroups(count);
    pass.end();
    device.queue.submit([encoder.finish()]);
  };
  const read = async (buffer, size) => {
    const copy = device.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    const encoder = device.createCommandEncoder();
    encoder.copyBufferToBuffer(buffer, 0, copy, 0, size);
    device.queue.submit([encoder.finish()]);
    await copy.mapAsync(GPUMapMode.READ);
    return copy.getMappedRange();
  };

  const told = store(spots.length * 20);
  run(await program(fields, 'ask'), [store(spots.length * 16, new Int32Array(spots.flatMap((s) => [...s, 0]))), told], spots.length);
  const lines = [...Array(spots.length).keys()];
  const values = new Float32Array(await read(told, spots.length * 20));
  const answer = lines.map((k) => `spot ${spots[k].join(' ')} ${[...values.slice(k * 5, k * 5 + 5)].join(' ')}`);

  // Each brick is made from its parent, from the root down, as mote does.
  const pipeline = await program(refine, 'main');
  const WORDS = 3430;
  const LIST = 5168;
  for (const [level, ...at] of bricks) {
    const field = store(WORDS * 4 * (level + 1));
    for (let l = 0; l <= level; l++) {
      const here = at.map((v) => v >> (level - l));
      const octant = (here[0] & 1) | ((here[1] & 1) << 1) | ((here[2] & 1) << 2);
      const job = new Int32Array(LIST / 4);
      job.set([l, l === 0 ? -1 : l - 1, octant, l, ...here, 0]);
      run(pipeline, [store(LIST, job), field], 1);
    }
    const halves = new Uint16Array(await read(field, WORDS * 4 * (level + 1)), level * WORDS * 4, 6859);
    const half = (h) => {
      const [sign, e, m] = [h & 0x8000 ? -1 : 1, (h >> 10) & 31, h & 1023];
      return sign * (e === 0 ? m * 2 ** -24 : (1 + m / 1024) * 2 ** (e - 15));
    };
    const some = [];
    for (let k = 0; k < 6859; k += 211) some.push(half(halves[k]));
    answer.push(`weights ${level} ${at.join(' ')} ${some.join(' ')}`);
  }
  return answer;
}

const browser = await chromium.launch({
  executablePath: process.env.CHROME ?? '/usr/bin/google-chrome-stable',
  headless: true,
  args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--use-angle=swiftshader'],
});
try {
  const page = await browser.newPage();
  await page.route('**/*', (route) => route.fulfill({ contentType: 'text/html', body: '<title>mote</title>' }));
  await page.goto('https://localhost/');
  const answer = await page.evaluate(inPage, {
    fields: text('common', 'field') + FIELDS,
    refine: text('common', 'field', 'forest', 'stones', 'refine'),
    spots: of('spot'),
    bricks: of('brick'),
  });
  writeFileSync(out, `${answer.join('\n')}\n`);
} finally {
  await browser.close();
}
