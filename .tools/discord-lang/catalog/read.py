# Reads the simple entries of a .po file: one identifier, one text on one line.
import re
from pathlib import Path

from .quoting import unquote

SIMPLE = re.compile(r'\A(?:#[^\n]*\n)*msgid ("[^\n]*")\nmsgstr ("[^\n]*")\Z')


def key_of(block: str) -> str | None:
    found = SIMPLE.match(block.strip("\n"))
    return unquote(found.group(1)) if found else None


def texts(path: Path) -> dict[str, str]:
    entries = {}
    for block in path.read_text().split("\n\n"):
        found = SIMPLE.match(block.strip("\n"))
        if found and unquote(found.group(1)):
            entries[unquote(found.group(1))] = unquote(found.group(2))
    return entries
