import type { Stage } from "@telperion/render/rust-stage";
import { useEffect, useRef, useState } from "react";
import { rememberPicture } from "../resume";
import { covered, frame } from "../Phone";
import { sameKind, standing, type Find } from "./finds";
import { cut, snap } from "./picture";
import type { ScreensProps } from "./Screens";
import type { Tile } from "./sources";
import type { SheetState } from "./sheet";

/** Read the displayed frame without changing the camera, even for a single draw. */
export async function photograph(stage: Stage, root: HTMLElement, size = 640) {
  const area = frame(root, covered(root));
  const crop = { left: area.left, top: area.top, side: root.clientWidth - area.left - area.right, width: root.clientWidth };
  return (await cut(await snap(stage), size, crop)).toDataURL("image/webp", .9);
}

/** The sheet remembers the last successful edit of each card for this visit.
 * Keep its original place and key, so Undo can uncover the untouched card. */
export function useEdits({ explore, params, standing: ready, panel, stage, canvas }: ScreensProps, sheet: SheetState) {
  const [edits, set] = useState(new Map<string, Find>());
  const { find, place } = explore;
  // A shared tree can start outside the prepared sheet. Reserve a card
  // only for the edited result, so Undo takes the sheet back to its size.
  const shared = useRef(new Set<string>());
  const origin = useRef<{ find: Find; key: string } | null>(null);
  useEffect(() => {
    if (!find || place !== "known" || !ready) return;
    if (origin.current?.find !== find) {
      const source = sheet.tiles.find(tile => tile && ((edits.get(tile.key) ?? tile.find)?.key === find.key || tile.key === find.key));
      if (!source && (explore.view.kind !== "all" || explore.catalogue || explore.search)) return;
      const previous = source?.key ?? [...shared.current].find(key => edits.get(key)?.key === find.key);
      if (!previous) shared.current.add(find.key);
      origin.current = { find, key: previous ?? find.key };
    }
    const { key } = origin.current;
    if (sameKind(find.params, params) && find.params.seed === params.seed && find.params.family.age === params.family.age) {
      if (edits.has(key) && edits.get(key)?.key !== find.key) undo(key);
      return;
    }
    const edit = standing(null, params);
    edit.picture = edits.get(key)?.picture;
    set(old => new Map(old).set(key, edit));
    const live = stage(), root = canvas()?.closest("main");
    if (!live || !root) return;
    const capture = () => {
      void photograph(live, root).then(picture => {
        rememberPicture(params, picture);
        set(old => old.get(key) !== edit ? old : new Map(old).set(key, { ...edit, picture }));
      }).catch(() => { /* The recipe remains available even if the picture failed. */ });
    };
    // The stage glides into the larger space as Shape closes.
    if (panel) capture();
    else {
      const timer = setTimeout(capture, 420);
      return () => clearTimeout(timer);
    }
  }, [find, params, place, ready, sheet.tiles, panel]);
  const undo = (key: string) => set(old => {
    const next = new Map(old);
    next.delete(key);
    return next;
  });
  const tiles = sheet.tiles.map(tile => {
    const edit = tile && edits.get(tile.key);
    return edit ? { ...tile, find: edit, picture: edit.picture ?? tile.picture, undo: () => undo(tile.key) } : tile;
  });
  if (explore.view.kind !== "all" || explore.catalogue || explore.search) return { ...sheet, tiles };
  const extra: Tile[] = [...shared.current].flatMap(key => {
    const find = edits.get(key);
    return find && !tiles.some(tile => tile?.key === key)
      ? [{ key, find, picture: find.picture ?? "", undo: () => undo(key) }] : [];
  });
  return { ...sheet, tiles: extra.concat(tiles), size: sheet.size + extra.length };
}
