package us.nimbusxr.appd

import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.StandardMethodCodec

/** What `lib/appd_node.dart` asks of an Android phone. */
class AppdNodePlugin : FlutterPlugin {
    private var way: MethodChannel? = null
    override fun onAttachedToEngine(engine: FlutterPlugin.FlutterPluginBinding) {
        way = MethodChannel(engine.binaryMessenger, "appd/node", StandardMethodCodec.INSTANCE, engine.binaryMessenger.makeBackgroundTaskQueue()).apply {
            setMethodCallHandler { call, result -> if (call.method == "start") result.success(EdgeHost.starts(engine.applicationContext, call.arguments as String)) else result.notImplemented() }
        }
    }
    override fun onDetachedFromEngine(engine: FlutterPlugin.FlutterPluginBinding) { way?.setMethodCallHandler(null); way = null }
}
