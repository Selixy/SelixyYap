// Starts the headless browser, here or on the host over ssh, and closes it.
import { spawn, spawnSync } from "node:child_process";
import { settings, time } from "#common";
import * as session from "#session";
import { sshArgs } from "./tunnel.js";

const CLOSE_MS = 2000;

function flags() {
  return [
    "--headless=new",
    `--user-data-dir=${settings.PROFILE}`,
    "--password-store=basic",
    "--no-first-run",
    `--remote-debugging-port=${settings.PORT}`,
    `--window-size=${settings.VIEWPORT.width},${settings.VIEWPORT.height}`,
    "--hide-scrollbars",
    `--lang=${settings.LANGUAGE}`,
    "about:blank",
  ];
}

function startHere() {
  const browser = spawn(settings.BROWSER, flags(), {
    detached: true,
    stdio: "ignore",
  });
  browser.unref();
}

function startOnHost() {
  const running = `curl -s -m 2 ${settings.ENDPOINT}/json/version >/dev/null`;
  const quoted = flags()
    .map((flag) => `'${flag}'`)
    .join(" ");
  const start = `setsid -f ${settings.BROWSER} ${quoted} >/dev/null 2>&1`;
  spawnSync("ssh", sshArgs([], [`${running} || ${start}`]), {
    stdio: "inherit",
  });
}

export function startBrowser() {
  if (settings.HOST) return startOnHost();
  return startHere();
}

export async function closeBrowser(version) {
  const browser = await session.connect(version.webSocketDebuggerUrl);
  await Promise.race([browser.send("Browser.close"), time.sleep(CLOSE_MS)]);
  browser.close();
}
