// Reads the bench's settings from .env/paths.env at the repository's root.
// Without that file the browser runs on this machine, its profile in the cache.
import { existsSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dirname, "..", "..", "..", "..");
const ENV_FILE = join(ROOT, ".env", "paths.env");
const DEFAULT_PORT = 9333;

if (existsSync(ENV_FILE)) process.loadEnvFile(ENV_FILE);

export const CACHE = join(ROOT, ".tools", "cache", "discord-web");
export const PORT = Number(process.env.DISCORD_WEB_PORT || DEFAULT_PORT);
export const ENDPOINT = `http://127.0.0.1:${PORT}`;
export const HOST = process.env.DISCORD_WEB_HOST || "";
export const JUMP = process.env.DISCORD_WEB_JUMP || "";
export const LINK = process.env.DISCORD_WEB_LINK || "";
export const PROFILE = process.env.DISCORD_WEB_PROFILE || join(CACHE, "profile");
export const BROWSER = process.env.DISCORD_WEB_BROWSER || "chromium";
export const HOME = "https://discord.com/channels/@me";
export const LANGUAGE = "fr";
export const VIEWPORT = {
  width: 1280,
  height: 800,
};
