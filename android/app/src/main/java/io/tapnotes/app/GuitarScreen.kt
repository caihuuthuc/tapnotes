package io.tapnotes.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Drawing
import uniffi.tapnotes_ffi.Fret
import uniffi.tapnotes_ffi.GuitarCard
import uniffi.tapnotes_ffi.GuitarTopic
import uniffi.tapnotes_ffi.GuitarTrainer
import uniffi.tapnotes_ffi.Screen
import uniffi.tapnotes_ffi.Shape
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.placeName

val GuitarTopic.title: String
    get() = when (this) {
        GuitarTopic.PLACES -> "Nốt trên cần đàn"
        GuitarTopic.CHORD_SHAPES -> "Thế bấm"
    }

val GuitarTopic.about: String
    get() = when (this) {
        GuitarTopic.PLACES -> "Đọc nốt và tìm chỗ bấm"
        GuitarTopic.CHORD_SHAPES -> "Hình thế bấm và tên hợp âm"
    }

/** An exercise of the guitar with levels: pick one, or begin with `opening`, then one question after another. */
@Composable
fun GuitarScreen(
    state: AppState,
    topic: GuitarTopic,
    trainer: GuitarTrainer = remember(topic) { GuitarTrainer(topic, state.guitar(topic), Math.random()) },
    opening: Step? = null,
    onStep: (Step) -> Unit = {},
    onBack: () -> Unit,
) {
    DisposableEffect(trainer) { onDispose { trainer.stop(); trainer.close() } }
    var card by remember { mutableStateOf(trainer.card()) }
    val shown = rememberSaveable { mutableStateOf(Shown.Levels) }
    val scope = rememberCoroutineScope()
    val at = remember { LevelState(Sounds(scope, trainer::stop), shown) }
    fun keep() {
        at.saved = state.saveGuitar(topic, trainer.stored())
        card = trainer.card()
    }
    fun ask() {
        at.sounds.stop()
        at.thinking.start()
        at.shown = Shown.Question
    }
    fun start(level: UInt) {
        val first = trainer.start(level, Math.random())
        at.thinking.reset()
        keep()
        if (first) at.shown = Shown.Guide else ask()
    }
    /** `give` hands the answer over; it plays the notes, for as long as they are shown. */
    fun answer(give: (Double) -> Boolean) {
        val ms = at.thinking.ms.toDouble()
        val taken = at.sounds.play({ if (give(ms)) trainer.card().showMs else null })
        if (taken != null) {
            keep()
            at.answered()
        }
    }
    LaunchedEffect(Unit) { opening?.let { start(it.level) } }
    at.Follow(
        showMs = { card.showMs },
        next = { trainer.next(Math.random()).also { if (it) card = trainer.card() } },
        resume = { at.thinking.start() },
    )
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
                    Heading("‹ Trang chủ", topic.title, onBack)
                    Levels(trainer.levels(state.guitarStored()), trainer.current().toInt()) { start(it.toUInt()) }
                }
                at.shown == Shown.Guide -> {
                    val guide = remember(card.level) { trainer.guide() }
                    Heading("‹ Các cấp", card.title, at::toLevels)
                    GuidePage(guide.text, { at.sounds.play(trainer::playGuide) }, ::ask) { Pictures(guide.drawings, it) }
                }
                pass != null -> Passed(
                    pass,
                    remember(card) { trainer.after(state.guitarStored()) },
                    onNext = { if (it.screen == Screen.Guitar(topic)) start(it.level) else onStep(it) },
                    onAgain = { start(card.level) },
                    onLevels = at::toLevels,
                )
                else -> {
                    LevelBar(card.title, card.points, card.goal, at::toLevels) {
                        at.thinking.pause()
                        at.shown = Shown.Guide
                    }
                    Question(
                        card,
                        onAnswer = { choice -> answer { trainer.answer(choice, it) } },
                        onPlace = { place -> answer { trainer.answerAt(place, it) } },
                    )
                }
            }
            if (!at.saved) ErrorLine("Không lưu được tiến độ trên máy này")
        }
    }
}

