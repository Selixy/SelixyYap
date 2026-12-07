// shot NAME, snap NAME (with every element's rectangle and style), menu NAME
// (the open menu's entries) and lang LOCALE (a language's messages).
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  dump,
  inPage,
  lang as messages,
  MAX_ELEMENTS,
  menu as openMenu,
  STYLE_KEYS,
} from "./page/index.js";

export async function shot({ send, out }, name) {
  const picture = await send("Page.captureScreenshot", { format: "png" });
  const file = join(out, `${name}.png`);
  writeFileSync(file, Buffer.from(picture.data, "base64"));
  console.log(file);
}

export async function snap(context, name) {
  await shot(context, name);
  const file = join(context.out, `${name}.json`);
  writeFileSync(file, await context.evaluate(inPage(dump, STYLE_KEYS, MAX_ELEMENTS)));
  console.log(file);
}

export async function menu(context, name) {
  const entries = await context.evaluate(inPage(openMenu));
  if (!entries) throw new Error("No menu is open.");
  const file = join(context.out, `${name}.menu.json`);
  writeFileSync(file, `${entries}\n`);
  console.log(file);
}

export async function lang(context, locale) {
  const file = join(context.out, `${locale}.lang.json`);
  writeFileSync(file, await context.evaluate(inPage(messages, locale)));
  console.log(file);
}
