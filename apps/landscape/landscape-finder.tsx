/* The warm/cold finder `/landscape?gift=<id>` opens for a gift's owner:
 * one quiet line saying how near their tree is, a way to fly straight to
 * it, and a close button. Without the parameter the valley shows nothing. */
import { useEffect, useState } from "react";
import type { Vec3 } from "@telperion/render/camera";
import { facePose, giftSpot, type ValleyGift } from "./landscape-gifts";

const BANDS: [number, string][] = [
  [12, "Hot! Look for the face in the bark."],
  [30, "Warm, very close now."],
  [70, "Warmer."],
  [150, "Cool. Your tree is somewhere else in the valley."],
  [Infinity, "Cold. Your tree is far from here."],
];

export function GiftFinder({ gifts, giftId, eye, onGo }: {
  gifts: Promise<readonly ValleyGift[]>; giftId: string; eye: () => Vec3;
  onGo: (pose: { position: Vec3; target: Vec3 }) => void;
}) {
  const [gift, setGift] = useState<ValleyGift | null | undefined>(undefined);
  const [distance, setDistance] = useState<number | null>(null);
  const [trend, setTrend] = useState<"warmer" | "colder" | null>(null);
  const [closed, setClosed] = useState(false);

  useEffect(() => {
    let live = true;
    void gifts.then(list => { if (live) setGift(list.find(g => g.id === giftId) ?? null); });
    return () => { live = false; };
  }, [gifts, giftId]);

  useEffect(() => {
    const spot = gift && giftSpot(gift);
    if (!spot || closed) return;
    let last: number | null = null;
    const timer = setInterval(() => {
      const [x, y, z] = eye();
      const now = Math.hypot(x - spot.x, y - spot.y, z - spot.z);
      if (last !== null && Math.abs(now - last) > 1.5) setTrend(now < last ? "warmer" : "colder");
      last = now;
      setDistance(now);
    }, 400);
    return () => clearInterval(timer);
  }, [gift, closed, eye]);

  if (closed || gift === undefined) return null;
  const spot = gift && giftSpot(gift);
  const line = !gift || !spot ? "This gift tree isn’t in the valley yet."
    : distance === null ? "Finding your tree…" : BANDS.find(([edge]) => distance < edge)![1];
  return <aside className="ls-glass ls-finder" aria-live="polite">
    <span>{line}{trend && distance !== null && distance >= 12 &&
      <em> {trend === "warmer" ? "Getting warmer" : "Getting colder"}</em>}</span>
    {gift && spot && <button type="button" onClick={() => onGo(facePose(spot, gift.carving))}>Take me there</button>}
    <button type="button" aria-label="Close the finder" onClick={() => setClosed(true)}>×</button>
  </aside>;
}
