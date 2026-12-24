package io.tapnotes.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleStartEffect
import uniffi.tapnotes_ffi.LessonPage
import uniffi.tapnotes_ffi.Session
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.strongCount

/** What stands before the lesson: the reminder to calibrate, a calibration, its page. */
private enum class Before { Reminder, Calibration, Page }

/** The lesson to tap along to, what comes before it and what a run leads to. */
@Composable
fun RhythmScreen(
    state: AppState,
    run: Runner,
    menu: Boolean,
    onMenu: (Boolean) -> Unit,
    onStep: (Step) -> Unit,
    onLeave: () -> Unit,
) {
    var before by rememberSaveable { mutableStateOf<Before?>(null) }
    // The lesson that was opened last.
    var opened by rememberSaveable { mutableStateOf<String?>(null) }
    val page = remember(state.lesson) { state.shelf.page(state.lesson) }
    fun toLesson() {
        before = if (state.openPage()) Before.Page else null
    }
    // On entering, after a pick, and when the lesson chosen was deleted, once the menu is closed.
    LaunchedEffect(state.lesson, menu) {
        if (menu || opened == state.lesson) return@LaunchedEffect
        opened = state.lesson
        when {
            // Started from the menu that closed just now.
            run.calibration != null -> before = Before.Calibration
            state.remind() -> before = Before.Reminder
            else -> toLesson()
        }
    }
    // However the calibration ended, the lesson comes next, once the menu is closed.
    LaunchedEffect(before, run.calibration == null, menu) {
        if (!menu && before == Before.Calibration && run.calibration == null) toLesson()
    }
    when {
        before == Before.Reminder -> {
            BackHandler(onBack = ::toLesson)
            ReminderScreen(
                onCalibrate = {
                    run.calibrate()
                    before = Before.Calibration
                },
                onSkip = ::toLesson,
            )
        }
        before == Before.Page && page != null -> {
            BackHandler { before = null }
            LessonPageScreen(state, page, run::silent, onBack = { before = null }) {
                before = null
                run.start()
            }
        }
        else -> Practice(state, run, menu, onMenu, page?.let { { before = Before.Page } }, onStep, onLeave)
    }
}

/** `onPage` is `null` for a lesson without a page. */
@Composable
private fun Practice(
    state: AppState,
    run: Runner,
    menu: Boolean,
    onMenu: (Boolean) -> Unit,
    onPage: (() -> Unit)?,
    onStep: (Step) -> Unit,
    onLeave: () -> Unit,
) {
    Box(Modifier.fillMaxSize()) {
        val stopped = !run.running && run.report == null && run.calibration == null
        Zones(state, run.tick, run::tap)
        if (stopped) StartTarget(run::start)
        run.count?.let {
            val beats = remember(state.lesson) { state.shelf.meta(state.lesson).beats }
            CountOverlay(it, strongCount(beats, it.toUInt()), run.last?.verdict)
        }
        run.report?.let {
            val next = remember(it) { if (it.passed) state.shelf.after(state.lesson, state.stored()) else null }
            ResultsScreen(it, next, onStep, onAgain = run::start) { run.report = null }
        }
        run.calibration?.let { calibration ->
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
        if (run.report == null && run.calibration == null) {
            // Also during a run: the page of a lesson starts one without the stopped lesson.
            val notice = remember(state.lesson, state.only) {
                state.shelf.noNotesFor(state.lesson, state.only?.toUInt())
            }
            notice?.let { Notice(it, Modifier.align(Alignment.BottomCenter)) }
        }
        MeterSign(state)
        if (stopped && onPage != null) PageButton(Modifier.align(Alignment.TopEnd), onPage)
        MenuButton {
            run.stop()
            onMenu(true)
        }
        Drawer(
            menu,
            state,
            onClose = { onMenu(false) },
            onPicked = { onMenu(false) },
            onCalibrate = {
                onMenu(false)
                run.calibrate()
            },
            onLeave = {
                onMenu(false)
                run.report = null
                onLeave()
            },
        )
    }
}

/** Explains the rhythm of the lesson: its notes with their Counts, a few sentences, and how it sounds. */
@Composable
private fun LessonPageScreen(
    state: AppState,
    page: LessonPage,
    onSilent: () -> Unit,
    onBack: () -> Unit,
    onStart: () -> Unit,
) {
    // Apart from the one that runs lessons: what ends here never ends a run.
    val session = remember { Session() }
    val scope = rememberCoroutineScope()
    val sounds = remember { Sounds(scope, session::stop) }
    DisposableEffect(Unit) { onDispose { session.stop(); session.close() } }
    // Leaving the app ends the sound.
    LifecycleStartEffect(Unit) { onStopOrDispose { sounds.stop() } }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Heading("‹ Luyện nhịp", state.lesson, onBack)
            GuidePage(
                page.text,
                onPlay = { if (sounds.play({ session.listen(state.shelf, state.lesson) }) == null) onSilent() },
                onStart = {
                    sounds.stop()
                    onStart()
                },
            ) { Notes(page, it) }
        }
    }
}

/** The right hand above the left, both over one row of Counts. A hand alone has them in its own colour. */
@Composable
private fun Notes(page: LessonPage, modifier: Modifier) {
    val hands = listOf(Triple("Tay phải", page.right, Ink.right), Triple("Tay trái", page.left, Ink.left))
        .filter { it.second != null }
    val inset = Modifier.padding(horizontal = 8.dp)
    Column(modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        for ((name, notes, color) in hands) {
            Column(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(16.dp)).background(color).padding(vertical = 4.dp)
            ) {
                Text(
                    name,
                    Modifier.padding(horizontal = 16.dp),
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = Ink.text,
                )
                Box(inset) { notes?.let { MarkedBar(it, marks = false) } }
                if (hands.size == 1) Counts(page.counts, inset)
            }
        }
        if (hands.size > 1) Counts(page.counts, inset)
    }
}
