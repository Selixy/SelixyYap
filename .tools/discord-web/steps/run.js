// Runs steps, in order, in the tab of a name; the first error stops the rest.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { settings, time } from "#common";
import * as host from "#host";
import * as session from "#session";
import { verbs } from "./verbs/index.js";

const NAME = /^[\w-]+$/;
const SETTLE_MS = 400;

async function apply(context, step) {
  const [verb, ...rest] = step.split(" ");
  const action = verbs[verb];
  if (!action) throw new Error(`Unknown step: ${verb}`);
  await action(context, rest.join(" "));
}

async function open(name) {
  const out = join(settings.CACHE, name);
  mkdirSync(out, { recursive: true });
  await host.up();
  const page = await session.connect(await session.tab(name));
  const context = { ...page, out };
  await verbs.viewport(context, `${settings.VIEWPORT.width} ${settings.VIEWPORT.height}`);
  await time.sleep(SETTLE_MS);
  return context;
}

export async function run(name, ...steps) {
  if (!NAME.test(name ?? "")) throw new Error("run NAME STEP...");
  const context = await open(name);
  try {
    for (const step of steps) await apply(context, step);
  } finally {
    context.close();
  }
}
