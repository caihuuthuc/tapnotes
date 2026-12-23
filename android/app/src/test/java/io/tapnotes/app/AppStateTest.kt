package io.tapnotes.app

import android.content.Context
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment

@RunWith(RobolectricTestRunner::class)
class AppStateTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    @Test
    fun choicesSurviveARestart() {
        val before = AppState(context)
        val lesson = before.shelf.rows(null)[3]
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
        val first = AppState(context).shelf.rows(null)[0]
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

    private fun prefs(name: String) = context.getSharedPreferences(name, Context.MODE_PRIVATE).edit()
}
