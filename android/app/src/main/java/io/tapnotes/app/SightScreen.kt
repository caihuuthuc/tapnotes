package io.tapnotes.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Piece

/** Sight-reading: pick a piece, then look through it and play it at one's own pace. */
@Composable
fun SightScreen(state: AppState, onBack: () -> Unit) {
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    // The list stays where it was while a piece is open.
    val scroll = rememberScrollState()
    Column(
        Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        when (val piece = open) {
            null -> {
                Heading("‹ Thực hành", "Thị tấu", onBack)
                Pieces(state, scroll) {
                    state.read(it)
                    open = it
                }
            }
            else -> {
                BackHandler { open = null }
                PieceBar(state, piece) { open = null }
                Sheet(state, piece)
            }
        }
    }
}

/** The Songs, then what the learner imported. */
@Composable
private fun ColumnScope.Pieces(state: AppState, scroll: ScrollState, onOpen: (String) -> Unit) {
    // The shelf is not observable, so this is bumped after it changes.
    var version by remember { mutableIntStateOf(0) }
    var error by remember { mutableStateOf<String?>(null) }
    val (songs, imported) = remember(version) { state.shelf.pieces().partition { it.song } }
    val import = rememberImport(state) {
        error = it
        version++
    }
    Column(Modifier.weight(1f).widthIn(max = 720.dp).fillMaxWidth().verticalScroll(scroll)) {
        Group("Bài hát", songs, state.piece, onOpen)
        if (imported.isNotEmpty()) Group("Bài đã thêm", imported, state.piece, onOpen)
        OutlinedButton(import, Modifier.padding(top = 8.dp)) { Text("Thêm bài") }
        error?.let { Text(it, color = Ink.error) }
    }
}

@Composable
private fun Group(title: String, pieces: List<Piece>, last: String?, onOpen: (String) -> Unit) {
    Text(
        title,
        Modifier.padding(start = 8.dp, top = 8.dp).semantics { heading() },
        fontSize = 14.sp,
        fontWeight = FontWeight.SemiBold,
        color = Ink.muted,
    )
    for (piece in pieces) {
        val recent = piece.name == last
        Row(
            Modifier
                .fillMaxWidth()
                .clickable(role = Role.Button) { onOpen(piece.name) }
                .heightIn(min = 48.dp)
                .padding(horizontal = 8.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Column(Modifier.weight(1f)) {
                Text(
                    piece.name,
                    fontSize = 18.sp,
                    fontWeight = if (recent) FontWeight.Bold else FontWeight.Normal,
                    color = if (recent) Ink.blue else Ink.text,
                )
                if (recent) Text("Đọc gần nhất", fontSize = 14.sp, lineHeight = 18.sp, color = Ink.muted)
            }
            Text(piece.about, color = Ink.muted)
        }
    }
}

/** The way back, the name of the piece, and what of it is shown. */
@Composable
private fun PieceBar(state: AppState, piece: String, onBack: () -> Unit) {
    @Composable
    fun Choices() {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for ((label, hand) in listOf("Trái" to 0, "Phải" to 1, "Hai tay" to null)) {
                FilterChip(state.pieceHand == hand, { state.readHand(hand) }, { Text(label) })
            }
            FilterChip(state.noteNames, { state.nameNotes(!state.noteNames) }, { Text("Tên nốt") })
        }
    }
    // Large text leaves no room for the choices beside the name.
    val large = LocalDensity.current.fontScale > 1.3f
    Row(
        Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        OutlinedButton(onBack) { Text("‹ Thị tấu") }
        Text(
            piece,
            Modifier.weight(1f).semantics { heading() },
            fontSize = 20.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (!large) Choices()
    }
    if (large) Choices()
}

/** The whole piece, line by line, to scroll through. */
@Composable
private fun ColumnScope.Sheet(state: AppState, piece: String) {
    BoxWithConstraints(Modifier.weight(1f).fillMaxWidth()) {
        val systems = remember(piece, state.pieceHand, state.noteNames, maxWidth) {
            state.shelf.sheet(piece, state.pieceHand?.toUInt(), state.noteNames, maxWidth.value.toDouble())
        }
        Column(Modifier.verticalScroll(rememberScrollState())) {
            for (system in systems) {
                val (first, last) = system.bars.first().bar + 1u to system.bars.last().bar + 1u
                val drawing = system.drawing
                Shapes(
                    drawing.shapes,
                    drawing.width,
                    drawing.height,
                    Modifier
                        .fillMaxWidth()
                        .aspectRatio((drawing.width / drawing.height).toFloat())
                        .semantics {
                            contentDescription = if (first == last) "Ô nhịp $first" else "Ô nhịp $first đến $last"
                        },
                )
            }
        }
    }
}
