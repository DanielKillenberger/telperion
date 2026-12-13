import { expect, it } from "vitest";
import { packContacts } from "./contact";

/* interactive-limb-contact-response R6: contacts cross into the bindings as
   seven floats each, in the order the Rust side unpacks them. */

it("packs each contact as centre, radius, then push", () => {
  const packed = packContacts([
    { centre: [1, 2, 3], radius: 0.5, push: [4, 5, 6] },
    { centre: [-1, 0.25, 7], radius: 2, push: [0, -1, 0] },
  ]);
  expect([...packed]).toEqual([1, 2, 3, 0.5, 4, 5, 6, -1, 0.25, 7, 2, 0, -1, 0]);
});

it("packs no contacts as an empty array, which releases the limbs", () => {
  expect(packContacts([]).length).toBe(0);
});
