package us.nimbusxr.appd.camera

import android.Manifest.permission.CAMERA
import android.content.Context
import android.content.pm.PackageManager
import androidx.lifecycle.LifecycleOwner
import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.embedding.engine.plugins.activity.ActivityAware
import io.flutter.embedding.engine.plugins.activity.ActivityPluginBinding
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.PluginRegistry.RequestPermissionsResultListener
import io.flutter.plugin.common.StandardMessageCodec
import io.flutter.plugin.platform.PlatformView
import io.flutter.plugin.platform.PlatformViewFactory

/** The SDK's camera in a place that Flutter gives it, for `lib/appd_camera.dart`. */
class AppdCameraPlugin : FlutterPlugin, ActivityAware, RequestPermissionsResultListener {
    private var app: ActivityPluginBinding? = null
    /** Who waits for somebody to say whether the camera may be used. */
    private var waiting = emptyList<(Boolean) -> Unit>()

    override fun onAttachedToEngine(engine: FlutterPlugin.FlutterPluginBinding) {
        engine.platformViewRegistry.registerViewFactory("appd/camera", object : PlatformViewFactory(StandardMessageCodec.INSTANCE) {
            override fun create(context: Context, id: Int, said: Any?) = Shown(context, engine.binaryMessenger, id, said)
        })
    }
    override fun onDetachedFromEngine(engine: FlutterPlugin.FlutterPluginBinding) {}
    override fun onAttachedToActivity(to: ActivityPluginBinding) { app = to; to.addRequestPermissionsResultListener(this) }
    override fun onReattachedToActivityForConfigChanges(to: ActivityPluginBinding) = onAttachedToActivity(to)
    override fun onDetachedFromActivity() { app?.removeRequestPermissionsResultListener(this); app = null; answer(false) }
    override fun onDetachedFromActivityForConfigChanges() = onDetachedFromActivity()

    private fun asks(answers: (Boolean) -> Unit) {
        val here = app?.activity ?: return answers(false)
        if (!here.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) return answers(false)
        if (here.checkSelfPermission(CAMERA) == PackageManager.PERMISSION_GRANTED) return answers(true)
        waiting += answers; if (waiting.size == 1) here.requestPermissions(arrayOf(CAMERA), ASKED)
    }
    private fun answer(may: Boolean) { val all = waiting; waiting = emptyList(); all.forEach { it(may) } }
    override fun onRequestPermissionsResult(asked: Int, names: Array<out String>, said: IntArray): Boolean {
        if (asked != ASKED) return false
        answer(said.firstOrNull() == PackageManager.PERMISSION_GRANTED); return true
    }

    private inner class Shown(context: Context, to: BinaryMessenger, id: Int, said: Any?) : PlatformView {
        private val camera = CameraView(context); private val way = MethodChannel(to, "appd/camera/$id"); private var gone = false
        init {
            camera.formats = texts(said); camera.found = { way.invokeMethod("found", it) }
            way.setMethodCallHandler { call, result -> camera.formats = texts(call.arguments); result.success(null) }
            // (The other side listens as soon as this view is made.)
            camera.post { asks { may -> val owner = app?.activity as? LifecycleOwner; if (gone) return@asks; if (may && owner != null) camera.begins(owner, ::cannot) else cannot() } }
        }
        private fun cannot() = way.invokeMethod("cannot", null)
        private fun texts(said: Any?) = (said as? List<*>)?.filterIsInstance<String>()
        override fun getView() = camera
        override fun dispose() { gone = true; way.setMethodCallHandler(null); camera.ends() }
    }
    private companion object { const val ASKED = 0xa99d }
}
