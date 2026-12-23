package io.tapnotes.app

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.tapnotes_ffi.Drawing
import uniffi.tapnotes_ffi.Guide
import uniffi.tapnotes_ffi.IntervalCard
import uniffi.tapnotes_ffi.IntervalTrainer
import uniffi.tapnotes_ffi.Keyboard

/** `Guide` is the page that explains the level. */
private enum class Theory { Topics, Levels, Guide, Question }

/** Music theory: a list of topics, then the levels of one. So far intervals only. */
@Composable
fun TheoryScreen(
    state: AppState,
    trainer: IntervalTrainer = remember { IntervalTrainer(state.intervals(), Math.random()) },
    onHome: () -> Unit,
) {
    DisposableEffect(Unit) { onDispose { trainer.stop(); trainer.close() } }
    var shown by rememberSaveable { mutableStateOf(Theory.Topics) }
    var card by remember { mutableStateOf(trainer.card()) }
    var askedAt by remember { mutableLongStateOf(SystemClock.uptimeMillis()) }
    // How long the question had been on screen when the page covered it.
    var spent by remember { mutableLongStateOf(0L) }
    var answers by remember { mutableIntStateOf(0) }
    var saved by remember { mutableStateOf(true) }
    val scope = rememberCoroutineScope()
    val sounds = remember { Sounds(scope, trainer::stop) }
    fun keep() {
        saved = state.saveIntervals(trainer.stored())
        card = trainer.card()
    }
    fun ask() {
        sounds.stop()
        askedAt = SystemClock.uptimeMillis() - spent
        shown = Theory.Question
    }
    fun start(level: UInt) {
        val first = trainer.start(level, Math.random())
        spent = 0
        keep()
        if (first) shown = Theory.Guide else ask()
    }
    fun toLevels() {
        sounds.stop()
        shown = Theory.Levels
    }
    // After each answer: let the notes sound, then go on if it was right.
    LaunchedEffect(answers) {
        if (answers == 0) return@LaunchedEffect
        delay(card.showMs.toLong())
        if (trainer.next(Math.random())) {
            card = trainer.card()
            askedAt = SystemClock.uptimeMillis()
            spent = 0
        }
    }
    BackHandler(shown == Theory.Levels) { shown = Theory.Topics }
    BackHandler(shown == Theory.Guide || shown == Theory.Question) { toLevels() }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val pass = card.pass
            when {
                shown == Theory.Topics -> {
                    Heading("‹ Trang chủ", "Nhạc lý", onHome)
                    Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                        Card(
                            "Quãng",
                            "Hai nốt cách nhau bao xa",
                            "Đang ở ${trainer.place()}",
                            { shown = Theory.Levels },
                            Modifier.widthIn(max = 360.dp).heightIn(max = 360.dp),
                        ) { IntervalPicture() }
                    }
                }
                shown == Theory.Levels -> {
                    Heading("‹ Nhạc lý", "Quãng") { shown = Theory.Topics }
                    Levels(trainer.levels(), trainer.current().toInt()) { start(it.toUInt()) }
                }
                shown == Theory.Guide -> {
                    Heading("‹ Các cấp", card.title, ::toLevels)
                    GuidePage(remember(card.level) { trainer.guide() }, { sounds.play(trainer::playGuide) }, ::ask)
                }
                pass != null -> Passed(
                    pass,
                    onNext = { start(card.level + 1u) },
                    onAgain = { start(card.level) },
                    onLevels = ::toLevels,
                )
                else -> {
                    LevelBar(card.title, card.points, card.goal, ::toLevels) {
                        spent = SystemClock.uptimeMillis() - askedAt
                        shown = Theory.Guide
                    }
                    Question(card) { choice ->
                        val ms = (SystemClock.uptimeMillis() - askedAt).toDouble()
                        // It plays the notes, for as long as they are shown.
                        val taken = sounds.play({ if (trainer.answer(choice, ms)) card.showMs else null })
                        if (taken != null) {
                            keep()
                            answers++
                        }
                    }
                }
            }
            if (!saved) Text("Không lưu được tiến độ trên máy này", color = Ink.error)
        }
    }
}

