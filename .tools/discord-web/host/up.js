// up makes sure the reference browser answers on this machine; stop closes it
// and its tunnel.
import { settings } from "#common";
import * as session from "#session";
import { closeBrowser, startBrowser } from "./browser.js";
import { version, waitReachable } from "./reach.js";
import { closeTunnel, openTunnel } from "./tunnel.js";

export async function up() {
  if (await version()) return;
  session.forgetTabs();
  startBrowser();
  if (settings.HOST) openTunnel();
  if (!(await waitReachable())) throw new Error("The reference browser does not answer.");
}

export async function stop() {
  const running = await version();
  if (running) await closeBrowser(running);
  closeTunnel();
  session.forgetTabs();
}
