# The .po quoting of scripts/i18n, loaded from that script so it is defined once.
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[3] / "scripts" / "i18n"

loader = SourceFileLoader("selixyyap_i18n", str(SCRIPT))
spec = spec_from_loader(loader.name, loader)
module = module_from_spec(spec)
loader.exec_module(module)

quote = module.quote
unquote = module.unquote
