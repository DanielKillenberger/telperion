/** Show a convenient unit, keeping the exact value for editing and the
 * original catalogue unit in recipes, URLs and the API. */
export function displayUnit(unit: string | undefined, value: number | undefined) {
  if (unit === "m" && value !== undefined && Math.abs(value) < 1) return { factor: 100, suffix: "cm" };
  if (unit === "rad" || unit === "rad/m") return { factor: 180 / Math.PI, suffix: unit === "rad" ? "°" : "°/m" };
  if (unit === "share" || unit === "reflectance") return { factor: 100, suffix: "%" };
  if (unit === "turns / 2") return { factor: 2, suffix: "turns" };
  if (unit?.startsWith("multiple of") || unit === "times the natural size" || unit === "ratio")
    return { factor: 1, suffix: "×" };
  const suffix = unit === "degrees" ? "°" : unit === "years" ? "yr" : unit === "m" || unit === "petal lengths" ? unit : "";
  return { factor: 1, suffix };
}

export function displayNumber(value: number) {
  return Number(value.toPrecision(3));
}
