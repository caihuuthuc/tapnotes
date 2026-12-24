package io.tapnotes.app

import android.net.Uri
import androidx.activity.ComponentActivity
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.core.app.ActivityOptionsCompat
import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

private const val SONG = "Khúc hoan ca"
private const val LAST = "Đọc gần nhất"
private const val BUILT_IN = "Nốt đen, tay phải"

/** Sight-reading, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
class SightScreenTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val state = AppState(RuntimeEnvironment.getApplication())

    /** The file the learner picks. */
    private var picked: File? = null

    private val files = object : ActivityResultRegistryOwner {
        override val activityResultRegistry = object : ActivityResultRegistry() {
            override fun <I, O> onLaunch(code: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
                dispatchResult(code, picked?.let(Uri::fromFile))
            }
        }
    }

    private fun openList(state: AppState = this.state) {
        rule.setContent {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides files) { App(state, Runner(state)) }
        }
        press("Thực hành")
        press("Thị tấu")
    }

    private fun press(text: String) = rule.onNodeWithText(text).performClick()

    private fun shows(text: String) = rule.onNodeWithText(text).assertIsDisplayed()

    private fun hides(text: String) = rule.onNodeWithText(text).assertDoesNotExist()

    private fun find(text: String) = rule.onNodeWithText(text).performScrollTo()

    /** The file is read beside the screen's own work, which waiting for the screen does not include. */
    private fun waitFor(text: String) = rule.waitUntil(5_000) {
        rule.onAllNodesWithText(text, substring = true).fetchSemanticsNodes().isNotEmpty()
    }

    private fun back() {
        rule.waitForIdle()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
    }

    private fun lines() = rule.onAllNodesWithContentDescription("Ô nhịp", substring = true).fetchSemanticsNodes().size

    @Test
    fun theListHasTheSongsAndLeadsToAPieceAndBack() {
        openList()
        for (leave in listOf(::back, { press("‹ Thị tấu") })) {
            shows("Bài hát")
            shows("Kìa con bướm vàng")
            find(SONG).assert(hasText("4/4 · 16 ô nhịp")).performClick()
            hides("Thêm bài")
            shows(SONG)
            rule.onNodeWithContentDescription("Ô nhịp 1 đến 4").assertIsDisplayed()
            rule.onNodeWithContentDescription("Ô nhịp 13 đến 16").performScrollTo().assertIsDisplayed()
            leave()
            find("Thêm bài").assertIsDisplayed()
        }
        // Nothing was imported, and the lessons for rhythm are not for reading.
        hides("Bài đã thêm")
        hides(BUILT_IN)
        back()
        shows("‹ Trang chủ")
        press("Thị tấu")
        press("‹ Thực hành")
        shows("‹ Trang chủ")
    }

    @Test
    fun thePieceReadLastCanBeToldApart() {
        openList()
        hides(LAST)
        find(SONG).performClick()
        back()
        find(SONG).assert(hasText(LAST))
        find("Kìa con bướm vàng").performClick()
        back()
        // One piece only.
        find(LAST).assert(hasText("Kìa con bướm vàng"))
    }

    @Test
    fun handsAndNamesAreChosenAndRemembered() {
        openList()
        find(SONG).performClick()
        rule.onNodeWithText("Hai tay").assertIsSelected()
        rule.onNodeWithText("Tên nốt").assertIsNotSelected()
        val both = lines()
        press("Phải")
        // Larger, so on more lines.
        assertTrue(lines() > both)
        press("Trái")
        press("Tên nốt")
        back()
        find("Kìa con bướm vàng").performClick()
        rule.onNodeWithText("Trái").assertIsSelected()
        rule.onNodeWithText("Hai tay").assertIsNotSelected()
        rule.onNodeWithText("Tên nốt").assertIsSelected()
    }

    @Test
    fun anImportedPieceIsListedAndRead() {
        picked = File("../../core/tests/data/giai-dieu.tapnotes")
        openList()
        find("Thêm bài").performClick()
        waitFor("Bài đã thêm")
        val name = state.shelf.pieces().single { !it.song }.name
        find("Bài đã thêm").assertIsDisplayed()
        find(name).performClick()
        shows("‹ Thị tấu")
        assertTrue(lines() > 0)
        // It is kept.
        assertTrue(AppState(RuntimeEnvironment.getApplication()).shelf.pieces().any { it.name == name })
    }

    @Test
    fun aFileThatIsNoPieceIsRefused() {
        picked = File("build.gradle.kts")
        openList()
        find("Thêm bài").performClick()
        waitFor("File bị hỏng")
        hides("Bài đã thêm")
    }

    @Test
    @Config(fontScale = 2f)
    fun withLargeTextThePieceAndItsButtonsStayInReach() {
        openList()
        find(SONG).performClick()
        listOf("‹ Thị tấu", "Trái", "Phải", "Hai tay", "Tên nốt").forEach(::shows)
        rule.onNodeWithContentDescription("Ô nhịp 1 đến 4").performScrollTo().assertIsDisplayed()
    }
}
