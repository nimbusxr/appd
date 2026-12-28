package us.nimbusxr.appd.camera

import android.Manifest.permission.CAMERA
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.compose.LocalLifecycleOwner
import us.nimbusxr.appd.blocks.Piece
import us.nimbusxr.appd.blocks.asTallAsWide
import us.nimbusxr.appd.get
import us.nimbusxr.appd.list
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonPrimitive

/**
 * What the camera at the back sees, and what it reads there, for the name `scanner` or any other: `pieces = mapOf("scanner" to {
 * CameraScanner(it) })`. What it is told:
 *
 *     { "name": "code", "formats": ["ean_13", "qr_code"], "over": { … } }
 *
 * What it read stands under `name`, and then `found` happened: once for each code, and again for the same one after another was
 * read or it was out of sight for two seconds. Without `formats` it reads all it can. `over` is a block that lies over the picture.
 */
@Composable
fun CameraScanner(piece: Piece) {
    val context = LocalContext.current
    var may by remember { mutableStateOf(context.checkSelfPermission(CAMERA) == PackageManager.PERMISSION_GRANTED) }
    val ask = rememberLauncherForActivityResult(RequestPermission()) { may = it; if (!it) piece.cannot() }
    LaunchedEffect(Unit) { if (!context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) piece.cannot() else if (!may) ask.launch(CAMERA) }
    Box(Modifier.asTallAsWide().background(Color.Black), propagateMinConstraints = true) {
        if (may) Seen(piece.says["formats"].list.map { it.text }, piece::cannot) { piece.happened("found", mapOf(piece.says["name"].text to JsonPrimitive(it))) }
        piece.Draw(piece.says["over"])
    }
}

@Composable
private fun Seen(formats: List<String>, cannot: () -> Unit, found: (String) -> Unit) {
    val context = LocalContext.current; val owner = LocalLifecycleOwner.current; val say by rememberUpdatedState(found)
    val view = remember { CameraView(context).apply { this.found = { say(it) } } }
    view.formats = formats
    DisposableEffect(owner) { view.begins(owner, cannot); onDispose { view.ends() } }
    AndroidView({ view }, Modifier.fillMaxSize())
}
