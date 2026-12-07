// clicktext TEXT, hovertext TEXT, clicknav TEXT: reach an element by its text
// or its aria-label rather than by coordinates.
import { center, inPage, pressInNav } from "../page/index.js";
import { click, move } from "./pointer.js";

async function locate(context, verb, text) {
  const at = await context.evaluate(inPage(center, text));
  console.log(`${verb} ${text}: ${JSON.stringify(at)}`);
  return at;
}

export async function clicktext(context, text) {
  const at = await locate(context, "clicktext", text);
  if (at) await click(context, at.join(" "));
}

export async function hovertext(context, text) {
  const at = await locate(context, "hovertext", text);
  if (at) await move(context, at.join(" "));
}

export async function clicknav(context, text) {
  const found = await context.evaluate(inPage(pressInNav, text));
  console.log(`clicknav ${text}: ${found}`);
}