/** The top row of a question: the way back, how far the level is, and its page again. */
@Composable
fun LevelBar(title: String, points: UInt, goal: UInt, onLevels: () -> Unit, onGuide: () -> Unit) {
    Row(
        Modifier.widthIn(max = 720.dp).fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        OutlinedButton(onLevels) { Text("‹ Các cấp") }
        Climb(title, points, goal)
        OutlinedButton(
            onGuide,
            Modifier.size(48.dp).semantics { contentDescription = "Xem lại giải thích" },
            contentPadding = PaddingValues(0.dp),
        ) { Text("?", fontSize = 18.sp) }
    }
}

@Composable
private fun ColumnScope.Question(card: IntervalCard, onAnswer: (UInt) -> Unit) {
    // The keyboard has its place kept, so that the staff does not move when it comes.
    Row(Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Spacer(Modifier.weight(1f))
        Picture(card.staff, Modifier.weight(1.3f).fillMaxHeight())
        Box(Modifier.weight(1f)) { card.keyboard?.let { Piano(it, Modifier.height(100.dp)) } }
    }
    Text(
        card.message,
        Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        fontSize = 20.sp,
        fontWeight = FontWeight.SemiBold,
        color = if (card.wrong != null) Ink.error else Ink.text,
    )
    Answers(card.options, card.solution, card.wrong, if (card.counting) 24.sp else 18.sp, onAnswer)
}

/** One button for each answer, in two rows of smaller ones if there are many. */
@Composable
fun Answers(options: List<String>, solution: UInt?, wrong: UInt?, size: TextUnit, onAnswer: (UInt) -> Unit) {
    val many = options.size > 8
    Column(Modifier.widthIn(max = 720.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        options.withIndex().chunked(if (many) (options.size + 1) / 2 else options.size).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for ((i, name) in row) {
                    OutlinedButton(
                        { onAnswer(i.toUInt()) },
                        Modifier.weight(1f).height(if (many) 52.dp else 72.dp),
                        shape = RoundedCornerShape(24.dp),
                        colors = when (i.toUInt()) {
                            solution -> filled(Ink.good)
                            wrong -> filled(Ink.danger)
                            else -> plain()
                        },
                        contentPadding = PaddingValues(0.dp),
                    ) {
                        Text(
                            name,
                            fontSize = if (many) 15.sp else size,
                            fontWeight = FontWeight.SemiBold,
                            textAlign = TextAlign.Center,
                            maxLines = if (many) 2 else 1,
                        )
                    }
                }
            }
        }
    }
}

/** Explains the level: a picture, a few sentences, and what it sounds like. */
@Composable
fun ColumnScope.GuidePage(guide: Guide, onPlay: () -> Unit, onStart: () -> Unit) {
    Row(
        Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(24.dp),
    ) {
        Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Picture(guide.staff, Modifier.weight(1.2f).fillMaxWidth())
            Piano(guide.keyboard, Modifier.weight(1f))
        }
        Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                Text(
                    guide.text,
                    Modifier.verticalScroll(rememberScrollState()),
                    fontSize = 17.sp,
                    lineHeight = 25.sp,
                    color = Ink.text,
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                OutlinedButton(onPlay, Modifier.weight(1f).height(48.dp)) { Text("Nghe thử") }
                Button(onStart, Modifier.weight(1f).height(48.dp)) { Text("Bắt đầu") }
            }
        }
    }
}

/** The piano with two keys marked. Only to look at. */
@Composable
private fun Piano(keyboard: Keyboard, modifier: Modifier) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally) {
        Text(keyboard.caption, fontSize = 14.sp, color = Ink.muted)
        Picture(keyboard.drawing, Modifier.weight(1f).fillMaxWidth())
    }
}

@Composable
fun Picture(drawing: Drawing, modifier: Modifier, color: Color = Ink.text) {
    Shapes(drawing.shapes, drawing.width, drawing.height, modifier, color)
}
