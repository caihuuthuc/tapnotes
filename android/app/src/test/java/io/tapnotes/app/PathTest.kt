package io.tapnotes.app

import androidx.activity.ComponentActivity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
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

/** The same screen without the 48 dp that the system bars take on a phone; there are none in a test. */
private const val BETWEEN_BARS = "w740dp-h312dp-land"

/** The whole app, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
// Measures text as a phone does.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PathTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val state = AppState(RuntimeEnvironment.getApplication())

    private fun home() = rule.setContent { App(state, Runner(state)) }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun back() {
        // What was pressed last may still open something for Back to leave.
        rule.waitForIdle()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
    }

    @Test
    fun theButtonLeadsANewLearnerToTheFirstLesson() {
        state.practise(0)
        state.pick("Chùm ba")
        home()
        shows("Luyện nhịp · Nốt đen, tay phải")
        press("Học tiếp")
        // As when it is picked from the list.
        shows("Đo độ trễ của máy trước nhé?")
        press("Bỏ qua")
        shows("Nốt đen, tay phải")
        shows("Bắt đầu")
        assertEquals(70 to null, state.bpm to state.only)
        back()
        rule.onNodeWithContentDescription("Chạy").assertIsDisplayed()
        back()
        showsPractice()
        back()
        shows("Học tiếp")
    }

    @Test
    fun thePracticePageCountsNoLessons() {
        state.passLessons(4)
        home()
        press("Thực hành")
        rule.onNodeWithText("Đã qua", substring = true).assertDoesNotExist()
        rule.onNode(hasText("Luyện nhịp") and hasClickAction()).assert(hasText("Gõ theo bài bằng hai tay"))
    }

    @Test
    fun theButtonOpensThePageOfTheFirstLevelAndBackLeadsThroughTheList() {
        state.passLessons(4)
        home()
        shows("Đọc nốt · Cấp 1 · Khoá Sol")
        press("Học tiếp")
        shows("Cấp 1 · Khoá Sol")
        shows("Bắt đầu")
        back()
        shows("Dòng kẻ phụ")
        back()
        // A card opens the list, also after the button was used.
        showsPractice()
        press("Đọc nốt")
        shows("Dòng kẻ phụ")
    }

    @Test
    fun aLevelLeftHalfDoneKeepsItsPoints() {
        state.passLessons(32)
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
        state.passLessons(32)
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
        shows("Thực hành")
    }

    /** The page between the home page and the four exercises. */
    private fun showsPractice() {
        shows("‹ Trang chủ")
        cards.keys.forEach(::shows)
    }

    /** Leaves an exercise whose first screen shows `inside`, once with each way back, and returns to the home page. */
    private fun leadsBackToPractice(open: () -> Unit, inside: String) {
        for (leave in listOf(::back, { press("‹ Thực hành") })) {
            open()
            shows(inside)
            leave()
            showsPractice()
            press("‹ Trang chủ")
            shows("Học tiếp")
        }
    }

    @Test
    fun theHomePageHasTwoGroups() {
        home()
        groups.keys.forEach(::shows)
        cards.keys.forEach { rule.onNodeWithText(it).assertDoesNotExist() }
        press("Nhạc lý")
        shows("Hợp âm")
        press("‹ Trang chủ")
        press("Thực hành")
        showsPractice()
        back()
        shows("Học tiếp")
    }

    @Test
    fun readingLeadsBackToPractice() {
        state.passLessons(4)
        home()
        leadsBackToPractice({ press("Thực hành"); press("Đọc nốt") }, "Dòng kẻ phụ")
        leadsBackToPractice({ press("Học tiếp"); back() }, "Dòng kẻ phụ")
    }

    @Test
    fun earTrainingLeadsBackToPractice() {
        state.passLessons(32)
        state.saveReading(storedProgress(3, *Array(4) { 1 to 0 }, *Array(4) { 0 to 0 }))
        state.saveTheory(TheoryTopic.INTERVALS, storedProgress(1, 1 to 0, 1 to 0, *Array(5) { 0 to 0 }))
        home()
        leadsBackToPractice({ press("Thực hành"); press("Luyện tai") }, "Lên hay xuống")
        leadsBackToPractice({ press("Học tiếp"); back() }, "Lên hay xuống")
    }

    @Test
    fun rhythmLeadsBackToPracticeWithItsButton() {
        fun leaveByMenu() {
            rule.onNodeWithContentDescription("Menu").performClick()
            press("‹ Thực hành")
            showsPractice()
        }
        home()
        press("Thực hành")
        press("Luyện nhịp")
        press("Bỏ qua")
        back()
        leaveByMenu()
        press("‹ Trang chủ")
        // The same lesson, whose page has been seen.
        press("Học tiếp")
        leaveByMenu()
    }

    /** All of a text on the cards can be read, after scrolling. */
    private fun readable(text: String, lines: Int? = null) {
        val nodes = rule.onAllNodesWithText(text, useUnmergedTree = true)
        val count = nodes.fetchSemanticsNodes().size
        assertTrue(text, count > 0)
        for (i in 0 until count) {
            val layout = mutableListOf<TextLayoutResult>()
            nodes[i]
                .performScrollTo()
                .assertIsDisplayed()
                .performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layout) }
            assertFalse(text, layout.single().didOverflowHeight)
            lines?.let { assertEquals(text, it, layout.single().lineCount) }
        }
    }

    /** The picture is all there is above the title of a card. */
    private fun hasPicture(title: String) {
        val card = rule.onNode(hasText(title) and hasClickAction()).getUnclippedBoundsInRoot()
        val text = rule.onNodeWithText(title, useUnmergedTree = true).getUnclippedBoundsInRoot()
        assertTrue(title, text.top - card.top >= 48.dp)
    }

    private fun scrolls() =
        rule.onNode(hasScrollAction()).fetchSemanticsNode().config[SemanticsProperties.VerticalScrollAxisRange].maxValue() > 0f

    private val groups = mapOf(
        "Thực hành" to "Nhịp, đọc nốt, thị tấu, luyện tai",
        "Nhạc lý" to "Quãng, gam, hợp âm",
    )
    private val cards = mapOf(
        "Luyện nhịp" to "Gõ theo bài bằng hai tay",
        "Đọc nốt" to "Nhìn khuông, gọi tên nốt",
        "Thị tấu" to "Đọc bài hát trên hai khuông",
        "Luyện tai" to "Nghe quãng và hợp âm",
    )
    private val topics = mapOf(
        "Quãng" to "Hai nốt cách nhau bao xa",
        "Gam và giọng" to "Hoá biểu, trưởng và thứ",
        "Hợp âm" to "Ba nốt trở lên cùng vang",
    )

    /** `titleLines` is how many lines a name takes; `null` for any. */
    private fun canBeRead(cards: Map<String, String>, titleLines: Int? = null) = cards.forEach { (title, about) ->
        hasPicture(title)
        readable(title, titleLines)
        readable(about)
    }

    @Test
    @Config(qualifiers = BETWEEN_BARS, fontScale = 2f)
    fun largeTextOnTheCardsCanBeReadToTheEnd() {
        home()
        canBeRead(groups)
        press("Thực hành")
        canBeRead(cards)
        press("‹ Trang chủ")
        press("Nhạc lý")
        canBeRead(topics)
        readable("Đang ở cấp 1/7")
    }

    @Test
    @Config(qualifiers = BETWEEN_BARS)
    fun theCardsFitWithoutScrollingAtNormalTextSize() {
        home()
        assertFalse(scrolls())
        canBeRead(groups, titleLines = 1)
        press("Thực hành")
        assertFalse(scrolls())
        canBeRead(cards, titleLines = 1)
        press("‹ Trang chủ")
        press("Nhạc lý")
        assertFalse(scrolls())
        canBeRead(topics)
    }
}
