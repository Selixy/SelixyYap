// Steps on the page itself: nav URL, wait MS, viewport W H, eval JS, token.
import { settings, time } from "#common";
import { inPage, storeToken } from "./page/index.js";

const LOAD_MS = 15000;

export async function nav({ send }, url) {
  await send("Page.navigate", { url });
}

export async function wait(_context, milliseconds) {
  await time.sleep(Number(milliseconds));
}

export async function viewport({ send }, size) {
  const [width, height] = size.split(" ").map(Number);
  await send("Emulation.setDeviceMetricsOverride", {
    width,
    height,
    deviceScaleFactor: 1,
    mobile: false,
  });
}

async function evaluate(context, expression) {
  console.log(JSON.stringify(await context.evaluate(expression)));
}

export async function token({ send }) {
  const secret = process.env.DISCORD_WEB_TOKEN;
  if (!secret) throw new Error("DISCORD_WEB_TOKEN is not set.");
  const origin = new URL(settings.HOME).origin;
  const source = inPage(storeToken, secret, origin);
  await send("Page.enable");
  const script = await send("Page.addScriptToEvaluateOnNewDocument", { source });
  await send("Page.navigate", { url: settings.HOME });
  await time.sleep(LOAD_MS);
  await send("Page.removeScriptToEvaluateOnNewDocument", script);
}

export { evaluate as eval };
