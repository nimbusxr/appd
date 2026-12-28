package dev.appd.starter

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.blocks.BlockScreen
import us.nimbusxr.appd.scene.SolidScene

/**
 * An app with a place for what components draw in building blocks, and a line for what became of a press. It has one piece of its own, `scene`:
 * `test-web/plain` is the same in a browser, and `Plain` on an iPhone.
 */
class Plain : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val app = AppdApp(application); var place by mutableStateOf(intent.data?.let { app.open(it) })
        app.onGo = { place = it }
        setContent {
            val view by app.view.collectAsState(); val screen = remember(place) { place?.let { app.screen(it) } } ?: return@setContent
            Column(Modifier.verticalScroll(rememberScrollState()).safeDrawingPadding()) {
                BlockScreen(screen, app, pieces = mapOf("scene" to { SolidScene(it) }))
                view.notice?.let { Text(it.said) }
            }
        }
    }
}
