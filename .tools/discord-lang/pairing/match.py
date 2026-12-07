# Pairs an identifier with the Discord key that has the same English text,
# when every such key reads the same in every language.
import catalog
import messages
from common import paths

from . import table

VARIABLE = "{"
AMBIGUOUS = "ambiguous.tsv"


def by_text(texts: dict[str, str]) -> dict[str, list[str]]:
    keys: dict[str, list[str]] = {}
    for key, text in texts.items():
        keys.setdefault(text, []).append(key)
    return keys


def agree(keys: list[str], languages: list[dict[str, str]]) -> bool:
    return all(len({language.get(key) for key in keys}) == 1 for language in languages)


def report(doubts: dict[str, list[str]]) -> None:
    paths.REPORTS.mkdir(parents=True, exist_ok=True)
    lines = [f"{key}\t{' '.join(doubts[key])}" for key in sorted(doubts)]
    (paths.REPORTS / AMBIGUOUS).write_text("\n".join(lines) + "\n")


def match() -> None:
    ours = catalog.texts(paths.catalog(paths.BASE))
    keys = by_text(messages.load(paths.SOURCE))
    languages = [messages.load(code) for code in messages.locales() if code != paths.SOURCE]
    pairs = table.read()
    doubts = {}
    for key, text in ours.items():
        found = sorted(keys.get(text, []))
        if key in pairs or VARIABLE in text or not found:
            continue
        if agree(found, languages):
            pairs[key] = found[0]
        else:
            doubts[key] = found
    table.write(pairs)
    report(doubts)
    print(f"{len(pairs)} pairs in {paths.TABLE}; {len(doubts)} ambiguous in {paths.REPORTS}")
