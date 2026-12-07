"""Discord's own pictures and icons, fetched by `fetch-logos`.

The addresses come from the web client's build named in `BUNDLE`.
"""
import re
from pathlib import Path

BASE = "https://discord.com/assets"
BUNDLE = "web.fc78a1fdc22afd2b.js"
ICONS = {
    "trash-2": "TrashIcon",
    "volume-2-lock": "VoiceLockIcon",
    "arrow-up-right": "LinkExternalSmallIcon",
    "settings-gift": "GiftIcon",
    "settings-connected": "LinkIcon",
    "settings-logout": "DoorExitIcon",
    "settings-pencil": "PencilIcon",
    "filter-show": "EyeIcon",
    "filter-blur": "ImageIcon",
    "filter-block": "DenyIcon",
    "viewer-previous": "ArrowLargeLeftIcon",
    "viewer-next": "ArrowLargeRightIcon",
}
LAZY_ICONS = {
    "settings-billing": ("f7ddd12908ea1bcd.js", "CreditCardIcon"),
    "settings-privacy": ("0ca66ac702a6591b.js", "ShieldLockIcon"),
    "settings-subscriptions": ("ada75af468e2fae0.js", "SubscriptionIcon"),
    "viewer-zoom-in": ("7a0cd749050139ab.js", "MagnifyingGlassPlusIcon"),
    "viewer-zoom-out": ("40cb11118c4ed452.js", "MagnifyingGlassMinusIcon"),
}
DRAWINGS = {
    "boost-heart": ("HeartIcon", "#bbbac1"),
}
FILES = Path(__file__).with_name("discord-assets.tsv")


def vector(bundle, component):
    start = re.search(rf"\b{component}:function", bundle).start()
    body = bundle[start:bundle.index("})}})}", start)]
    paths = []
    for found in re.finditer(r'\("path",\{(.*?)className', body):
        shape = re.search(r'\bd:"([^"]+)"', found[1])[1]
        rule = ' fill-rule="evenodd"' if 'fillRule:"evenodd"' in found[1] else ""
        paths.append(f'<path fill="currentColor"{rule} d="{shape}"/>')
    if not paths:
        raise SystemExit(f"{component}: no path in the bundle")
    box = 'xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"'
    return f"<svg {box}>{''.join(paths)}</svg>\n"


def write(folder, name, content):
    target = folder / name
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(content)
    print(target)


def address(asset):
    return asset if asset.startswith("https://") else f"{BASE}/{asset}"


def fetch_discord(folder, fetch):
    bundle = fetch(f"{BASE}/{BUNDLE}").decode()
    for name, component in ICONS.items():
        write(folder, f"icons/{name}.svg", vector(bundle, component).encode())
    for name, (chunk, component) in LAZY_ICONS.items():
        source = fetch(f"{BASE}/{chunk}").decode()
        write(folder, f"icons/{name}.svg", vector(source, component).encode())
    for name, (component, ink) in DRAWINGS.items():
        drawing = vector(bundle, component).replace("currentColor", ink)
        write(folder, f"illustrations/{name}.svg", drawing.encode())
    for line in FILES.read_text().splitlines():
        name, asset = line.split("\t")
        write(folder, f"{name}{Path(asset).suffix}", fetch(address(asset)))
