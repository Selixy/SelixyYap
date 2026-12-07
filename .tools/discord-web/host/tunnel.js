// ssh to the machine that runs the browser, and the tunnel that brings its
// debugging port here.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { settings } from "#common";

const PID_FILE = join(settings.CACHE, "tunnel.pid");
const CONNECT_SECONDS = 15;

export function sshArgs(options, command = []) {
  const direct = !settings.LINK || existsSync(`/sys/class/net/${settings.LINK}`);
  const jump = settings.JUMP && !direct ? ["-J", settings.JUMP] : [];
  return [
    "-o",
    `ConnectTimeout=${CONNECT_SECONDS}`,
    ...jump,
    ...options,
    settings.HOST,
    ...command,
  ];
}

function forward() {
  return `${settings.PORT}:127.0.0.1:${settings.PORT}`;
}

export function openTunnel() {
  closeTunnel();
  const options = ["-o", "ExitOnForwardFailure=yes", "-N", "-L", forward()];
  const tunnel = spawn("ssh", sshArgs(options), {
    detached: true,
    stdio: "ignore",
  });
  tunnel.unref();
  mkdirSync(settings.CACHE, { recursive: true });
  writeFileSync(PID_FILE, `${tunnel.pid}\n`);
}

export function closeTunnel() {
  if (!existsSync(PID_FILE)) return;
  const pid = Number(readFileSync(PID_FILE, "utf8"));
  const command = `/proc/${pid}/cmdline`;
  rmSync(PID_FILE);
  if (!existsSync(command)) return;
  if (readFileSync(command, "utf8").includes(forward())) process.kill(pid);
}
