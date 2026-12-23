package io.tapnotes.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import java.time.Duration
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowSystemClock
import uniffi.tapnotes_ffi.IntervalTrainer

private const val ASKED = "Quãng này là quãng gì?"

/** Asks the same questions every time, and remembers what the screen told it. */
private class Trainer : IntervalTrainer(null, 0.0) {
    var stops = 0
    val answeredAfter = mutableListOf<Double>()

    override fun start(level: UInt, random: Double) = super.start(level, 0.0)

    override fun answer(choice: UInt, ms: Double): Boolean {
        answeredAfter += ms
        return super.answer(choice, ms)
    }

    override fun stop() {
        stops++
        super.stop()
    }
}

@RunWith(RobolectricTestRunner::class)
class TheoryScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val state = AppState(RuntimeEnvironment.getApplication())
    private val trainer = Trainer()
    private val showMs = trainer.card().showMs.toLong()

    /** Lets time pass, for the timers and for the clock that times answers. */
    private fun pass(ms: Long) {
        ShadowSystemClock.advanceBy(Duration.ofMillis(ms))
        rule.mainClock.advanceTimeBy(ms)
        rule.waitForIdle()
    }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    /** Opens a level for the first time, which shows its page, and goes on to the question. */
    private fun open(level: String) {
        press(level)
        press("Bắt đầu")
        rule.onNodeWithText(ASKED).assertIsDisplayed()
    }

    private fun toLevels() {
        rule.setContent { TheoryScreen(state, trainer) {} }
        press("Quãng")
    }

    /** Presses the right answer. The first question of a level is always the same one. */
    private fun answer(level: UInt) {
        val options = trainer.card().options
        val right = options.indices.first { i ->
            IntervalTrainer(null, 0.0).use {
                it.start(level, 0.0)
                it.answer(i.toUInt(), 0.0)
                it.card().wrong == null
            }
        }
        press(options[right])
    }

    @Test
    fun aRightAnswerIsSavedAndGoesOnOnceItHasSounded() {
        toLevels()
        open("Quãng 2 và 3")
        answer(2u)
        rule.onNodeWithText("1/20").assertIsDisplayed()
        assertEquals(trainer.stored(), AppState(RuntimeEnvironment.getApplication()).intervals())
        pass(showMs - 100)
        rule.onNodeWithText(ASKED).assertDoesNotExist()
        pass(200)
        rule.onNodeWithText(ASKED).assertIsDisplayed()
    }

    @Test
    fun theNextQuestionDoesNotCutOffTheExample() {
        toLevels()
        open("Quãng 2 và 3")
        answer(2u)
        rule.onNodeWithContentDescription("Xem lại giải thích").performClick()
        press("Nghe thử")
        rule.waitForIdle()
        val before = trainer.stops
        pass(showMs + 100)
        assertEquals(before, trainer.stops)
        pass(60_000)
        assertEquals("the device is closed after the sound", before + 1, trainer.stops)
    }

    @Test
    fun readingThePageAgainDoesNotCountAsThinking() {
        toLevels()
        open("Quãng 2 và 3")
        pass(3_000)
        rule.onNodeWithContentDescription("Xem lại giải thích").performClick()
        pass(60_000)
        press("Bắt đầu")
        pass(2_000)
        answer(2u)
        assertEquals(5_000.0, trainer.answeredAfter.single(), 200.0)
    }

    @Test
    fun aTimerFromTheLevelBeforeChangesNothing() {
        toLevels()
        open("Quãng 2 và 3")
        answer(2u)
        press("‹ Các cấp")
        open("Quãng 6 và 7")
        pass(5_000)
        rule.onNodeWithText("0/20").assertIsDisplayed()
        answer(4u)
        assertEquals(5_000.0, trainer.answeredAfter.last(), 200.0)
    }
}
