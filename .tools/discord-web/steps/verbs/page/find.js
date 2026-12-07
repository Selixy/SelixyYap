// In the page: an element's own text, the centre of the element that carries
// a text, and a click on an entry of a navigation list.
export function ownText(element) {
  const TEXT_NODE = 3;
  return [...element.childNodes]
    .filter((node) => node.nodeType === TEXT_NODE)
    .map((node) => node.textContent.trim())
    .join(" ")
    .trim();
}

export function center(text) {
  const matches = [...document.querySelectorAll("body *")].filter(
    (element) => ownText(element) === text || element.getAttribute("aria-label") === text,
  );
  const element = matches.pop();
  if (!element) return null;
  element.scrollIntoView({ block: "center" });
  const rect = element.getBoundingClientRect();
  return [Math.round(rect.x + rect.width / 2), Math.round(rect.y + rect.height / 2)];
}

export function pressInNav(text) {
  const matches = [...document.querySelectorAll("nav *")].filter(
    (element) => element.textContent.trim() === text,
  );
  const element = matches.pop();
  if (!element) return false;
  element.scrollIntoView({ block: "center" });
  element.click();
  return true;
}
