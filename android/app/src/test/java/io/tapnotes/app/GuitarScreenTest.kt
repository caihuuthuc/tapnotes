package io.tapnotes.app

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.tapnotes_ffi.Frame
import uniffi.tapnotes_ffi.GuitarTopic
import uniffi.tapnotes_ffi.GuitarTrainer
import uniffi.tapnotes_ffi.Instrument
import uniffi.tapnotes_ffi.NoHandle
import uniffi.tapnotes_ffi.Report
import uniffi.tapnotes_ffi.Session
import uniffi.tapnotes_ffi.Shape

private const val FIRST = "Mỗi phách một quạt"

/** Runs a pattern for as long as the test wants. */
private class Strummed : Session(NoHandle) {
    var frame: Frame = Frame.Idle
    val asked = mutableListOf<List<Any>>()
    var taps = mutableListOf<UInt>()

    override fun strum(pattern: String, bpm: UInt, clicksOnly: Boolean): Boolean {
        asked += listOf(pattern, bpm.toInt(), clicksOnly)
        frame = Frame.Playing(null, 0.0)
        return true
    }

    override fun frame(manualMs: Double?) = frame.also { if (it is Frame.Done) frame = Frame.Idle }

    override fun tap(hand: UInt, ageMs: Long) {
        taps += hand
    }

    override fun stop() {
        frame = Frame.Idle
    }
}

