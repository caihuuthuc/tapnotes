package io.tapnotes.app

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Report
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.clickCounts

private val veil = Color.White.copy(alpha = 0.7f)

/** A size of text that does not follow the text size of the system: for signs, and where there is no room to grow. */
@Composable
fun Dp.asText(): TextUnit = with(LocalDensity.current) { toSp() }

/** This size, but never larger than `limit`, for text that cannot scroll. */
@Composable
fun TextUnit.atMost(limit: Dp): TextUnit = with(LocalDensity.current) { minOf(toDp(), limit).toSp() }

/** Something that went wrong, which a screen reader tells at once. */
@Composable
fun ErrorLine(text: String) =
    Text(text, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, color = Ink.error)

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
            // Smaller than what takes the tap, so that it covers no notes.
            Box(Modifier.size(64.dp).background(Ink.bg, CircleShape), contentAlignment = Alignment.Center) {
                Text("▶", fontSize = 32.dp.asText(), color = Ink.text)
            }
        }
    }
}

/** Over the zones, which still get the taps that land on it. */
@Composable
fun Notice(text: String, modifier: Modifier) {
    Text(
        text,
        modifier
            .safeDrawingPadding()
            .padding(8.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(Ink.bg)
            .padding(horizontal = 16.dp, vertical = 8.dp),
        color = Ink.text,
        textAlign = TextAlign.Center,
    )
}

/** Top left, over everything but the menu itself. */
@Composable
fun MenuButton(onClick: () -> Unit) = RoundButton("≡", "Menu", Modifier, onClick)

/** Opens the page of the lesson, while nothing runs. */
@Composable
fun PageButton(modifier: Modifier, onClick: () -> Unit) = RoundButton("?", "Xem lại giải thích", modifier, onClick)

@Composable
private fun RoundButton(sign: String, name: String, modifier: Modifier, onClick: () -> Unit) {
    Box(
        modifier
            .safeDrawingPadding()
            .padding(8.dp)
            .size(48.dp)
            .clip(CircleShape)
            .background(Ink.bg)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) {
        Text(sign, fontSize = 24.sp, color = Ink.text)
    }
}

/** The time signature, right of the menu button. It takes no touches: a tap on it is a tap on the zone. */
@Composable
fun MeterSign(state: AppState) {
    val meta = remember(state.lesson) { state.shelf.meta(state.lesson) }
    // One text of two lines: a line on its own is never drawn lower than the font's height.
    Text(
        "${meta.meter}\n${meta.unit}",
        Modifier
            .safeDrawingPadding()
            .padding(start = 68.dp, top = 8.dp)
            .height(48.dp)
            .wrapContentHeight(unbounded = true)
            .clearAndSetSemantics { contentDescription = "Nhịp ${meta.meter}/${meta.unit}" },
        fontSize = 25.dp.asText(),
        lineHeight = 23.dp.asText(),
        fontWeight = FontWeight.Bold,
        color = Ink.text,
    )
}

/** `strong` is false for the numbers between the beats of 6/8. */
@Composable
fun CountOverlay(count: Int, strong: Boolean, last: String?) {
    Box(Modifier.fillMaxSize().background(veil), contentAlignment = Alignment.Center) {
        Text(
            "$count",
            fontSize = 160.dp.asText(),
            fontWeight = if (strong) FontWeight.Black else FontWeight.Normal,
            color = if (strong) Ink.text else Ink.muted,
        )
        last?.let {
            Text(
                "Lần trước: $it",
                Modifier.align(Alignment.BottomCenter).safeDrawingPadding().padding(16.dp),
                fontSize = 24.sp,
                fontWeight = FontWeight.SemiBold,
                color = Ink.text,
            )
        }
    }
}

/** A page over the zones; touches stop here. `buttons` stay in view below what scrolls. */
@Composable
private fun Overlay(
    place: Alignment.Vertical = Alignment.Top,
    buttons: @Composable (() -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    Column(
        Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }.safeDrawingPadding()
    ) {
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 16.dp, end = 16.dp, top = 64.dp, bottom = 16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp, place),
        ) { content() }
        buttons?.let {
            HorizontalDivider(color = Ink.outline)
            it()
        }
    }
}

