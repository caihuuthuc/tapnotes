package io.tapnotes.app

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
import uniffi.tapnotes_ffi.AnswerStaff
import uniffi.tapnotes_ffi.EarCard
import uniffi.tapnotes_ffi.EarTrainer
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.earPicture

/** Training the ear: pick a level, or begin with `opening`, then name the interval or the chord that is only heard. */
@Composable
fun EarScreen(
    state: AppState,
    trainer: EarTrainer = remember { EarTrainer(state.ear(), Math.random()) },
    opening: Step? = null,
    onStep: (Step) -> Unit = {},
    onBack: () -> Unit,
) {
    DisposableEffect(Unit) { onDispose { trainer.stop(); trainer.close() } }
    var card by remember { mutableStateOf(trainer.card()) }
    // The last sound could not be played.
    var silent by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val at = remember { LevelState(Sounds(scope, trainer::stop), mutableStateOf(Shown.Levels)) }
    fun keep() {
        at.saved = state.saveEar(trainer.stored())
        card = trainer.card()
    }
    fun mute() {
        at.thinking.pause()
        at.sounds.stop()
        silent = true
    }
    fun sound(start: () -> UInt?): UInt? {
        val ms = at.sounds.play(start) { if (trainer.lost()) mute() }
        if (ms == null) mute()
        return ms
    }
    /** Shows the question and plays it, unless it is answered already. */
    fun ask() {
        at.sounds.stop()
        silent = false
        at.shown = Shown.Question
        if (card.solution != null || card.pass != null) return
        val ms = sound(trainer::play) ?: return
        // The clock starts when the first playing ends.
        at.thinking.start(ms.toLong())
    }
    fun again() {
        if (trainer.lost()) mute() else sound(trainer::play)
    }
    fun start(level: UInt) {
        val first = trainer.start(level, Math.random())
        at.thinking.reset()
        silent = false
        keep()
        if (first) at.shown = Shown.Guide else ask()
    }
    fun toGuide() {
        at.thinking.pause()
        at.sounds.stop()
        silent = false
        at.shown = Shown.Guide
    }
    fun answer(choice: UInt) {
        if (!trainer.answer(choice, at.thinking.ms.toDouble())) {
            if (card.solution == null) mute()
            return
        }
        keep()
        if (card.wrong != null) sound(trainer::playBoth) else if (card.resounds) sound(trainer::play)
        at.answered()
    }
    at.Follow(
        showMs = { card.showMs },
        next = { trainer.next(Math.random()).also { if (it) card = trainer.card() } },
        resume = ::ask,
    )
    LaunchedEffect(Unit) { opening?.let { start(it.level) } }
    BackHandler(at.shown != Shown.Levels) { at.toLevels() }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val pass = card.pass
            when {
                at.shown == Shown.Levels -> {
                    Heading("‹ Thực hành", "Luyện tai", onBack)
                    Levels(trainer.levels(state.stored()), trainer.current().toInt()) { start(it.toUInt()) }
                }
                at.shown == Shown.Guide && !silent -> {
                    Heading("‹ Các cấp", card.title, at::toLevels)
                    GuidePage(remember(card.level) { trainer.guide() }, { sound(trainer::playGuide) }, ::ask)
                }
                pass != null && !silent -> Passed(
                    pass,
                    remember(card) { trainer.after(state.stored()) },
                    onNext = { if (it.screen is Screen.Ear) start(it.level) else onStep(it) },
                    onAgain = { start(card.level) },
                    onLevels = at::toLevels,
                )
                else -> {
                    LevelBar(card.title, card.points, card.goal, at::toLevels, ::toGuide)
                    if (silent) {
                        NoSound(::ask)
                    } else {
                        Question(card, at.sounds.playing, ::again, ::answer) { right ->
                            sound(if (right) trainer::play else trainer::playWrong)
                        }
                    }
                }
            }
            if (!at.saved) ErrorLine("Không lưu được tiến độ trên máy này")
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
    Message(card.message, card.wrong != null)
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
