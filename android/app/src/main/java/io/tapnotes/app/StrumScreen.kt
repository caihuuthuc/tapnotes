package io.tapnotes.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.ScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.Strum
import uniffi.tapnotes_ffi.currentBar
import uniffi.tapnotes_ffi.strongCount

/** Strumming patterns: a list, or `opening` first, and one to tap along to with one hand. */
@Composable
fun StrumScreen(state: AppState, run: Runner, opening: Step? = null, onStep: (Step) -> Unit = {}, onBack: () -> Unit) {
    var open by rememberSaveable { mutableStateOf((opening?.screen as? Screen.Strumming)?.pattern) }
    var reminded by rememberSaveable { mutableStateOf(false) }
    val scroll = rememberScrollState()
    // What a run left behind belongs to this screen.
    DisposableEffect(run) {
        onDispose {
            run.stop()
            run.report = null
        }
    }
    // Read again after each run: it may have been passed.
    val patterns = remember(run.report) { state.strumming.patterns(state.guitarStored()) }
    val pattern = patterns.find { it.name == open }
    val calibration = run.calibration
    when {
        calibration != null -> Box(Modifier.fillMaxSize()) {
            TapArea(run) {}
            CalibrationScreen(
                calibration,
                onSave = { ms ->
                    if (!state.setLatency(ms)) run.error = "Không lưu được độ trễ trên máy này"
                    run.stop()
                },
                onRetry = run::calibrate,
                onCancel = run::stop,
            )
        }
        pattern == null -> Column(
            Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Heading("‹ Trang chủ", "Quạt dây", onBack)
            Patterns(state, patterns, scroll, run::calibrate) { open = it }
        }
        !reminded && remember { state.remindOfDelay() } -> {
            BackHandler { reminded = true }
            ReminderScreen(
                onCalibrate = {
                    reminded = true
                    run.calibrate()
                },
                onSkip = { reminded = true },
                later = "nút Hiệu chỉnh tay ở danh sách kiểu quạt",
            )
        }
        else -> OpenPattern(state, run, pattern, onStep = { step ->
            run.report = null
            val next = step.screen
            if (next is Screen.Strumming) open = next.pattern else onStep(step)
        }) { open = null }
    }
}

@Composable
private fun ColumnScope.Patterns(
    state: AppState,
    patterns: List<Strum>,
    scroll: ScrollState,
    onCalibrate: () -> Unit,
    onOpen: (String) -> Unit,
) {
    Column(Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth().verticalScroll(scroll)) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(state.strumming.passedLabel(), Modifier.weight(1f), color = Ink.muted)
            OutlinedButton(onCalibrate) { Text("Hiệu chỉnh tay") }
        }
        for (each in patterns) {
            // Not due yet: faded by colour, and as easy to open.
            val color = if (each.advice == null) Ink.text else Ink.muted
            Row(
                Modifier
                    .fillMaxWidth()
                    .clickable(role = Role.Button) { onOpen(each.name) }
                    .heightIn(min = 48.dp)
                    .padding(horizontal = 8.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Column(Modifier.weight(1f)) {
                    Text(each.name, fontSize = 18.sp, color = color)
                    each.advice?.let { Text(it, fontSize = 13.sp, color = Ink.muted) }
                }
                Text(each.about, fontSize = 18.sp, color = color)
                Text(
                    each.badge ?: "${each.tempo} BPM",
                    Modifier.widthIn(min = 88.dp),
                    textAlign = TextAlign.End,
                    color = if (each.badge == null) Ink.muted else Ink.good,
                )
            }
        }
    }
}

/** A pattern, stopped or running, and what a run leads to. */
@Composable
private fun OpenPattern(state: AppState, run: Runner, pattern: Strum, onStep: (Step) -> Unit, onBack: () -> Unit) {
    // Not stored: a pattern opens at its own.
    var bpm by rememberSaveable(pattern.name) { mutableIntStateOf(pattern.tempo.toInt()) }
    fun start() = run.strum(pattern.name, bpm)
    val stopped = !run.running && run.report == null
    BackHandler(stopped, onBack)
    Box(Modifier.fillMaxSize()) {
        TapArea(run) {
            val current = currentBar(run.tick, bpm.toUInt(), pattern.meter, pattern.bars.size.toUInt()).toInt()
            pattern.bars.forEachIndexed { n, bar -> BarRow(bar, n - current, run.tick.takeUnless { state.clicksOnly }) }
        }
        if (stopped) {
            StartTarget(::start)
            Row(
                Modifier.fillMaxWidth().background(Ink.bg).safeDrawingPadding().padding(8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedButton(onBack) { Text("‹ Quạt dây") }
                Text(
                    pattern.name,
                    Modifier.weight(1f).padding(horizontal = 8.dp).semantics { heading() },
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                FilterChip(state.clicksOnly, { state.clicks(!state.clicksOnly) }, { Text("Chỉ có click") })
                Tempo(pattern.meter, bpm) { bpm = it }
            }
            Notice("Gõ một tay, chỗ nào cũng được. ↓ là quạt xuống, ↑ là quạt lên.", Modifier.align(Alignment.BottomCenter))
        }
        run.count?.let { CountOverlay(it, strongCount(pattern.meter, it.toUInt()), null) }
        run.report?.let {
            val next = remember(it) { if (it.passed) state.strumming.after(pattern.name, state.guitarStored()) else null }
            ResultsScreen(it, next, onStep, onAgain = ::start) { run.report = null }
        }
    }
}

/** The whole screen takes the taps of one hand, whichever. */
@Composable
private fun TapArea(run: Runner, content: @Composable () -> Unit) {
    Box(
        Modifier
            .fillMaxSize()
            .background(Ink.right)
            .taps(1, run::tap)
            .safeDrawingPadding()
            .padding(start = 12.dp, end = 12.dp, top = 64.dp, bottom = 8.dp)
            .semantics { contentDescription = "Chỗ gõ" }
    ) { content() }
}
