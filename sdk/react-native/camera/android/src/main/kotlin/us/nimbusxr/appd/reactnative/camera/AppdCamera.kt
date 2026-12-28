package us.nimbusxr.appd.reactnative.camera

import android.Manifest.permission.CAMERA
import android.content.pm.PackageManager
import android.view.View
import androidx.lifecycle.LifecycleOwner
import com.facebook.react.BaseReactPackage
import com.facebook.react.bridge.Arguments
import com.facebook.react.bridge.NativeModule
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReadableArray
import com.facebook.react.bridge.WritableMap
import com.facebook.react.module.model.ReactModuleInfoProvider
import com.facebook.react.modules.core.PermissionAwareActivity
import com.facebook.react.modules.core.PermissionListener
import com.facebook.react.uimanager.SimpleViewManager
import com.facebook.react.uimanager.ThemedReactContext
import com.facebook.react.uimanager.UIManagerHelper
import com.facebook.react.uimanager.ViewManager
import com.facebook.react.uimanager.events.Event
import com.facebook.react.viewmanagers.AppdCameraManagerDelegate
import com.facebook.react.viewmanagers.AppdCameraManagerInterface
import us.nimbusxr.appd.camera.CameraView

/** The SDK's camera in a place that React Native gives it: see `src/AppdCameraNativeComponent.ts`. */
class AppdCamera : SimpleViewManager<CameraView>(), AppdCameraManagerInterface<CameraView> {
    private val told = AppdCameraManagerDelegate(this)
    /** Who waits for somebody to say whether the camera may be used. */
    private var waiting = emptyList<(Boolean) -> Unit>()

    override fun getName() = "AppdCamera"
    override fun getDelegate() = told
    override fun setFormats(view: CameraView, value: ReadableArray?) { view.formats = value?.toArrayList()?.filterIsInstance<String>() }

    override fun createViewInstance(context: ThemedReactContext) = CameraView(context).also { camera ->
        camera.found = { says(camera, "topFound", Arguments.createMap().apply { putString("code", it) }) }
        val cannot = { says(camera, "topCannot") }
        // (A sheet that is closed and a screen under another are in no window.)
        camera.addOnAttachStateChangeListener(object : View.OnAttachStateChangeListener {
            override fun onViewAttachedToWindow(view: View) = asks(context) { may ->
                val owner = context.currentActivity as? LifecycleOwner
                if (camera.isAttachedToWindow) { if (may && owner != null) camera.begins(owner, cannot) else cannot() }
            }
            override fun onViewDetachedFromWindow(view: View) = camera.ends()
        })
    }
    override fun onDropViewInstance(view: CameraView) { super.onDropViewInstance(view); view.ends() }

    private fun asks(context: ThemedReactContext, answers: (Boolean) -> Unit) {
        val here = context.currentActivity
        if (here == null || !here.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) return answers(false)
        if (here.checkSelfPermission(CAMERA) == PackageManager.PERMISSION_GRANTED) return answers(true)
        waiting += answers; if (waiting.size > 1) return
        val said = PermissionListener { _, _, said -> val all = waiting; waiting = emptyList(); all.forEach { it(said.firstOrNull() == PackageManager.PERMISSION_GRANTED) }; true }
        (here as PermissionAwareActivity).requestPermissions(arrayOf(CAMERA), 0xa99d, said)
    }
    private fun says(camera: CameraView, what: String, more: WritableMap? = null) {
        val context = camera.context as ThemedReactContext
        UIManagerHelper.getEventDispatcherForReactTag(context, camera.id)?.dispatchEvent(Said(UIManagerHelper.getSurfaceId(context), camera.id, what, more))
    }
    private class Said(surface: Int, view: Int, private val what: String, private val more: WritableMap?) : Event<Said>(surface, view) {
        override fun getEventName() = what
        override fun getEventData() = more
    }
}

class AppdCameraPackage : BaseReactPackage() {
    override fun createViewManagers(reactContext: ReactApplicationContext): List<ViewManager<*, *>> = listOf(AppdCamera())
    override fun getModule(name: String, reactContext: ReactApplicationContext): NativeModule? = null
    override fun getReactModuleInfoProvider() = ReactModuleInfoProvider { emptyMap() }
}
