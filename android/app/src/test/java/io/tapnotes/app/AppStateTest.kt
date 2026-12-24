package io.tapnotes.app

import android.content.Context
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import uniffi.tapnotes_ffi.nextStep

@RunWith(RobolectricTestRunner::class)
class AppStateTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    @Test
    fun choicesSurviveARestart() {
        val before = AppState(context)
        val lesson = before.lessons()[3]
        before.pick(lesson.name)
        assertEquals(lesson.tempo.toInt(), before.bpm)
        before.tempo(77)
        before.practise(1)
        before.loop(true)
        before.clicks(true)
        before.setLatency(120.5)

        val after = AppState(context)
        assertEquals(lesson.name, after.lesson)
        assertEquals(77, after.bpm)
        assertEquals(1, after.only)
        assertEquals(true, after.looping)
        assertEquals(true, after.clicksOnly)
        assertEquals(120.5, after.manualMs!!, 0.0)
    }

    @Test
    fun aDeletedLessonFallsBackToTheFirst() {
        val first = AppState(context).lessons()[0]
        prefs("tapnotes").putString("tapnotes.lesson", "gone").putString("tapnotes.bpm", "junk").commit()

        val state = AppState(context)
        assertEquals(first.name, state.lesson)
        assertEquals(first.tempo.toInt(), state.bpm)
    }

    /** Earlier builds kept the delay with what is backed up to other phones. */
    @Test
    fun theDelayMovesOutOfTheBackup() {
        prefs("tapnotes").putString("tapnotes.latency_ms", "85.0").commit()

        assertEquals(85.0, AppState(context).manualMs!!, 0.0)
        assertFalse(context.getSharedPreferences("tapnotes", Context.MODE_PRIVATE).contains("tapnotes.latency_ms"))
        assertEquals(85.0, AppState(context).manualMs!!, 0.0)
    }

    @Test
    fun aNewLearnerStartsWithOneHandAndStaysThere() {
        assertEquals("Nốt đen, tay phải", AppState(context).lesson)
        // The progress of a new learner does not make one from before.
        AppState(context).pass(70)
        assertEquals("Nốt đen, tay phải", AppState(context).lesson)
    }

    /** Earlier builds stored no lesson until one was picked. */
    @Test
    fun aLearnerFromBeforeKeepsTheLessonNeverPicked() {
        prefs("tapnotes").putString("tapnotes.progress", """{"Nốt đen, hai tay cùng lúc":[0,0,85]}""").commit()

        val state = AppState(context)
        assertEquals("Nốt đen, hai tay cùng lúc", state.lesson)
        assertEquals("✓ 85 BPM", state.lessons().single { it.name == state.lesson }.badge)
        assertEquals(state.lesson, AppState(context).lesson)
    }

    @Test
    fun whoOnlyImportedALessonIsFromBeforeToo() {
        prefs("tapnotes").putString("tapnotes.lessons", "[]").commit()
        assertEquals("Nốt đen, hai tay cùng lúc", AppState(context).lesson)
    }

    @Test
    fun anImportedLessonThatMakesWayStaysChosenWithItsProgress() {
        val before = AppState(context)
        val first = before.lessons()[0].name
        val own = before.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        prefs("tapnotes")
            .putString("tapnotes.lessons", before.shelf.stored().replace(own, first))
            .putString("tapnotes.progress", """{"$first":[0,0,50]}""")
            .putString("tapnotes.lesson", first)
            .commit()

        // The second start reads what the first one stored.
        repeat(2) {
            val state = AppState(context)
            assertEquals("$first (2)", state.lesson)
            val badges = state.lessons().associate { it.name to it.badge }
            assertEquals(null, badges[first])
            assertTrue(badges.getValue("$first (2)")!!.contains("50 BPM"))
        }
    }

    /** The file of these is in the backup, that of the device is not. */
    @Test
    fun howPiecesAreReadSurvivesARestart() {
        val before = AppState(context)
        assertEquals(Triple(null, null, false), Triple(before.piece, before.pieceHand, before.noteNames))
        before.openPiece("Khúc hoan ca")
        before.showHand(0)
        before.nameNotes(true)

        val after = AppState(context)
        assertEquals(Triple("Khúc hoan ca", 0, true), Triple(after.piece, after.pieceHand, after.noteNames))
        // Rhythm practice has a choice of hands of its own.
        assertEquals(null, after.only)
        val backedUp = context.getSharedPreferences("tapnotes", Context.MODE_PRIVATE)
        assertTrue(listOf("piece", "piece_hand", "piece_names").all { backedUp.contains("tapnotes.$it") })
        after.showHand(null)
        assertEquals(null, AppState(context).pieceHand)
    }

    @Test
    fun aPieceThatMakesWayForASongStaysTheLastOne() {
        val before = AppState(context)
        val own = before.shelf.import(File("../../core/tests/data/giai-dieu.tapnotes").readText())
        prefs("tapnotes")
            .putString("tapnotes.lessons", before.shelf.stored().replace(own, "Khúc hoan ca"))
            .putString("tapnotes.piece", "Khúc hoan ca")
            .commit()
        repeat(2) { assertEquals("Khúc hoan ca (2)", AppState(context).piece) }
    }

    @Test
    fun aBestTempoFromBeforeThePathCountsFromTheFirstStart() {
        val lessons = AppState(context).lessons().take(4).joinToString(",") { """"${it.name}":[0,0,55]""" }
        prefs("tapnotes").putString("tapnotes.progress", "{$lessons}").commit()
        val state = AppState(context)
        assertEquals("Đã qua 4/32 bài", state.shelf.passedLabel())
        assertEquals("Đọc nốt · Cấp 1 · Khoá Sol", nextStep(state.stored())?.text)
    }

    /** The backup rules leave the file of the device out. */
    @Test
    fun theReminderIsRememberedOnThisDeviceOnly() {
        assertTrue(AppState(context).remind())
        assertFalse(AppState(context).remind())
        assertTrue(context.getSharedPreferences("tapnotes_device", Context.MODE_PRIVATE).contains("tapnotes.reminded"))
        assertFalse(context.getSharedPreferences("tapnotes", Context.MODE_PRIVATE).contains("tapnotes.reminded"))
    }

    private fun prefs(name: String) = context.getSharedPreferences(name, Context.MODE_PRIVATE).edit()
}
