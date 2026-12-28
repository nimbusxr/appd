package us.nimbusxr.appd.scene

import android.content.Context
import android.graphics.SurfaceTexture
import android.view.TextureView
import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.StandardMessageCodec
import io.flutter.plugin.platform.PlatformView
import io.flutter.plugin.platform.PlatformViewFactory

/** The SDK's view in three dimensions in a place that Flutter gives it, for `lib/appd_scene.dart`. */
class AppdScenePlugin : FlutterPlugin {
    override fun onAttachedToEngine(engine: FlutterPlugin.FlutterPluginBinding) {
        engine.platformViewRegistry.registerViewFactory("appd/scene", object : PlatformViewFactory(StandardMessageCodec.INSTANCE) {
            override fun create(context: Context, id: Int, said: Any?) = Shown(context, engine.binaryMessenger, id, said)
        })
    }
    override fun onDetachedFromEngine(engine: FlutterPlugin.FlutterPluginBinding) {}

    private class Shown(context: Context, to: BinaryMessenger, id: Int, said: Any?) : PlatformView {
        private val scene = SceneView(context); private val way = MethodChannel(to, "appd/scene/$id"); private var things = emptyMap<String, Any?>()
        init {
            scene.pressed = { way.invokeMethod("pressed", it) }; scene.cannot = { way.invokeMethod("cannot", null) }
            scene.moved = { all ->
                val to = DoubleArray(all.size * 5); var i = 0; for ((n, it) in all) for (one in doubleArrayOf(n.toDouble(), it.x, it.y, it.deep, it.seen)) to[i++] = one
                // (In the frame in which the solids are seen there: see below.)
                scene.postOnAnimation { way.invokeMethod("moved", to) }
            }
            way.setMethodCallHandler { call, result ->
                when (call.method) {
                    "says" -> says(call.arguments)
                    "goes" -> { val (turn, tilt, near, now) = call.arguments as DoubleArray; scene.goes(turn, tilt, near, now != 0.0) }
                    "presses" -> { val (x, y) = call.arguments as DoubleArray; scene.presses(x, y) }
                }
                result.success(null)
            }
            // Flutter has the view drawn into a picture of its own before the window has taken over what is new in it, and shows what was there before. So
            // it is drawn once more after each: or the last one, and one that stands still, would never be seen.
            val own = scene.surfaceTextureListener!!
            scene.surfaceTextureListener = object : TextureView.SurfaceTextureListener by own {
                override fun onSurfaceTextureUpdated(on: SurfaceTexture) = scene.postOnAnimation(scene::invalidate)
            }
            // (The other side listens as soon as this view is made.)
            scene.post { says(said) }
        }
        /** Without `scene` it is the one that was said before. */
        @Suppress("UNCHECKED_CAST") private fun says(said: Any?) {
            val all = said as Map<String, Any?>; (all["scene"] as? Map<String, Any?>)?.let { things = it }; val colors = all["colors"] as Map<String, Number>
            scene.takes(things, all["chosen"] as String?, all["still"] == true) { colors[it]?.toInt() ?: 0 }
        }
        override fun getView() = scene
        override fun dispose() { way.setMethodCallHandler(null) }
    }
}
