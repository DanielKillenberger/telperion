import { expect, it, vi } from "vitest";
import { trouble } from "../apps/studio/add-tree";
import { publish } from "../apps/studio/publish";
import { smallPicture } from "../apps/studio/small-picture";
import { OPENING_PARAMS } from "@telperion/render/params";
import { unfit } from "../library/names";
import { data, image, local } from "./fixtures/library-env";

const baseline = Buffer.from("/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAoHBwgHBgoICAgLCgoLDhgQDg0NDh0VFhEYIx8lJCIfIiEmKzcvJik0KSEiMEExNDk7Pj4+JS5ESUM8SDc9Pjv/2wBDAQoLCw4NDhwQEBw7KCIoOzs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozv/wAARCAAMABADASIAAhEBAxEB/8QAFgABAQEAAAAAAAAAAAAAAAAAAAMH/8QAGhAAAQUBAAAAAAAAAAAAAAAAAAQVFlJjof/EABUBAQEAAAAAAAAAAAAAAAAAAAQF/8QAFhEAAwAAAAAAAAAAAAAAAAAAAAIU/9oADAMBAAIRAxEAPwCkVz4Irnw1huTUDcmoClUnRKf/2Q==", "base64");
const progressive = Buffer.from("/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAA0JCgsKCA0LCgsODg0PEyAVExISEyccHhcgLikxMC4pLSwzOko+MzZGNywtQFdBRkxOUlNSMj5aYVpQYEpRUk//2wBDAQ4ODhMREyYVFSZPNS01T09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT0//wgARCAAMABADASIAAhEBAxEB/8QAFgABAQEAAAAAAAAAAAAAAAAAAAEG/8QAFAEBAAAAAAAAAAAAAAAAAAAAA//aAAwDAQACEAMQAAABrRCH/8QAFxABAAMAAAAAAAAAAAAAAAAAAAESE//aAAgBAQABBQLBgpCkP//EABYRAAMAAAAAAAAAAAAAAAAAAAABE//aAAgBAwEBPwGSP//EABURAQEAAAAAAAAAAAAAAAAAAAAT/9oACAECAQE/AZv/xAAUEAEAAAAAAAAAAAAAAAAAAAAg/9oACAEBAAY/Ah//xAAWEAEBAQAAAAAAAAAAAAAAAAAAYXH/2gAIAQEAAT8hyyii/9oADAMBAAIAAwAAABD7/8QAFBEBAAAAAAAAAAAAAAAAAAAAAP/aAAgBAwEBPxAf/8QAFREBAQAAAAAAAAAAAAAAAAAAABH/2gAIAQIBAT8Qh//EABcQAAMBAAAAAAAAAAAAAAAAAAAR8BD/2gAIAQEAAT8QlErUv//Z", "base64");

/** A block of metadata, as a camera or a browser writes one. */
const app = (marker: number, head: string, body: Buffer) => {
  const length = 2 + head.length + body.length;
  return Buffer.concat([Buffer.from([0xff, marker, length >> 8, length & 255]), Buffer.from(head, "latin1"), body]);
};

const blob = (type: string, size = 1000) => ({ type, size }) as Blob;
/** A browser that writes PNG where it does not know a format, as every browser must. */
const browser = (writes: string[], size = (_: number) => 1000) => (type: string, quality: number) =>
  Promise.resolve(writes.includes(type) ? blob(type, size(quality)) : blob("image/png", 400_000));

it("takes a JPEG from a browser that writes no WebP, and serves it as one", async () => {
  // Safari may write the picture's size and its colour profile beside it.
  const noted = Buffer.concat([baseline.subarray(0, 20), app(0xe1, "Exif\0\0MM\0*", Buffer.alloc(8)), app(0xe2, "ICC_PROFILE\0\x01\x01", Buffer.alloc(64)), baseline.subarray(20)]);
  for (const picture of [baseline, progressive, noted]) {
    const { post, call, objects } = local();
    const response = await post(data, picture);
    expect(response.status).toBe(201);
    const { thumb_key } = await (await call("trees/" + (await response.json()).id)).json();
    expect(thumb_key).toMatch(/\.jpg$/);
    const thumb = await call("thumbs/" + thumb_key);
    expect(thumb.headers.get("Content-Type")).toBe("image/jpeg");
    expect(thumb.headers.get("X-Content-Type-Options")).toBe("nosniff");
    expect(Buffer.from(await thumb.arrayBuffer())).toEqual(picture);
    expect(objects.size).toBe(1);
  }
});

