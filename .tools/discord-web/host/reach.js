// Tells whether the browser's debugging port answers on this machine.
import { settings, time } from "#common";

const ANSWER_MS = 2000;
const RETRY_MS = 500;
const RETRIES = 30;

export async function version() {
  try {
    const answer = await fetch(`${settings.ENDPOINT}/json/version`, {
      signal: AbortSignal.timeout(ANSWER_MS),
    });
    return await answer.json();
  } catch {
    return null;
  }
}

export async function waitReachable() {
  for (let attempt = 0; attempt < RETRIES; attempt += 1) {
    if (await version()) return true;
    await time.sleep(RETRY_MS);
  }
  return false;
}
