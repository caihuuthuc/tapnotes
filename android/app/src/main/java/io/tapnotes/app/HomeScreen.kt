package io.tapnotes.app

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.EarTrainer
import uniffi.tapnotes_ffi.Reader
import uniffi.tapnotes_ffi.TheoryTopic
import uniffi.tapnotes_ffi.TheoryTrainer
import uniffi.tapnotes_ffi.earPicture
import uniffi.tapnotes_ffi.topicPicture

/** The first page: what to practise. */
@Composable
fun HomeScreen(state: AppState, onRhythm: () -> Unit, onRead: () -> Unit, onTheory: () -> Unit, onEar: () -> Unit) {
    val bar = remember(state.lesson) { state.shelf.bars(state.lesson, 1u).firstOrNull() }
    val (card, summary) = remember { Reader(state.reading(), 0.0).use { it.card() to it.summary() } }
    val places = remember {
        TheoryTopic.entries.joinToString("\n") { topic ->
            TheoryTrainer(topic, state.theory(topic), 0.0).use { "${topic.title}: ${it.place()}" }
        }
    }
    val earPlace = remember { EarTrainer(state.ear(), 0.0).use { it.place() } }
    Column(
        Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            "TapNotes",
            Modifier.semantics { heading() },
            fontSize = 28.sp,
            fontWeight = FontWeight.Bold,
            color = Ink.text,
        )
        Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
            Row(
                Modifier.widthIn(max = 960.dp).heightIn(max = 360.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Card("Luyện nhịp", "Gõ theo bài bằng hai tay", "Tiếp: ${state.lesson}", onRhythm, Modifier.weight(1f)) {
                    bar?.let { MarkedBar(it) }
                }
                Card("Đọc nốt", "Nhìn khuông, gọi tên nốt", summary, onRead, Modifier.weight(1f)) {
                    Shapes(card.shapes, card.width, card.height, Modifier.fillMaxSize())
                }
                Card("Nhạc lý", "Quãng, gam và giọng", places, onTheory, Modifier.weight(1f)) {
                    TopicPicture(TheoryTopic.INTERVALS)
                }
                Card("Luyện tai", "Nghe hai nốt, đoán quãng", "Đang ở $earPlace", onEar, Modifier.weight(1f)) {
                    Picture(remember { earPicture() }, Modifier.size(64.dp))
                }
            }
        }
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
    next: String,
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
            Modifier.fillMaxSize().padding(16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically),
        ) {
            Box(
                Modifier.weight(1f, fill = false).height(120.dp).fillMaxWidth(),
                contentAlignment = Alignment.Center,
            ) { picture() }
            Text(title, fontSize = 24.sp, fontWeight = FontWeight.Bold)
            Text(about, fontSize = 16.sp, textAlign = TextAlign.Center)
            // A line for each thing to go on with.
            for (line in next.lines()) {
                Text(line, fontSize = 14.sp, color = Ink.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}
