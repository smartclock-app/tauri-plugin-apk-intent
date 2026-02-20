<script>
  import Greet from "./lib/Greet.svelte";
  import { installApk } from "tauri-plugin-apk-intent-api";

  let response = $state("");
  let apkPath = $state("");

  function updateResponse(returnValue) {
    response +=
      `[${new Date().toLocaleTimeString()}] ` +
      (typeof returnValue === "string" ? returnValue : JSON.stringify(returnValue)) +
      "<br>";
  }

  async function _installApk() {
    if (!apkPath.trim()) {
      updateResponse("Please enter an APK file path");
      return;
    }

    try {
      await installApk(apkPath);
      updateResponse("APK install intent launched successfully!");
    } catch (error) {
      updateResponse(`Error: ${error}`);
    }
  }
</script>

<main class="container">
  <h1>Welcome to Tauri!</h1>

  <div class="row">
    <a href="https://vite.dev" target="_blank">
      <img src="/vite.svg" class="logo vite" alt="Vite Logo" />
    </a>
    <a href="https://tauri.app" target="_blank">
      <img src="/tauri.svg" class="logo tauri" alt="Tauri Logo" />
    </a>
    <a href="https://svelte.dev" target="_blank">
      <img src="/svelte.svg" class="logo svelte" alt="Svelte Logo" />
    </a>
  </div>

  <p>Click on the Tauri, Vite, and Svelte logos to learn more.</p>

  <div class="row">
    <Greet />
  </div>

  <div>
    <h2>APK Installer</h2>
    <p><strong>Note:</strong> This plugin only works on Android devices. Desktop and iOS will return an error.</p>
    <div style="margin: 10px 0;">
      <input
        type="text"
        bind:value={apkPath}
        placeholder="/storage/emulated/0/Download/app.apk"
        style="width: 400px; padding: 5px; margin-right: 10px;"
      />
      <button onclick={_installApk} disabled={!apkPath.trim()}>Install APK</button>
    </div>
    <p style="font-size: 0.85em; color: #888;">Enter the absolute path to an APK file on the device.</p>
    <div>{@html response}</div>
  </div>
</main>

<style>
  .logo.vite:hover {
    filter: drop-shadow(0 0 2em #747bff);
  }

  .logo.svelte:hover {
    filter: drop-shadow(0 0 2em #ff3e00);
  }
</style>
