package io.rustray.app

import android.content.Context
import android.content.res.Configuration
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.content.ContextCompat
import androidx.core.view.WindowCompat
import com.google.android.material.color.DynamicColors
import com.google.android.material.color.MaterialColors

object ThemeHelper {

    fun applyNightMode(mode: AppThemeMode) {
        val target = when (mode) {
            AppThemeMode.SYSTEM -> AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM
            AppThemeMode.DARK -> AppCompatDelegate.MODE_NIGHT_YES
            AppThemeMode.LIGHT -> AppCompatDelegate.MODE_NIGHT_NO
        }
        if (AppCompatDelegate.getDefaultNightMode() != target) {
            AppCompatDelegate.setDefaultNightMode(target)
        }
    }

    fun applyActivityTheme(activity: AppCompatActivity): Pair<AppThemeMode, AppThemeAccent> {
        val settings = SettingsStore(activity).load()
        applyNightMode(settings.themeMode)

        when (settings.themeAccent) {
            AppThemeAccent.EMERALD -> activity.theme.applyStyle(R.style.ThemeOverlay_RustRay_Emerald, true)
            AppThemeAccent.OPENCODE -> activity.theme.applyStyle(R.style.ThemeOverlay_RustRay_OpenCode, true)
            AppThemeAccent.AMBER -> activity.theme.applyStyle(R.style.ThemeOverlay_RustRay_Amber, true)
            AppThemeAccent.DYNAMIC -> {
                if (DynamicColors.isDynamicColorAvailable()) {
                    DynamicColors.applyToActivityIfAvailable(activity)
                } else {
                    activity.theme.applyStyle(R.style.ThemeOverlay_RustRay_Emerald, true)
                }
            }
        }

        val isDark = isDarkActive(activity, settings.themeMode)
        WindowCompat.getInsetsController(activity.window, activity.window.decorView).apply {
            isAppearanceLightStatusBars = !isDark
            isAppearanceLightNavigationBars = !isDark
        }

        return settings.themeMode to settings.themeAccent
    }

    private fun isDarkActive(context: Context, mode: AppThemeMode): Boolean = when (mode) {
        AppThemeMode.DARK -> true
        AppThemeMode.LIGHT -> false
        AppThemeMode.SYSTEM -> {
            val mask = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
            mask == Configuration.UI_MODE_NIGHT_YES
        }
    }

    fun colorPrimary(context: Context): Int = MaterialColors.getColor(
        context,
        com.google.android.material.R.attr.colorPrimary,
        ContextCompat.getColor(context, R.color.primary),
    )

    fun colorOnPrimary(context: Context): Int = MaterialColors.getColor(
        context,
        com.google.android.material.R.attr.colorOnPrimary,
        ContextCompat.getColor(context, R.color.on_primary),
    )

    fun colorSecondary(context: Context): Int = MaterialColors.getColor(
        context,
        com.google.android.material.R.attr.colorSecondary,
        ContextCompat.getColor(context, R.color.accent),
    )
}
