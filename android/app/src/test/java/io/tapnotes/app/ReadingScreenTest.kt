package io.tapnotes.app

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle.State
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.tapnotes_ffi.Reader
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step

private const val ASKED = "Nốt này tên gì?"

/** Asks for Rê first, and remembers what the screen told it. */
private class Asker(stored: String? = null) : Reader(stored, 0.0) {
    var stops = 0
    val answeredAfter = mutableListOf<Double>()

    override fun start(level: UInt, random: Double) = super.start(level, 0.0)

    override fun answer(name: UInt, ms: Double): Boolean {
        answeredAfter += ms
        return super.answer(name, ms)
    }

    override fun stop() {
        stops++
        super.stop()
    }
}

@RunWith(RobolectricTestRunner::class)
class ReadingScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val state = AppState(RuntimeEnvironment.getApplication())
    private val reader = Asker()

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun guide() = rule.onNodeWithContentDescription("Xem lại giải thích").performClick()

    /** Opens level 1 from the list. */
    private fun open() = press("1")

    @Test
    fun thePageOpensByItselfOnlyTheFirstTime() {
        rule.setContent { ReadingScreen(state, reader) {} }
        open()
        rule.onNodeWithText(ASKED).assertDoesNotExist()
        press("Bắt đầu")
        rule.onNodeWithText(ASKED).assertIsDisplayed()
        press("‹ Các cấp")
        open()
        rule.onNodeWithText(ASKED).assertIsDisplayed()
    }

    @Test
    fun anEarlyLevelSaysWhatToLearnFirstAndStillOpens() {
        state.passLessons(4)
        rule.setContent { ReadingScreen(state, reader) {} }
        // One node, so a screen reader reads the advice with the level.
        rule.onNodeWithText("6").assert(hasText("Nên học trước: Đọc nốt cấp 1"))
        rule.onNodeWithText("1").assert(hasText("Chưa học"))
        press("6")
        rule.onNodeWithText("Cấp 6 · Thăng và giáng").assertIsDisplayed()
        press("Bắt đầu")
        rule.onNodeWithText("0/20").assertIsDisplayed()
    }

    @Test
    fun anEarlyLevelMayAskForALesson() {
        state.saveReading(storedProgress(3, *Array(4) { 1 to 0 }, *Array(4) { 0 to 0 }))
        state.passLessons(4)
        rule.setContent { ReadingScreen(state, reader) {} }
        rule.onNodeWithText("5").assert(hasText("Nên học trước: bài Nốt đen, hai tay cùng lúc"))
    }

    @Test
    fun afterAPassTheButtonLeadsToTheOtherExerciseWhoseTurnItIs() {
        val stored = storedProgress(3, 1 to 0, 1 to 0, 1 to 0, 0 to 19, *Array(4) { 0 to 0 })
        state.saveReading(stored)
        state.passLessons(4)
        val almost = Asker(stored)
        var step: Step? = null
        rule.setContent { ReadingScreen(state, almost, onStep = { step = it }) {} }
        press("4")
        val names = almost.card().names
        val right = Asker(stored).use {
            it.start(3u, 0.0)
            // Any answer gives the right one away.
            it.answer(0u, 0.0)
            it.card().solution!!.toInt()
        }
        press(names[right])
        rule.pass(almost.card().showMs.toLong() + 100)
        press("Luyện nhịp · Nốt đen, hai tay cùng lúc")
        assertEquals(Screen.Rhythm("Nốt đen, hai tay cùng lúc"), step?.screen)
    }

    @Test
    fun readingThePageAgainDoesNotCountAsThinking() {
        rule.setContent { ReadingScreen(state, reader) {} }
        open()
        press("Bắt đầu")
        rule.pass(3_000)
        guide()
        rule.pass(60_000)
        press("Bắt đầu")
        rule.pass(2_000)
        press("Rê")
        assertEquals(5_000.0, reader.answeredAfter.single(), 200.0)
        rule.onNodeWithText("1/20").assertIsDisplayed()
    }

    @Test
    fun outOfTheAppNothingSoundsAndNoTimeCounts() {
        val app = TestApp()
        rule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides app) { ReadingScreen(state, reader) {} }
        }
        open()
        press("Nghe thử")
        val before = reader.stops
        rule.runOnUiThread { app.lifecycle.currentState = State.CREATED }
        assertEquals(before + 1, reader.stops)
        rule.runOnUiThread { app.lifecycle.currentState = State.RESUMED }
        press("Bắt đầu")
        rule.pass(3_000)
        rule.runOnUiThread { app.lifecycle.currentState = State.CREATED }
        rule.pass(60_000)
        rule.runOnUiThread { app.lifecycle.currentState = State.RESUMED }
        rule.pass(2_000)
        press("Rê")
        assertEquals(5_000.0, reader.answeredAfter.single(), 200.0)
    }

    @Test
    fun theNextNoteDoesNotCutOffTheExample() {
        rule.setContent { ReadingScreen(state, reader) {} }
        open()
        press("Bắt đầu")
        press("Rê")
        guide()
        press("Nghe thử")
        rule.waitForIdle()
        val before = reader.stops
        rule.pass(reader.card().showMs.toLong() + 100)
        assertEquals(before, reader.stops)
        rule.pass(60_000)
        assertEquals("the device is closed after the sound", before + 1, reader.stops)
    }

    /** As high as a small phone lying down has it between its system bars. */
    @Test
    @Config(qualifiers = "w740dp-h312dp-land", fontScale = 2f)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun withLargeTextTheNamesAreWholeAndLeaveTheStaffRoom() {
        rule.setContent { ReadingScreen(state, reader) {} }
        rule.onNodeWithText("6").performClick()
        press("Bắt đầu")
        rule.onNodeWithText("Đô").assertHeightIsAtLeast(48.dp)
        val message = rule.onNodeWithText(ASKED).fetchSemanticsNode().boundsInRoot.top
        val bar = rule.onNodeWithText("0/20").fetchSemanticsNode().boundsInRoot.bottom
        assertTrue("the staff has ${message - bar} px", message - bar >= with(rule.density) { 64.dp.toPx() })
    }

    @Test
    fun theLevelReachedIsReadOutAsSelected() {
        rule.setContent { ReadingScreen(state, reader) {} }
        rule.onNodeWithText("1").assertIsSelected()
    }

    /** WCAG asks for 4.5 to 1. */
    @Test
    fun whiteTextCanBeReadOnBlue() {
        val contrast = (Color.White.luminance() + 0.05f) / (Ink.blue.luminance() + 0.05f)
        assertTrue("$contrast", contrast >= 4.5f)
    }
}
