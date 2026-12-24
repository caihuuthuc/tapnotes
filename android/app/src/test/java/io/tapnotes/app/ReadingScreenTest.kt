package io.tapnotes.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import uniffi.tapnotes_ffi.Reader

private const val ASKED = "Nốt này tên gì?"

/** Asks for Rê first, and remembers what the screen told it. */
private class Asker : Reader(null, 0.0) {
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
}
