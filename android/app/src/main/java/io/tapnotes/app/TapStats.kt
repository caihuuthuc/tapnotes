package io.tapnotes.app

import kotlin.math.sqrt

/** Tap offsets in ms: the last one, plus mean and sample standard deviation of the last 16. */
class TapStats {
    private val window = ArrayDeque<Double>()

    var count = 0
        private set
    var last = Double.NaN
        private set

    val mean: Double
        get() = if (window.isEmpty()) Double.NaN else window.average()

    val stdDev: Double
        get() {
            if (window.size < 2) return Double.NaN
            val m = mean
            return sqrt(window.sumOf { (it - m) * (it - m) } / (window.size - 1))
        }

    fun add(offsetMs: Double) {
        window.addLast(offsetMs)
        if (window.size > WINDOW) window.removeFirst()
        last = offsetMs
        count++
    }

    private companion object {
        const val WINDOW = 16
    }
}