@Composable
private fun Primary(text: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Button(onClick, modifier.widthIn(min = 200.dp).heightIn(min = 48.dp)) { Text(text, textAlign = TextAlign.Center) }
}

/** `next` is the next step on the Path, once the run is passed. */
@Composable
fun ResultsScreen(report: Report, next: Step?, onNext: (Step) -> Unit, onAgain: () -> Unit, onClose: () -> Unit) {
    val shownAt = remember(report) { SystemClock.uptimeMillis() }
    // A hand still tapping must not close the result it has not seen.
    fun press(action: () -> Unit) {
        if (SystemClock.uptimeMillis() - shownAt >= 500) action()
    }
    Overlay(buttons = {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
        ) {
            if (next == null) {
                Primary("Chạy lại") { press(onAgain) }
            } else {
                // A long name wraps, so that the other two keep their place.
                Primary(next.text, Modifier.weight(1f, fill = false)) { press { onNext(next) } }
                OutlinedButton({ press(onAgain) }, Modifier.heightIn(min = 48.dp)) { Text("Chạy lại") }
            }
            TextButton({ press(onClose) }) { Text("Đóng") }
        }
    }) {
        report.verdict?.let {
            Text(
                it,
                fontSize = 24.sp,
                fontWeight = FontWeight.SemiBold,
                color = if (report.passed) Ink.good else Ink.text,
            )
        }
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterHorizontally),
        ) {
            for ((title, column) in listOf("Tay trái" to report.left, "Tay phải" to report.right)) {
                if (column == null) continue
                Column(
                    Modifier.weight(1f, fill = false).widthIn(max = 600.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    column.lines.forEachIndexed { i, line ->
                        Text(
                            line,
                            color = if (i == 0) Ink.text else Ink.muted,
                            fontWeight = if (i == 0) FontWeight.SemiBold else FontWeight.Normal,
                            textAlign = TextAlign.Center,
                        )
                    }
                    if (column.offsets.isNotEmpty()) {
                        Column(Modifier.semantics { contentDescription = column.offsets.joinToString() }) {
                            column.bars.forEach { MarkedBar(it) }
                        }
                    }
                }
            }
        }
        Text(report.latency, color = Ink.muted, textAlign = TextAlign.Center)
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
            TextButton(onCancel, Modifier.align(Alignment.BottomCenter).safeDrawingPadding().padding(16.dp)) { Text("Huỷ") }
        }
        is Calibration.Done -> Overlay {
            val ms = calibration.ms?.let { Math.round(it) }
            if (ms != null) {
                Text("Độ trễ: $ms ms")
                Primary("Lưu") { onSave(ms.toDouble()) }
            } else {
                Text("Chưa đo được, hãy gõ đúng theo từng tiếng click", textAlign = TextAlign.Center)
                Primary("Thử lại", onClick = onRetry)
            }
            TextButton(onCancel) { Text("Huỷ") }
        }
    }
}

/** Comes once, before the first lesson. Both buttons lead on to it. `later` is where else to calibrate. */
@Composable
fun ReminderScreen(onCalibrate: () -> Unit, onSkip: () -> Unit, later: String = "Menu › Hiệu chỉnh tay") {
    Overlay(Alignment.CenterVertically) {
        Text(
            "Đo độ trễ của máy trước nhé?",
            Modifier.semantics { heading() },
            fontSize = 24.sp,
            fontWeight = FontWeight.SemiBold,
            color = Ink.text,
            textAlign = TextAlign.Center,
        )
        Text(
            "Máy nào cũng phát tiếng và nhận chạm chậm một chút.\nĐo một lần để gõ đúng không bị chấm sai.",
            fontSize = 17.sp,
            lineHeight = 25.sp,
            color = Ink.text,
            textAlign = TextAlign.Center,
        )
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Primary("Hiệu chỉnh", onClick = onCalibrate)
            OutlinedButton(onSkip, Modifier.heightIn(min = 48.dp)) { Text("Bỏ qua") }
        }
        Text("Bỏ qua thì vẫn đo được sau: $later", color = Ink.muted, textAlign = TextAlign.Center)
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
