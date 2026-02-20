use tauri::{command, AppHandle, Runtime};

use crate::models::*;
use crate::ApkIntentExt;
use crate::Result;

#[command]
pub(crate) async fn install_apk<R: Runtime>(
    app: AppHandle<R>,
    payload: InstallApkRequest,
) -> Result<InstallApkResponse> {
    app.apk_intent().install_apk(payload)
}
