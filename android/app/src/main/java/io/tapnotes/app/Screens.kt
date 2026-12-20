package io.tapnotes.app

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Report
import uniffi.tapnotes_ffi.clickCounts

private val veil = Color.White.copy(alpha = 0.7f)

/** The only way to start: the middle of the screen, while nothing runs. */
@Composable
fun StartTarget(onStart: () -> Unit) {
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        Box(
            Modifier
                .size(128.dp)
                .clip(CircleShape)
                .clickable(role = Role.Button, onClick = onStart)
                .semantics { contentDescription = "Chạy" },
            contentAlignment = Alignment.Center,
        ) {
            Text("▶", fontSize = 64.sp, color = Ink.text.copy(alpha = 0.25f))
        }
    }
}

/** Top left, over everything but the menu itself. */
@Composable
fun MenuButton(onClick: () -> Unit) {
    Box(
        Modifier
            .safeDrawingPadding()
            .padding(8.dp)
            .size(48.dp)
            .clip(CircleShape)
            .background(Ink.bg)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = "Menu" },
        contentAlignment = Alignment.Center,
    ) {
        Text("≡", fontSize = 24.sp, color = Ink.text)
    }
}

@Composable
fun CountOverlay(count: Int) {
    Box(Modifier.fillMaxSize().background(veil), contentAlignment = Alignment.Center) {
        Text("$count", fontSize = 160.sp, fontWeight = FontWeight.Black, color = Ink.text)
    }
}

/** A page over the zones; touches stop here. */
@Composable
private fun Overlay(content: @Composable () -> Unit) {
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .verticalScroll(rememberScrollState())
                .padding(start = 16.dp, end = 16.dp, top = 64.dp, bottom = 16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) { content() }
    }
}

@Composable
private fun Primary(text: String, onClick: () -> Unit) {
    Button(onClick, Modifier.widthIn(min = 200.dp).heightIn(min = 48.dp)) { Text(text) }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ResultsScreen(report: Report, onClose: () -> Unit) {
    val shownAt = remember(report) { SystemClock.uptimeMillis() }
    Overlay {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            for ((title, column) in listOf("Tay trái" to report.left, "Tay phải" to report.right)) {
                Column(
                    Modifier.weight(1f),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    column.lines.forEach { Text(it, textAlign = TextAlign.Center) }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally)) {
                        column.offsets.forEach { Text(it, color = Ink.muted) }
                    }
                }
            }
        }
        Text(report.latency, color = Ink.muted, textAlign = TextAlign.Center)
        // A hand still tapping must not close the result it has not seen.
        Primary("Đóng") { if (SystemClock.uptimeMillis() - shownAt >= 500) onClose() }
    }
}

@Composable
fun CalibrationScreen(
    calibration: Calibration,
    onSave: (Double) -> Unit,
    onRetry: () -> Unit,
    onCancel: () -> Unit,
) {
    val counts = remember { clickCounts() }
    val warmup = counts.warmup.toInt()
    when (calibration) {
        // No background handler: taps must reach the zones underneath.
        // Opaque: notes behind the dots are only in the way.
        is Calibration.Listening -> Box(Modifier.fillMaxSize().background(Ink.bg)) {
            val tapping = calibration.click - warmup
            Column(
                Modifier.align(Alignment.Center),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    if (tapping <= 0) "Nghe nhịp, chưa gõ" else "Gõ theo từng tiếng click",
                    fontSize = 24.sp,
                    color = Ink.text,
                )
                // One dot per click: the ones heard are filled.
                val (filled, dots) = if (tapping <= 0) {
                    calibration.click to warmup
                } else {
                    tapping to counts.tapped.toInt()
                }
                Text("●".repeat(filled) + "○".repeat(dots - filled), fontSize = 32.sp, color = Ink.text)
                Text("Đã nhận ${calibration.taps} lần gõ", color = Ink.text)
            }
            // At the bottom, where a tap for the click will not land on it.
            TextButton(onCancel, Modifier.align(Alignment.BottomCenter).padding(16.dp)) { Text("Huỷ") }
        }
        is Calibration.Done -> Overlay {
            val ms = calibration.ms?.let { Math.round(it) }
            if (ms != null) {
                Text("Độ trễ: $ms ms")
                Primary("Lưu") { onSave(ms.toDouble()) }
            } else {
                Text("Chưa đo được, hãy gõ đúng theo từng tiếng click", textAlign = TextAlign.Center)
                Primary("Thử lại", onRetry)
            }
            TextButton(onCancel) { Text("Huỷ") }
        }
    }
}

@Composable
fun ErrorDialog(message: String, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = { TextButton(onDismiss) { Text("Đóng") } },
        text = { Text(message) },
    )
}
