package io.tapnotes.app

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import uniffi.tapnotes_ffi.Shelf
import uniffi.tapnotes_ffi.Stored
import uniffi.tapnotes_ffi.TheoryTopic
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

    val shelf = Shelf(
        prefs.getString("tapnotes.lessons", null),
        prefs.getString("tapnotes.progress", null),
        prefs.getString("tapnotes.pages", null),
    )

    var lesson by mutableStateOf(chosen())
        private set

    init {
        // Kept from the first start on: progress alone would later pass for that of an earlier build.
        val edit = prefs.edit().putString("tapnotes.lesson", lesson)
        if (shelf.renamed().isNotEmpty()) {
            // In one go, so that no lesson loses its progress.
            edit.putString("tapnotes.lessons", shelf.stored()).putString("tapnotes.progress", shelf.progress())
            prefs.getString("tapnotes.piece", null)?.let { shelf.renamed()[it] }?.let { edit.putString("tapnotes.piece", it) }
        }
        edit.commit()
    }

    var bpm by mutableIntStateOf(
        prefs.getString("tapnotes.bpm", null)?.let(::parseBpm)?.toInt()
            ?: shelf.meta(lesson).tempo.toInt()
    )
        private set

    /** The hand practised, 0 (left) or 1 (right); `null` for both. */
    var only by mutableStateOf(prefs.getString("tapnotes.hand", null)?.toIntOrNull()?.takeIf { it in 0..1 })
        private set

    /** Play the lesson again and again until stopped. */
    var looping by mutableStateOf(prefs.getString("tapnotes.loop", null) == "1")
        private set

    /** The notes neither sound nor light up: the learner has to read them. */
    var clicksOnly by mutableStateOf(prefs.getString("tapnotes.clicks", null) == "1")
        private set

    /** The piece read last in Sight-reading; `null` before the first. */
    var piece by mutableStateOf(prefs.getString("tapnotes.piece", null)?.let { shelf.renamed()[it] ?: it })
        private set

    /** The hand shown in Sight-reading, as `only`. */
    var pieceHand by mutableStateOf(prefs.getString("tapnotes.piece_hand", null)?.toIntOrNull()?.takeIf { it in 0..1 })
        private set

    /** The names of the notes are shown in Sight-reading. */
    var noteNames by mutableStateOf(prefs.getString("tapnotes.piece_names", null) == "1")
        private set
    private var latency by mutableDoubleStateOf(
        device.getString("tapnotes.latency_ms", null)?.toDoubleOrNull() ?: Double.NaN
    )

    /** The calibrated delay, if there is one. */
    val manualMs: Double? get() = latency.takeUnless { it.isNaN() }

    /** The lesson of last time. A name that no longer exists falls back to the first built-in lesson. */
    private fun chosen(): String {
        val saved = prefs.getString("tapnotes.lesson", null)
        if (saved != null) return shelf.meta(shelf.renamed()[saved] ?: saved).name
        // Earlier builds stored it only when it was picked, but these tell of a learner from before.
        val kept = listOf("lessons", "progress", "bpm", "hand", "loop", "clicks").any { prefs.contains("tapnotes.$it") }
        return shelf.first(kept || device.contains("tapnotes.latency_ms"))
    }

    /** Whether the page of the lesson is to open by itself, which is once. */
    fun openPage(): Boolean {
        if (!shelf.openPage(lesson)) return false
        put("tapnotes.pages", shelf.pages())
        return true
    }

    /** Whether to remind of calibrating before the lesson opens, which is once on each phone. */
    fun remind(): Boolean {
        if (!shelf.reminds(lesson, manualMs != null, device.contains("tapnotes.reminded"))) return false
        device.edit().putString("tapnotes.reminded", "1").commit()
        return true
    }

    private fun put(key: String, value: String): Boolean =
        prefs.edit().putString(key, value).commit()

    fun pick(name: String) {
        val meta = shelf.meta(name)
        lesson = meta.name
        tempo(meta.tempo.toInt())
        put("tapnotes.lesson", lesson)
    }

    /** Picks a lesson as the next step on the Path, which only both hands always pass. */
    fun follow(name: String) {
        practise(null)
        pick(name)
    }

    fun tempo(value: Int) {
        bpm = value
        put("tapnotes.bpm", value.toString())
    }

    fun practise(hand: Int?) {
        only = hand
        put("tapnotes.hand", hand?.toString() ?: "")
    }

    fun loop(on: Boolean) {
        looping = on
        put("tapnotes.loop", if (on) "1" else "")
    }

    fun clicks(only: Boolean) {
        clicksOnly = only
        put("tapnotes.clicks", if (only) "1" else "")
    }

    fun read(name: String) {
        piece = name
        put("tapnotes.piece", name)
    }

    fun readHand(hand: Int?) {
        pieceHand = hand
        put("tapnotes.piece_hand", hand?.toString() ?: "")
    }

    fun nameNotes(on: Boolean) {
        noteNames = on
        put("tapnotes.piece_names", if (on) "1" else "")
    }

    /** The lesson was passed at `bpm`; `false` when that could not be written. */
    fun pass(bpm: Int): Boolean {
        shelf.pass(lesson, only?.toUInt(), bpm.toUInt())
        return saveProgress()
    }

    fun saveProgress(): Boolean = put("tapnotes.progress", shelf.progress())

    fun reading(): String? = prefs.getString("tapnotes.reading", null)

    fun saveReading(stored: String): Boolean = put("tapnotes.reading", stored)

    fun theory(topic: TheoryTopic): String? = prefs.getString(key(topic), null)

    fun saveTheory(topic: TheoryTopic, stored: String): Boolean = put(key(topic), stored)

    private fun key(topic: TheoryTopic) = when (topic) {
        TheoryTopic.INTERVALS -> "tapnotes.intervals"
        TheoryTopic.KEYS -> "tapnotes.keys"
        TheoryTopic.CHORDS -> "tapnotes.chords"
    }

    fun ear(): String? = prefs.getString("tapnotes.ear", null)

    fun saveEar(stored: String): Boolean = put("tapnotes.ear", stored)

    /** The progress the Path is worked out from. */
    fun stored() = Stored(
        rhythm = shelf.progress(),
        reading = reading(),
        intervals = theory(TheoryTopic.INTERVALS),
        keys = theory(TheoryTopic.KEYS),
        chords = theory(TheoryTopic.CHORDS),
        ear = ear(),
    )

    fun setLatency(ms: Double?): Boolean {
        if (!device.edit().putString("tapnotes.latency_ms", ms?.toString() ?: "").commit()) return false
        latency = ms ?: Double.NaN
        return true
    }

    /** `false` when the lessons could not be written. */
    fun saveLessons(): Boolean = put("tapnotes.lessons", shelf.stored())
}
