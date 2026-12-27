package io.tapnotes.app

import android.os.SystemClock
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import uniffi.tapnotes_ffi.Frame
import uniffi.tapnotes_ffi.Report
import uniffi.tapnotes_ffi.Session
import uniffi.tapnotes_ffi.SessionInterface

sealed interface Calibration {
    data class Listening(val click: Int = 0, val taps: Int = 0) : Calibration
    data class Done(val ms: Double?) : Calibration
}

/** The run in progress and what it left behind. */
class Runner(private val state: AppState, private val session: SessionInterface = Session()) {

    var running by mutableStateOf(false)
        private set
    var count by mutableStateOf<Int?>(null)
        private set
    var tick by mutableStateOf<Double?>(null)
        private set

    /** The bar of a piece that is due, from 0. */
    var bar by mutableStateOf<Int?>(null)
        private set
    var report by mutableStateOf<Report?>(null)

    /** While looping: what the time before scored. */
    var last by mutableStateOf<Report?>(null)
        private set
    private var bpm = 0

    /** The strumming pattern that runs; `null` for a lesson. */
    private var pattern: String? = null

    /** When the lesson was started, until its count-in shows. */
    private var startedAt: Long? = null
    var calibration by mutableStateOf<Calibration?>(null)
        private set
    var error by mutableStateOf<String?>(null)

    fun start() {
        stop()
        playLesson()
    }

    private fun playLesson() {
        val pressed = SystemClock.uptimeMillis()
        startedAt = pressed
        report = null
        pattern = null
        bpm = state.bpm
        began(
            session.start(state.shelf, state.lesson, bpm.toUInt(), state.only?.toUInt(), state.clicksOnly)
        )
        // `phone.py start` reads this line and the one in `frame`.
        Log.i(LOG, "${state.lesson}: session.start took ${SystemClock.uptimeMillis() - pressed} ms")
    }

    /** Runs a strumming pattern, once. */
    fun strum(name: String, bpm: Int) {
        stop()
        report = null
        pattern = name
        this.bpm = bpm
        began(session.strum(name, bpm.toUInt(), state.clicksOnly))
    }

    /** Starts the read-through of a piece with the clicks, and with its `notes` to listen to it. */
    fun readThrough(piece: String, bpm: Int, notes: Boolean) {
        stop()
        began(session.readThrough(state.shelf, piece, bpm.toUInt(), state.pieceHand?.toUInt(), notes))
    }

    /** Ends the run at the learner's wish. A loop leaves the last full time to look at. */
    fun halt() {
        val shown = last ?: report
        stop()
        report = shown
    }

    fun calibrate() {
        stop()
        report = null
        began(session.calibrate())
        if (running) calibration = Calibration.Listening()
    }

    private fun began(ok: Boolean) {
        running = ok
        if (!ok) silent()
    }

    fun silent() {
        error = NO_SOUND
    }

    fun stop() {
        session.stop()
        running = false
        last = null
        calibration = null
        count = null
        tick = null
        bar = null
    }

    /** `eventMs` is when the finger landed, on the `uptimeMillis` clock. */
    fun tap(hand: Int, eventMs: Long) {
        if (running) session.tap(hand.toUInt(), SystemClock.uptimeMillis() - eventMs)
    }

    fun frame() {
        when (val f = session.frame(state.manualMs)) {
            is Frame.Idle -> Unit
            is Frame.Playing -> {
                startedAt?.let { Log.i(LOG, "count-in after ${SystemClock.uptimeMillis() - it} ms") }
                startedAt = null
                count = f.count?.toInt()
                tick = f.tick
            }
            is Frame.Done -> {
                stop()
                val strummed = pattern
                fun keep() = if (strummed == null) state.pass(bpm) else state.passStrum(strummed, bpm)
                if (f.report.passed && !keep()) error = "Không lưu được tiến độ trên máy này"
                if (state.looping && strummed == null) playLesson()
                // Not running if there is no loop, or no sound for it.
                if (running) last = f.report else report = f.report
            }
            is Frame.ReadThrough -> {
                count = f.count?.toInt()
                bar = f.bar.toInt()
            }
            is Frame.Ended -> stop()
            is Frame.Calibrating -> {
                calibration = Calibration.Listening(f.click.toInt(), f.taps.toInt())
            }
            is Frame.Calibrated -> {
                stop()
                calibration = Calibration.Done(f.ms)
            }
            is Frame.Failed -> {
                stop()
                silent()
            }
        }
    }

    private companion object {
        const val LOG = "TapNotes"
        const val NO_SOUND = "Không phát được âm thanh"
    }
}
