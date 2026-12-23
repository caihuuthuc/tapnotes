package io.tapnotes.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** What the device may still have to play when the sound should be over. */
private const val TAIL_MS = 500L

/**
 * The sounds of one screen, one at a time. `close` ends the sound and closes the device. The end of
 * a sound closes the device only if no other took its place.
 */
class Sounds(private val scope: CoroutineScope, private val close: () -> Unit) {
    var playing by mutableStateOf(false)
        private set
    private var ending: Job? = null

    /** `start` returns how long its sound takes, in ms; `null` when there is none. */
    fun play(start: () -> UInt?, onEnd: () -> Unit = {}): UInt? {
        val ms = start() ?: return null
        ending?.cancel()
        playing = true
        ending = scope.launch {
            delay(ms.toLong())
            playing = false
            onEnd()
            delay(TAIL_MS)
            close()
        }
        return ms
    }

    fun stop() {
        ending?.cancel()
        close()
        playing = false
    }
}
