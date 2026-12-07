// One tab of the reference browser per name, kept from one run to the next.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { settings, time } from "#common";

const PREFIX = "tab-";
const FIRST_LOAD_MS = 12000;

async function create(file) {
  const answer = await fetch(`${settings.ENDPOINT}/json/new?${settings.HOME}`, {
    method: "PUT",
  });
  const page = await answer.json();
  mkdirSync(settings.CACHE, { recursive: true });
  writeFileSync(file, `${page.id}\n`);
  await time.sleep(FIRST_LOAD_MS);
  return page;
}

export async function tab(name) {
  const file = join(settings.CACHE, `${PREFIX}${name}`);
  const known = existsSync(file) ? readFileSync(file, "utf8").trim() : "";
  const pages = await (await fetch(`${settings.ENDPOINT}/json`)).json();
  const page = pages.find((entry) => entry.id === known) ?? (await create(file));
  return page.webSocketDebuggerUrl;
}

export function forgetTabs() {
  if (!existsSync(settings.CACHE)) return;
  for (const entry of readdirSync(settings.CACHE)) {
    if (entry.startsWith(PREFIX)) rmSync(join(settings.CACHE, entry));
  }
}
