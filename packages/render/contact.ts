/* Spheres an actor presses into trees (interactive-limb-contact-response):
   the renderer's limbs bend away from them with their own stiffness and
   spring back once they are gone. */

type Point = readonly [number, number, number];

/** One sphere pressing on a tree: its centre and radius in metres, and its
 *  push, a force in the units of the wind's drag on a limb (about 1 for a
 *  moderate gust). A single-tree renderer reads it in the tree's own space,
 *  a forest in world space. */
export interface Contact {
  centre: Point;
  radius: number;
  push: Point;
}

/** Floats per packed contact: `cx, cy, cz, radius, px, py, pz`. */
const PACKED = 7;

/** Packs contacts the way the renderer bindings' `setContacts` reads them. */
export function packContacts(contacts: readonly Contact[]): Float32Array {
  const packed = new Float32Array(contacts.length * PACKED);
  contacts.forEach(({ centre, radius, push }, i) => {
    packed.set([...centre, radius, ...push], i * PACKED);
  });
  return packed;
}
