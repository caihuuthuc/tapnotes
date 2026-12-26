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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import uniffi.tapnotes_ffi.GuitarTopic
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step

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
            MaterialTheme(colorScheme = Ink.scheme) { App(state, run) }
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

private enum class Page { Home, Practice, Rhythm, Reading, Sight, Theory, Ear, Places, ChordShapes, Strumming }

private fun pageOf(topic: GuitarTopic) = when (topic) {
    GuitarTopic.PLACES -> Page.Places
    GuitarTopic.CHORD_SHAPES -> Page.ChordShapes
}

@Composable
internal fun App(state: AppState, run: Runner) {
    LaunchedEffect(run.running) {
        while (run.running) withFrameNanos { run.frame() }
    }
    // A result belongs to the lesson, tempo and hands it was scored on.
    LaunchedEffect(state.lesson, state.bpm, state.only) { run.report = null }

    var menu by rememberSaveable { mutableStateOf(false) }
    var page by rememberSaveable { mutableStateOf(Page.Home) }
    // The step the page opens with: a level instead of its list. A lesson is chosen in `state`. Not kept: the page keeps where it is.
    var opening by remember { mutableStateOf<Step?>(null) }
    fun open(to: Page, step: Step? = null) {
        opening = step
        page = to
    }
    fun follow(step: Step) {
        // The result it may come from has been seen.
        run.report = null
        val to = when (val screen = step.screen) {
            is Screen.Rhythm -> {
                state.follow(screen.lesson)
                Page.Rhythm
            }
            is Screen.Reading -> Page.Reading
            is Screen.Theory -> Page.Theory
            is Screen.Ear -> Page.Ear
            is Screen.Guitar -> pageOf(screen.topic)
            is Screen.Strumming -> Page.Strumming
        }
        open(to, step)
    }

    // The same way back however an exercise was opened.
    fun leave() {
        page = when (page) {
            Page.Rhythm, Page.Reading, Page.Sight, Page.Ear -> Page.Practice
            Page.Practice, Page.Theory, Page.Home, Page.Places, Page.ChordShapes, Page.Strumming -> Page.Home
        }
    }

    BackHandler(page != Page.Home, ::leave)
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
                onPractice = { open(Page.Practice) },
                onTheory = { open(Page.Theory) },
                onGuitar = { open(pageOf(it)) },
                onStrumming = { open(Page.Strumming) },
            )
            Page.Practice -> PracticeScreen(
                state,
                onRhythm = { open(Page.Rhythm) },
                onRead = { open(Page.Reading) },
                onSight = { open(Page.Sight) },
                onEar = { open(Page.Ear) },
                onHome = ::leave,
            )
            Page.Reading -> ReadingScreen(state, opening = opening, onStep = ::follow, onBack = ::leave)
            Page.Sight -> SightScreen(state, run, onBack = ::leave)
            Page.Theory -> TheoryScreen(state, opening = opening, onStep = ::follow, onHome = ::leave)
            Page.Ear -> EarScreen(state, opening = opening, onStep = ::follow, onBack = ::leave)
            Page.Places, Page.ChordShapes -> {
                val topic = if (page == Page.Places) GuitarTopic.PLACES else GuitarTopic.CHORD_SHAPES
                key(topic) { GuitarScreen(state, topic, opening = opening, onStep = ::follow, onBack = ::leave) }
            }
            Page.Strumming -> StrumScreen(state, run, opening, ::follow, ::leave)
            Page.Rhythm -> RhythmScreen(state, run, menu, { menu = it }, ::follow, ::leave)
        }
        run.error?.let { ErrorDialog(it) { run.error = null } }
    }
}
