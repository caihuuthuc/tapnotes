package io.tapnotes.app

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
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
import androidx.compose.runtime.key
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.tapnotes_ffi.Drawing
import uniffi.tapnotes_ffi.Guide
import uniffi.tapnotes_ffi.Keyboard
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.TheoryCard
import uniffi.tapnotes_ffi.TheoryTopic
import uniffi.tapnotes_ffi.TheoryTrainer

val TheoryTopic.title: String
    get() = when (this) {
        TheoryTopic.INTERVALS -> "Quãng"
        TheoryTopic.KEYS -> "Gam và giọng"
        TheoryTopic.CHORDS -> "Hợp âm"
    }

private val TheoryTopic.about: String
    get() = when (this) {
        TheoryTopic.INTERVALS -> "Hai nốt cách nhau bao xa"
        TheoryTopic.KEYS -> "Hoá biểu, trưởng và thứ"
        TheoryTopic.CHORDS -> "Ba nốt trở lên cùng vang"
    }

/** Music theory: a list of topics, then the levels of one, or the level of `opening` first. */
@Composable
fun TheoryScreen(
    state: AppState,
    load: (TheoryTopic) -> TheoryTrainer = { TheoryTrainer(it, state.theory(it), Math.random()) },
    opening: Step? = null,
    onStep: (Step) -> Unit = {},
    onHome: () -> Unit,
) {
    val trainers = remember { TheoryTopic.entries.associateWith(load) }
    DisposableEffect(Unit) { onDispose { trainers.values.forEach { it.stop(); it.close() } } }
    var topic by rememberSaveable { mutableStateOf((opening?.screen as? Screen.Theory)?.topic) }
    // The level the topic opens with, instead of its list.
    var level by remember { mutableStateOf(opening?.level) }
    fun open(to: TheoryTopic?, at: UInt? = null) {
        level = at
        topic = to
    }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            when (val open = topic) {
                null -> {
                    Heading("‹ Trang chủ", "Nhạc lý", onHome)
                    // Each at most 360 dp wide.
                    Cards(360.dp * trainers.size + CardGap * (trainers.size - 1), Modifier.weight(1f)) { size ->
                        for ((each, trainer) in trainers) {
                            Card(
                                each.title,
                                each.about,
                                "Đang ở ${trainer.place()}",
                                { open(each) },
                                size,
                            ) { TopicPicture(each) }
                        }
                    }
                }
                else -> key(open) {
                    Topic(
                        state,
                        open,
                        trainers.getValue(open),
                        level,
                        onStep = { step ->
                            val to = step.screen
                            if (to is Screen.Theory) open(to.topic, step.level) else onStep(step)
                        },
                    ) { open(null) }
                }
            }
        }
    }
}

/** `Guide` is the page that explains the level. */
private enum class Theory { Levels, Guide, Question }

