import { afterEach, expect, mock, spyOn, test } from "bun:test";
import { Menu } from "@tauri-apps/api/menu";
import type { MouseEvent } from "react";
import { ipc } from "../src/ipc";

afterEach(() => mock.restore());

test("a replacement menu waits for the previous native menu to close", async () => {
  // Bun's navigator may omit the language read when the UI module loads.
  const needsLanguage = !navigator.language;
  if (needsLanguage) Object.defineProperty(navigator, "language", { value: "en", configurable: true });
  const { showAppMenu } = await import("../src/menus").finally(() => {
    if (needsLanguage) Reflect.deleteProperty(navigator, "language");
  });
  const closing = Promise.withResolvers<void>();
  const closed = Promise.withResolvers<void>();
  const show = mock(async () => {});
  class TestMenu extends Menu {
    constructor() {
      super(1, "test");
    }
    override popup = show;
    override async close() {
      closing.resolve();
      await closed.promise;
    }
  }
  spyOn(Menu, "new").mockImplementation(async () => new TestMenu());
  spyOn(ipc, "autostartEnabled").mockResolvedValue(false);
  const event = { type: "contextmenu", clientX: 0, clientY: 0 } as MouseEvent;
  const open = () => showAppMenu(event, "test", { checking: false, enabled: true, onCheck: () => {} });

  await open();
  const replacement = open();
  await closing.promise;
  const shownDuringClose = show.mock.calls.length;
  closed.resolve();
  await replacement;

  expect(shownDuringClose).toBe(1);
  expect(show).toHaveBeenCalledTimes(2);
});
