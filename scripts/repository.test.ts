import { expect, test } from "bun:test";
import { $ } from "bun";

test("only the root user and agent guides are tracked Markdown", async () => {
  const files = await $`git ls-files --full-name -z -- ':(top,icase)*.md'`.text();
  expect(files.split("\0").filter(Boolean)).toEqual(["AGENTS.md", "README.md"]);
});
