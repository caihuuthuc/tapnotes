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
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.strongCount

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

private enum class Page { Home, Rhythm, Reading, Theory, Ear }

@Composable
internal fun App(state: AppState, run: Runner) {
    LaunchedEffect(run.running) {
        while (run.running) withFrameNanos { run.frame() }
    }
    // A result belongs to the lesson, tempo and hands it was scored on.
    LaunchedEffect(state.lesson, state.bpm, state.only) { run.report = null }

    var menu by rememberSaveable { mutableStateOf(false) }
    var page by rememberSaveable { mutableStateOf(Page.Home) }
    // The level the page opens with, instead of its list. Not kept: the page keeps where it is.
    var opening by remember { mutableStateOf<Step?>(null) }
    fun open(to: Page, step: Step? = null) {
        opening = step
        page = to
    }
    fun follow(step: Step) {
        val to = when (step.screen) {
            is Screen.Reading -> Page.Reading
            is Screen.Theory -> Page.Theory
            is Screen.Ear -> Page.Ear
        }
        open(to, step)
    }

    BackHandler(page != Page.Home) { page = Page.Home }
    BackHandler(run.running || run.report != null || run.calibration != null) {
        // The first press ends a run, the next one closes what it left to look at.
        if (run.running) {
            run.halt()
        } else {
            run.stop()
            run.report = null
        }
    }
    // Declared last, so it wins while the menu is open.
    BackHandler(menu) { menu = false }

    Box(Modifier.fillMaxSize()) {
        when (page) {
            Page.Home -> HomeScreen(
                state,
                onStep = ::follow,
                onRhythm = { open(Page.Rhythm) },
                onRead = { open(Page.Reading) },
                onTheory = { open(Page.Theory) },
                onEar = { open(Page.Ear) },
            )
            Page.Reading -> ReadingScreen(state, opening = opening, onStep = ::follow) { page = Page.Home }
            Page.Theory -> TheoryScreen(state, opening = opening, onStep = ::follow) { page = Page.Home }
            Page.Ear -> EarScreen(state, opening = opening, onStep = ::follow) { page = Page.Home }
            Page.Rhythm -> RhythmScreen(state, run, menu, { menu = it }) { page = Page.Home }
        }
        run.error?.let { ErrorDialog(it) { run.error = null } }
    }
}

/** The lesson to tap along to, and what a run leads to. */
@Composable
private fun RhythmScreen(state: AppState, run: Runner, menu: Boolean, onMenu: (Boolean) -> Unit, onHome: () -> Unit) {
    Box(Modifier.fillMaxSize()) {
        Zones(state, run.tick, run::tap)
        if (!run.running && run.report == null && run.calibration == null) StartTarget(run::start)
        run.count?.let {
            val beats = remember(state.lesson) { state.shelf.meta(state.lesson).beats }
            CountOverlay(it, strongCount(beats, it.toUInt()), run.last?.verdict)
        }
        run.report?.let { ResultsScreen(it, onAgain = run::start) { run.report = null } }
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
        MeterSign(state)
        MenuButton {
            run.stop()
            onMenu(true)
        }
        Drawer(
            menu,
            state,
            onClose = { onMenu(false) },
            onPicked = { onMenu(false) },
            onCalibrate = {
                onMenu(false)
                run.calibrate()
            },
            onHome = {
                onMenu(false)
                run.report = null
                onHome()
            },
        )
    }
}
