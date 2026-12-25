package io.tapnotes.app

import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.tapnotes_ffi.FfiException
import uniffi.tapnotes_ffi.beatNote
import uniffi.tapnotes_ffi.geometry
import uniffi.tapnotes_ffi.latencyLabel
import uniffi.tapnotes_ffi.parseBpm
import uniffi.tapnotes_ffi.stepBpm
import uniffi.tapnotes_ffi.tempoLabel

private const val SAVE_FAILED = "Không lưu được bài trên máy này"
private const val MAX_FILE = 1 shl 20

/** The choice of a hand, 0 (left) or 1 (right), or `null` for both. */
@Composable
fun HandChips(chosen: Int?, onPick: (Int?) -> Unit) {
    for ((label, hand) in listOf("Trái" to 0, "Phải" to 1, "Hai tay" to null)) {
        FilterChip(chosen == hand, { onPick(hand) }, { Text(label) })
    }
}

/** One step of BPM up or down. */
@Composable
fun StepButton(up: Boolean, onClick: () -> Unit) {
    OutlinedButton(
        onClick,
        Modifier.size(48.dp).semantics { contentDescription = if (up) "Tăng nhịp độ" else "Giảm nhịp độ" },
        contentPadding = PaddingValues(0.dp),
    ) { Text(if (up) "+" else "−") }
}

/** The note BPM counts, where `beats` is the upper number of the meter. */
@Composable
fun BeatNote(beats: UByte) {
    val geometry = remember { geometry() }
    Shapes(remember(beats) { beatNote(beats) }, geometry.beatWidth, geometry.beatHeight, Modifier.size(15.dp, 26.dp))
}

/** The file's text; `null` when it cannot be read or is too big to be a lesson. */
private fun readText(context: Context, uri: Uri): String? = runCatching {
    context.contentResolver.openInputStream(uri)?.use { input ->
        val buffer = ByteArray(MAX_FILE + 1)
        var size = 0
        while (size < buffer.size) {
            val n = input.read(buffer, size, buffer.size - size)
            if (n < 0) break
            size += n
        }
        // Browsers drop a byte order mark when they read a file; so does this.
        if (size > MAX_FILE) null else buffer.decodeToString(0, size).removePrefix("\uFEFF")
    }
}.getOrNull()

/** Lets the learner pick a `.tapnotes` file and adds it; `onDone` gets what went wrong, or `null`. */
@Composable
fun rememberImport(state: AppState, onDone: (String?) -> Unit): () -> Unit {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            val text = withContext(Dispatchers.IO) { readText(context, uri) }
            onDone(
                try {
                    when {
                        text == null -> "Không đọc được file"
                        else -> {
                            state.shelf.import(text)
                            if (state.saveLessons()) null else SAVE_FAILED
                        }
                    }
                } catch (e: FfiException.BadFile) {
                    e.reason
                }
            )
        }
    }
    return { picker.launch(arrayOf("*/*")) }
}

/** The slide-out panel: tempo, hands, loop and lessons. */
@Composable
fun Drawer(
    open: Boolean,
    state: AppState,
    onClose: () -> Unit,
    onPicked: () -> Unit,
    onCalibrate: () -> Unit,
    onBack: () -> Unit,
) {
    AnimatedVisibility(open, enter = androidx.compose.animation.fadeIn(), exit = androidx.compose.animation.fadeOut()) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.5f))
                .pointerInput(Unit) { detectTapGestures { onClose() } }
        )
    }
    AnimatedVisibility(
        open,
        enter = slideInHorizontally { -it },
        exit = slideOutHorizontally { -it },
    ) {
        Panel(state, open, onPicked, onCalibrate, onBack)
    }
}

/** Side by side, on the next line when large text leaves no room. */
@Composable
private fun Choices(content: @Composable () -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    itemVerticalAlignment = Alignment.CenterVertically,
) { content() }

