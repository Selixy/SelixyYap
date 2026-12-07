# Writes texts into a .po file: replaces an identifier's text, or adds the
# identifier at its alphabetical place.
from pathlib import Path

from .quoting import quote
from .read import key_of


def entry(key: str, text: str) -> str:
    return f"msgid {quote(key)}\nmsgstr {quote(text)}"


def place(blocks: list[str], key: str) -> int:
    for index, block in enumerate(blocks):
        other = key_of(block)
        if other is not None and other > key:
            return index
    return len(blocks)


def put(path: Path, values: dict[str, str]) -> dict[str, tuple[str, str]]:
    source = path.read_text()
    blocks = source.rstrip("\n").split("\n\n")
    index = {key_of(block): at for at, block in enumerate(blocks)}
    changes = {}
    for key in sorted(values):
        fresh = entry(key, values[key])
        if key in index:
            old = blocks[index[key]]
            lead = "".join(line + "\n" for line in old.split("\n") if line.startswith("#"))
            if old != lead + fresh:
                changes[key] = (old.rsplit("\nmsgstr ", 1)[-1], values[key])
                blocks[index[key]] = lead + fresh
        else:
            changes[key] = ("", values[key])
            blocks.insert(place(blocks, key), fresh)
            index = {key_of(block): at for at, block in enumerate(blocks)}
    if changes:
        path.write_text("\n\n".join(blocks) + "\n")
    return changes
