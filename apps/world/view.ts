import {
  aimFromEye,
  bindGroveInput,
  cameraFromPose,
  eyeOfCamera,
  flyStep,
  type Vec3,
  type CameraPose,
} from "@telperion/render/camera";
import { packContacts, type Contact } from "@telperion/render/contact";
import { applyPose } from "../landscape/landscape-tour";
import type { Stand } from "./stand";

export const opening: CameraPose = { position: [18, 3.6, 7], target: [0, 3.7, -2] };
const focal = () => innerHeight / (2 * Math.tan((19 * Math.PI) / 180));
type Hit = { index: number; hitPoint: Vec3 } | null;
export const tools = ["Fell", "Plant", "Prune", "Walk", "Inspect"] as const;
export type Tool = (typeof tools)[number];

export class View {
  camera = cameraFromPose(opening);
  tool: Tool = "Inspect";
  xray = "Off";
  keys = new Set<string>();
  pointer?: { x: number; y: number };
  contacts: Contact[] = [];
  private overlay = document.querySelector<HTMLCanvasElement>("#overlay")!.getContext("2d")!;
  private walking = false;

  constructor(
    readonly canvas: HTMLCanvasElement,
    public stand: Stand,
    act: (hit: Hit, terrain: Vec3 | null, dx: number, dz: number) => void,
  ) {
    let down: { x: number; y: number; hit: Hit } | null = null;
    const clear = () => {
      down = null;
      this.walking = false;
    };
    canvas.addEventListener("pointerdown", (e) => {
      if (!e.isPrimary || e.button !== 0 || e.shiftKey) return clear();
      down = { x: e.clientX, y: e.clientY, hit: this.pick(e.clientX, e.clientY) };
    });
    canvas.addEventListener("pointermove", (e) => {
      this.pointer = { x: e.clientX, y: e.clientY };
      if (down && this.tool === "Walk" && e.pointerType === "touch") this.walking = down.y - e.clientY > 25;
    });
    canvas.addEventListener("pointerleave", () => {
      this.pointer = undefined;
    });
    canvas.addEventListener("pointercancel", clear);
    canvas.addEventListener("pointerup", (e) => {
      if (!down) return;
      const { x, y, hit } = down;
      clear();
      const dx = e.clientX - x,
        dy = e.clientY - y;
      const drag = Math.hypot(dx, dy) > 6;
      if (drag && this.tool !== "Fell") return;
      const { yaw } = this.camera;
      const c = Math.cos(yaw),
        s = Math.sin(yaw);
      act(
        hit,
        this.tool === "Plant" ? this.ground(x, y) : null,
        drag ? c * dx + s * dy : 0,
        drag ? c * dy - s * dx : 0,
      );
    });
    bindGroveInput(
      canvas,
      () => this.camera,
      (next) => {
        if (!(this.tool === "Fell" && down?.hit)) this.camera = next;
      },
      this.keys,
      "look",
    );
  }

  pose(pose: CameraPose) {
    this.camera = cameraFromPose(pose);
  }

  ray(x: number, y: number): Vec3 {
    const { yaw, elevation } = this.camera;
    const u = (x - innerWidth / 2) / focal(),
      v = (innerHeight / 2 - y) / focal();
    const c = Math.cos(yaw),
      s = Math.sin(yaw);
    const f = Math.cos(elevation) + v * Math.sin(elevation);
    const length = Math.hypot(1, u, v);
    return [
      (c * u - s * f) / length,
      (v * Math.cos(elevation) - Math.sin(elevation)) / length,
      (-s * u - c * f) / length,
    ];
  }

  pick(x: number, y: number): Hit {
    return JSON.parse(this.stand.renderer.pickTree(...eyeOfCamera(this.camera), ...this.ray(x, y)));
  }

  ground(x: number, y: number): Vec3 | null {
    const [a, b, c] = eyeOfCamera(this.camera);
    const [dx, dy, dz] = this.ray(x, y);
    for (let t = 0; t < 800; t += 0.25) {
      const px = a + dx * t,
        pz = c + dz * t;
      if (Math.max(Math.abs(px), Math.abs(pz)) >= 280) continue;
      const py = this.stand.renderer.terrainHeightAt(px, pz);
      if (py >= b + dy * t) return [px, py, pz];
    }
    return null;
  }

  project([x, y, z]: Vec3) {
    const [a, b, c] = eyeOfCamera(this.camera);
    const { yaw, elevation } = this.camera;
    const dx = x - a,
      dy = y - b,
      dz = z - c;
    const horizontal = -Math.sin(yaw) * dx - Math.cos(yaw) * dz;
    const depth = horizontal * Math.cos(elevation) - dy * Math.sin(elevation);
    const scale = focal() / depth;
    return {
      x: innerWidth / 2 + (Math.cos(yaw) * dx - Math.sin(yaw) * dz) * scale,
      y: innerHeight / 2 - (horizontal * Math.sin(elevation) + dy * Math.cos(elevation)) * scale,
      scale,
    };
  }

  move(dt: number) {
    const { renderer } = this.stand;
    const walk = this.tool === "Walk";
    const keys = this.walking ? new Set([...this.keys, "KeyW"]) : this.keys;
    const next = flyStep(this.camera, keys, walk ? dt * 0.28 : dt, "look");
    const [x, y, z] = eyeOfCamera(next);
    const h = renderer.terrainHeightAt(x, z) + 1.7;
    const position: Vec3 = [x, walk ? h : Math.max(h, y), z];
    const target = aimFromEye(position, next);
    this.camera = { ...next, target };
    applyPose(renderer, { position, target });
    this.contacts = [];
    if (walk) {
      const dir = this.ray(innerWidth / 2, innerHeight / 2);
      this.contacts.push({ centre: [x, h - 0.55, z], radius: 0.75, push: dir });
      if (this.pointer) {
        const { x, y } = this.pointer;
        const hit = this.pick(x, y);
        if (hit) this.contacts.push({ centre: hit.hitPoint, radius: 1, push: this.ray(x, y) });
      }
    }
    renderer.setContacts(packContacts(this.contacts));
  }

  overlayFrame() {
    const ctx = this.overlay;
    ctx.clearRect(0, 0, innerWidth, innerHeight);
    if (this.xray === "Off") return;
    const { renderer, placed, trees, fallen } = this.stand;
    const circle = (point: Vec3, radius: number, color: string) => {
      const { x, y, scale } = this.project(point);
      if (!(scale > 0)) return;
      ctx.beginPath();
      ctx.arc(x, y, Math.max(4, radius * scale), 0, 2 * Math.PI);
      ctx.fillStyle = color + "55";
      ctx.strokeStyle = color;
      ctx.fill();
      ctx.stroke();
    };
    if (this.xray === "Capsules") {
      const spheres: Contact[] = JSON.parse(renderer.fellingContactsJson());
      for (const c of [...spheres, ...this.contacts]) circle(c.centre, c.radius, "#ffad61");
      return;
    }
    const diagnostics = renderer.treeDiagnostics();
    for (const [i, { id }] of placed) {
      const tier = diagnostics[i * 2 + 1];
      if (!tier || fallen.has(id)) continue;
      const [x, y, z] = trees[id].placement;
      const height = diagnostics[2 * i];
      const light = this.stand.light(id);
      const tint =
        this.xray === "LOD Tiers"
          ? ["", "#90ccff", "#e5cf6c", "#f98671"][tier]
          : light > 0.9
            ? "#ffe076"
            : light > 0.65
              ? "#92d7af"
              : "#8281ff";
      circle([x, y + height * 0.65, z], height * 0.23, tint);
    }
  }
}
