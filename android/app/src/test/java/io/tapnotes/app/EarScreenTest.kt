package io.tapnotes.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.runtime.CompositionLocalProvider
import androidx.lifecycle.Lifecycle.State
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import uniffi.tapnotes_ffi.EarTrainer
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step

private const val ASKED = "Bạn nghe thấy quãng nào?"
private const val SILENT = "Máy không phát được tiếng"
private const val PLAY_MS = 1_300L

/** Asks the same first question every time, plays nothing, and remembers what the screen told it. */
private class SilentTrainer(stored: String? = null) : EarTrainer(stored, 0.0) {
    var device = true
    var broken = false
    val played = mutableListOf<String>()
    val answeredAfter = mutableListOf<Double>()

    private fun sound(name: String): UInt? {
        if (!device) return null
        played += name
        return PLAY_MS.toUInt()
    }

    override fun start(level: UInt, random: Double) = super.start(level, 0.0)
    override fun play() = sound("question")
    override fun playWrong() = sound("wrong")
    override fun playBoth() = sound("both")
    override fun playGuide() = sound("guide")
    override fun lost() = broken

    var stops = 0
    override fun stop() {
        stops++
        super.stop()
    }

    override fun answer(choice: UInt, ms: Double): Boolean {
        if (broken) return false
        answeredAfter += ms
        return super.answer(choice, ms)
    }
}

