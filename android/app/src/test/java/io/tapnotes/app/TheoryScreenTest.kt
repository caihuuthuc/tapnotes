package io.tapnotes.app

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle.State
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.tapnotes_ffi.TheoryTopic
import uniffi.tapnotes_ffi.TheoryTrainer

private const val ASKED = "Quãng này là quãng gì?"

/** Asks the same questions every time, and remembers what the screen told it. */
private class Trainer(topic: TheoryTopic, stored: String? = null) : TheoryTrainer(topic, stored, 0.0) {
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
    private val trainers = TheoryTopic.entries.associateWith(::Trainer)
    private val trainer = trainers.getValue(TheoryTopic.INTERVALS)
    private val showMs = trainer.card().showMs.toLong()

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    /** Opens a level for the first time, which shows its page, and goes on to the question. */
    private fun open(level: String) {
        press(level)
        press("Bắt đầu")
        rule.onNodeWithText(ASKED).assertIsDisplayed()
    }

    private fun toLevels(topic: String = "Quãng") {
        rule.setContent { TheoryScreen(state, trainers::getValue) {} }
        press(topic)
    }

    /** Presses the right answer. The first question of a level is always the same one. */
    private fun answer(level: UInt) {
        val options = trainer.card().options
        val right = options.indices.first { i ->
            TheoryTrainer(TheoryTopic.INTERVALS, null, 0.0).use {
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
        assertEquals(trainer.stored(), AppState(RuntimeEnvironment.getApplication()).theory(TheoryTopic.INTERVALS))
        rule.pass(showMs - 100)
        rule.onNodeWithText(ASKED).assertDoesNotExist()
        rule.pass(200)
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
        rule.pass(showMs + 100)
        assertEquals(before, trainer.stops)
        rule.pass(60_000)
        assertEquals("the device is closed after the sound", before + 1, trainer.stops)
    }

    @Test
    fun readingThePageAgainDoesNotCountAsThinking() {
        toLevels()
        open("Quãng 2 và 3")
        rule.pass(3_000)
        rule.onNodeWithContentDescription("Xem lại giải thích").performClick()
        rule.pass(60_000)
        press("Bắt đầu")
        rule.pass(2_000)
        answer(2u)
        assertEquals(5_000.0, trainer.answeredAfter.single(), 200.0)
    }

    @Test
    fun outOfTheAppNothingSoundsAndNoTimeCounts() {
        val app = TestApp()
        rule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides app) { TheoryScreen(state, trainers::getValue) {} }
        }
        press("Quãng")
        press("Quãng 2 và 3")
        press("Nghe thử")
        val before = trainer.stops
        rule.runOnUiThread { app.lifecycle.currentState = State.CREATED }
        assertEquals(before + 1, trainer.stops)
        rule.runOnUiThread { app.lifecycle.currentState = State.RESUMED }
        press("Bắt đầu")
        rule.pass(3_000)
        rule.runOnUiThread { app.lifecycle.currentState = State.CREATED }
        rule.pass(60_000)
        rule.runOnUiThread { app.lifecycle.currentState = State.RESUMED }
        rule.pass(2_000)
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
        rule.pass(5_000)
        rule.onNodeWithText("0/20").assertIsDisplayed()
        answer(4u)
        assertEquals(5_000.0, trainer.answeredAfter.last(), 200.0)
    }

    @Test
    fun aKeyIsNamedByItsButtonOrSymbolAndSavedApartFromIntervals() {
        toLevels("Gam và giọng")
        press("Giọng thứ")
        press("Bắt đầu")
        // The first question is the one without signs, which La thứ has.
        rule.onNodeWithText("Hoá biểu này là giọng thứ nào?").assertIsDisplayed()
        rule.onNodeWithText("F♯m", substring = true).assertIsDisplayed()
        press("Mi")
        rule.onNodeWithText("Chưa đúng, đây là La thứ (Am). Bấm La để tiếp").assertIsDisplayed()
        rule.onNodeWithText("Am", useUnmergedTree = true).performClick()
        rule.onNodeWithText("Đúng, đây là La thứ (Am)").assertIsDisplayed()

        val after = AppState(RuntimeEnvironment.getApplication())
        val keys = trainers.getValue(TheoryTopic.KEYS)
        assertEquals(keys.stored(), after.theory(TheoryTopic.KEYS))
        assertEquals(null, after.theory(TheoryTopic.INTERVALS))
        // The whole scale sounds before the next question comes.
        rule.pass(keys.card().showMs.toLong() - 200)
        rule.onNodeWithText("Đúng, đây là La thứ (Am)").assertIsDisplayed()
        rule.pass(400)
        rule.onNodeWithText("Hoá biểu này là giọng thứ nào?").assertIsDisplayed()
    }

