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

let onScreen: Menu | undefined;

function anchor(event: MouseEvent): LogicalPosition {
  const target = event.currentTarget as HTMLElement | null;
  if (event.type === "click" && target) {
    const rect = target.getBoundingClientRect();
    return new LogicalPosition(rect.left, rect.bottom + 4);
  }
  return new LogicalPosition(event.clientX, event.clientY);
}

async function popup(items: NonNullable<MenuOptions["items"]>, at: LogicalPosition) {
  const menu = await Menu.new({ items });
  // popup() can resolve before a click. Keep the menu until the next one opens.
  const previous = onScreen;
  onScreen = menu;
  await Promise.all([menu.popup(at), previous?.close()]);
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