/** The drawings of an explanation page: those that stand upright side by side, others one under the other. */
@Composable
private fun Pictures(drawings: List<Drawing>, modifier: Modifier) {
    if (drawings.all { it.height > it.width }) {
        Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            for (row in drawings.chunked(2)) {
                Row(Modifier.weight(1f).fillMaxWidth()) {
                    for (each in row) Picture(each, Modifier.weight(1f).fillMaxHeight())
                }
            }
        }
    } else {
        Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            for (each in drawings) Picture(each, Modifier.weight(1f).fillMaxWidth())
        }
    }
}

@Composable
private fun ColumnScope.Question(card: GuitarCard, onAnswer: (UInt) -> Unit, onPlace: (Fret) -> Unit) {
    val space = Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth()
    val (staff, neck) = card.staff to card.neck
    when {
        card.diagrams.isNotEmpty() -> Diagrams(card, space, onAnswer)
        // A chord diagram stands alone.
        neck != null && neck.height > neck.width -> Picture(neck, space)
        else -> Row(space, verticalAlignment = Alignment.CenterVertically) {
            // Both have their place kept, so that neither moves when the other comes.
            Box(Modifier.weight(1f).fillMaxHeight()) { staff?.let { Picture(it, Modifier.fillMaxSize()) } }
            Box(Modifier.weight(2f).fillMaxHeight()) { neck?.let { Neck(it, onPlace.takeIf { card.finds }) } }
        }
    }
    Message(card.message, card.wrong != null)
    if (card.diagrams.isEmpty() && card.options.isNotEmpty()) {
        Answers(card.options, card.solution, card.wrong, if (card.options.size > 5) 17.sp else 20.sp, onAnswer)
    }
}

/** The chord diagrams to pick from. A screen reader tells how the strings of each are held. */
@Composable
private fun Diagrams(card: GuitarCard, modifier: Modifier, onAnswer: (UInt) -> Unit) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        card.diagrams.forEachIndexed { i, diagram ->
            val color = when (i.toUInt()) {
                card.solution -> Ink.good
                card.wrong -> Ink.danger
                else -> null
            }
            Surface(
                { onAnswer(i.toUInt()) },
                Modifier.weight(1f).fillMaxHeight().semantics {
                    role = Role.Button
                    contentDescription = card.options[i]
                },
                shape = RoundedCornerShape(16.dp),
                color = Ink.bg,
                contentColor = Ink.text,
                border = BorderStroke(if (color == null) 1.dp else 4.dp, color ?: Ink.outline),
            ) { Picture(diagram, Modifier.fillMaxSize().padding(8.dp)) }
        }
    }
}

/** The neck of the guitar; with `onPlace` each of its places can be pressed. */
@Composable
private fun Neck(drawing: Drawing, onPlace: ((Fret) -> Unit)?) {
    BoxWithConstraints(Modifier.fillMaxSize()) {
        Picture(drawing, Modifier.fillMaxSize())
        if (onPlace == null) return@BoxWithConstraints
        // As `Shapes` fits it.
        val unit = minOf(maxWidth / drawing.width.toFloat(), maxHeight / drawing.height.toFloat())
        val left = (maxWidth - unit * drawing.width.toFloat()) / 2
        val top = (maxHeight - unit * drawing.height.toFloat()) / 2
        for (place in drawing.shapes) {
            if (place !is Shape.Fret) continue
            Box(
                Modifier
                    .offset(left + unit * place.x.toFloat(), top + unit * place.y.toFloat())
                    .size(unit * place.w.toFloat(), unit * place.h.toFloat())
                    .clip(CircleShape)
                    .clickable(role = Role.Button) { onPlace(place.at) }
                    .semantics { contentDescription = placeName(place.at) }
            )
        }
    }
}
