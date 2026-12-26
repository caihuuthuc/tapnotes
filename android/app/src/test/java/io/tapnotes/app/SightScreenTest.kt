package io.tapnotes.app

import android.graphics.Bitmap
import android.graphics.Canvas
import android.net.Uri
import android.view.View
import android.view.ViewGroup
import androidx.activity.ComponentActivity
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.core.app.ActivityOptionsCompat
import java.io.File
import org.json.JSONArray
import org.json.JSONObject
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
import uniffi.tapnotes_ffi.Frame
import uniffi.tapnotes_ffi.SessionInterface
import uniffi.tapnotes_ffi.Shelf

private const val SONG = "Khúc hoan ca"
private const val LAST = "Đọc gần nhất"
private const val BUILT_IN = "Nốt đen, tay phải"

private const val STOP = "Dừng"

/** A device whose sound and clock are held: a test says what is heard. */
private class HeldSession(private val sounds: Boolean = true) : SessionInterface {
    var frame: Frame = Frame.Idle

    /** What was asked for: piece, BPM, hand, and whether its notes sound. */
    val asked = mutableListOf<List<Any?>>()
    var stopped = 0
    var delay: Double? = null

    override fun readThrough(shelf: Shelf, name: String, bpm: UInt, only: UInt?, notes: Boolean): Boolean {
        asked += listOf(name, bpm.toInt(), only?.toInt(), notes)
        frame = if (sounds) Frame.ReadThrough(3u, 0u) else Frame.Idle
        return sounds
    }

    override fun frame(manualMs: Double?): Frame {
        delay = manualMs
        val now = frame
        // As the real one: an end is told once.
        if (now is Frame.Ended || now is Frame.Failed) frame = Frame.Idle
        return now
    }

    override fun stop() {
        frame = Frame.Idle
        stopped++
    }

    override fun start(shelf: Shelf, name: String, bpm: UInt, only: UInt?, clicksOnly: Boolean) = error("not a piece")
    override fun listen(shelf: Shelf, name: String) = error("not a piece")
    override fun strum(pattern: String, bpm: UInt, clicksOnly: Boolean) = error("not a piece")
    override fun calibrate() = error("not a piece")
    override fun tap(hand: UInt, ageMs: Long) = error("nothing to tap")
}

