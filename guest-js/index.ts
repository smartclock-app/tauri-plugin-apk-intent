import { invoke } from "@tauri-apps/api/core";

/**
 * Installs an APK file on Android devices by launching the system install intent.
 * @param path - Absolute file path to the APK file
 * @returns Promise that resolves when the install intent is launched
 * @throws Error on non-Android platforms
 */
export async function installApk(path: string): Promise<void> {
  await invoke<{ success: boolean }>("plugin:apk-intent|install_apk", {
    payload: {
      path,
    },
  });
}
