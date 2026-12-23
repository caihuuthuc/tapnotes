package io.tapnotes.app

import android.os.SystemClock
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import java.time.Duration
import org.robolectric.shadows.ShadowSystemClock

/**
 * Lets time pass, for the timers of the screen and for the clock that times answers. They are two
 * clocks, and waiting moves the second a little by itself.
 */
fun ComposeContentTestRule.pass(ms: Long) {
    val end = SystemClock.uptimeMillis() + ms
    // In steps, as one timer may start the next.
    repeat((ms / 100).toInt()) {
        mainClock.advanceTimeBy(100, ignoreFrameDuration = true)
        waitForIdle()
    }
    ShadowSystemClock.advanceBy(Duration.ofMillis(maxOf(0, end - SystemClock.uptimeMillis())))
}
