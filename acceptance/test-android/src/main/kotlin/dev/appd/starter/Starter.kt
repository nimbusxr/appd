package dev.appd.starter

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import dev.appd.camera.CameraScanner
import dev.appd.scene.SolidScene
import dev.appd.ui.AppdScreens

/** An app that is all `AppdScreens` and nothing besides, but for two pieces: `test-web/guests` is the same in a browser, and `Starter` on an iPhone. */
class Starter : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { AppdScreens(pieces = mapOf("scanner" to { CameraScanner(it) }, "scene" to { SolidScene(it) })) }
    }
}
