// In the page: every message of a language, as the web client's own loaders
// give them, keyed by the client's message keys.
export async function lang(locale) {
  const LOADERS = /createLoader/;
  const ENTRY = new RegExp(
    [
      "[\"']?([A-Za-z]{2}(?:-[A-Za-z0-9]{2,4})?)[\"']?",
      ":\\(\\)=>\\w+\\.e\\((\\d+)\\)",
      "\\.then\\(\\w+\\.(?:t\\.)?bind\\(\\w+,(\\d+)",
    ].join(""),
    "g",
  );
  const runtimes = [];
  window.webpackChunkdiscord_app.push([
    [Symbol("lang")],
    {},
    (require) => {
      runtimes.push(require);
    },
  ]);
  const size = (runtime) => Object.keys(runtime.m).length;
  const require = runtimes
    .filter((runtime) => typeof runtime.e === "function")
    .sort((first, second) => size(second) - size(first))[0];
  const messages = {};
  let files = 0;
  for (const factory of Object.values(require.m)) {
    const source = factory.toString();
    if (!LOADERS.test(source)) continue;
    for (const [, code, chunk, module] of source.matchAll(ENTRY)) {
      if (code !== locale) continue;
      await require.e(Number(chunk));
      const loaded = require(Number(module));
      Object.assign(messages, loaded.default ?? loaded);
      files += 1;
    }
  }
  return JSON.stringify({ locale, files, messages });
}
