// Every step's verb, by name.
import * as browse from "./browse.js";
import * as capture from "./capture.js";
import * as input from "./input/index.js";

export const verbs = {
  ...browse,
  ...capture,
  ...input,
};
