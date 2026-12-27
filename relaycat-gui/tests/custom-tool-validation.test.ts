import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { I18N } from "../src/i18n.ts";

const source = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const addTool = source.match(/async function addCustomTool\(\) \{[\s\S]*?\n\}/)?.[0] ?? "";

test("custom tool errors explain the length limit with a localized settings title", () => {
  assert.match(addTool, /name\.length > 32[\s\S]*?t\("tool_name_too_long"\)/);
  assert.match(addTool, /t\("set_title"\)/);
  assert.doesNotMatch(addTool, /t\("settings"\)/);
  for (const language of ["zh", "en"] as const) {
    assert.match(I18N[language].tool_name_too_long, /32/);
    assert.ok(I18N[language].set_title);
  }
});
