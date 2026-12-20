package io.tapnotes.app

import android.graphics.Paint
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.input.pointer.changedToDown
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import uniffi.tapnotes_ffi.Bar
import uniffi.tapnotes_ffi.Geometry
import uniffi.tapnotes_ffi.Shape
import uniffi.tapnotes_ffi.currentBar
import uniffi.tapnotes_ffi.geometry
import uniffi.tapnotes_ffi.look

object Ink {
    val bg = Color.White
    val bar = Color(0xFFF1F2F4)
    val text = Color(0xFF111111)
    val muted = Color(0xFF5F6368)
    val blue = Color(0xFF1677FF)
    val sounding = Color(0xFF0A64E0)
    val downbeat = Color(0xFF7C3AED)
    val left = Color(0xFFE3EFFF)
    val right = Color(0xFFFFE5EF)
    val danger = Color(0xFFD93A3A)
    val error = Color(0xFFC62828)
}

/** The two halves of the screen, one per hand, told apart by their backgrounds. */
@Composable
fun Zones(
    state: AppState,
    tick: Double?,
    onTap: (hand: Int, eventMs: Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    val tap by rememberUpdatedState(onTap)
    val meta = remember(state.lesson) { state.shelf.meta(state.lesson) }
    val current = currentBar(tick, state.bpm.toUInt(), meta.barTicks, meta.bars).toInt()
    Row(modifier.fillMaxSize()) {
        for (hand in 0..1) {
            val bars = remember(state.lesson) { state.shelf.bars(state.lesson, hand.toUInt()) }
            val side = if (hand == 0) WindowInsetsSides.Left else WindowInsetsSides.Right
            Box(
                Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .background(if (hand == 0) Ink.left else Ink.right)
                    // Every finger that lands is a tap, so both hands count when they land together.
                    .pointerInput(hand) {
                        awaitPointerEventScope {
                            while (true) {
                                for (change in awaitPointerEvent().changes) {
                                    if (change.changedToDown()) {
                                        tap(hand, change.uptimeMillis)
                                        change.consume()
                                    }
                                }
                            }
                        }
                    }
                    .windowInsetsPadding(
                        WindowInsets.safeDrawing.only(side + WindowInsetsSides.Vertical)
                    )
                    .padding(start = 12.dp, end = 12.dp, top = 64.dp, bottom = 8.dp)
                    .semantics { contentDescription = if (hand == 0) "Tay trái" else "Tay phải" }
            ) {
                bars.forEachIndexed { n, bar -> BarRow(bar, n - current, tick) }
            }
        }
    }
}

/** One bar, gliding to its place around the current one. */
@Composable
private fun BarRow(bar: Bar, place: Int, tick: Double?) {
    val geometry = remember { geometry() }
    val look = look(place.toLong())
    // Both follow the system's animator scale, so "remove animations" turns the glide off.
    val y by animateFloatAsState(look.y.toFloat(), tween(500), label = "y")
    val alpha by animateFloatAsState(look.opacity.toFloat(), tween(500), label = "alpha")
    val paths = remember(bar) { HashMap<String, Path>() }
    Canvas(Modifier.fillMaxSize().graphicsLayer { this.alpha = alpha }) {
        inView(geometry, y) {
            for (note in bar.notes) {
                val on = !note.rest && tick != null &&
                    tick >= note.start.toDouble() && tick < note.end.toDouble()
                val color = when {
                    on && note.downbeat -> Ink.downbeat
                    on -> Ink.sounding
                    else -> Ink.text
                }
                note.shapes.forEach { draw(it, color, paths) }
            }
            bar.beams.forEach { draw(it, Ink.text, paths) }
        }
    }
}

/** Fits the view into the canvas, centred, and moves to the row at `y`. */
private fun DrawScope.inView(g: Geometry, y: Float, content: DrawScope.() -> Unit) {
    val k = minOf(size.width / g.width.toFloat(), size.height / g.view.toFloat())
    val left = (size.width - g.width.toFloat() * k) / 2
    val top = (size.height - g.view.toFloat() * k) / 2 - g.viewTop.toFloat() * k
    translate(left, top + (y - g.row.toFloat() / 2) * k) {
        scale(k, k, pivot = Offset.Zero) { content() }
    }
}

private fun DrawScope.draw(shape: Shape, color: Color, paths: HashMap<String, Path>) {
    fun path(d: String) = paths.getOrPut(d) {
        PathParser().parsePathString(d).toPath().apply { fillType = PathFillType.EvenOdd }
    }
    when (shape) {
        is Shape.Fill -> translate(shape.x.toFloat(), shape.y.toFloat()) {
            drawPath(path(shape.d), color)
        }
        is Shape.Stroke -> translate(shape.x.toFloat(), shape.y.toFloat()) {
            val pen = Stroke(shape.width.toFloat(), cap = StrokeCap.Round, join = StrokeJoin.Round)
            drawPath(path(shape.d), color, style = pen)
        }
        is Shape.Line -> drawLine(
            color,
            Offset(shape.x1.toFloat(), shape.y1.toFloat()),
            Offset(shape.x2.toFloat(), shape.y2.toFloat()),
            shape.width.toFloat(),
        )
        is Shape.Rect -> drawRect(
            color,
            Offset(shape.x.toFloat(), shape.y.toFloat()),
            Size(shape.w.toFloat(), shape.h.toFloat()),
        )
        is Shape.Dot -> drawCircle(
            color,
            shape.r.toFloat(),
            Offset(shape.cx.toFloat(), shape.cy.toFloat()),
        )
        is Shape.Text -> drawIntoCanvas {
            val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                this.color = color.toArgb()
                textSize = 14f
                textAlign = Paint.Align.CENTER
            }
            it.nativeCanvas.drawText(shape.text, shape.x.toFloat(), shape.y.toFloat(), paint)
        }
    }
}
