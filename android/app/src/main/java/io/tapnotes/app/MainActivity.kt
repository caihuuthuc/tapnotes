package io.tapnotes.app

import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme

class MainActivity : ComponentActivity() {
    private external fun initAndroid(context: Context)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // The native side may be told about the app only once per process.
        if (!started) {
            System.loadLibrary("tapnotes_ffi")
            initAndroid(applicationContext)
            started = true
        }
        // Light theme only, so dark icons in the system bars.
        val bars = SystemBarStyle.light(0, 0)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        val state = AppState(applicationContext)
        setContent {
            MaterialTheme(colorScheme = lightColorScheme(primary = Ink.blue)) { Zones(state, null) }
        }
    }

    private companion object {
        var started = false
    }
}
