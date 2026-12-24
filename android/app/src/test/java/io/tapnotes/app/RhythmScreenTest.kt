package io.tapnotes.app

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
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

private const val REMINDER = "Đo độ trễ của máy trước nhé?"
private const val FIRST = "Nốt đen, tay phải"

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

    private fun touch(name: String) = rule.onNodeWithContentDescription(name).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun hides(text: String) = rule.onNodeWithText(text).assertDoesNotExist()

    private fun back() {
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
        press("Luyện nhịp")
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
        press("Luyện nhịp")
        showsLesson()
    }

    @Test
    fun calibratingLeadsOnToTheLesson() {
        home()
        press("Luyện nhịp")
        whileRunning({ press("Hiệu chỉnh") }) { assertTrue(began()) }
        showsPage(FIRST)
        assertFalse(state.remind())
    }

    @Test
    fun theMenuOverTheCalibrationHoldsThePageBack() {
        home()
        press("Luyện nhịp")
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
        press("Luyện nhịp")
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
        press("Luyện nhịp")
        shows(REMINDER)
        back()
        showsPage(FIRST)
    }

    @Test
    fun thePageRunsTheLesson() {
        state.setLatency(80.0)
        home()
        press("Luyện nhịp")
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
        press("Luyện nhịp")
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
        press("Luyện nhịp")
        showsPage(FIRST)
    }

    @Test
    fun aPickedLessonOpensWithItsPageIfItHasOne() {
        val own = state.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        state.pick(own)
        home()
        press("Luyện nhịp")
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
    fun thePageStaysWhenTheSystemRebuildsTheScreen() {
        val tester = StateRestorationTester(rule)
        tester.setContent { App(state, run) }
        press("Luyện nhịp")
        press("Bỏ qua")
        showsPage(FIRST)
        tester.emulateSavedInstanceStateRestore()
        showsPage(FIRST)
    }

    @Test
    fun everyPageOpensOnThePickOfItsLesson() {
        state.setLatency(80.0)
        val pages = state.shelf.rows(null).filter { state.shelf.page(it.name) != null }
        assertEquals(21, pages.size)
        home()
        press("Luyện nhịp")
        for (lesson in pages) {
            rule.runOnUiThread { state.pick(lesson.name) }
            rule.waitForIdle()
            showsPage(lesson.name)
            press("‹ Luyện nhịp")
        }
    }
}
