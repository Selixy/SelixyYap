# Fills each language's .po file with Discord's text for every paired identifier.
import catalog
import messages
from common import paths

from . import table


def changes_file(code: str, changes: dict[str, tuple[str, str]]) -> None:
    paths.REPORTS.mkdir(parents=True, exist_ok=True)
    lines = [f"{key}\t{old}\t{new}" for key, (old, new) in sorted(changes.items())]
    (paths.REPORTS / f"changes-{code}.tsv").write_text("\n".join(lines) + "\n")


def generate() -> None:
    pairs = table.read()
    for code in messages.locales():
        path = paths.catalog(code)
        if code == paths.SOURCE or not path.exists():
            continue
        texts = messages.load(code)
        values = {key: texts[pair] for key, pair in pairs.items() if pair and pair in texts}
        changes = catalog.put(path, values)
        changes_file(code, changes)
        print(f"{code}: {len(values)} texts, {len(changes)} written")
