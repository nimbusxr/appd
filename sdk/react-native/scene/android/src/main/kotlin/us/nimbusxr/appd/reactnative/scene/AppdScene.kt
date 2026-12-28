package us.nimbusxr.appd.reactnative.scene

import android.animation.ValueAnimator
import android.view.MotionEvent
import android.view.View
import com.facebook.react.BaseReactPackage
import com.facebook.react.bridge.Arguments
import com.facebook.react.bridge.Dynamic
import com.facebook.react.bridge.NativeModule
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReadableArray
import com.facebook.react.bridge.WritableMap
import com.facebook.react.module.model.ReactModuleInfoProvider
import com.facebook.react.uimanager.ThemedReactContext
import com.facebook.react.uimanager.TouchTargetHelper
import com.facebook.react.uimanager.UIManagerHelper
import com.facebook.react.uimanager.ViewGroupManager
import com.facebook.react.uimanager.ViewManager
import com.facebook.react.uimanager.events.Event
import com.facebook.react.viewmanagers.AppdSceneManagerDelegate
import com.facebook.react.viewmanagers.AppdSceneManagerInterface
import com.facebook.react.views.view.ReactViewGroup
import us.nimbusxr.appd.scene.SceneView

/** The SDK's view in three dimensions in a place that React Native gives it, and over it what stands in it: see `src/AppdSceneNativeComponent.ts`. */
class Stage(context: ThemedReactContext) : ReactViewGroup(context) {
    val scene = SceneView(context)
    var said = emptyMap<String, Any?>(); var colors = emptyMap<String, Any?>(); var chosen: String? = null
    /** For each of the children which of the things it is. */
    var stands = emptyList<Int>()
    private var places = emptyMap<Int, SceneView.Place>()

    /** The finger that is down began on the scene, and not on something that stands in it. */
    var isOnScene = true

    init { super.addView(scene, 0); scene.moved = { places = it; puts() } }
    // (React Native says how large each of its own views is, and of this one it knows nothing.)
    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        scene.measure(MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY)); scene.layout(0, 0, w, h)
    }
    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        if (event.actionMasked == MotionEvent.ACTION_DOWN) isOnScene = TouchTargetHelper.findTargetTagForTouch(event.x, event.y, this) == id
        return super.dispatchTouchEvent(event)
    }
    fun shows() { scene.takes(said, chosen, !ValueAnimator.areAnimatorsEnabled()) { word -> (colors[word] as? Number)?.toLong()?.toInt() ?: 0 }; puts() }
    /** Each where it stands now, over those that are further away. One that has no place is not seen. */
    fun puts() {
        val density = resources.displayMetrics.density
        for (i in 1 until childCount) {
            val view = getChildAt(i); val place = stands.getOrNull(i - 1)?.let { places[it] }
            val seen = place?.seen?.toFloat() ?: 0f
            // (React Native lets somebody press what is there and only can't be seen.)
            view.alpha = seen; view.visibility = if (seen > 0) View.VISIBLE else View.INVISIBLE
            if (place != null) { view.translationX = place.x.toFloat() * density; view.translationY = place.y.toFloat() * density; view.translationZ = (1 / (1 + place.deep)).toFloat() }
        }
    }
}

class AppdScene : ViewGroupManager<Stage>(), AppdSceneManagerInterface<Stage> {
    private val told = AppdSceneManagerDelegate(this)

    override fun getName() = "AppdScene"
    override fun getDelegate() = told
    override fun setScene(view: Stage, value: Dynamic) { view.said = map(value) }
    override fun setColors(view: Stage, value: Dynamic) { view.colors = map(value) }
    override fun setChosen(view: Stage, value: String?) { view.chosen = value }
    override fun setStands(view: Stage, value: ReadableArray?) { view.stands = value?.let { all -> List(all.size()) { all.getInt(it) } }.orEmpty() }
    override fun goes(view: Stage, turn: Double, tilt: Double, near: Double) = view.scene.goes(turn, tilt, near, false)
    override fun onAfterUpdateTransaction(view: Stage) { super.onAfterUpdateTransaction(view); view.shows() }

    // (What React Native counts as its first child is the second: the scene itself is below them.)
    override fun addView(parent: Stage, child: View, index: Int) { parent.addView(child, index + 1); parent.puts() }
    override fun getChildCount(parent: Stage) = parent.childCount - 1
    override fun getChildAt(parent: Stage, index: Int): View? = parent.getChildAt(index + 1)
    override fun removeViewAt(parent: Stage, index: Int) = parent.removeViewAt(index + 1)

    override fun createViewInstance(context: ThemedReactContext) = Stage(context).also { stage ->
        stage.scene.pressed = { if (stage.isOnScene) says(stage, "topPressed", Arguments.createMap().apply { putString("key", it) }) }
        stage.scene.cannot = { says(stage, "topCannot") }
    }
    private fun map(value: Dynamic): Map<String, Any?> = if (value.isNull) emptyMap() else value.asMap()?.toHashMap().orEmpty()
    private fun says(stage: Stage, what: String, more: WritableMap? = null) {
        val context = stage.context as ThemedReactContext
        UIManagerHelper.getEventDispatcherForReactTag(context, stage.id)?.dispatchEvent(Said(UIManagerHelper.getSurfaceId(context), stage.id, what, more))
    }
    private class Said(surface: Int, view: Int, private val what: String, private val more: WritableMap?) : Event<Said>(surface, view) {
        override fun getEventName() = what
        override fun getEventData() = more
    }
}

class AppdScenePackage : BaseReactPackage() {
    override fun createViewManagers(reactContext: ReactApplicationContext): List<ViewManager<*, *>> = listOf(AppdScene())
    override fun getModule(name: String, reactContext: ReactApplicationContext): NativeModule? = null
    override fun getReactModuleInfoProvider() = ReactModuleInfoProvider { emptyMap() }
}