    @Test
    fun aChordIsNamedAndSoundsUntilTheNextQuestion() {
        toLevels("Hợp âm")
        press("Tên hợp âm")
        press("Bắt đầu")
        // Đô trưởng was asked on loading and does not come twice in a row.
        rule.onNodeWithText("Hợp âm này tên gì?").assertIsDisplayed()
        press("Đô trưởng")
        rule.onNodeWithText("Chưa đúng, đây là Rê thứ (Dm). Bấm Rê thứ để tiếp").assertIsDisplayed()
        rule.onNodeWithText("3 + 4 nửa cung").assertIsDisplayed()
        rule.onNodeWithText("Dm", useUnmergedTree = true).performClick()
        rule.onNodeWithText("Đúng, đây là Rê thứ (Dm)").assertIsDisplayed()

        val chords = trainers.getValue(TheoryTopic.CHORDS)
        val after = AppState(RuntimeEnvironment.getApplication())
        assertEquals(chords.stored(), after.theory(TheoryTopic.CHORDS))
        assertEquals(null, after.theory(TheoryTopic.KEYS))
        rule.pass(chords.card().showMs.toLong() - 200)
        rule.onNodeWithText("Đúng, đây là Rê thứ (Dm)").assertIsDisplayed()
        rule.pass(400)
        rule.onNodeWithText("Hợp âm này tên gì?").assertIsDisplayed()
    }

    @Test
    fun afterAPassTheButtonLeadsToTheTopicWhoseTurnItIs() {
        state.passAll()
        state.saveTheory(TheoryTopic.KEYS, almost(7))
        state.saveTheory(TheoryTopic.CHORDS, "")
        val keys = Trainer(TheoryTopic.KEYS, almost(7))
        rule.setContent {
            TheoryScreen(state, { if (it == TheoryTopic.KEYS) keys else trainers.getValue(it) }) {}
        }
        press("Gam và giọng")
        press("Ba loại gam")
        val right = Trainer(TheoryTopic.KEYS, almost(7)).use {
            it.start(6u, 0.0)
            it.answer(0u, 0.0)
            it.card().solution!!.toInt()
        }
        press(keys.card().options[right])
        rule.pass(keys.card().showMs.toLong() + 400)
        press("Hợp âm · Cấp 1 · Trưởng hay thứ")
        rule.onNodeWithText("Cấp 1 · Trưởng hay thứ").assertIsDisplayed()
        press("Bắt đầu")
        press("‹ Các cấp")
        rule.onNodeWithText("Thể đảo").assertIsDisplayed()
    }

    @Test
    fun backLeadsFromAQuestionToTheLevelsThenToTheTopics() {
        toLevels("Gam và giọng")
        press("Ba loại gam")
        press("Bắt đầu")
        rule.onNodeWithText("Gam này là gam gì?").assertIsDisplayed()
        press("‹ Các cấp")
        press("‹ Nhạc lý")
        rule.onNodeWithText("Hai nốt cách nhau bao xa").assertIsDisplayed()
    }

    /** The room of a small phone lying down, between its system bars and beside its camera. */
    @Test
    @Config(qualifiers = "w640dp-h308dp-land", fontScale = 2f)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun withLargeTextTheAnswersFitTheirButtonsAndLeaveTheStaffRoom() {
        toLevels("Gam và giọng")
        val keys = trainers.getValue(TheoryTopic.KEYS)
        for (level in 1..7) {
            rule.onNodeWithText("$level").performScrollTo().performClick()
            press("Bắt đầu")
            for (text in keys.card().options + keys.card().symbols) {
                val layouts = mutableListOf<TextLayoutResult>()
                rule.onAllNodesWithText(text, useUnmergedTree = true).onFirst()
                    .performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layouts) }
                val layout = layouts.single()
                assertFalse("level $level cuts $text", layout.didOverflowHeight)
                val breaks = (1 until layout.lineCount).map { text[layout.getLineStart(it) - 1] }
                assertTrue("level $level breaks a word of $text", breaks.all { it == ' ' })
            }
            val message = rule.onNodeWithText(keys.card().message).fetchSemanticsNode().boundsInRoot.top
            val bar = rule.onNodeWithText("0/20").fetchSemanticsNode().boundsInRoot.bottom
            assertTrue("level $level: the staff has ${message - bar} px", message - bar >= with(rule.density) { 48.dp.toPx() })
            press("‹ Các cấp")
        }
    }
}
