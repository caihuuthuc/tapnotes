package io.tapnotes.app

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleStartEffect
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import uniffi.tapnotes_ffi.AnswerStaff
import uniffi.tapnotes_ffi.EarCard
import uniffi.tapnotes_ffi.EarTrainer
import uniffi.tapnotes_ffi.earPicture

/** `Guide` is the page that explains the level. */
private enum class Ear { Levels, Guide, Question }

/** What the device may still have to play when the sound should be over. */
private const val TAIL_MS = 500L

/** Training the ear: pick a level, then name the interval of two notes that are only heard. */
@Composable
fun EarScreen(
    state: AppState,
    trainer: EarTrainer = remember { EarTrainer(state.ear(), Math.random()) },
    onHome: () -> Unit,
) {
    DisposableEffect(Unit) { onDispose { trainer.stop(); trainer.close() } }
    var shown by remember { mutableStateOf(Ear.Levels) }
    var card by remember { mutableStateOf(trainer.card()) }
    // When the first playing of the question ends: the clock starts then. `null` while it stands still.
    var clockFrom by remember { mutableStateOf<Long?>(null) }
    // How long the clock had run when it was stopped.
    var spent by remember { mutableLongStateOf(0L) }
    var answers by remember { mutableIntStateOf(0) }
    var saved by remember { mutableStateOf(true) }
    // The last sound could not be played.
    var silent by remember { mutableStateOf(false) }
    var playing by remember { mutableStateOf(false) }
    // The app is not on screen.
    var away by remember { mutableStateOf(false) }
    // Ends the last sound started.
    var ending by remember { mutableStateOf<Job?>(null) }
    val scope = rememberCoroutineScope()
    fun keep() {
        saved = state.saveEar(trainer.stored())
        card = trainer.card()
    }
    fun stop() {
        ending?.cancel()
        trainer.stop()
        playing = false
    }
    fun pause() {
        clockFrom?.let { spent = maxOf(0, SystemClock.uptimeMillis() - it) }
        clockFrom = null
    }
    fun mute() {
        pause()
        stop()
        silent = true
    }
    /** Plays in place of the sound before, whose end must not stop this one. */
    fun sound(play: () -> UInt?): UInt? {
        ending?.cancel()
        val ms = play()
        if (ms == null) {
            mute()
            return null
        }
        playing = true
        ending = scope.launch {
            delay(ms.toLong())
            playing = false
            if (trainer.lost()) mute()
            delay(TAIL_MS)
            trainer.stop()
        }
        return ms
    }
    /** Shows the question and plays it, unless it is answered already. */
    fun ask() {
        stop()
        silent = false
        shown = Ear.Question
        if (card.solution != null || card.pass != null) return
        val ms = sound(trainer::play) ?: return
        clockFrom = SystemClock.uptimeMillis() + ms.toLong() - spent
    }
    fun again() {
        if (trainer.lost()) mute() else sound(trainer::play)
    }
    fun start(level: UInt) {
        val first = trainer.start(level, Math.random())
        spent = 0
        silent = false
        keep()
        if (first) shown = Ear.Guide else ask()
    }
    fun toLevels() {
        stop()
        shown = Ear.Levels
    }
    fun toGuide() {
        pause()
        stop()
        silent = false
        shown = Ear.Guide
    }
    fun answer(choice: UInt) {
        val ms = clockFrom?.let { SystemClock.uptimeMillis() - it } ?: 0
        if (!trainer.answer(choice, ms.toDouble())) {
            if (card.solution == null) mute()
            return
        }
        keep()
        if (card.wrong != null) sound(trainer::playBoth)
        answers++
    }
    // After each answer: leave time to look, then go on if it was right.
    LaunchedEffect(answers) {
        if (answers == 0) return@LaunchedEffect
        delay(card.showMs.toLong())
        if (trainer.next(Math.random())) {
            card = trainer.card()
            clockFrom = null
            spent = 0
            if (shown == Ear.Question && !away) ask()
        }
    }
    // Out of the app nothing sounds and no time counts.
    LifecycleStartEffect(Unit) {
        away = false
        if (shown == Ear.Question) ask()
        onStopOrDispose {
            away = true
            pause()
            stop()
        }
    }
    BackHandler(shown != Ear.Levels) { toLevels() }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val pass = card.pass
            when {
                shown == Ear.Levels -> {
                    Heading("‹ Trang chủ", "Luyện tai", onHome)
                    Levels(trainer.levels(), trainer.current().toInt()) { start(it.toUInt()) }
                }
                shown == Ear.Guide && !silent -> {
                    Heading("‹ Các cấp", card.title, ::toLevels)
                    GuidePage(remember(card.level) { trainer.guide() }, { sound(trainer::playGuide) }, ::ask)
                }
                pass != null && !silent -> Passed(
                    pass,
                    onNext = { start(card.level + 1u) },
                    onAgain = { start(card.level) },
                    onLevels = ::toLevels,
                )
                else -> {
                    LevelBar(card.title, card.points, card.goal, ::toLevels, ::toGuide)
                    if (silent) {
                        NoSound(::ask)
                    } else {
                        Question(card, playing, ::again, ::answer) { right ->
                            sound(if (right) trainer::play else trainer::playWrong)
                        }
                    }
                }
            }
            if (!saved) Text("Không lưu được tiến độ trên máy này", color = Ink.error)
        }
    }
}

