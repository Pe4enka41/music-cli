package com.musiccli.android.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily

internal val TerminalBackground = Color(0xFF0B0F14)
internal val TerminalSurface = Color(0xFF121821)
internal val TerminalGreen = Color(0xFF58F5A6)
internal val TerminalCyan = Color(0xFF5CE1E6)
internal val TerminalAmber = Color(0xFFFFB86C)
internal val TerminalText = Color(0xFFE6EDF3)
internal val TerminalMuted = Color(0xFF7D8590)
internal val TerminalBorder = Color(0xFF354155)

private val terminalColors = darkColorScheme(
    primary = TerminalGreen,
    onPrimary = TerminalBackground,
    primaryContainer = TerminalSurface,
    onPrimaryContainer = TerminalGreen,
    secondary = TerminalCyan,
    onSecondary = TerminalBackground,
    tertiary = TerminalAmber,
    background = TerminalBackground,
    onBackground = TerminalText,
    surface = TerminalSurface,
    onSurface = TerminalText,
    surfaceVariant = TerminalSurface,
    onSurfaceVariant = TerminalMuted,
    error = TerminalAmber,
    onError = TerminalBackground,
    outline = TerminalMuted,
    outlineVariant = TerminalBorder,
)

private val defaultType = Typography()
private val mono = FontFamily.Monospace
private val terminalType = with(defaultType) {
    copy(
        displayLarge = displayLarge.copy(fontFamily = mono),
        displayMedium = displayMedium.copy(fontFamily = mono),
        displaySmall = displaySmall.copy(fontFamily = mono),
        headlineLarge = headlineLarge.copy(fontFamily = mono),
        headlineMedium = headlineMedium.copy(fontFamily = mono),
        headlineSmall = headlineSmall.copy(fontFamily = mono),
        titleLarge = titleLarge.copy(fontFamily = mono),
        titleMedium = titleMedium.copy(fontFamily = mono),
        titleSmall = titleSmall.copy(fontFamily = mono),
        bodyLarge = bodyLarge.copy(fontFamily = mono),
        bodyMedium = bodyMedium.copy(fontFamily = mono),
        bodySmall = bodySmall.copy(fontFamily = mono),
        labelLarge = labelLarge.copy(fontFamily = mono),
        labelMedium = labelMedium.copy(fontFamily = mono),
        labelSmall = labelSmall.copy(fontFamily = mono),
    )
}

@Composable
internal fun TerminalTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = terminalColors, typography = terminalType, content = content)
}
