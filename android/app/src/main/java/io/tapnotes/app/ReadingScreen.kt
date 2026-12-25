package io.tapnotes.app

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.tapnotes_ffi.Level
import uniffi.tapnotes_ffi.Pass
import uniffi.tapnotes_ffi.Reader
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Step

/** `Guide` is the page that explains the level. */
private enum class Reading { Levels, Guide, Question }

/** Reading notes: pick a level, or begin with `opening`, then name one note on a staff after another. */
@Composable
fun ReadingScreen(
    state: AppState,
    reader: Reader = remember { Reader(state.reading(), Math.random()) },
    opening: Step? = null,
    onStep: (Step) -> Unit = {},
    onBack: () -> Unit,
) {
    DisposableEffect(Unit) { onDispose { reader.stop(); reader.close() } }
    var shown by rememberSaveable { mutableStateOf(Reading.Levels) }
    var card by remember { mutableStateOf(reader.card()) }
    var askedAt by remember { mutableLongStateOf(SystemClock.uptimeMillis()) }
    // How long the note had been on screen when the page covered it.
    var spent by remember { mutableLongStateOf(0L) }
    var answers by remember { mutableIntStateOf(0) }
    var saved by remember { mutableStateOf(true) }
    val scope = rememberCoroutineScope()
    val sounds = remember { Sounds(scope, reader::stop) }
    fun keep() {
        saved = state.saveReading(reader.stored())
        card = reader.card()
    }
    fun ask() {
        sounds.stop()
        askedAt = SystemClock.uptimeMillis() - spent
        shown = Reading.Question
    }
    fun start(level: UInt) {
        val first = reader.start(level, Math.random())
        spent = 0
        keep()
        if (first) shown = Reading.Guide else ask()
    }
    fun toLevels() {
        sounds.stop()
        shown = Reading.Levels
    }
    LaunchedEffect(Unit) { opening?.let { start(it.level) } }
    // After each answer: let the note sound, then go on if it was right.
    LaunchedEffect(answers) {
        if (answers == 0) return@LaunchedEffect
        delay(card.showMs.toLong())
        if (reader.next(Math.random())) {
            card = reader.card()
            askedAt = SystemClock.uptimeMillis()
            spent = 0
        }
    }
    BackHandler(shown != Reading.Levels) { toLevels() }
    Box(Modifier.fillMaxSize().background(Ink.bg).pointerInput(Unit) { detectTapGestures { } }) {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val pass = card.pass
            when {
                shown == Reading.Levels -> {
                    Heading("‹ Thực hành", "Đọc nốt", onBack)
                    Levels(reader.levels(state.stored()), reader.current().toInt()) { start(it.toUInt()) }
                }
                shown == Reading.Guide -> {
                    Heading("‹ Các cấp", card.title, ::toLevels)
                    GuidePage(remember(card.level) { reader.guide() }, { sounds.play(reader::playGuide) }, ::ask)
                }
                pass != null -> Passed(
                    pass,
                    remember(card) { reader.after(state.stored()) },
                    onNext = { if (it.screen is Screen.Reading) start(it.level) else onStep(it) },
                    onAgain = { start(card.level) },
                    onLevels = ::toLevels,
                )
                else -> {
                    LevelBar(card.title, card.points, card.goal, ::toLevels) {
                        spent = SystemClock.uptimeMillis() - askedAt
                        shown = Reading.Guide
                    }
                    Shapes(card.shapes, card.width, card.height, Modifier.weight(1f).fillMaxWidth())
                    Message(card.message, card.missed)
                    card.sign?.let { sign ->
                        Row(Modifier.widthIn(max = 412.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            for ((label, value) in listOf("♭ Giáng" to -1, "Thường" to 0, "♯ Thăng" to 1)) {
                                val on = sign == value
                                OutlinedButton(
                                    {
                                        reader.chooseSign(value)
                                        card = reader.card()
                                    },
                                    Modifier.weight(1f).heightIn(min = 48.dp).semantics { selected = on },
                                    colors = if (on) filled(Ink.blue) else plain(),
                                    contentPadding = PaddingValues(0.dp),
                                ) { Text(label, fontSize = 16.sp) }
                            }
                        }
                    }
                    Row(
                        // A share of the height, so that the staff keeps its place on low screens.
                        Modifier.widthIn(max = 720.dp).weight(if (card.sign == null) 0.7f else 0.75f, fill = false).heightIn(min = 48.dp, max = 96.dp),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        card.names.forEachIndexed { i, name ->
                            OutlinedButton(
                                {
                                    val ms = (SystemClock.uptimeMillis() - askedAt).toDouble()
                                    // It plays the note, for as long as it is shown.
                                    val taken = sounds.play({ if (reader.answer(i.toUInt(), ms)) card.showMs else null })
                                    if (taken != null) {
                                        keep()
                                        answers++
                                    }
                                },
                                Modifier.weight(1f).fillMaxHeight(),
                                shape = RoundedCornerShape(24.dp),
                                colors = when (i.toUInt()) {
                                    card.solution -> filled(Ink.good)
                                    card.wrong -> filled(Ink.danger)
                                    else -> plain()
                                },
                                contentPadding = PaddingValues(0.dp),
                            ) { Text(name, fontSize = 26.sp.atMost(32.dp), lineHeight = 1.2.em, fontWeight = FontWeight.SemiBold, maxLines = 1) }
                        }
                    }
                }
            }
            if (!saved) ErrorLine("Không lưu được tiến độ trên máy này")
        }
    }
}