/** The guitar, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
class GuitarScreenTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val state = AppState(RuntimeEnvironment.getApplication())
    private val session = Strummed()

    private fun later() = AppState(RuntimeEnvironment.getApplication())

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun hides(text: String) = rule.onNodeWithText(text).assertDoesNotExist()

    private fun back() {
        rule.waitForIdle()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
    }

    private fun home() = rule.setContent { App(state, Runner(state, session)) }

    @Test
    fun theInstrumentIsChosenAndRememberedAndThePianoStaysAsItWas() {
        state.passLessons(4)
        home()
        rule.onNodeWithText("Piano").assertIsSelected()
        shows("Đọc nốt · Cấp 1 · Khoá Sol")
        press("Guitar")
        hides("Thực hành")
        shows("Nốt trên cần đàn · Cấp 1 · Dây 1")
        shows("Thế bấm")
        shows("Quạt dây")
        assertEquals(Instrument.GUITAR, later().instrument)
        press("Piano")
        shows("Đọc nốt · Cấp 1 · Khoá Sol")
        assertEquals(Instrument.PIANO, later().instrument)
    }

    @Test
    fun thePathLeadsThroughTheExercisesAndLocksNothing() {
        state.choose(Instrument.GUITAR)
        state.saveGuitar(GuitarTopic.PLACES, storedProgress(1, 1 to 0, 1 to 0, *Array(8) { 0 to 0 }))
        home()
        shows("Thế bấm · Cấp 1 · Bốn thế đầu tiên")
        press("Học tiếp")
        shows("Cấp 1 · Bốn thế đầu tiên")
        shows("Bắt đầu")
        back()
        // Early, and it opens like any other.
        press("Chặn dời đi")
        shows("Cấp 6 · Chặn dời đi")
        press("Bắt đầu")
        shows("0/20")
        back()
        back()
        shows("Học tiếp")
    }

    /** A trainer that asks a question `wanted`, whatever the screen draws from. */
    private fun asking(topic: GuitarTopic, level: UInt, wanted: (GuitarTrainer) -> Boolean): GuitarTrainer {
        val random = (0..99).map { it / 100.0 }.first { r ->
            GuitarTrainer(topic, null, 0.0).use { it.start(level, r); wanted(it) }
        }
        return object : GuitarTrainer(topic, null, 0.0) {
            override fun start(level: UInt, random_: Double) = super.start(level, random)
        }
    }

    private fun open(topic: GuitarTopic, trainer: GuitarTrainer, level: String) {
        rule.setContent { GuitarScreen(state, topic, trainer) {} }
        press(level)
        press("Bắt đầu")
    }

    @Test
    fun aWrittenNoteIsTappedOnTheNeck() {
        val trainer = asking(GuitarTopic.PLACES, 0u) { it.card().finds }
        open(GuitarTopic.PLACES, trainer, "Dây 1")
        shows("Bấm chỗ của nốt này trên cần đàn")
        rule.onNodeWithContentDescription("Dây 6, ngăn 4").performClick()
        rule.onNodeWithText("Chưa đúng", substring = true).assertIsDisplayed()
        val right = trainer.card().neck!!.shapes.filterIsInstance<Shape.Fret>().first { it.on && it.at.string == 1.toUByte() }.at
        rule.onNodeWithContentDescription(if (right.fret == 0.toUByte()) "Dây 1 buông" else "Dây 1, ngăn ${right.fret}").performClick()
        rule.onNodeWithText("Đúng, ", substring = true).assertIsDisplayed()
        assertNull(trainer.card().wrong)
        assertEquals(trainer.stored(), later().guitar(GuitarTopic.PLACES))
        assertNull(later().reading())
        rule.pass(trainer.card().showMs.toLong() + 200)
        assertNull(trainer.card().solution)
    }

    @Test
    fun aPlaceOnTheNeckIsNamedByAButton() {
        val trainer = asking(GuitarTopic.PLACES, 0u) { it.card().staff == null }
        open(GuitarTopic.PLACES, trainer, "Dây 1")
        shows("Chỗ này là nốt gì?")
        // The neck is only to look at.
        rule.onNodeWithContentDescription("Dây 1, ngăn 1").assertDoesNotExist()
        press("Đô")
        rule.onNodeWithText("Chưa đúng, đây là", substring = true).assertIsDisplayed()
    }

    @Test
    fun aDiagramIsPickedForAChord() {
        val trainer = asking(GuitarTopic.CHORD_SHAPES, 0u) { it.card().diagrams.isNotEmpty() }
        open(GuitarTopic.CHORD_SHAPES, trainer, "Bốn thế đầu tiên")
        rule.onNodeWithText("Đâu là thế bấm của", substring = true).assertIsDisplayed()
        for (option in trainer.card().options) {
            if (trainer.card().points > 0u) break
            rule.onNodeWithContentDescription(option, substring = true).performClick()
            rule.waitForIdle()
            if (trainer.card().solution != null) break
        }
        val solution = trainer.card().solution!!.toInt()
        rule.onNodeWithContentDescription(trainer.card().options[solution]).performClick()
        assertNull(trainer.card().wrong)
    }

    private fun openPattern() {
        state.choose(Instrument.GUITAR)
        home()
        press("Quạt dây")
        shows("Đã qua 0/12 kiểu")
        press(FIRST)
        shows("Đo độ trễ của máy trước nhé?")
        press("Bỏ qua")
        rule.onNodeWithText("Gõ một tay", substring = true).assertIsDisplayed()
    }

    @Test
    fun aStrummingPatternIsTappedAndItsPassKept() {
        openPattern()
        rule.mainClock.autoAdvance = false
        rule.onNodeWithContentDescription("Tăng nhịp độ").performClick()
        rule.mainClock.advanceTimeBy(100)
        rule.onNodeWithContentDescription("Chạy").performClick()
        rule.mainClock.advanceTimeBy(100)
        assertEquals(listOf<Any>(FIRST, 80, false), session.asked.single())
        rule.onNodeWithContentDescription("Chỗ gõ").performTouchInput { down(topLeft); up() }
        assertEquals(listOf(1u), session.taps)
        session.frame = Frame.Done(Report(emptyList(), "", "Đạt 95%", true))
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
        shows("Đạt 95%")
        assertTrue(later().strumming.patterns(later().guitarStored()).first().badge == "✓ 80 BPM")
        assertFalse(later().shelf.progress().contains(FIRST))
        // It leads on along the Path: the notes of string 1 are not passed.
        rule.pass(600)
        press("Nốt trên cần đàn · Cấp 1 · Dây 1")
        shows("Cấp 1 · Dây 1")
    }

    @Test
    fun backLeadsFromAPatternThroughTheListHome() {
        openPattern()
        back()
        rule.onNode(hasText("Kiểu đệm phổ biến")).performScrollTo().assertIsDisplayed()
        back()
        shows("Học tiếp")
    }
}
