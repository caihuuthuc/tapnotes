package io.tapnotes.app

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.LifecycleStartEffect
import kotlinx.coroutines.delay

/** What is on screen of an exercise with Levels: their list, the page that explains one, or its questions. */
enum class Shown { Levels, Guide, Question }

/** How long a question has been thought about. */
class Thinking {
    // `null` while the clock stands still.
    private var from: Long? = null
    private var before = 0L

    val ms get() = from?.let { SystemClock.uptimeMillis() - it } ?: before

    /** Goes on counting `delay` ms from now. */
    fun start(delay: Long = 0) {
        from = SystemClock.uptimeMillis() + delay - before
    }

    fun pause() {
        before = maxOf(0, ms)
        from = null
    }

    fun reset() {
        before = 0
        from = null
    }
}

/** What the exercises with Levels have in common on screen. */
class LevelState(val sounds: Sounds, shown: MutableState<Shown>) {
    var shown by shown
    var saved by mutableStateOf(true)
    val thinking = Thinking()
    private var answers by mutableIntStateOf(0)

    /** The app is not on screen. */
    private var away = false

    fun toLevels() {
        sounds.stop()
        shown = Shown.Levels
    }

    fun answered() {
        answers++
    }

    /**
     * After each answer: leaves it on screen for `showMs`, then `next` brings the next question if there
     * is one. `resume` goes on with the question on screen. Out of the app nothing sounds and no time counts.
     */
    @Composable
    fun Follow(showMs: () -> UInt, next: () -> Boolean, resume: () -> Unit) {
        LaunchedEffect(answers) {
            if (answers == 0) return@LaunchedEffect
            delay(showMs().toLong())
            if (next()) {
                thinking.reset()
                if (shown == Shown.Question && !away) resume()
            }
        }
        LifecycleStartEffect(Unit) {
            away = false
            if (shown == Shown.Question) resume()
            onStopOrDispose {
                away = true
                thinking.pause()
                sounds.stop()
            }
        }
    }
}
