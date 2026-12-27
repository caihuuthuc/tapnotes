package io.tapnotes.app

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.tapnotes_ffi.Column
import uniffi.tapnotes_ffi.Frame
import uniffi.tapnotes_ffi.Report
import uniffi.tapnotes_ffi.Session
import uniffi.tapnotes_ffi.SessionInterface
import uniffi.tapnotes_ffi.Shelf

private const val REMINDER = "Đo độ trễ của máy trước nhé?"
private const val FIRST = "Nốt đen, tay phải"
private const val SECOND = "Nốt trắng và nốt tròn, tay phải"

/** What comes before the first run of a lesson, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
class RhythmScreenTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val context: Context = RuntimeEnvironment.getApplication()
    private val state = AppState(context)
    private val run = Runner(state)

    private fun home() = rule.setContent { App(state, run) }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    /** From the home page. */
    private fun openRhythm() {
        press("Thực hành")
        press("Luyện nhịp")
    }

    private fun touch(name: String) = rule.onNodeWithContentDescription(name).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun hides(text: String) = rule.onNodeWithText(text).assertDoesNotExist()

    private fun back() {
        // What was pressed last may still open something for Back to leave.
        rule.waitForIdle()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
    }

    private fun showsPage(lesson: String) {
        shows("‹ Luyện nhịp")
        shows(lesson)
        shows("Nghe thử")
        shows("Bắt đầu")
    }

    /** The lesson, waiting to be run. */
    private fun showsLesson() {
        rule.onNodeWithContentDescription("Chạy").assertIsDisplayed()
        hides("Bắt đầu")
        hides(REMINDER)
    }

    private fun pick(lesson: String) {
        touch("Menu")
        rule.onNodeWithText(lesson).performScrollTo().performClick()
        rule.waitForIdle()
    }

    /** `action` starts a sound that is followed frame by frame, so the screen is not idle until it stops. */
    private fun whileRunning(action: () -> Unit, check: () -> Unit) {
        rule.waitForIdle()
        rule.mainClock.autoAdvance = false
        action()
        check()
        rule.runOnUiThread { run.stop() }
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
    }

    /** Lets the screen follow while the clock is held. */
    private fun frames() {
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(500)
    }

    /** A computer without sound says so instead. */
    private fun began() = run.running || run.error != null

    @Test
    fun aNewLearnerIsRemindedThenTaughtOnce() {
        home()
        openRhythm()
        shows(REMINDER)
        press("Bỏ qua")
        showsPage(FIRST)
        rule.onNodeWithContentDescription("Đếm: 1 2 3 4").assertIsDisplayed()
        back()
        showsLesson()

        touch("Xem lại giải thích")
        showsPage(FIRST)
        press("‹ Luyện nhịp")
        showsLesson()

        back()
        press("Luyện nhịp")
        showsLesson()
    }

    @Test
    fun neitherComesAgainAfterARestart() {
        assertTrue(state.remind() && state.openPage())
        val later = AppState(context)
        rule.setContent { App(later, Runner(later)) }
        openRhythm()
        showsLesson()
    }

    @Test
    fun calibratingLeadsOnToTheLesson() {
        home()
        openRhythm()
        whileRunning({ press("Hiệu chỉnh") }) { assertTrue(began()) }
        showsPage(FIRST)
        assertFalse(state.remind())
    }

    @Test
    fun theMenuOverTheCalibrationHoldsThePageBack() {
        home()
        openRhythm()
        whileRunning({ press("Hiệu chỉnh") }) {
            assumeTrue("this computer has sound", run.calibration != null)
            frames()
            touch("Menu")
        }
        rule.onNodeWithText("Hiệu chỉnh tay").assertExists()
        hides("Bắt đầu")
        back()
        showsPage(FIRST)
    }

    /** The menu stays open when the lesson chosen is deleted, and another one takes its place. */
    @Test
    fun calibratingFromTheMenuComesBeforeThePage() {
        state.pick("Đảo phách, 4 ô")
        home()
        openRhythm()
        touch("Menu")
        rule.runOnUiThread { state.pick(FIRST) }
        rule.onNodeWithText("Hiệu chỉnh tay").performScrollTo()
        whileRunning({ press("Hiệu chỉnh tay") }) {
            assumeTrue("this computer has sound", run.calibration != null)
            frames()
            shows("Huỷ")
            hides(REMINDER)
        }
        showsPage(FIRST)
    }

    @Test
    fun backFromTheReminderSkipsIt() {
        home()
        openRhythm()
        shows(REMINDER)
        back()
        showsPage(FIRST)
    }

    @Test
    fun thePageRunsTheLesson() {
        state.setLatency(80.0)
        home()
        openRhythm()
        showsPage(FIRST)
        whileRunning({ press("Bắt đầu") }) { assertTrue(began() && run.calibration == null) }
        showsLesson()
    }

    @Test
    fun aHandWithoutNotesIsTold() {
        val told = "Bài này không có nốt cho tay trái nên không chấm được. Chọn Phải hoặc Hai tay trong Menu."
        state.setLatency(80.0)
        state.practise(0)
        home()
        openRhythm()
        whileRunning({ press("Bắt đầu") }) {
            frames()
            shows(told)
        }
        shows(told)
        rule.runOnUiThread { state.practise(null) }
        rule.waitForIdle()
        hides(told)
    }

    @Test
    fun whoPassedALessonIsNotReminded() {
        state.shelf.pass("Chùm ba", 0u, 40u)
        home()
        openRhythm()
        showsPage(FIRST)
    }

    @Test
    fun aPickedLessonOpensWithItsPageIfItHasOne() {
        val own = state.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        state.pick(own)
        home()
        openRhythm()
        showsLesson()
        rule.onNodeWithContentDescription("Xem lại giải thích").assertDoesNotExist()

        pick("Chùm ba")
        showsPage("Chùm ba")
        back()
        pick("Đảo phách, 4 ô")
        showsLesson()
        rule.onNodeWithContentDescription("Xem lại giải thích").assertDoesNotExist()

        pick(FIRST)
        shows(REMINDER)
        press("Bỏ qua")
        showsPage(FIRST)
    }

    @Test
    fun theListCountsTheLessonsPassedAndFadesTheEarlyOnes() {
        val own = state.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        state.setLatency(80.0)
        state.passLessons(1)
        state.shelf.pass("Chùm ba", null, 40u)
        home()
        openRhythm()
        back()
        touch("Menu")
        rule.onNodeWithText("Đã qua 2/32 bài").performScrollTo().assertIsDisplayed()
        val advised = hasText("Nên học trước", substring = true)
        for (due in listOf(FIRST, SECOND, "Chùm ba", own)) rule.onNodeWithText(due).assert(!advised)
        // One node, so a screen reader reads the advice with the name.
        rule.onNodeWithText("Đảo phách").assert(hasText("Nên học trước: $SECOND"))
        rule.onNodeWithText("Đảo phách").performScrollTo().performClick()
        showsPage("Đảo phách")
    }

    private fun result(passed: Boolean, bars: Int = 4): Report {
        val bar = state.shelf.bars(FIRST, 1u)[0]
        val right = Column("Tay phải", listOf("Đúng 16/16"), listOf("0"), List(bars) { bar }, 84.0)
        return Report(listOf(right), "Độ trễ", if (passed) "Đạt 100%" else "Chưa đạt 50%", passed)
    }

    /** A run of the lesson chosen that was passed, as `Runner` ends it. */
    private fun passes() {
        rule.runOnUiThread {
            state.pass(40)
            run.report = result(true)
        }
        rule.waitForIdle()
        // Presses right after the last note are taken for taps.
        rule.pass(600)
    }

    /** A run that ends when the test says so, without sound. */
    private class Told : SessionInterface by Session() {
        var ended: Report? = null

        override fun start(shelf: Shelf, name: String, bpm: UInt, only: UInt?, clicksOnly: Boolean) = true

        override fun frame(manualMs: Double?) = ended?.let { Frame.Done(it) }.also { ended = null } ?: Frame.Idle
    }

    @Test
    fun theMenuEndsALoopAndLeavesTheLastFullTimeToLookAt() {
        val session = Told()
        val run = Runner(state, session)
        state.setLatency(80.0)
        state.loop(true)
        rule.setContent { App(state, run) }
        openRhythm()
        back()
        rule.mainClock.autoAdvance = false
        rule.runOnUiThread { run.start() }
        session.ended = result(false)
        frames()
        assertTrue("the next time runs", run.running && run.last != null)
        touch("Menu")
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
        assertFalse(run.running)
        back()
        shows("Chưa đạt 50%")
    }

    @Test
    fun aTempoTypedInTheMenuCountsAsSoonAsItCloses() {
        state.setLatency(80.0)
        home()
        openRhythm()
        back()
        touch("Menu")
        rule.onNode(hasSetTextAction()).performTextReplacement("90")
        rule.mainClock.autoAdvance = false
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.mainClock.advanceTimeBy(50)
        assertEquals("while the menu still slides away", 90, state.bpm)
        rule.mainClock.autoAdvance = true
    }

    @Test
    fun aPassedRunOffersTheNextLessonThenALevel() {
        state.setLatency(80.0)
        home()
        openRhythm()
        back()
        passes()
        shows("Chạy lại")
        press("Bài sau · $SECOND")
        showsPage(SECOND)
        hides("Đạt 100%")
        back()
        showsLesson()

        state.passLessons(4)
        passes()
        press("Đọc nốt · Cấp 1 · Khoá Sol")
        shows("Cấp 1 · Khoá Sol")
        shows("Bắt đầu")
        back()
        shows("Dòng kẻ phụ")
        back()
        shows("‹ Trang chủ")
    }

    @Test
    fun aPassWithOneHandOffersTheSameLessonWithBoth() {
        state.passLessons(4)
        state.saveReading(passed(8))
        state.setLatency(80.0)
        state.pick("Nốt đen, hai tay cùng lúc")
        state.practise(1)
        state.tempo(50)
        home()
        openRhythm()
        back()
        passes()
        press("Hai tay · Nốt đen, hai tay cùng lúc")
        showsLesson()
        assertEquals(80 to null, state.bpm to state.only)
    }

    @Test
    fun onlyAPassOnThePathOffersTheNextStep() {
        val own = state.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        state.pick(own)
        home()
        openRhythm()
        passes()
        shows("Chạy lại")
        rule.onNodeWithText("Luyện nhịp ·", substring = true).assertDoesNotExist()
        rule.onNodeWithText("Bài sau ·", substring = true).assertDoesNotExist()

        rule.runOnUiThread { state.pick("Đảo phách, 4 ô") }
        rule.waitForIdle()
        rule.runOnUiThread { run.report = result(false) }
        shows("Chạy lại")
        rule.onNodeWithText("Bài sau ·", substring = true).assertDoesNotExist()
    }

    @Test
    fun theButtonsStayInViewWhileTheBarsScroll() {
        state.setLatency(80.0)
        home()
        openRhythm()
        back()
        rule.runOnUiThread { run.report = result(false, bars = 16) }
        shows("Chạy lại")
        shows("Đóng")
        rule.onNodeWithText("Độ trễ").performScrollTo().assertIsDisplayed()
        shows("Chạy lại")
    }

    @Test
    fun thePageStaysWhenTheSystemRebuildsTheScreen() {
        val tester = StateRestorationTester(rule)
        tester.setContent { App(state, run) }
        openRhythm()
        press("Bỏ qua")
        showsPage(FIRST)
        tester.emulateSavedInstanceStateRestore()
        showsPage(FIRST)
    }

    @Test
    fun everyPageOpensOnThePickOfItsLesson() {
        state.setLatency(80.0)
        val pages = state.lessons().filter { state.shelf.page(it.name) != null }
        assertEquals(21, pages.size)
        home()
        openRhythm()
        for (lesson in pages) {
            rule.runOnUiThread { state.pick(lesson.name) }
            rule.waitForIdle()
            showsPage(lesson.name)
            press("‹ Luyện nhịp")
        }
    }

    @Test
    @Config(fontScale = 2f)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun withLargeTextTheMenuKeepsItsButtonsWhole() {
        state.pick("Chùm ba")
        // What comes before a lesson the first time has been seen.
        state.remind()
        state.openPage()
        home()
        openRhythm()
        touch("Menu")
        for (name in listOf("Giảm nhịp độ", "Tăng nhịp độ")) rule.onNodeWithContentDescription(name).assertWidthIsAtLeast(48.dp)
        for (chip in listOf("Hai tay", "Chỉ có click")) {
            val height = rule.onNodeWithText(chip).performScrollTo().getUnclippedBoundsInRoot().height
            assertTrue("$chip is $height high", height <= 56.dp)
        }
        rule.onNodeWithText("Chùm ba").performScrollTo().assertIsSelected()
    }
}
