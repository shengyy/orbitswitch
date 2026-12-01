import { LogicalPosition } from "@tauri-apps/api/dpi";
import { Menu, type MenuOptions } from "@tauri-apps/api/menu";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { MouseEvent } from "react";
import { t } from "./i18n";
import { ipc } from "./ipc";
import type { Account } from "./types";

const REPOSITORY = "https://github.com/shengyy/orbitswitch";
const WEBSITE = "https://shengyy.github.io/orbitswitch/";

let lastMenu: Promise<Menu | undefined> = Promise.resolve(undefined);

function anchor(event: MouseEvent): LogicalPosition {
  const target = event.currentTarget as HTMLElement | null;
  if (event.type === "click" && target) {
    const rect = target.getBoundingClientRect();
    return new LogicalPosition(rect.left, rect.bottom + 4);
  }
  return new LogicalPosition(event.clientX, event.clientY);
}

function popup(items: NonNullable<MenuOptions["items"]>, at: LogicalPosition) {
  // popup() can resolve before a click. Keep its menu alive until the next
  // request, and finish closing it before asking Tauri to show the next one.
  const next = lastMenu.then(async (previous) => {
    await previous?.close();
    const menu = await Menu.new({ items });
    try {
      await menu.popup(at);
      return menu;
    } catch (error) {
      await menu.close();
      throw error;
    }
  });
  lastMenu = next.catch(() => undefined);
  return next;
}

export async function showAppMenu(
  event: MouseEvent,
  version: string,
  update: { checking: boolean; enabled: boolean; onCheck: () => void },
) {
  const at = anchor(event);
  const launchAtLogin = await ipc.autostartEnabled().catch(() => false);
  await popup(
    [
      { text: `OrbitSwitch ${version}`, enabled: false },
      {
        text: t(update.checking ? "update.checking" : "menu.checkUpdate"),
        enabled: update.enabled && !update.checking,
        action: update.onCheck,
      },
      { item: "Separator" },
      {
        text: t("menu.launchAtLogin"),
        checked: launchAtLogin,
        action: () => void ipc.setAutostart(!launchAtLogin),
      },
      { text: t("menu.logs"), action: () => void ipc.revealLogs() },
      { item: "Separator" },
      { text: t("menu.website"), action: () => void openUrl(WEBSITE) },
      { text: t("menu.github"), action: () => void openUrl(REPOSITORY) },
      { item: "Separator" },
      { text: t("menu.quit"), action: () => void ipc.quit() },
    ],
    at,
  );
}

interface AccountActions {
  onReauth: () => void;
  onRemove: () => void;
}

export async function showAccountMenu(event: MouseEvent, account: Account, actions: AccountActions) {
  await popup(
    [
      { text: t("menu.reauth"), action: actions.onReauth },
      // A native menu click is not a page gesture, so the web clipboard API would refuse it.
      { text: t("menu.copyEmail"), action: () => void writeText(account.email) },
      { item: "Separator" },
      { text: t("menu.remove"), action: actions.onRemove },
    ],
    anchor(event),
  );
}
