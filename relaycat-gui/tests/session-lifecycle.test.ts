import assert from "node:assert/strict";
import test from "node:test";
import { createWithCancellation } from "../src/session-lifecycle.ts";

test("a session created after its tab closes is closed exactly once", async () => {
  let finishCreate!: (id: string) => void;
  let tabOpen = true;
  const closed: string[] = [];
  const created = createWithCancellation(
    () => new Promise<string>((resolve) => { finishCreate = resolve; }),
    () => tabOpen,
    async () => { closed.push("session-1"); },
  );
  tabOpen = false;
  finishCreate("session-1");
  assert.equal(await created, null);
  assert.deepEqual(closed, ["session-1"]);
});

test("a tab that remains open keeps its created session", async () => {
  let closed = false;
  const created = await createWithCancellation(
    async () => "session-2",
    () => true,
    async () => { closed = true; },
  );
  assert.equal(created, "session-2");
  assert.equal(closed, false);
});
