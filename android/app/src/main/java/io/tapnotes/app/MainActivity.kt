package io.tapnotes.app

import android.content.Context
import android.media.AudioManager
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier

class MainActivity : ComponentActivity() {
    private var runner: Runner? = null

    private external fun initAndroid(context: Context)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // The native side may be told about the app only once per process.
        if (!started) {
            System.loadLibrary("tapnotes_ffi")
            initAndroid(applicationContext)
            started = true
        }
        // The volume keys set the click's volume even before the first run.
        volumeControlStream = AudioManager.STREAM_MUSIC
        // Light theme only, so dark icons in the system bars.
        val bars = SystemBarStyle.light(0, 0)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        val state = AppState(applicationContext)
        val run = Runner(state).also { runner = it }
        setContent {
            MaterialTheme(colorScheme = lightColorScheme(primary = Ink.blue)) { App(state, run) }
        }
    }

    /** Leaving the app ends the run. */
    override fun onStop() {
        super.onStop()
        runner?.stop()
    }

    override fun onDestroy() {
        super.onDestroy()
        runner?.stop()
    }

    private companion object {
        var started = false
    }
}

@Composable
private fun App(state: AppState, run: Runner) {
    LaunchedEffect(run.running) {
        while (run.running) withFrameNanos { run.frame() }
    }
    // A result belongs to the lesson and tempo it was scored on.
    LaunchedEffect(state.lesson, state.bpm) { run.report = null }

    var menu by rememberSaveable { mutableStateOf(false) }

    BackHandler(run.running || run.report != null || run.calibration != null) {
        run.stop()
        run.report = null
    }
    // Declared last, so it wins while the menu is open.
    BackHandler(menu) { menu = false }

    Box(Modifier.fillMaxSize()) {
        Zones(state, run.tick, run::tap)
        if (!run.running && run.report == null && run.calibration == null) StartTarget(run::start)
        run.count?.let { CountOverlay(it) }
        run.report?.let { ResultsScreen(it) { run.report = null } }
        run.calibration?.let { calibration ->
            CalibrationScreen(
                calibration,
                onSave = { ms ->
                    if (!state.setLatency(ms)) run.error = "Không lưu được độ trễ trên máy này"
                    run.stop()
                },
                onRetry = run::calibrate,
                onCancel = run::stop,
            )
        }
        MenuButton {
            run.stop()
            menu = true
        }
        Drawer(
            menu,
            state,
            onClose = { menu = false },
            onCalibrate = {
                menu = false
                run.calibrate()
            },
        )
        run.error?.let { ErrorDialog(it) { run.error = null } }
    }
}