@RunWith(RobolectricTestRunner::class)
class EarScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val state = AppState(RuntimeEnvironment.getApplication())
    private val trainer = SilentTrainer()
    private val app = object : LifecycleOwner {
        override val lifecycle = LifecycleRegistry.createUnsafe(this).apply { currentState = State.RESUMED }
    }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    /** Opens a level for the first time, which shows its page, and goes on to the question. */
    private fun open(level: String = "Quãng 3") {
        rule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides app) { EarScreen(state, trainer) {} }
        }
        press(level)
        press("Bắt đầu")
    }

    private val right by lazy {
        EarTrainer(null, 0.0).use {
            it.start(2u, 0.0)
            it.answer(0u, 0.0)
            it.card().solution!!.toInt()
        }
    }
    private val names = listOf("3 thứ", "3 trưởng")

    @Test
    fun aQuestionPlaysByItselfAndAgainForFree() {
        open()
        assertEquals(listOf("question"), trainer.played)
        shows("Đang phát…")
        rule.pass(PLAY_MS + 300)
        press("Nghe lại")
        rule.pass(PLAY_MS + 300)
        press("Nghe lại")
        assertEquals(3, trainer.played.size)
        shows("0/20")
        shows(ASKED)
    }

    @Test
    fun aLevelOpenedFromThePathPlaysOnce() {
        val seen = SilentTrainer(passed(10))
        rule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides app) {
                EarScreen(state, seen, Step(Screen.Ear, 2u, "")) {}
            }
        }
        rule.waitForIdle()
        assertEquals(listOf("question"), seen.played)
        shows("Cấp 3 · Quãng 3")
    }

    @Test
    fun theClockStartsWhenTheFirstPlayingEnds() {
        open()
        rule.pass(PLAY_MS + 1_000)
        press("Nghe lại")
        rule.pass(1_000)
        press(names[right])
        assertEquals(2_000.0, trainer.answeredAfter.single(), 200.0)
        shows("Đúng, ${names[right]}")
        assertEquals(trainer.stored(), AppState(RuntimeEnvironment.getApplication()).ear())
        rule.pass(1_500)
        shows(ASKED)
        assertEquals(listOf("question", "question", "question"), trainer.played)
    }

    @Test
    fun aMissPlaysBothAndEachStaffPlaysItsOwn() {
        open()
        press(names[1 - right])
        shows("Chưa đúng, đây là ${names[right]}. Bấm ${names[right]} để tiếp")
        press("✗ Bạn chọn: ${names[1 - right]}")
        press("✓ Đúng là: ${names[right]}")
        assertEquals(listOf("question", "both", "wrong", "question"), trainer.played)
        rule.pass(10_000)
        press("✓ ${names[right]}")
        rule.pass(1_500)
        shows(ASKED)
    }

    @Test
    fun aChordSoundsOnceMoreAfterTheRightAnswerAndThenTheNextOneComes() {
        open("Hợp âm")
        shows("Bạn nghe thấy hợp âm nào?")
        rule.pass(PLAY_MS + 300)
        // The first question is a major chord.
        press("Trưởng")
        assertEquals(listOf("question", "question"), trainer.played)
        val showMs = trainer.card().showMs.toLong()
        rule.pass(showMs - 200)
        assertEquals("not before it has sounded", 2, trainer.played.size)
        rule.pass(400)
        shows("Bạn nghe thấy hợp âm nào?")
        assertEquals(3, trainer.played.size)
    }

    @Test
    fun aMissedChordIsComparedWithTheOneChosen() {
        open("Hợp âm")
        press("Thứ")
        assertEquals(listOf("question", "both"), trainer.played)
        shows("✗ Bạn chọn: Thứ")
        shows("✓ Đúng là: Trưởng")
    }

    @Test
    fun withoutSoundThereIsNothingToAnswer() {
        trainer.device = false
        open()
        shows(SILENT)
        rule.onNodeWithText(names[0]).assertDoesNotExist()
        rule.pass(60_000)
        trainer.device = true
        press("Thử lại")
        rule.pass(PLAY_MS + 1_000)
        press(names[right])
        assertEquals(1_000.0, trainer.answeredAfter.single(), 200.0)
    }

    @Test
    fun aSoundThatBreaksOffTakesNoPoints() {
        open()
        trainer.broken = true
        press(names[1 - right])
        shows(SILENT)
        assertEquals(0, trainer.answeredAfter.size)
    }

    @Test
    fun thePageStopsTheClockAndTheQuestionPlaysAfterIt() {
        open()
        rule.pass(PLAY_MS + 3_000)
        rule.onNodeWithContentDescription("Xem lại giải thích").performClick()
        rule.pass(60_000)
        press("Bắt đầu")
        assertEquals(listOf("question", "question"), trainer.played)
        rule.pass(PLAY_MS + 1_000)
        press(names[right])
        assertEquals(4_000.0, trainer.answeredAfter.single(), 200.0)
    }

    @Test
    fun theNextQuestionStaysSilentUntilItIsOnScreen() {
        open()
        press(names[right])
        rule.onNodeWithContentDescription("Xem lại giải thích").performClick()
        rule.pass(5_000)
        assertEquals(listOf("question"), trainer.played)
        press("Bắt đầu")
        assertEquals(listOf("question", "question"), trainer.played)
        press("‹ Các cấp")
        rule.pass(5_000)
        assertEquals(2, trainer.played.size)
    }

    @Test
    fun aComparisonThatCannotBeHeardIsToldAndTheAnswerStays() {
        open()
        trainer.device = false
        press(names[1 - right])
        shows(SILENT)
        press("Thử lại")
        shows("Chưa đúng, đây là ${names[right]}. Bấm ${names[right]} để tiếp")
    }

    @Test
    fun theEndOfASoundDoesNotStopTheNextOne() {
        open()
        rule.pass(PLAY_MS + 300)
        press("Nghe lại")
        val before = trainer.stops
        rule.pass(1_000)
        assertEquals("the end of the first sound", before, trainer.stops)
        rule.pass(1_000)
        assertEquals("its own end", before + 1, trainer.stops)
    }

    @Test
    fun nothingPlaysOrCountsOutOfTheApp() {
        open()
        rule.pass(PLAY_MS + 1_000)
        rule.runOnIdle { app.lifecycle.currentState = State.CREATED }
        rule.pass(60_000)
        assertEquals(1, trainer.played.size)
        rule.runOnIdle { app.lifecycle.currentState = State.RESUMED }
        rule.pass(PLAY_MS + 1_000)
        press(names[right])
        assertEquals(2_000.0, trainer.answeredAfter.single(), 200.0)
        rule.runOnIdle { app.lifecycle.currentState = State.CREATED }
        rule.pass(5_000)
        assertEquals("the next question waits", 2, trainer.played.size)
        rule.runOnIdle { app.lifecycle.currentState = State.RESUMED }
        rule.waitForIdle()
        assertEquals(3, trainer.played.size)
    }
}
