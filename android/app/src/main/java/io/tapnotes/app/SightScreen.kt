package io.tapnotes.app

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.tapnotes_ffi.Piece
import uniffi.tapnotes_ffi.StaffSystem
import uniffi.tapnotes_ffi.stepBpm
import uniffi.tapnotes_ffi.strongCount
import uniffi.tapnotes_ffi.tempoLabel

/** Beside the sheet while a piece runs: the stop button and the count-in. */
private val SIDE = 64.dp

/** Sight-reading: pick a piece, look through it, then play it at one's own pace or along with the clicks. */
@Composable
fun SightScreen(state: AppState, run: Runner, onBack: () -> Unit) {
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    // The list stays where it was while a piece is open.
    val scroll = rememberScrollState()
    DisposableEffect(run) { onDispose { run.stop() } }
    Column(
        Modifier.fillMaxSize().background(Ink.bg).safeDrawingPadding().padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        when (val piece = remember(open) { state.shelf.pieces().find { it.name == open } }) {
            null -> {
                Heading("‹ Thực hành", "Thị tấu", onBack)
                Pieces(state, scroll) {
                    state.openPiece(it)
                    open = it
                }
            }
            else -> OpenPiece(state, run, piece) { open = null }
        }
    }
}

/** A piece, stopped or running. */
@Composable
private fun ColumnScope.OpenPiece(state: AppState, run: Runner, piece: Piece, onBack: () -> Unit) {
    // Not stored: a piece opens at its own.
    var bpm by rememberSaveable { mutableIntStateOf(piece.tempo.toInt()) }
    // The sheet is where it was once the piece has stopped.
    val scroll = rememberScrollState()
    if (run.running) {
        BackHandler(onBack = run::stop)
        ReadThrough(state, run, piece)
    } else {
        BackHandler(onBack = onBack)
        PieceBar(piece.name, onBack, onListen = { run.readThrough(piece.name, bpm, notes = true) }) {
            run.readThrough(piece.name, bpm, notes = false)
        }
        BoxWithConstraints(Modifier.weight(1f).fillMaxWidth()) {
            val systems = systems(state, piece, maxWidth)
            Column(Modifier.verticalScroll(scroll)) {
                Choices(state, piece.meter, bpm) { bpm = it }
                for (system in systems) Line(system, Modifier.fillMaxWidth())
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
        error?.let { ErrorLine(it) }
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

/** The way back, the name of the piece, and what starts it. */
@Composable
private fun PieceBar(piece: String, onBack: () -> Unit, onListen: () -> Unit, onRun: () -> Unit) {
    Row(
        Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        OutlinedButton(onBack) { Text("‹ Thị tấu") }
        Text(
            piece,
            Modifier.weight(1f).padding(horizontal = 8.dp).semantics { heading() },
            fontSize = 20.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        OutlinedButton(onListen) { Text("Nghe mẫu") }
        Button(onRun) { Text("Chạy") }
    }
}

/** What of the piece is shown, and how fast it runs. They scroll away with the sheet, to leave it room. */
@Composable
private fun Choices(state: AppState, meter: UByte, bpm: Int, onBpm: (Int) -> Unit) {
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        HandChips(state.pieceHand, state::showHand)
        FilterChip(state.noteNames, { state.nameNotes(!state.noteNames) }, { Text("Tên nốt") })
        Tempo(meter, bpm, onBpm)
    }
}

/** The BPM between the buttons that change it. */
@Composable
fun Tempo(meter: UByte, bpm: Int, onBpm: (Int) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        StepButton(up = false) { onBpm(stepBpm(bpm.toUInt(), false).toInt()) }
        val spoken = "${tempoLabel(meter)}: $bpm"
        Row(
            Modifier.clearAndSetSemantics { contentDescription = spoken },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BeatNote(meter)
            Text(" = $bpm")
        }
        StepButton(up = true) { onBpm(stepBpm(bpm.toUInt(), true).toInt()) }
    }
}

/** The lines of music on a screen `width` wide. */
@Composable
private fun systems(state: AppState, piece: Piece, width: Dp): List<StaffSystem> =
    remember(piece, state.pieceHand, state.noteNames, width) {
        state.shelf.sheet(piece.name, state.pieceHand?.toUInt(), state.noteNames, width.value.toDouble())
    }

/** One line of music, with the bar `due` marked from top to bottom. */
@Composable
private fun Line(system: StaffSystem, modifier: Modifier, due: Int? = null) {
    val (first, last) = system.bars.first().bar + 1u to system.bars.last().bar + 1u
    val drawing = system.drawing
    val mark = system.bars.find { it.bar.toInt() == due }
    Shapes(
        drawing.shapes,
        drawing.width,
        drawing.height,
        modifier
            .aspectRatio((drawing.width / drawing.height).toFloat())
            .drawBehind {
                mark?.let {
                    val k = size.width / drawing.width.toFloat()
                    drawRect(Ink.left, Offset(it.x.toFloat() * k, 0f), Size(it.width.toFloat() * k, size.height))
                }
            }
            .semantics {
                contentDescription = if (first == last) "Ô nhịp $first" else "Ô nhịp $first đến $last"
            },
    )
}

/**
 * The read-through of a piece. It has the lines it had while stopped, but small enough for any two of them to fit: the
 * one with the bar that is due stands on top, so the bar after it is always in view.
 */
@Composable
private fun ColumnScope.ReadThrough(state: AppState, run: Runner, piece: Piece) {
    val view = LocalView.current
    DisposableEffect(view) {
        view.keepScreenOn = true
        onDispose { view.keepScreenOn = false }
    }
    val bar = run.bar ?: 0
    BoxWithConstraints(Modifier.weight(1f).fillMaxWidth()) {
        val systems = systems(state, piece, maxWidth)
        fun height(lines: List<StaffSystem>) = lines.sumOf { it.drawing.height / it.drawing.width }.toFloat()
        val width = minOf(maxWidth - SIDE, maxHeight / systems.windowed(minOf(2, systems.size)).maxOf(::height))
        val line = systems.indexOfFirst { system -> system.bars.any { it.bar.toInt() == bar } }
        val top = with(LocalDensity.current) { (width * height(systems.take(line))).roundToPx() }
        val scroll = rememberScrollState()
        // Also when the window changes its size.
        LaunchedEffect(top) { scroll.animateScrollTo(top, tween(500)) }
        Row(Modifier.fillMaxSize()) {
            Column(Modifier.width(SIDE), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(
                    run::stop,
                    Modifier.size(56.dp).semantics { contentDescription = "Dừng" },
                    contentPadding = PaddingValues(0.dp),
                ) { Text("■", Modifier.clearAndSetSemantics { }, fontSize = with(LocalDensity.current) { 28.dp.toSp() }) }
                run.count?.let {
                    val strong = strongCount(piece.meter, it.toUInt())
                    Text(
                        "$it",
                        Modifier.width(56.dp),
                        // As wide as the column, however large the text is set.
                        fontSize = with(LocalDensity.current) { 56.dp.toSp() },
                        fontWeight = if (strong) FontWeight.Black else FontWeight.Normal,
                        color = if (strong) Ink.text else Ink.muted,
                        textAlign = TextAlign.Center,
                    )
                }
            }
            Box(
                Modifier.weight(1f).fillMaxHeight().semantics {
                    liveRegion = LiveRegionMode.Polite
                    contentDescription = "Đang ở ô nhịp ${bar + 1}"
                },
                contentAlignment = Alignment.TopCenter,
            ) {
                Column(Modifier.verticalScroll(scroll, enabled = false)) {
                    for (system in systems) Line(system, Modifier.width(width), bar)
                }
            }
        }
    }
}
