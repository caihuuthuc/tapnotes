package io.tapnotes.app

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import uniffi.tapnotes_ffi.Shelf
import uniffi.tapnotes_ffi.parseBpm

/** What the app remembers, under the same keys as the web app's `localStorage`. */
class AppState(context: Context) {
    private val prefs = context.getSharedPreferences("tapnotes", Context.MODE_PRIVATE)

    // What belongs to this phone alone; the backup rules leave this file out.
    private val device = context.getSharedPreferences("tapnotes_device", Context.MODE_PRIVATE)

    init {
        // Earlier builds kept the delay with the rest.
        prefs.getString("tapnotes.latency_ms", null)?.let {
            if (device.edit().putString("tapnotes.latency_ms", it).commit()) {
                prefs.edit().remove("tapnotes.latency_ms").commit()
            }
        }
    }

    val shelf = Shelf(prefs.getString("tapnotes.lessons", null))

    // A saved name that no longer exists falls back to the first built-in lesson.
    var lesson by mutableStateOf(shelf.meta(prefs.getString("tapnotes.lesson", null) ?: "").name)
        private set
    var bpm by mutableIntStateOf(
        prefs.getString("tapnotes.bpm", null)?.let(::parseBpm)?.toInt()
            ?: shelf.meta(lesson).tempo.toInt()
    )
        private set
    private var latency by mutableDoubleStateOf(
        device.getString("tapnotes.latency_ms", null)?.toDoubleOrNull() ?: Double.NaN
    )

    /** The calibrated delay, if there is one. */
    val manualMs: Double? get() = latency.takeUnless { it.isNaN() }

    private fun put(key: String, value: String): Boolean =
        prefs.edit().putString(key, value).commit()

    fun pick(name: String) {
        val meta = shelf.meta(name)
        lesson = meta.name
        tempo(meta.tempo.toInt())
        put("tapnotes.lesson", lesson)
    }

    fun tempo(value: Int) {
        bpm = value
        put("tapnotes.bpm", value.toString())
    }

    fun setLatency(ms: Double?): Boolean {
        if (!device.edit().putString("tapnotes.latency_ms", ms?.toString() ?: "").commit()) return false
        latency = ms ?: Double.NaN
        return true
    }

    /** `false` when the lessons could not be written. */
    fun saveLessons(): Boolean = put("tapnotes.lessons", shelf.stored())
}
