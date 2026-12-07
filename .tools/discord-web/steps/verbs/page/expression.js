// Turns a function of this folder and its arguments into an expression for
// the page, with ownText in its reach.
import { ownText } from "./find.js";

export function inPage(run, ...args) {
  const values = args.map((value) => JSON.stringify(value)).join(", ");
  return `(() => {
    const ownText = ${ownText};
    return (${run})(${values});
  })()`;
}
