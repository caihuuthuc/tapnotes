package io.tapnotes.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TapStatsTest {
    @Test
    fun emptyHasNoMean() {
        val s = TapStats()
        assertTrue(s.mean.isNaN())
        assertTrue(s.stdDev.isNaN())
        assertEquals(0, s.count)
    }

    @Test
    fun meanAndSampleStdDev() {
        val s = TapStats()
        listOf(10.0, 20.0, 30.0).forEach(s::add)
        assertEquals(20.0, s.mean, 1e-9)
        assertEquals(10.0, s.stdDev, 1e-9)
        assertEquals(30.0, s.last, 1e-9)
    }

    @Test
    fun keepsOnlyLastSixteenButCountsAll() {
        val s = TapStats()
        repeat(4) { s.add(1000.0) }
        repeat(16) { s.add(5.0) }
        assertEquals(5.0, s.mean, 1e-9)
        assertEquals(0.0, s.stdDev, 1e-9)
        assertEquals(20, s.count)
    }
}
