package uk.co.danpeak.smartclock.apk_intent

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import androidx.core.content.FileProvider
import java.io.File

class Example {
    fun installApk(activity: Activity, path: String) {
        val file = File(path)
        
        if (!file.exists()) {
            throw IllegalArgumentException("APK file does not exist: $path")
        }
        
        if (!file.name.endsWith(".apk", ignoreCase = true)) {
            throw IllegalArgumentException("File is not an APK: $path")
        }
        
        val uri: Uri = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            // For Android 7.0 and above, use FileProvider
            val authority = "${activity.packageName}.fileprovider"
            FileProvider.getUriForFile(activity, authority, file)
        } else {
            // For older versions, use file:// URI
            Uri.fromFile(file)
        }
        
        val intent = Intent(Intent.ACTION_INSTALL_PACKAGE).apply {
            data = uri
            flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK
            putExtra(Intent.EXTRA_NOT_UNKNOWN_SOURCE, true)
            putExtra(Intent.EXTRA_RETURN_RESULT, true)
        }
        
        activity.startActivity(intent)
    }
}
