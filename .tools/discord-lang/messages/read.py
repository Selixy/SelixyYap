# Reads a language's messages and keeps those made of plain text only.
import json

from common import paths

SUFFIX = ".lang.json"
VARIABLE = "{"


def locales() -> list[str]:
    return sorted(file.name.removesuffix(SUFFIX) for file in paths.MESSAGES.glob(f"*{SUFFIX}"))


def plain(parts: object) -> str | None:
    if isinstance(parts, str):
        parts = [parts]
    if not isinstance(parts, list) or not all(isinstance(part, str) for part in parts):
        return None
    text = "".join(parts)
    return None if VARIABLE in text else text


def load(locale: str) -> dict[str, str]:
    saved = json.loads((paths.MESSAGES / f"{locale}{SUFFIX}").read_text())
    texts = {}
    for key, parts in saved["messages"].items():
        text = plain(parts)
        if text is not None:
            texts[key] = text
    return texts
