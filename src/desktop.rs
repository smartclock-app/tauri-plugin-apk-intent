use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> crate::Result<ApkIntent<R>> {
  Ok(ApkIntent(app.clone()))
}

/// Access to the apk-intent APIs.
pub struct ApkIntent<R: Runtime>(AppHandle<R>);

impl<R: Runtime> ApkIntent<R> {
  pub fn install_apk(&self, _payload: InstallApkRequest) -> crate::Result<InstallApkResponse> {
    Err(crate::Error::UnsupportedPlatform)
  }
}
