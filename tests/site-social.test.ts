import { readFileSync } from "node:fs";
import { expect, test } from "vitest";

const origin = "https://telperion.killenberger.com";

test.each([
  ["studio/index", "/", "og-telperion.jpg"],
  ["world/world", "/world", "og-landscape.jpg"],
])("%s exposes a static social preview", (page, route, card) => {
  const head = readFileSync(`apps/${page}.html`, "utf8").split("</head>")[0];
  const meta = Object.fromEntries(
    Array.from(head.matchAll(/<meta (?:name|property)="([^"]+)" content="([^"]+)"/g),
      ([, key, value]) => [key, value]),
  );
  expect(head).toContain(`rel="canonical" href="${origin}${route}"`);
  expect(head).toContain('rel="icon" type="image/svg+xml" href="./favicon.svg"');
  expect(readFileSync("apps/site-assets/favicon.svg", "utf8")).toContain("<svg");
  expect(meta).toMatchObject({
    "theme-color": expect.any(String),
    description: expect.any(String),
    "og:url": origin + route,
    "og:type": "website",
    "og:site_name": "Telperion",
    "og:image:type": "image/jpeg",
    "og:image:width": "1200",
    "og:image:height": "630",
    "og:image:alt": expect.any(String),
    "twitter:card": "summary_large_image",
  });
  for (const prefix of ["og", "twitter"]) {
    expect(meta[`${prefix}:title`]).toBe(head.match(/<title>(.+)<\/title>/)?.[1]);
    expect(meta[`${prefix}:description`]).toBe(meta.description);
    expect(meta[`${prefix}:image`]).toBe(`${origin}/${card}`);
    expect(meta[`${prefix}:image:alt`]).toBe(meta["og:image:alt"]);
  }
  const jpeg = readFileSync(`apps/site-assets/${card}`);
  expect(jpeg.length).toBeLessThan(250_000);
  // Baseline JPEG frame header stores height before width.
  const frame = jpeg.indexOf(Buffer.from([0xff, 0xc0]));
  expect(frame).toBeGreaterThan(0);
  expect(jpeg.readUInt16BE(frame + 5)).toBe(630);
  expect(jpeg.readUInt16BE(frame + 7)).toBe(1200);
});

test.each(["landscape/landscape", "grove/grove"])("%s redirects to Living Forest", (page) => {
  const html = readFileSync(`apps/${page}.html`, "utf8");
  expect(html).toContain('location.replace("./world.html" + location.search + location.hash)');
});
