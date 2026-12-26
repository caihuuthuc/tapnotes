package io.tapnotes.app

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.GuitarTopic
import uniffi.tapnotes_ffi.Instrument
import uniffi.tapnotes_ffi.Reader
import uniffi.tapnotes_ffi.Step
import uniffi.tapnotes_ffi.TheoryTopic
import uniffi.tapnotes_ffi.earPicture
import uniffi.tapnotes_ffi.guitarPicture
import uniffi.tapnotes_ffi.instrumentName
import uniffi.tapnotes_ffi.nextGuitarStep
import uniffi.tapnotes_ffi.nextStep
import uniffi.tapnotes_ffi.sheetPicture
import uniffi.tapnotes_ffi.strummingPicture
import uniffi.tapnotes_ffi.topicPicture

/** The first page: the next step on the Path, and what else to do: two groups for the piano, the exercises for the guitar. */
@Composable
fun HomeScreen(
    state: AppState,
    onStep: (Step) -> Unit,
    onPractice: () -> Unit,
    onTheory: () -> Unit,
    onGuitar: (GuitarTopic) -> Unit,
    onStrumming: () -> Unit,
) {
    val guitar = state.instrument == Instrument.GUITAR
    val next = remember(guitar) { if (guitar) nextGuitarStep(state.guitarStored()) else nextStep(state.stored()) }
    Column(
        Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(
            Modifier.widthIn(max = 960.dp).fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            // Large text needs its room for the next step.
            if (LocalDensity.current.fontScale < 1.5f) {
                Text(
                    "TapNotes",
                    Modifier.semantics { heading() },
                    fontSize = 28.sp,
                    fontWeight = FontWeight.Bold,
                    color = Ink.text,
                )
            }
            for (each in Instrument.entries) {
                FilterChip(state.instrument == each, { state.choose(each) }, { Text(instrumentName(each)) })
            }
            if (next != null) {
                Button({ onStep(next) }, Modifier.weight(1f).heightIn(min = 48.dp)) {
                    Text("Học tiếp", fontSize = 19.sp, fontWeight = FontWeight.Bold)
                    Box(Modifier.padding(horizontal = 12.dp).width(1.dp).height(20.dp).background(Ink.bg))
                    Text(
                        next.text,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            } else {
                Text(
                    "✓ Bạn đã qua hết lộ trình. Luyện lại phần nào cũng được.",
                    Modifier.weight(1f),
                    fontSize = 16.sp,
                    fontWeight = FontWeight.SemiBold,
                    textAlign = TextAlign.End,
                    color = Ink.good,
                )
            }
        }
        if (guitar) Cards(960.dp, Modifier.weight(1f)) { size ->
            for (each in GuitarTopic.entries) {
                Card(each.title, each.about, null, { onGuitar(each) }, size) {
                    Picture(remember { guitarPicture(each) }, Modifier.fillMaxSize())
                }
            }
            Card("Quạt dây", "Gõ kiểu quạt lên xuống", null, onStrumming, size) {
                Picture(remember { strummingPicture() }, Modifier.fillMaxSize())
            }
        } else Cards(960.dp, Modifier.weight(1f)) { size ->
            Card("Thực hành", "Nhịp, đọc nốt, thị tấu, luyện tai", null, onPractice, size) { LessonPicture(state) }
            Card("Nhạc lý", "Quãng, gam, hợp âm", null, onTheory, size) {
                TopicPicture(TheoryTopic.INTERVALS)
            }
        }
    }
}

/** The exercises for the eye, the hands and the ear. */
@Composable
fun PracticeScreen(
    state: AppState,
    onRhythm: () -> Unit,
    onRead: () -> Unit,
    onSight: () -> Unit,
    onEar: () -> Unit,
    onHome: () -> Unit,
) {
    val card = remember { Reader(state.reading(), 0.0).use { it.card() } }
    Column(
        Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Heading("‹ Trang chủ", "Thực hành", onHome)
        Cards(960.dp, Modifier.weight(1f)) { size ->
            Card("Luyện nhịp", "Gõ theo bài bằng hai tay", null, onRhythm, size) { LessonPicture(state) }
            Card("Đọc nốt", "Nhìn khuông, gọi tên nốt", null, onRead, size) {
                Shapes(card.shapes, card.width, card.height, Modifier.fillMaxSize())
            }
            Card("Thị tấu", "Đọc bài hát trên hai khuông", null, onSight, size) {
                val picture = remember { sheetPicture() }
                Shapes(picture.shapes, picture.width, picture.height, Modifier.fillMaxSize())
            }
            Card("Luyện tai", "Nghe quãng và hợp âm", null, onEar, size) {
                Picture(remember { earPicture() }, Modifier.size(64.dp))
            }
        }
    }
}

/** The first bar of the lesson chosen, right hand. */
@Composable
private fun LessonPicture(state: AppState) {
    val bar = remember(state.lesson) { state.shelf.bars(state.lesson, 1u).firstOrNull() }
    bar?.let { MarkedBar(it) }
}

val CardGap = 12.dp

/**
 * A row of cards in the middle, each with the modifier it is given. Large text makes a card as high as it needs,
 * and then the row scrolls.
 */
@Composable
fun Cards(maxWidth: Dp, modifier: Modifier, cards: @Composable RowScope.(Modifier) -> Unit) {
    BoxWithConstraints(modifier, contentAlignment = Alignment.Center) {
        val height = minOf(maxHeight, 360.dp)
        Row(
            Modifier.widthIn(max = maxWidth).verticalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(CardGap),
        ) { cards(Modifier.weight(1f).heightIn(min = height).height(IntrinsicSize.Min)) }
    }
}

@Composable
fun TopicPicture(topic: TheoryTopic) {
    val drawing = remember(topic) { topicPicture(topic) }
    Shapes(drawing.shapes, drawing.width, drawing.height, Modifier.fillMaxSize())
}

@Composable
fun Card(
    title: String,
    about: String,
    place: String?,
    onClick: () -> Unit,
    modifier: Modifier,
    picture: @Composable () -> Unit,
) {
    Surface(
        onClick,
        modifier.semantics { role = Role.Button },
        shape = RoundedCornerShape(20.dp),
        color = Ink.bg,
        contentColor = Ink.text,
        border = BorderStroke(2.dp, Ink.blue),
    ) {
        Column(
            Modifier.fillMaxSize().padding(horizontal = 8.dp, vertical = 16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically),
        ) {
            Box(
                Modifier.weight(1f, fill = false).heightIn(min = 48.dp, max = 120.dp).fillMaxSize(),
                contentAlignment = Alignment.Center,
            ) { picture() }
            Text(title, fontSize = 24.sp, lineHeight = 28.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
            Text(about, fontSize = 16.sp, lineHeight = 20.sp, textAlign = TextAlign.Center)
            place?.let {
                Text(it, fontSize = 14.sp, lineHeight = 18.sp, color = Ink.muted, textAlign = TextAlign.Center)
            }
        }
    }
}
