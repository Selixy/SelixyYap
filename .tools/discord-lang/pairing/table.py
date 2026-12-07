# The table of pairs, one "identifier<TAB>Discord key" per line, sorted; an
# identifier with no key is ours and is never paired.
from common import paths


def read() -> dict[str, str]:
    if not paths.TABLE.exists():
        return {}
    lines = paths.TABLE.read_text().splitlines()
    return dict(line.split("\t") for line in lines if line)


def write(pairs: dict[str, str]) -> None:
    lines = [f"{key}\t{pairs[key]}" for key in sorted(pairs)]
    paths.TABLE.write_text("\n".join(lines) + "\n")
