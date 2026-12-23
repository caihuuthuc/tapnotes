package io.tapnotes.app

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SoundsTest {
    private val scope = TestScope()
    private var closed = 0
    private val sounds = Sounds(scope) { closed++ }

    @Test
    fun aSoundDueToEndDoesNotStopTheOneThatTookItsPlace() {
        sounds.play({ 1_000u })
        // The end of the first is due now, and has not run yet.
        scope.advanceTimeBy(1_500)
        sounds.play({ 1_000u })
        scope.advanceTimeBy(900)
        assertEquals(0, closed)
        assertTrue(sounds.playing)
        scope.advanceUntilIdle()
        assertEquals(1, closed)
        assertFalse(sounds.playing)
    }

    @Test
    fun whatDoesNotSoundLeavesTheOneBeforeToEnd() {
        sounds.play({ 1_000u })
        assertEquals(null, sounds.play({ null }))
        scope.advanceUntilIdle()
        assertEquals(1, closed)
    }
}