@Composable
fun filled(color: Color) = ButtonDefaults.outlinedButtonColors(color, Color.White)

@Composable
fun plain() = ButtonDefaults.outlinedButtonColors(contentColor = Ink.text)

/** The question, or what was wrong with the answer. In large text it leaves the staff its room. */
@Composable
fun Message(text: String, wrong: Boolean) = Text(
    text,
    Modifier.semantics { liveRegion = LiveRegionMode.Polite },
    fontSize = 20.sp.atMost(28.dp),
    lineHeight = 1.2.em,
    fontWeight = FontWeight.SemiBold,
    color = if (wrong) Ink.error else Ink.text,
)

@Composable
fun RowScope.Climb(title: String, points: UInt, goal: UInt) {
    Text(title, Modifier.weight(1f), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
    // Large text needs its room, and the count says the same.
    if (LocalDensity.current.fontScale < 1.5f) {
        LinearProgressIndicator(
            { points.toFloat() / goal.toFloat() },
            Modifier.width(170.dp),
            color = Ink.blue,
            trackColor = Ink.bar,
            drawStopIndicator = {},
        )
    }
    Text("$points/$goal", color = Ink.muted, fontSize = 14.sp)
}

/** A page's back button and title. */
@Composable
fun Heading(back: String, title: String, onBack: () -> Unit) {
    Row(
        Modifier.widthIn(max = 720.dp).fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        OutlinedButton(onBack) { Text(back) }
        Text(title, Modifier.semantics { heading() }, fontSize = 20.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
fun ColumnScope.Levels(levels: List<Level>, current: Int, onPick: (Int) -> Unit) {
    BoxWithConstraints(Modifier.weight(1f, fill = false).heightIn(max = 400.dp).widthIn(max = 720.dp)) {
        // Two rows, so that ten levels are as high as eight.
        val columns = maxOf(4, (levels.size + 1) / 2)
        val rows = levels.withIndex().chunked(columns)
        // They fill the height. Large text makes them higher, and then the list scrolls.
        val height = (maxHeight - 10.dp * (rows.size - 1)) / rows.size
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            rows.forEach { row ->
                Row(Modifier.heightIn(min = height).height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    for ((i, level) in row) {
                        // Not due yet: faded by colour, so that it stays readable, and as easy to open.
                        val early = level.advice != null
                        Surface(
                            { onPick(i) },
                            Modifier.weight(1f).fillMaxHeight().semantics { role = Role.Button; selected = i == current },
                            shape = RoundedCornerShape(16.dp),
                            color = if (early) Ink.bar else Ink.bg,
                            contentColor = if (early) Ink.muted else Ink.text,
                            border = when {
                                i == current -> BorderStroke(2.dp, Ink.blue)
                                early -> null
                                else -> BorderStroke(1.dp, Ink.outline)
                            },
                        ) {
                            Column(Modifier.padding(horizontal = 12.dp, vertical = 6.dp)) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text("${i + 1}", Modifier.weight(1f), fontSize = 20.sp, lineHeight = 24.sp, fontWeight = FontWeight.Bold)
                                    // The advice takes the place of the state.
                                    if (early) level.points?.let { Text(it, fontSize = 13.sp, lineHeight = 17.sp) }
                                }
                                Text(level.title, fontSize = 15.sp, lineHeight = 20.sp, fontWeight = FontWeight.SemiBold)
                                Text(
                                    level.about,
                                    fontSize = 13.sp,
                                    lineHeight = 17.sp,
                                    color = Ink.muted,
                                    maxLines = if (early) 1 else 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Spacer(Modifier.weight(1f))
                                level.advice?.let {
                                    Text(it, fontSize = 12.sp, lineHeight = 15.sp, fontWeight = FontWeight.SemiBold)
                                } ?: Text(level.state, fontSize = 14.sp, lineHeight = 18.sp, color = Ink.muted)
                            }
                        }
                    }
                    // Cards of a short row stay as wide as the others.
                    repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
fun ColumnScope.Passed(pass: Pass, next: Step?, onNext: (Step) -> Unit, onAgain: () -> Unit, onLevels: () -> Unit) {
    Column(
        Modifier.weight(1f).verticalScroll(rememberScrollState()),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
    ) {
        Text(
            pass.title,
            Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            fontSize = 24.sp,
            fontWeight = FontWeight.SemiBold,
            color = Ink.good,
        )
        Text(pass.stars, fontSize = 48.sp)
        Text(pass.mean, fontSize = 18.sp)
        pass.hint?.let { Text(it, color = Ink.muted) }
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            // The name of a lesson may be long; it wraps, so that the other two keep their place.
            next?.let {
                Button({ onNext(it) }, Modifier.weight(1f, fill = false).widthIn(min = 200.dp)) {
                    Text(it.text, textAlign = TextAlign.Center)
                }
            }
            OutlinedButton(onAgain) { Text("Làm lại") }
            OutlinedButton(onLevels) { Text("Các cấp") }
        }
    }
}
