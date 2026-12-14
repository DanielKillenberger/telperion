import { createRoot } from "react-dom/client";
import { WebForestRenderer as Renderer } from "@telperion/render/bindings";
import { loadModule } from "@telperion/render/module";
import { toFamily } from "@telperion/render/family";
import { wire } from "telperion/internal/wire";
import { createGlbDownload, DEFAULT_EXPORT_OPTIONS, ExportWorkerClient } from "../studio/export-client";
import { LandscapeWorkerPool } from "../landscape/landscape-pool";
import { sampleSplinePose } from "../landscape/landscape-tour";
import { Stand } from "./stand";
import { opening, tools, View, type Tool } from "./view";
import { Hud } from "./world-hud";
import "./world.css";

const root = createRoot(document.getElementById("root")!);
const canvas = document.querySelector<HTMLCanvasElement>("#forest")!;
const overlay = document.querySelector<HTMLCanvasElement>("#overlay")!;
const query = new URLSearchParams(location.search);

export class World {
  pool = new LandscapeWorkerPool();
  stand: Stand;
  view: View;
  season = "Summer";
  wind = "Breeze";
  species = query.has("studioTree") ? "studio" : "yoshino-cherry";
  selected: number | undefined;
  message = "";
  fps = 0;
  frames = 0;
  // Deterministic capture can step the simulation without queuing extra
  // GPU submissions between camera changes on software WebGPU.
  manual = query.get("bench") === "1" && query.get("manual") === "1";
  drawRequested = false;
  exporting = false;
  demoStart = 0;
  private demoIndex?: number;
  private jumped = false;
  private timer = 0;
  private last = performance.now();
  private sample = this.last;
  private sampled = 0;
  private hudAt = 0;

  constructor(readonly renderer: Renderer) {
    const n = Number(query.get("density"));
    this.stand = new Stand(renderer, this.pool, [64, 256, 512, 1024].includes(n) ? n : 256, this.manual);
    this.view = new View(canvas, this.stand, (hit, ground, dx, dz) => {
      try {
        const { tool } = this.view;
        if (tool === "Plant") {
          if (!ground) return this.tell("Choose a patch of ground.");
          void this.stand.plant(ground[0], ground[2], this.species).then(
            () => this.tell("Planted · Year 1"),
            (e) => {
              if (!(e instanceof Error && e.message === "Valley reset")) this.tell(String(e));
            },
          );
        } else if (tool !== "Walk") {
          this.selected = undefined;
          if (!hit) return this.tell("Choose a standing tree.");
          if (tool === "Inspect") this.selected = hit.index;
          if (tool === "Fell") this.stand.fell(hit.index, dx, dz);
          if (tool === "Prune")
            void this.stand.top(hit.index).then(
              () => this.tell("Crown topped · Advance to see new growth"),
              (e) => {
                if (!(e instanceof Error && e.message === "Valley reset")) this.tell(String(e));
              },
            );
        }
        this.update();
      } catch (e) {
        this.tell(String(e));
      }
    });
    this.mood();
    window.addEventListener("resize", () => resize(renderer));
    const interrupt = () => {
      this.demoStart = 0;
    };
    for (const event of ["pointerdown", "wheel", "keydown", "touchstart"])
      window.addEventListener(event, interrupt, true);
    window.addEventListener("keydown", (e) => {
      if (e.metaKey || e.altKey || e.ctrlKey || e.target instanceof HTMLSelectElement) return;
      const tool = tools[Number(e.key) - 1];
      if (tool) this.choose(tool);
      if (e.key === "Escape") this.choose("Inspect");
    });
    requestAnimationFrame(this.frame);
  }

  update() {
    root.render(<Hud world={this} />);
  }

  tell(message: string) {
    this.message = message;
    clearTimeout(this.timer);
    this.timer = window.setTimeout(() => {
      this.message = "";
    }, 3000);
    this.update();
  }

  reset(n: number) {
    this.stand.stop();
    this.stand = this.view.stand = new Stand(this.renderer, this.pool, n, this.manual);
    this.view.pose(opening);
    this.choose("Inspect");
    this.mood();
  }

  choose(tool: Tool) {
    this.selected = undefined;
    this.view.tool = tool;
    this.message = "";
    this.update();
  }

  mood(season = this.season, wind = this.wind) {
    this.season = season;
    this.wind = wind;
    this.renderer.setMood(
      wind === "Storm" ? "storm" : season.toLowerCase(),
      season === "Winter" ? 1 : season === "Autumn" ? 0.5 : 0,
      wind === "Calm",
    );
    this.update();
  }