/** The levels of a topic, and the questions of one. */
@Composable
private fun ColumnScope.Topic(
    state: AppState,
    topic: TheoryTopic,
    trainer: TheoryTrainer,
    opening: UInt?,
    onStep: (Step) -> Unit,
    onTopics: () -> Unit,
) {
    var shown by rememberSaveable { mutableStateOf(Theory.Levels) }
    var card by remember { mutableStateOf(trainer.card()) }
    var askedAt by remember { mutableLongStateOf(SystemClock.uptimeMillis()) }
    // How long the question had been on screen when the page covered it.
    var spent by remember { mutableLongStateOf(0L) }
    var answers by remember { mutableIntStateOf(0) }
    var saved by remember { mutableStateOf(true) }
    val scope = rememberCoroutineScope()
    val sounds = remember { Sounds(scope, trainer::stop) }
    fun keep() {
        saved = state.saveTheory(topic, trainer.stored())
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
    LaunchedEffect(Unit) { opening?.let(::start) }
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
    BackHandler { if (shown == Theory.Levels) onTopics() else toLevels() }
    val pass = card.pass
    when {
        shown == Theory.Levels -> {
            Heading("‹ Nhạc lý", topic.title, onTopics)
            Levels(trainer.levels(state.stored()), trainer.current().toInt()) { start(it.toUInt()) }
        }
        shown == Theory.Guide -> {
            Heading("‹ Các cấp", card.title, ::toLevels)
            GuidePage(remember(card.level) { trainer.guide() }, { sounds.play(trainer::playGuide) }, ::ask)
        }
        pass != null -> Passed(
            pass,
            remember(card) { trainer.after(state.stored()) },
            onNext = { if (it.screen == Screen.Theory(topic)) start(it.level) else onStep(it) },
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
    if (!saved) ErrorLine("Không lưu được tiến độ trên máy này")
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
private fun ColumnScope.Question(card: TheoryCard, onAnswer: (UInt) -> Unit) {
    if (card.wide) {
        Picture(card.staff, Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth())
    } else Row(Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        // The keyboard has its place kept, so that the staff does not move when it comes.
        Spacer(Modifier.weight(1f))
        Picture(card.staff, Modifier.weight(1.3f).fillMaxHeight())
        Box(Modifier.weight(1f)) { card.keyboard?.let { Piano(it, Modifier.height(100.dp)) } }
    }
    Message(card.message, card.wrong != null)
    val size = when {
        card.counting -> 24.sp
        // "Sol trưởng" has to fit, seven in a row.
        card.options.size > 5 -> 15.sp
        else -> 18.sp
    }
    Answers(card.options, card.solution, card.wrong, size, onAnswer, card.symbols)
}

/** One button for each answer, with its symbol underneath if it has one; in two rows of smaller ones if there are many. */
@Composable
fun Answers(
    options: List<String>,
    solution: UInt?,
    wrong: UInt?,
    size: TextUnit,
    onAnswer: (UInt) -> Unit,
    symbols: List<String> = emptyList(),
) {
    val many = options.size > 8
    Column(Modifier.widthIn(max = 720.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        options.withIndex().chunked(if (many) (options.size + 1) / 2 else options.size).forEach { row ->
            Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for ((i, name) in row) {
                    OutlinedButton(
                        { onAnswer(i.toUInt()) },
                        Modifier.weight(1f).fillMaxHeight().heightIn(min = if (many) 52.dp else 72.dp),
                        shape = RoundedCornerShape(24.dp),
                        colors = when (i.toUInt()) {
                            solution -> filled(Ink.good)
                            wrong -> filled(Ink.danger)
                            else -> plain()
                        },
                        contentPadding = PaddingValues(0.dp),
                    ) {
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(
                                name,
                                fontSize = (if (many) 15.sp else size).let { it.atMost(it.value.dp * 1.4f) },
                                lineHeight = 1.2.em,
                                fontWeight = FontWeight.SemiBold,
                                textAlign = TextAlign.Center,
                                maxLines = if (many) 2 else 1,
                            )
                            symbols.getOrNull(i)?.let { Text(it, fontSize = 15.sp.atMost(21.dp), lineHeight = 1.2.em) }
                        }
                    }
                }
            }
        }
    }
}

/** Explains the level: a picture, a few sentences, and what it sounds like. */
@Composable
fun ColumnScope.GuidePage(guide: Guide, onPlay: () -> Unit, onStart: () -> Unit) {
    GuidePage(guide.text, onPlay, onStart) {
        Column(it, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Picture(guide.staff, Modifier.weight(1.2f).fillMaxWidth())
            Piano(guide.keyboard, Modifier.weight(1f))
        }
    }
}

/** A page that explains something: `picture` on the left half, the text and the buttons on the right. */
@Composable
fun ColumnScope.GuidePage(
    text: String,
    onPlay: () -> Unit,
    onStart: () -> Unit,
    picture: @Composable (Modifier) -> Unit,
) {
    Row(
        Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(24.dp),
    ) {
        picture(Modifier.weight(1f).fillMaxHeight())
        Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                Text(
                    text,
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

/** The piano with keys marked. Only to look at. */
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
