/* The newest finds people claimed, once there are some. Without a library, or
 * with none claimed yet, the page says nothing about them. */

import { FIND } from "../../library/claim";
import type { Card } from "../studio/library-live";

function tile({ id, common_name, author, thumb_key }: Card) {
  const link = document.createElement("a"), picture = new Image(), name = document.createElement("h3"), by = document.createElement("p");
  link.href = "/?" + new URLSearchParams({ tree: id });
  picture.src = "/api/thumbs/" + thumb_key;
  picture.alt = "";
  name.textContent = common_name;
  by.textContent = `Found by ${author}`;
  link.append(picture, name, by);
  return link;
}

async function newest() {
  const response = await fetch("/api/trees?" + new URLSearchParams({ tag: FIND, limit: "8" }));
  if (!response.ok) return;
  const { cards } = await response.json() as { cards: Card[] };
  const found = cards.filter(card => card.thumb_key);
  if (!found.length) return;
  const shelf = document.querySelector<HTMLElement>("#found")!;
  shelf.querySelector(".finds")!.append(...found.map(tile));
  shelf.hidden = false;
}

newest().catch(() => {});
