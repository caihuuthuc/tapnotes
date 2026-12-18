package io.tapnotes.app

import android.os.Bundle
import android.os.SystemClock
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.FfiException
import uniffi.tapnotes_ffi.Metronome
import kotlin.math.floor

private const val TICKS_PER_BEAT = 12
private const val BEATS_PER_BAR = 4
private const val MIN_BPM = 40
private const val MAX_BPM = 200

private val Background = Color(0xFF1C1D22)
private val Bar = Color(0xFF26282E)
private val Blue = Color(0xFF1677FF)
private val BlueFlash = Color(0xFF5AA0FF)
private val Accent = Color(0xFFB98CFF)
private val Off = Color(0xFF55575C)

class MainActivity : ComponentActivity() {
    private val metronome = Metronome()
    private var running by mutableStateOf(false)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            LaunchedEffect(running) {
                if (running) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            }
            SpikeScreen(metronome, running) { running = it }
        }
    }

    override fun onStop() {
        super.onStop()
        // No sound behind the lock screen or another app.
        metronome.stop()
        running = false
    }

    override fun onDestroy() {
        metronome.close()
        super.onDestroy()
    }
}

@Composable
private fun SpikeScreen(metronome: Metronome, running: Boolean, setRunning: (Boolean) -> Unit) {
    var bpm by remember { mutableIntStateOf(80) }
    var tick by remember { mutableDoubleStateOf(Double.NaN) }
    var latencyMs by remember { mutableDoubleStateOf(0.0) }
    var error by remember { mutableStateOf<String?>(null) }
    val stats = remember { TapStats() }
    var statsVersion by remember { mutableIntStateOf(0) }

    LaunchedEffect(running) {
        while (running) {
            withFrameNanos { }
            tick = metronome.nowTick()
            latencyMs = metronome.outputLatencyMs()
            if (metronome.failed()) {
                metronome.stop()
                error = "Mất thiết bị âm thanh"
                setRunning(false)
            }
        }
        tick = Double.NaN
    }

    fun start() {
        try {
            metronome.start(bpm.toDouble())
            error = null
            setRunning(true)
        } catch (e: FfiException.Audio) {
            error = e.reason
        }
    }

    fun changeBpm(delta: Int) {
        bpm = (bpm + delta).coerceIn(MIN_BPM, MAX_BPM)
        if (running) metronome.setBpm(bpm.toDouble())
    }

    val beatIndex = if (tick >= 0) floor(tick / TICKS_PER_BEAT).toInt() else -1
    val beatInBar = if (beatIndex >= 0) beatIndex % BEATS_PER_BAR + 1 else 0
    // Flash for the first 100 ms of each beat: bpm * 0.02 ticks.
    val flash = beatIndex >= 0 && tick % TICKS_PER_BEAT < bpm * 0.02
    val panelColor = when {
        flash && beatInBar == 1 -> Accent
        flash -> BlueFlash
        else -> Blue
    }
    statsVersion // read so the stats text recomposes after each tap

    Column(
        Modifier
            .fillMaxSize()
            .background(Background)
            .safeDrawingPadding()
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .background(Bar)
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text("TapNotes", color = Color.White, fontSize = 22.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.weight(1f))
            OutlinedButton(onClick = { changeBpm(-5) }) { Text("–", color = Color.White) }
            Text(
                "$bpm BPM",
                color = Color.White,
                fontSize = 18.sp,
                modifier = Modifier.padding(horizontal = 12.dp)
            )
            OutlinedButton(onClick = { changeBpm(5) }) { Text("+", color = Color.White) }
            Spacer(Modifier.weight(1f))
            Text(
                "Trễ ra loa: ${latencyMs.toInt()} ms",
                color = Color.White,
                fontSize = 16.sp
            )
        }

        // Tap area: everything between the top and bottom bars.
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .pointerInput(Unit) {
                    awaitPointerEventScope {
                        while (true) {
                            val event = awaitPointerEvent()
                            for (change in event.changes) {
                                if (change.pressed && !change.previousPressed) {
                                    // Age of the touch, so time spent getting here is not counted.
                                    val age = SystemClock.uptimeMillis() - change.uptimeMillis
                                    val offset = metronome.tapOffsetMs(age)
                                    if (!offset.isNaN()) {
                                        stats.add(offset)
                                        statsVersion++
                                    }
                                }
                                change.consume()
                            }
                        }
                    }
                }
                .padding(horizontal = 20.dp, vertical = 10.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .clip(RoundedCornerShape(20.dp))
                    .background(panelColor),
                contentAlignment = Alignment.Center
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        if (beatInBar > 0) "$beatInBar" else "–",
                        color = Color.White,
                        fontSize = 96.sp,
                        fontWeight = FontWeight.Black
                    )
                    Text(
                        if (beatInBar > 0) "Phách $beatInBar / $BEATS_PER_BAR" else "Sẵn sàng",
                        color = Color.White,
                        fontSize = 24.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                for (i in 1..BEATS_PER_BAR) {
                    Box(
                        Modifier
                            .size(28.dp)
                            .clip(RoundedCornerShape(6.dp))
                            .background(if (i <= beatInBar) Blue else Off)
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            Text(
                error ?: "Chạm theo tiếng click",
                color = if (error != null) Color(0xFFFF6B6B) else Color.White,
                fontSize = 22.sp
            )
            Text(
                "Lần cuối: ${ms(stats.last)}   Trung bình 16 lần: ${ms(stats.mean)}   " +
                    "Độ lệch chuẩn: ${ms(stats.stdDev, signed = false)}   Số lần chạm: ${stats.count}",
                color = Color(0xFFB0B3B8),
                fontSize = 16.sp
            )
        }

        Row(
            Modifier
                .fillMaxWidth()
                .background(Bar)
                .padding(vertical = 8.dp),
            horizontalArrangement = Arrangement.Center
        ) {
            Button(
                onClick = {
                    if (running) {
                        metronome.stop()
                        setRunning(false)
                    } else {
                        start()
                    }
                },
                colors = ButtonDefaults.buttonColors(containerColor = if (running) Color(0xFFD93A3A) else Blue),
                modifier = Modifier.width(200.dp)
            ) {
                Text(if (running) "■  Dừng" else "▶  Chạy", fontSize = 20.sp)
            }
        }
    }
}

private fun ms(value: Double, signed: Boolean = true): String = when {
    value.isNaN() -> "–"
    signed -> "%+d ms".format(value.toInt())
    else -> "%d ms".format(value.toInt())
}
