import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { isValidRemoteGrid } from "../src/remote-grid.ts";

const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

test("GUI accepts the complete CLI terminal cell budget", () => {
  assert.equal(isValidRemoteGrid(1200, 24), true);
  assert.equal(isValidRemoteGrid(4096, 64), true);
  assert.equal(isValidRemoteGrid(4096, 65), false);
  assert.equal(isValidRemoteGrid(4097, 1), false);
  assert.equal(isValidRemoteGrid(1, 4097), false);
});

test("only authenticated relay events can change the remote grid", () => {
  assert.doesNotMatch(main, /registerOscHandler\(9780/);
  assert.match(main, /payload\.remote_grid/);
});
