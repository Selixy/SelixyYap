// In the page: the rectangle and computed style of every visible element.
export const MAX_ELEMENTS = 5000;
export const STYLE_KEYS = [
  "fontSize",
  "fontWeight",
  "fontFamily",
  "lineHeight",
  "color",
  "backgroundColor",
  "backgroundImage",
  "borderRadius",
  "borderTopWidth",
  "borderTopColor",
  "paddingTop",
  "paddingRight",
  "paddingBottom",
  "paddingLeft",
  "marginTop",
  "marginRight",
  "marginBottom",
  "marginLeft",
  "gap",
  "opacity",
  "textTransform",
  "letterSpacing",
  "boxShadow",
];

export function dump(styleKeys, maxElements) {
  const TEXT_LENGTH = 80;
  const elements = [];
  for (const element of document.querySelectorAll("body *")) {
    const rect = element.getBoundingClientRect();
    const computed = getComputedStyle(element);
    const empty = rect.width < 1 || rect.height < 1;
    const outside =
      rect.bottom < 0 || rect.top > innerHeight || rect.right < 0 || rect.left > innerWidth;
    const hidden = computed.visibility === "hidden" || computed.display === "none";
    if (empty || outside || hidden) continue;
    elements.push({
      tag: element.tagName.toLowerCase(),
      cls: typeof element.className === "string" ? element.className : "",
      role: element.getAttribute("role") || "",
      label: element.getAttribute("aria-label") || "",
      text: ownText(element).slice(0, TEXT_LENGTH),
      rect: [
        Math.round(rect.x),
        Math.round(rect.y),
        Math.round(rect.width),
        Math.round(rect.height),
      ],
      style: Object.fromEntries(styleKeys.map((key) => [key, computed[key]])),
    });
    if (elements.length >= maxElements) break;
  }
  return JSON.stringify(elements);
}
