#!/usr/bin/env node
// Reference captures of Discord's web client: up, run NAME STEP..., stop.
import * as host from "#host";
import * as steps from "#steps";

const USAGE = "discord-web up | run NAME STEP... | stop";
const commands = {
  up: host.up,
  run: steps.run,
  stop: host.stop,
};
const [command, ...rest] = process.argv.slice(2);
const action = commands[command];

if (!action) {
  console.error(USAGE);
  process.exit(2);
}
await action(...rest);