it("holds a JPEG to the checks a WebP passes", async () => {
  const { post, objects } = local();
  const scan = baseline.indexOf(Buffer.from([0xff, 0xda]));
  const frame = baseline.indexOf(Buffer.from([0xff, 0xc0]));
  const changed = (at: number, ...bytes: number[]) => { const copy = Buffer.from(baseline); copy.set(bytes, at); return copy; };
  for (const [why, picture] of Object.entries({
    "cut short": baseline.subarray(0, -2), "half of it": baseline.subarray(0, frame + 6), "only its start": baseline.subarray(0, 2),
    "something after its end": Buffer.concat([baseline, Buffer.from("<script>")]), "a second picture": Buffer.concat([baseline, baseline]),
    "too wide": changed(frame + 7, 2, 1), "too high": changed(frame + 5, 2, 1), "no width": changed(frame + 7, 0, 0),
    "no frame": Buffer.concat([baseline.subarray(0, frame), baseline.subarray(frame + 19)]),
    "two frames": Buffer.concat([baseline.subarray(0, frame + 19), baseline.subarray(frame)]),
    "no pixels": Buffer.from("ffd8ffc00008080001000101ffda0002ffd9", "hex"),
    "an empty scan": Buffer.concat([baseline.subarray(0, scan + 2 + baseline.readUInt16BE(scan + 2)), Buffer.from("ffd9", "hex")]),
    "a scan of one restart": Buffer.concat([baseline.subarray(0, scan + 2 + baseline.readUInt16BE(scan + 2)), Buffer.from("ffd0ffd9", "hex")]),
    "a thumbnail as long as a header": Buffer.concat([baseline.subarray(0, 2), app(0xe0, "JFXX\0\x13\x02\x01", Buffer.alloc(6)), baseline.subarray(2)]),
    "a picture in its header": Buffer.concat([baseline.subarray(0, 2), app(0xe0, "JFXX\0\x10", baseline), baseline.subarray(2)]),
    "a picture in its notes": Buffer.concat([baseline.subarray(0, 2), app(0xe1, "Exif\0\0", baseline), baseline.subarray(2)]),
    "a PNG": Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64"),
  })) expect((await post(data, picture)).status, why).toBe(400);
  expect((await post(data, Buffer.concat([baseline, Buffer.alloc(61440)]))).status).toBe(413);
  expect(objects.size).toBe(0);
});

it("asks for WebP, then JPEG, and gives the sharpest that fits", async () => {
  const steps = [0.8, 0.4];
  expect((await smallPicture(browser(["image/webp", "image/jpeg"]), 2000, steps)).type).toBe("image/webp");
  expect((await smallPicture(browser(["image/jpeg"]), 2000, steps)).type).toBe("image/jpeg");
  expect((await smallPicture(browser(["image/jpeg"], quality => quality * 4000), 2000, steps)).size).toBe(1600);
  await expect(smallPicture(browser([]), 2000, steps)).rejects.toThrow("cannot write the picture");
  const large = await smallPicture(browser(["image/jpeg"], () => 9000), 2000, steps).catch((error: Error) => error);
  expect(trouble(large, true).say).toContain("too detailed");
});

const LINKS = ["https://example.org", "see http://a.b", "www.trees.example", "Buy at trees.com", "TREES.SHOP now", "a.example/b", "me@trees.org", "mailto:me", "trees．com", "trees。com"];
const HIDDEN = ["Red\u200Blantern", "Red\u0007", "\u202Eevil", "Oak\u00AD", "\u3164", "\u2800", "Line\nbreak", "a\u200Db", "1\uFE0F", "Jose\u0301\u200DSmith", "Oak\uFEFF", "\tOak", "١\u200D٢"];
const PLAIN = ["Red lantern", "St. John's oak", "J.R.R. Tolkien", "Dr.Smith", "No. 7", "@alba", "a.mueller", "Mañana", "赤い灯", "شجرة", "می\u200Cخواهم", "क्\u200Dष", "Oak 🌳", "❤️", "👩‍🌾", "👩🏽‍🌾", "1️⃣ tree", "3.5 m", "Oak: the return", "Wait...what?"];

it("knows a link and a hidden character, and leaves every plain name alone", () => {
  for (const name of LINKS) expect(unfit(name), name).toBe("a link");
  for (const name of HIDDEN) expect(unfit(name), JSON.stringify(name)).toBe("a hidden character");
  for (const name of PLAIN) expect(unfit(name), name).toBeNull();
});

it("refuses such a name on the server, whoever sends it", async () => {
  const { post, objects } = local();
  for (const name of [LINKS[0], HIDDEN[0], "Oak\uFEFF"])
    for (const field of ["common_name", "author", "scientific_name"])
      for (const headers of [{}, { Authorization: "Bearer test-admin" }]) expect((await post({ ...data, [field]: name }, image, headers)).status).toBe(400);
  expect(objects.size).toBe(0);
  expect((await post({ ...data, common_name: "👩‍🌾 oak", author: "a.mueller" })).status).toBe(201);
});

it("refuses it on the page before anything is sent, beside its field and in plain words", async () => {
  const send = vi.fn();
  const fields = { common_name: "Red lantern", author: "Mira", licence: "CC BY 4.0", scientific_name: "", tags: [], summary: "", notes: "", sources: [], citations: {} };
  for (const [field, at] of [["common_name", "name"], ["author", "author"], ["scientific_name", "species"]] as const)
    for (const [name, words] of [[LINKS[0], "cannot hold a link"], [HIDDEN[0], "nobody can see"]]) {
      const error = await publish(OPENING_PARAMS, { ...fields, [field]: name }, "", new AbortController().signal,
        { send, picture: { blob: new Blob(), buildMs: 0 } }).catch((error: Error) => error);
      const said = trouble(error, true);
      expect(said.at).toBe(at);
      expect(said.say).toContain(words);
    }
  expect(send).not.toHaveBeenCalled();
});