@Composable
private fun ColumnScope.Question(
    card: EarCard,
    playing: Boolean,
    onAgain: () -> Unit,
    onAnswer: (UInt) -> Unit,
    onStaff: (right: Boolean) -> Unit,
) {
    Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
        if (card.staves.isEmpty()) {
            Listen(playing, onAgain)
        } else {
            Row(Modifier.fillMaxHeight(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                card.staves.forEach { Staff(it) { onStaff(it.right) } }
            }
        }
    }
    Text(
        card.message,
        Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        fontSize = 20.sp,
        fontWeight = FontWeight.SemiBold,
        color = if (card.wrong != null) Ink.error else Ink.text,
    )
    Answers(card.options, card.solution, card.wrong, 18.sp, onAnswer)
}

/** The main button while the question is open. It says nothing about what it plays. */
@Composable
private fun Listen(playing: Boolean, onClick: () -> Unit) {
    Column(
        Modifier.clip(RoundedCornerShape(16.dp)).clickable(role = Role.Button, onClick = onClick).padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(Modifier.size(88.dp).background(Ink.blue, CircleShape), contentAlignment = Alignment.Center) {
            Picture(remember { earPicture() }, Modifier.size(48.dp), Color.White)
        }
        Text(
            if (playing) "Đang phát…" else "Nghe lại",
            Modifier.widthIn(min = 100.dp),
            fontSize = 17.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
            color = Ink.text,
        )
    }
}

/** The notes of one answer. A tap plays them. */
@Composable
private fun Staff(answer: AnswerStaff, onClick: () -> Unit) {
    val color = if (answer.right) Ink.good else Ink.error
    Surface(
        onClick,
        Modifier.width(240.dp).fillMaxHeight(),
        shape = RoundedCornerShape(16.dp),
        color = Ink.bg,
        border = BorderStroke(2.dp, color),
    ) {
        Column(Modifier.padding(6.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Picture(answer.staff, Modifier.weight(1f).fillMaxWidth())
            Text(answer.label, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = color, maxLines = 1)
        }
    }
}

/** Instead of the answers: without sound there is nothing to answer. */
@Composable
private fun ColumnScope.NoSound(onRetry: () -> Unit) {
    Column(
        Modifier.weight(1f).semantics { liveRegion = LiveRegionMode.Polite },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
    ) {
        Text("Máy không phát được tiếng", fontSize = 24.sp, fontWeight = FontWeight.SemiBold, color = Ink.error)
        Text(
            "Kiểm tra loa hoặc tai nghe rồi thử lại. Điểm của bạn vẫn giữ nguyên.",
            fontSize = 16.sp,
            textAlign = TextAlign.Center,
            color = Ink.text,
        )
        Button(onRetry, Modifier.width(200.dp).height(48.dp)) { Text("Thử lại") }
    }
}
