package us.nimbusxr.appd.visit

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.util.Log

/** Somebody at an address outside, one at a time. The SDKs for Android, Flutter and React Native open one with this. */
object Visiting {
    internal var to: String? = null
    private var over: ((String?) -> Unit)? = null
    private var at: String? = null

    /**
     * Opens an address in a tab of the browser over the app: people are signed in there as they are in it, and the app sees nothing of what
     * they do. `over` hears to which address they came back, or null where they closed it.
     */
    fun open(context: Context, to: String, over: (String?) -> Unit) {
        if (this.over != null) return over(null)
        this.to = to; this.over = over
        context.startActivity(Intent(context, VisitActivity::class.java).apply { if (context !is Activity) addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) })
    }

    /** To which address somebody came back whose app Android had ended meanwhile. It is said once. */
    fun came(): String? = at.also { at = null }

    internal fun ends(at: String?) {
        val over = over
        this.over = null; to = null
        if (over != null) over(at) else if (at != null) this.at = at
    }
}

/**
 * What stands below that tab, and is seen by nobody. The address that people come back to opens it again, and closes the tab: "<the app's id>:/back". Seen again
 * without one, the tab was closed. (Anybody may open it: what it is told counts only for whoever was led outside from here.)
 */
class VisitActivity : Activity() {
    private var left = false
    private var over = false

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        left = state?.getBoolean("left") == true
    }
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }
    override fun onResume() {
        super.onResume()
        val to = Visiting.to.takeIf { !left && intent.data == null }
        if (to != null) {
            left = true; Visiting.to = null
            // (With this, whatever browser there is opens it as a tab over the app.)
            val tab = Bundle().apply { putBinder("android.support.customtabs.extra.SESSION", null) }
            try { return startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(to)).putExtras(tab)) } catch (none: ActivityNotFoundException) { Log.w("appd", "this device has no browser", none) }
        }
        over = true
        Visiting.ends(intent.dataString)
        // (The app was gone, and this alone is there.)
        if (isTaskRoot) packageManager.getLaunchIntentForPackage(packageName)?.let(::startActivity)
        finish()
    }
    override fun onSaveInstanceState(state: Bundle) {
        super.onSaveInstanceState(state)
        state.putBoolean("left", left)
    }
    override fun onDestroy() {
        if (left && !over && isFinishing) Visiting.ends(null)
        super.onDestroy()
    }
}
