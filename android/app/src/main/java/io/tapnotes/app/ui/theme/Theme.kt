package io.tapnotes.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable

// Always dark, no dynamic color: color encodes timing (see docs/design-system.md).
private val TapColorScheme = darkColorScheme(
    primary = TapColors.Blue,
    onPrimary = TapColors.Text,
    background = TapColors.Bg,
    onBackground = TapColors.Text,
    surface = TapColors.Bar,
    onSurface = TapColors.Text,
    error = TapColors.Error,
    tertiary = TapColors.Downbeat
)

@Composable
fun TapNotesTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = TapColorScheme,
        typography = Typography,
        content = content
    )
}
