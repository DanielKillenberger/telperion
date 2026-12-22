import { createElement as h } from "react";
import { renderToStaticMarkup as html } from "react-dom/server";
import { expect, it } from "vitest";
import { BarButtons, PhoneFoot, PhoneTop, Sheet, type BarButton, type Phone } from "./Phone";

const phone = (state: Partial<Phone> = {}): Phone => ({
  on: true, root: { current: null }, sheet: null, hidden: false,
  open: () => {}, close: () => {}, setHidden: () => {}, ...state,
});
const buttons: BarButton[] = [
  { opens: "light", label: "Light", icon: "sun" },
  { opens: "motion", label: "Motion", icon: "wind", active: "wind is on" },
];

it("says in words what Hide does, and keeps it last in the row", () => {
  const row = (hidden: boolean) => html(h(PhoneTop, { phone: phone({ hidden }), children: h("b", null, "Beech") }));
  expect(row(false)).toMatch(/Beech.*aria-label="Hide controls".*Hide<\/button><\/div>$/);
  expect(row(true)).toMatch(/aria-label="Show controls".*Show<\/button>/);
});

it("tells which sheet is open, and what is on inside a closed one", () => {
  const bar = html(h(BarButtons, { phone: phone({ sheet: "light" }), buttons }));
  expect(bar).toMatch(/data-opens="light" aria-expanded="true" aria-controls="phone-sheet" aria-label="Light"/);
  expect(bar).toMatch(/data-opens="motion" aria-expanded="false" aria-label="Motion, wind is on"/);
});

it("names a sheet and its way out, and stands it over the bar", () => {
  const sheet = h(Sheet, { title: "Light", onClose: () => {}, children: "rigs" });
  const foot = html(h(PhoneFoot, { label: "Stage controls", sheet, note: "Growing…", children: "bar" }));
  expect(foot).toMatch(/role="status".*Growing….*role="dialog" aria-label="Light" tabindex="-1".*aria-label="Close Light".*rigs.*aria-label="Stage controls"/);
});
