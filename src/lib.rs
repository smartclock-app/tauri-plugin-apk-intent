use tauri::{
  plugin::{Builder, TauriPlugin},
  Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::ApkIntent;
#[cfg(mobile)]
use mobile::ApkIntent;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the apk-intent APIs.
pub trait ApkIntentExt<R: Runtime> {
  fn apk_intent(&self) -> &ApkIntent<R>;
}

impl<R: Runtime, T: Manager<R>> crate::ApkIntentExt<R> for T {
  fn apk_intent(&self) -> &ApkIntent<R> {
    self.state::<ApkIntent<R>>().inner()
  }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  Builder::new("apk-intent")
    .invoke_handler(tauri::generate_handler![commands::install_apk])
    .setup(|app, api| {
      #[cfg(mobile)]
      let apk_intent = mobile::init(app, api)?;
      #[cfg(desktop)]
      let apk_intent = desktop::init(app, api)?;
      app.manage(apk_intent);
      Ok(())
    })
    .build()
}