@Composable
private fun Panel(state: AppState, open: Boolean, onPicked: () -> Unit, onCalibrate: () -> Unit, onBack: () -> Unit) {
    val focus = LocalFocusManager.current
    var error by remember { mutableStateOf<String?>(null) }
    var doomed by remember { mutableStateOf<String?>(null) }
    // The shelf is not observable, so this is bumped after it changes.
    var version by remember { mutableIntStateOf(0) }
    val rows = remember(version, state.only) { state.shelf.rows(state.only?.toUInt(), state.stored()) }
    var typed by remember(state.bpm) { mutableStateOf(state.bpm.toString()) }
    val beats = remember(state.lesson) { state.shelf.meta(state.lesson).beats }
    fun commit() {
        parseBpm(typed)?.let { state.tempo(it.toInt()) }
        typed = state.bpm.toString()
    }
    // Closing the menu does not take the focus away first, so keep what was typed.
    val commitOnClose by rememberUpdatedState(::commit)
    DisposableEffect(Unit) { onDispose { commitOnClose() } }
    // Not only once it has slid away: a run may start before.
    LaunchedEffect(open) { if (!open) commit() }

    val import = rememberImport(state) {
        error = it
        version++
    }

    Column(
        Modifier
            .widthIn(max = 360.dp)
            .fillMaxWidth(0.9f)
            .fillMaxHeight()
            .background(Ink.bg)
            .pointerInput(Unit) { detectTapGestures { focus.clearFocus() } }
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        OutlinedButton(onBack, Modifier.fillMaxWidth()) { Text("‹ Thực hành") }
        Choices {
            Column {
                Text("BPM")
                Row(Modifier.clearAndSetSemantics { }, verticalAlignment = Alignment.CenterVertically) {
                    BeatNote(beats)
                    Text(" =")
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                StepButton(up = false) { commit(); state.tempo(stepBpm(state.bpm.toUInt(), false).toInt()) }
                OutlinedTextField(
                    typed,
                    { typed = it },
                    Modifier
                        // Three digits, also in large text.
                        .width(80.dp * LocalDensity.current.fontScale.coerceIn(1f, 1.4f))
                        .onFocusChanged { if (!it.isFocused) commit() }
                        .semantics { contentDescription = tempoLabel(beats) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number, imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { commit(); focus.clearFocus() }),
                )
                StepButton(up = true) { commit(); state.tempo(stepBpm(state.bpm.toUInt(), true).toInt()) }
            }
        }
        Choices {
            HandChips(state.only, state::practise)
        }
        Choices {
            FilterChip(state.looping, { state.loop(!state.looping) }, { Text("Lặp bài") })
            FilterChip(state.clicksOnly, { state.clicks(!state.clicksOnly) }, { Text("Chỉ có click") })
        }
        Text("Độ trễ: " + latencyLabel(state.manualMs))
        Choices {
            OutlinedButton(onCalibrate) { Text("Hiệu chỉnh tay") }
            OutlinedButton({ state.setLatency(null) }) { Text("Đặt lại") }
        }
        Text(remember(version) { state.shelf.passedLabel() }, color = Ink.muted)
        for (row in rows) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(
                    Modifier
                        .weight(1f)
                        .semantics { selected = row.name == state.lesson }
                        .clickable(role = Role.Button) {
                            // Else what was typed would replace this lesson's tempo on close.
                            typed = ""
                            state.pick(row.name)
                            onPicked()
                        }
                        .padding(vertical = 12.dp),
                ) {
                    Text(
                        row.name,
                        fontWeight = if (row.name == state.lesson) FontWeight.Bold else FontWeight.Normal,
                        color = when {
                            row.name == state.lesson -> Ink.blue
                            // Not due yet: faded by colour, so that it stays readable, and as easy to open.
                            row.advice != null -> Ink.muted
                            else -> Ink.text
                        },
                    )
                    row.advice?.let {
                        Text(it, fontSize = 12.sp, lineHeight = 15.sp, fontWeight = FontWeight.SemiBold, color = Ink.muted)
                    }
                }
                row.badge?.let { Text(it, color = Ink.muted) }
                if (row.deletable) TextButton({ doomed = row.name }) { Text("Xoá", color = Ink.danger) }
            }
        }
        OutlinedButton(import) { Text("Thêm bài") }
        error?.let { ErrorLine(it) }
    }

    doomed?.let { name ->
        AlertDialog(
            onDismissRequest = { doomed = null },
            text = { Text("Xoá bài \"$name\"?") },
            confirmButton = {
                TextButton({
                    doomed = null
                    error = null
                    state.shelf.remove(name)
                    version++
                    if (!state.saveLessons()) error = SAVE_FAILED
                    state.saveProgress()
                    // The deleted lesson may be the one on screen.
                    if (state.lesson == name) state.pick("")
                }) { Text("Xoá") }
            },
            dismissButton = { TextButton({ doomed = null }) { Text("Huỷ") } },
        )
    }
}
