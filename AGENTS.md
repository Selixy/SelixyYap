# SelixyYap

How to work on this repository. These rules come before any habit of yours.

## Build and test

- Run every cargo command in the dev shell, with the `fast` profile:
  `nix develop path:./nix --command cargo build --profile fast`.
- While working, build and test only what changed, such as
  `cargo test --profile fast -p selixyyap-core history`. Run
  `scripts/check --fast` once, before the last commit of a piece of work,
  not before each commit. Its steps run one after another: compiles run
  together run the machine out of memory.
- In a new worktree, run `scripts/warm-worktree` before building.
- An edit under `vendor/gpui` recompiles GPUI and the window's crates; settle
  such a patch in as few builds as possible.
- See the app: `scripts/ui-session` (private display, screenshots, input; run
  it with `--help`). Measure with the `measure` profile.
- Say plainly what was built, tested or seen on screen, and what was not.

## Code layout

- Hard limits: 5 functions and 200 lines per file; 5 code items per folder
  (files and subfolders together, `README.md` not counted). Past a limit,
  split into subfolders, never squeeze code onto fewer lines.
- One responsibility per file, one thing per function.
- Every folder is a module with a `mod.rs` that declares and re-exports;
  never `name.rs` next to a `name/` folder. A folder reaches another only
  through its `mod.rs`, from the crate root, never by climbing up.
- Shared code lives in `common/`, in single-purpose subfolders.
- Never one-line definitions: structs, arrays, blocks, long strings and
  calls with several arguments go one item per line. 100 characters per
  line at most.
- No copies. Look for what exists in the kit (`crates/gpui/kit`) and in
  `crates/common/*` first; a thing is defined once and imported elsewhere.
  Fix or report a duplicate you come across.
- No magic values: colours and measures in the window come from the kit's
  theme and metrics (`crates/gpui/kit/src/theme/`). A missing one is added
  there, named after what it measures.
- No `todo!`, no dead code, no control without an effect.

## Comments, docs and language

- No comments in code, except a header of 3 lines at most at the top of a
  file. Explanations go in the folder's `README.md`.
- Every folder has a `README.md`, in French: which file does what, how it is
  used, and why. When it would pass 200 lines, a `<file>.md` next to the
  file holds the rest. Update it in the same change.
- `docs/` is in English. Docs describe how things work now; history and
  measurements go in the commit message. A change in behaviour updates its
  doc in the same commit.
- Names (files, types, functions, variables) are in English. Keep the words
  the project already uses; do not rename with a term of your own.
- Never invent intent or text: titles, taglines, explanations, the "why" of
  a README. What is not given is Lorem Ipsum or "à compléter".

## The window copies Discord

- For now the GPUI window (`crates/gpui/*`) is a copy of Discord's web
  client: same structure, elements, labels, measures, colours and states.
  Nothing is invented. Check each screen next to the same screen of the web
  client, and measure there (`getComputedStyle`, `getBoundingClientRect`)
  rather than guess.
- Reference captures and measures of the web client: `.tools/discord-web`
  (`run NAME 'nav URL' 'snap SCREEN'`, see its `README.md`). It only looks
  and measures; nothing is sent from the account.
- Interface text goes through `tr("key")`. Add each key by hand to
  `translations/en/LC_MESSAGES/selixyyap-ui.po` (Discord's English text),
  `translations/fr/LC_MESSAGES/selixyyap-ui.po` (the web client's exact
  French text) and `translations/selixyyap-ui.pot`, in alphabetical place.
  A missing key shows raw on screen.
- Discord's own texts come from its language files: an identifier paired in
  `translations/discord-keys.tsv` is filled in every language by
  `.tools/discord-lang generate` (see its `README.md`); do not edit its
  translations by hand.

## Discord

- Discord's API, as its own apps use it: https://docs.discord.food. Look up
  an endpoint, payload or gateway event there before adding or changing one.
- How SelixyYap does each Discord feature: `docs/discord/`; adding a
  feature, layer by layer: `docs/discord/adding-a-feature.md`.
- Where code lives, and how a UI change flows from the window to
  `application/`: `docs/architecture.md`. Window areas:
  `docs/client/structure.md` and `docs/client/`. Shells, logging
  (`SELIXYYAP_LOG`, not `RUST_LOG`) and dependencies: `docs/building.md`.
- Try actions (send, react, create, block) in tests, never on a real account.

## Memory and battery

- Both are product goals. Share data held in two places (`Arc`, a borrow),
  make work that runs on every event or frame touch only what changed, no
  allocation or copy on each render, long lists virtual, no animation that
  redraws without end. Targets and how to measure:
  `docs/measurements/README.md`. A commit that saves memory gives its numbers.

## Git

- Start new branches from `origin/main` after `git fetch`.
- Small commits in the present tense, in English, Conventional Commits
  (`feat(gpui): …`), one subject each.
- No trace of an assistant in commits, pull requests or files: no
  `Co-Authored-By` line, no "Generated with".
- Ask before any push.
