# Keeps the translation files in step with Discord's own language files:
# python3 .tools/discord-lang match | generate
import sys

import pairing

USAGE = "discord-lang match | generate"
COMMANDS = {
    "match": pairing.match,
    "generate": pairing.generate,
}

command = COMMANDS.get(sys.argv[1] if len(sys.argv) > 1 else "")
if command is None:
    sys.exit(USAGE)
command()
