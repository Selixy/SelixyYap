# Folders and files of the tool, from the repository's root.
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
TRANSLATIONS = ROOT / "translations"
MESSAGES = ROOT / ".tools" / "cache" / "discord-web" / "langues"
REPORTS = ROOT / ".tools" / "cache" / "discord-lang"
TABLE = TRANSLATIONS / "discord-keys.tsv"
SOURCE = "en-US"
BASE = "en"
DOMAIN = "selixyyap-ui"


def catalog(locale: str) -> Path:
    return TRANSLATIONS / locale / "LC_MESSAGES" / f"{DOMAIN}.po"
