import { useLayoutEffect, useRef } from "react";
import { covered, frame } from "../Phone";

/** The card fills the opening frame. Extend only the sky and ground at
 * its edges until the stage can paint the rest of the clearing. */
export function Opening({ src, gone }: { src: string; gone?: boolean }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useLayoutEffect(() => {
    const canvas = ref.current!, root = canvas.closest("main")!;
    const image = new Image();
    let edge: number | undefined;
    // A branch or its shadow may meet one edge. Continue the quieter edge on both sides.
    function sky() {
      const strip = document.createElement("canvas");
      strip.width = 2;
      strip.height = image.naturalHeight;
      const ctx = strip.getContext("2d")!;
      const score = (i: number) => {
        ctx.drawImage(image, i, 0, 1, strip.height, 0, 0, 1, strip.height);
        const { data } = ctx.getImageData(0, 0, 1, strip.height);
        let sum = 0;
        for (let j = 4; j < data.length; j++) sum += Math.abs(data[j] - data[j - 4]);
        return sum;
      };
      const last = image.naturalWidth - 1;
      return score(0) <= score(last) ? 0 : last;
    }

    const draw = () => {
      if (!image.naturalWidth) return;
      const { left, top, right, bottom } = frame(root, covered(root));
      const w = canvas.width = root.clientWidth, h = canvas.height = root.clientHeight;
      const ctx = canvas.getContext("2d")!;
      const n = image.naturalWidth, m = image.naturalHeight;
      edge ??= sky();
      const rows = [[0, 1, 0, top], [0, m, top, h - top - bottom], [m - 1, 1, h - bottom, bottom]];
      for (const [sy, sh, y, height] of rows) {
        ctx.drawImage(image, edge, sy, 1, sh, 0, y, Math.ceil(left), height);
        ctx.drawImage(image, edge, sy, 1, sh, Math.floor(w - right), y, right + 1, height);
        ctx.drawImage(image, 0, sy, n, sh, left, y, w - left - right, height);
      }
    };
    image.onload = draw;
    image.src = src;
    draw();
    const watch = new ResizeObserver(draw);
    watch.observe(root);
    root.querySelectorAll("[data-covers]").forEach(part => watch.observe(part));
    return () => { watch.disconnect(); image.onload = null; };
  }, [src]);
  return <canvas ref={ref} className="find-picture opening" aria-hidden="true" data-gone={gone || undefined}/>;
}
