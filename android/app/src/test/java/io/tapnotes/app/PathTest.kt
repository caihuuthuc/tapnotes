package io.tapnotes.app

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.tapnotes_ffi.TheoryTopic

/** The whole app, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
class PathTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val state = AppState(RuntimeEnvironment.getApplication())

    private fun home() = rule.setContent { App(state, Runner(state)) }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun back() {
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
    }

    @Test
    fun theButtonOpensThePageOfTheFirstLevelAndBackLeadsThroughTheList() {
        home()
        shows("Đọc nốt · Cấp 1 · Khoá Sol")
        press("Học tiếp")
        shows("Cấp 1 · Khoá Sol")
        shows("Bắt đầu")
        back()
        shows("Dòng kẻ phụ")
        back()
        shows("Học tiếp")
        // A card opens the list, also after the button was used.
        press("Đọc nốt")
        shows("Dòng kẻ phụ")
    }

    @Test
    fun aLevelLeftHalfDoneKeepsItsPoints() {
        state.saveReading(storedProgress(3, 1 to 0, 2 to 0, 1 to 0, 1 to 0, *Array(4) { 0 to 0 }))
        state.saveTheory(TheoryTopic.INTERVALS, storedProgress(4, 1 to 0, 0 to 7, *Array(5) { 0 to 0 }))
        home()
        shows("Quãng · Cấp 2 · Đếm tới 8")
        press("Học tiếp")
        shows("7/20")
        back()
        shows("Quãng 6 và 7")
        back()
        shows("Hai nốt cách nhau bao xa")
        back()
        shows("Học tiếp")
    }

    @Test
    fun theButtonAlsoLeadsToEarTraining() {
        state.saveReading(storedProgress(3, *Array(4) { 1 to 0 }, *Array(4) { 0 to 0 }))
        state.saveTheory(TheoryTopic.INTERVALS, storedProgress(1, 1 to 0, 1 to 0, *Array(5) { 0 to 0 }))
        home()
        shows("Luyện tai · Cấp 1 · Lên hay xuống")
        press("Học tiếp")
        shows("Cấp 1 · Lên hay xuống")
        shows("Bắt đầu")
    }

    @Test
    fun aLineTakesThePlaceOfTheButtonAtTheEnd() {
        state.passAll()
        home()
        shows("✓ Bạn đã qua hết lộ trình. Luyện lại phần nào cũng được.")
        rule.onNodeWithText("Học tiếp").assertDoesNotExist()
        shows("Luyện nhịp")
    }
}
