# Grammar and AI correction: options

Plan for what comes after [spelling](client/spelling.md): grammar and
agreement checks, and an optional correction by an AI model once a sentence
is finished. None of it is built. Figures marked measured come from a
4-core desktop; those marked estimate are not measured here.

## Grammar engines

| Engine | Languages | Memory | Latency | Fit |
| --- | --- | --- | --- | --- |
| Grammalecte (Python, `grammalecte-cli.py`/server) | French | 72 MiB, measured | 0.2 s for a whole run on one paragraph, interpreter start included, measured | The French agreement, conjugation and typography rules; 62 MiB installed (`grammalecte` on Arch) |
| LanguageTool (Java, local server) | 30+ | 660-690 MiB, measured | 3.6-4.5 s cold, measured | The reference for French grammar, but the Java process costs ten times SelixyYap's own memory; keep it off |
| Harper (Rust) | English only | small, not measured | milliseconds | Fits English; no French |

A French grammar pass at a pause in typing would run Grammalecte as a
child process kept for the session and stopped when the setting is off,
fed the message once typing pauses, its `nStart`/`nEnd` ranges drawn like
spelling's with another colour. English grammar through Harper could follow.

## AI correction at the end of a sentence

A switch in Settings, off by default, that sends the finished sentence to a
model and offers the corrected text.

**Local model** (llama.cpp's `llama-server`, or Ollama):

- Memory, estimate: a 1.5B-parameter model in 4-bit weights needs about
  1-1.5 GiB, a 3B one about 2-2.5 GiB, a 7B one 4.5-5 GiB. On a 7 GiB
  machine only the 1.5B-3B range leaves room for SelixyYap and the desktop,
  and those models correct spelling and simple agreements more than style.
- Speed, estimate: a 1.5B model on a laptop CPU writes roughly 10-20
  tokens a second, so a sentence takes a few seconds, at full CPU load: a
  battery cost on each sentence. Loading the model takes seconds and its
  memory stays while it is loaded, so it would start on the first use and
  unload after a few idle minutes.
- Privacy: the text never leaves the machine. The model is a download of
  1-2 GiB the person chooses.

**Free API**:

- LanguageTool's public API needs no key: its free plan allows about 20
  requests a minute and a size per request, with no AI rewriting, only its
  rules (the same grammar as the local server, without its memory).
- Google's Gemini API has a free tier with a key from AI Studio, with
  per-minute and per-day request limits that Google changes; on the free
  tier Google may use what is sent to improve its products. The limits and
  terms must be read again when this is built.
- Privacy: each sentence leaves the machine for the provider's servers,
  including text written in private chats. The setting must say so where it
  is switched on, and send nothing from end-to-end encrypted rooms.

**Direction**: LanguageTool's free API or Grammalecte for grammar without a
model; a small local model for rewriting when the person accepts the
memory and battery cost; a hosted model only as a choice with its key kept
in the person's own settings. The finished sentence is the trigger for all
of them, never each keystroke.