/** Sight-reading, from the home page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w740dp-h360dp-land")
class SightScreenTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val state = AppState(RuntimeEnvironment.getApplication())

    private var session = HeldSession()
    private val run by lazy { Runner(state, session) }

    /** The file the learner picks. */
    private var picked: File? = null

    private val files = object : ActivityResultRegistryOwner {
        override val activityResultRegistry = object : ActivityResultRegistry() {
            override fun <I, O> onLaunch(code: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
                dispatchResult(code, picked?.let(Uri::fromFile))
            }
        }
    }

    private fun openList() {
        rule.setContent {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides files) { App(state, run) }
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
            find("Bài hát").assertIsDisplayed()
            find("Kìa con bướm vàng").assertIsDisplayed()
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
        rule.onNodeWithText("File bị hỏng", substring = true).assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.LiveRegion))
        hides("Bài đã thêm")
    }

    private fun touch(name: String) = rule.onNodeWithContentDescription(name).performClick()

    /** A running piece is followed frame by frame, so the screen is never idle: the clock is held. */
    private fun start(button: String) {
        rule.waitForIdle()
        rule.mainClock.autoAdvance = false
        press(button)
        frames()
    }

    private fun frames() = repeat(8) {
        rule.mainClock.advanceTimeBy(100)
        rule.waitForIdle()
    }

    /** What is heard now, and the screen after it. */
    private fun hear(frame: Frame) {
        session.frame = frame
        frames()
    }

    /** Lets the clock go: nothing runs, and both buttons are back. */
    private fun stopped() {
        frames()
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
        assertFalse(run.running)
        shows("Chạy")
        shows("Nghe mẫu")
    }

    private fun marks(bar: Int) = rule.onNodeWithContentDescription("Đang ở ô nhịp $bar").assertExists()

    private fun keepsScreenOn(view: View = rule.activity.window.decorView): Boolean =
        view.keepScreenOn || view is ViewGroup && (0 until view.childCount).any { keepsScreenOn(view.getChildAt(it)) }

    /** The line with `bar` and the one after it are whole on the screen. */
    private fun twoLinesInView(bar: Int) {
        val screen = rule.onRoot().getUnclippedBoundsInRoot()
        val lines = rule.onAllNodesWithContentDescription("Ô nhịp", substring = true)
        val bars = lines.fetchSemanticsNodes().map { node ->
            Regex("\\d+").findAll(node.config[SemanticsProperties.ContentDescription].single()).map { it.value.toInt() }.toList()
        }
        val line = bars.indexOfFirst { bar in it.first()..it.last() }
        for (i in line..minOf(line + 1, bars.lastIndex)) {
            val bounds = lines[i].getUnclippedBoundsInRoot()
            assertTrue("bar $bar: line $i at $bounds in $screen", bounds.top >= 0.dp && bounds.bottom <= screen.bottom)
        }
    }

    @Test
    fun aPieceRunsWithClicksOrWithItsNotesAndStops() {
        openList()
        find(SONG).performClick()
        val before = state.stored()
        for ((button, notes) in listOf("Chạy" to false, "Nghe mẫu" to true)) {
            for (stop in listOf({ touch(STOP) }, { rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() } })) {
                start(button)
                assertEquals(listOf(SONG, 100, null, notes), session.asked.last())
                shows("3")
                marks(1)
                assertTrue(keepsScreenOn())
                // Nothing else is offered meanwhile.
                listOf("Chạy", "Nghe mẫu", "Trái", "Phải", "Hai tay", "Tên nốt", "‹ Thị tấu").forEach(::hides)
                rule.onNodeWithContentDescription("Tăng nhịp độ").assertDoesNotExist()
                hear(Frame.ReadThrough(null, 1u))
                hides("3")
                marks(2)
                stop()
                stopped()
                shows(SONG)
                assertEquals(Frame.Idle, session.frame)
                assertFalse(keepsScreenOn())
            }
        }
        assertEquals(before, state.stored())
    }

    /** The columns of the first line that are marked, each from the top to the bottom; `null` when none is. */
    private fun mark(): IntRange? {
        val box = rule.onNodeWithContentDescription("Ô nhịp 1 đến 4").fetchSemanticsNode().boundsInWindow
        // `captureToImage` waits for a frame, which the held clock never gives.
        val window = rule.runOnUiThread {
            val view = rule.activity.window.decorView
            Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
        }
        val image = Bitmap.createBitmap(window, box.left.toInt(), box.top.toInt(), box.width.toInt(), box.height.toInt())
        val pastel = 0xFFE3EFFF.toInt()
        val columns = (0 until image.width).filter { x -> image.getPixel(x, 1) == pastel && image.getPixel(x, image.height - 2) == pastel }
        // Nothing of it elsewhere.
        val any = (0 until image.width).filter { x -> (0 until image.height).any { image.getPixel(x, it) == pastel } }
        assertEquals(any, columns)
        return if (columns.isEmpty()) null else columns.first()..columns.last()
    }

    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun theWholeBarIsMarkedOnBothStaves() {
        state.setLatency(80.0)
        openList()
        find(SONG).performClick()
        rule.waitForIdle()
        assertEquals(null, mark())
        start("Chạy")
        assertEquals(80.0, session.delay)
        val first = mark()!!
        hear(Frame.ReadThrough(null, 1u))
        val second = mark()!!
        assertTrue("$first then $second", second.first in first.last..first.last + 2 && second.last > second.first + 50)
        hear(Frame.ReadThrough(null, 4u))
        rule.onNodeWithContentDescription("Đang ở ô nhịp 5").assertExists()
        touch(STOP)
        stopped()
    }

    @Test
    fun atTheEndItStopsByItselfWithoutAResult() {
        openList()
        find(SONG).performClick()
        val before = state.stored()
        start("Chạy")
        hear(Frame.Ended)
        stopped()
        assertEquals(null, run.report)
        assertEquals(null, run.error)
        assertEquals(before, state.stored())
        back()
        shows("Bài hát")
    }

    @Test
    fun theNextBarIsInViewBeforeItBeginsInAPieceOf32Bars() {
        val file = JSONObject(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        val lesson = file.getJSONObject("lesson")
        val times = 32 / lesson.getInt("bars")
        for (hand in listOf("left", "right")) {
            val items = lesson.getJSONArray(hand)
            val all = JSONArray()
            repeat(times) { for (i in 0 until items.length()) all.put(items.get(i)) }
            lesson.put(hand, all)
        }
        lesson.put("bars", 32)
        val name = state.shelf.import(file.toString())
        openList()
        find(name).performClick()
        for (hand in listOf("Hai tay", "Phải")) {
            press(hand)
            start("Chạy")
            for (bar in 1..32) {
                hear(Frame.ReadThrough(null, (bar - 1).toUInt()))
                marks(bar)
                twoLinesInView(bar)
            }
            touch(STOP)
            stopped()
        }
    }

    @Test
    fun aPieceOpensAtItsOwnBpmWhichCanBeChanged() {
        openList()
        find(SONG).performClick()
        rule.onNodeWithContentDescription("100", substring = true).assertIsDisplayed()
        repeat(2) { touch("Giảm nhịp độ") }
        press("Phải")
        start("Nghe mẫu")
        assertEquals(listOf(SONG, 80, 1, true), session.asked.last())
        touch(STOP)
        stopped()
        // It is still there for the next time, down to the slowest there is.
        repeat(9) { touch("Giảm nhịp độ") }
        rule.onNodeWithContentDescription("40", substring = true).assertIsDisplayed()
        back()
        find(SONG).performClick()
        rule.onNodeWithContentDescription("100", substring = true).assertIsDisplayed()
    }

    @Test
    fun leavingTheScreenStopsTheSound() {
        var shown by mutableStateOf(true)
        rule.setContent {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides files) { if (shown) SightScreen(state, run) {} }
        }
        find(SONG).performClick()
        start("Chạy")
        assertTrue(run.running)
        val before = session.stopped
        rule.runOnUiThread { shown = false }
        frames()
        assertTrue(!run.running && session.stopped > before)
        assertFalse(keepsScreenOn())
    }

    @Test
    fun aDeviceWithoutSoundSaysSo() {
        session = HeldSession(sounds = false)
        openList()
        find(SONG).performClick()
        press("Chạy")
        shows("Không phát được âm thanh")
        assertFalse(run.running)
    }

    @Test
    fun soundThatFailsOnTheWaySaysSo() {
        openList()
        find(SONG).performClick()
        start("Chạy")
        hear(Frame.Failed)
        rule.mainClock.autoAdvance = true
        shows("Không phát được âm thanh")
        assertFalse(run.running)
    }

    @Test
    @Config(fontScale = 2f)
    fun withLargeTextThePieceAndItsButtonsStayInReach() {
        openList()
        find(SONG).performClick()
        listOf("‹ Thị tấu", "Trái", "Phải", "Hai tay", "Tên nốt", "Nghe mẫu", "Chạy").forEach(::shows)
        rule.onNodeWithContentDescription("Ô nhịp 1 đến 4").performScrollTo().assertIsDisplayed()
    }
}
