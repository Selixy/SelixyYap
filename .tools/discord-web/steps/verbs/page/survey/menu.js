// In the page: the entries of the open menu, in order, as the web client
// builds them (identifier, label, icon, separators, checkbox, submenu).
export function menu() {
  const ENTRY = "[role^=menuitem], [role=separator]";
  const menus = document.querySelectorAll("[role=menu]");
  const open = menus[menus.length - 1];
  if (!open) return null;
  const rect = open.getBoundingClientRect();
  const entries = [...open.querySelectorAll(ENTRY)].map((entry) => {
    const role = entry.getAttribute("role");
    if (role === "separator") return { separator: true };
    const label = entry.querySelector("[class*=label]");
    const sublabel = entry.querySelector("[class*=subtext]");
    const icon = entry.querySelector("[class*=iconContainer] svg, [class*=icon_] svg");
    return {
      id: entry.id,
      role,
      label: (label ?? entry).innerText.trim(),
      sublabel: sublabel ? sublabel.innerText.trim() : "",
      checked: entry.getAttribute("aria-checked"),
      disabled: entry.getAttribute("aria-disabled") === "true",
      danger: /colorDanger/.test(entry.className),
      submenu: entry.hasAttribute("aria-haspopup") || entry.hasAttribute("aria-expanded"),
      icon: icon ? [...icon.querySelectorAll("path")].map((path) => path.getAttribute("d")) : [],
      height: Math.round(entry.getBoundingClientRect().height),
    };
  });
  return JSON.stringify(
    {
      label: open.getAttribute("aria-label") || "",
      rect: [rect.x, rect.y, rect.width, rect.height].map(Math.round),
      entries,
    },
    null,
    2,
  );
}