  async download(index: number) {
    const { id, age } = this.stand.placed.get(index)!;
    const { params, name } = this.stand.trees[id];
    const client = new ExportWorkerClient();
    this.exporting = true;
    this.update();
    try {
      const family = { ...toFamily(params), age };
      const result = await client.prepare(1, wire(family), DEFAULT_EXPORT_OPTIONS);
      const { buffer } = await client.encode(1, result.preparedId);
      const link = createGlbDownload(buffer, name + "-" + params.seed + ".glb");
      link.trigger();
      setTimeout(() => link.revoke(), 30000);
    } catch (e) {
      this.tell(String(e));
    } finally {
      client.dispose();
      this.exporting = false;
      this.update();
    }
  }

  demo() {
    this.stand.pause();
    this.choose("Inspect");
    this.view.xray = "Off";
    this.demoIndex =
      [...this.stand.placed].find(([, p]) => p.id === 1 && !this.stand.fallen.has(p.id))?.[0] ??
      [...this.stand.placed].find(([, p]) => !this.stand.fallen.has(p.id))?.[0];
    if (this.demoIndex === undefined) return this.tell("Grow a tree first.");
    this.jumped = false;
    this.demoStart = performance.now();
    this.mood("Summer", "Breeze");
  }

  private reel(t: number) {
    const index = this.demoIndex!;
    const { id } = this.stand.placed.get(index)!;
    const [x, y, z] = this.stand.trees[id].placement;
    if (t < 11) this.view.pose(sampleSplinePose(1.4 * t));
    else if (t < 16)
      this.view.pose({ position: [x + 2.8 - 0.23 * (t - 11), y + 1.7, z + 1], target: [x, y + 0.8, z] });
    else if (t < 28) {
      this.view.pose({ position: [x + 17, y + 5, z + 4], target: [x, y + 3, z - 1] });
      if (t >= 17 && !this.stand.fallen.has(id)) this.stand.fell(index, -2, -5.5);
      if (t >= 21 && !this.jumped && this.stand.settled) {
        this.stand.advance(15);
        this.jumped = true;
      }
    } else {
      this.view.pose(sampleSplinePose(14 + ((t - 28) * 12) / 17));
      const season = t < 31 ? "Spring" : t < 34 ? "Autumn" : t < 37 ? "Winter" : "Summer";
      const wind = t >= 37 && t < 41 ? "Storm" : "Breeze";
      if (this.season !== season || this.wind !== wind) this.mood(season, wind);
    }
    if (t >= 45) this.demoStart = 0;
  }

  private frame = (now: number) => {
    try {
      const dt = Math.min(0.1, (now - this.last) / 1000);
      this.last = now;
      if (this.demoStart) this.reel((now - this.demoStart) / 1000);
      this.view.move(dt);
      this.renderer.setWindTime(now / 1000);
      if (this.stand.fallen.size) this.renderer.stepFelling(dt);
      this.stand.frame();
      if ((!this.manual || this.drawRequested) && !JSON.parse(this.renderer.draw()).skipped) {
        this.drawRequested = false;
        this.frames++;
        const m = this.stand.metrics;
        m.growthStepsPresented = m.growthStepsApplied;
        this.view.overlayFrame();
      }
      if (now - this.sample >= 1000) {
        this.fps = Math.round(((this.frames - this.sampled) * 1000) / (now - this.sample));
        this.sampled = this.frames;
        this.sample = now;
      }
      if (now - this.hudAt > 120) {
        this.update();
        this.hudAt = now;
      }
      requestAnimationFrame(this.frame);
    } catch (e) {
      fail(e);
    }
  };
}

function resize(renderer?: Renderer) {
  canvas.width = overlay.width = innerWidth;
  canvas.height = overlay.height = innerHeight;
  renderer?.resize(canvas.width, canvas.height);
}

function fail(e: unknown) {
  console.error(e);
  root.render(
    <section role="alert">
      Living Forest needs WebGPU. {String(e)} <a href="./">Tree Studio</a>
    </section>,
  );
}

async function start() {
  root.render(<section role="status">Preparing the valley…</section>);
  await loadModule();
  resize();
  const world = new World(await Renderer.create(canvas, query.get("software") === "1"));
  if (query.get("bench") === "1") Object.assign(window, { __worldBench: world, __worldDebug: world });
}
void start().catch(fail);
