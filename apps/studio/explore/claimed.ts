import { useEffect, useMemo, useState } from "react";
import { FIND } from "../../../library/claim";
import { append, type Card } from "../library-live";
import { fromEntry } from "./address";
import type { Tile } from "./sources";

export function useClaimedTrees(active: boolean, search: string) {
  const [cards, show] = useState<Card[]>([]);
  const [cursor, next] = useState("");
  const [more, page] = useState("");
  const [status, say] = useState("");
  const [retry, reload] = useState(0);
  // The query can also change through browser history. Discard the old
  // cards and cursor together, before requesting a page of the new list.
  const [list, setList] = useState(search);
  if (search !== list) {
    setList(search);
    next("");
    show([]);
    page("");
    say("");
  }
  useEffect(() => {
    if (!active) return;
    const job = new AbortController();
    say("Looking for claimed trees…");
    const timer = setTimeout(async () => {
      try {
        const query = new URLSearchParams({ q: search, tag: FIND, limit: "48", cursor });
        const response = await fetch("/api/trees?" + query, { signal: job.signal });
        if (!response.ok) throw Error();
        const result = await response.json() as { cards: Card[]; cursor?: string };
        if (job.signal.aborted) return;
        if (!Array.isArray(result.cards)) throw Error();
        show(old => cursor ? append(old, result.cards) : result.cards);
        page(result.cursor ?? "");
        say(cursor || result.cards.length ? "" : search ? "No trees match that name." : "Nobody has claimed a tree yet.");
      } catch {
        if (!job.signal.aborted) say("Couldn’t reach the library. Check your connection.");
      }
    }, cursor ? 0 : 180);
    return () => { clearTimeout(timer); job.abort(); };
  }, [active, cursor, search, retry]);
  const tiles = useMemo<Tile[]>(() => cards.map(card => ({
    key: fromEntry(card.id), picture: card.thumb_key ? "/api/thumbs/" + card.thumb_key : "",
    species: { name: card.common_name, note: "Found by " + card.author },
  })), [cards]);
  return { tiles, status,
    more: !status && more ? () => next(more) : undefined,
    retry: status.startsWith("Couldn’t") ? () => reload(i => i + 1) : undefined };
}
