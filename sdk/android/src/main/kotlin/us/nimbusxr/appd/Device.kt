package us.nimbusxr.appd

import android.app.Activity
import android.app.Application
import android.content.Context
import android.net.ConnectivityManager
import android.os.Bundle
import android.util.Log
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

/** What this needs of what it runs on: Android in an app, and something that stands in for it in the tests. */
internal interface Device {
    /** What is kept for the next time the app runs. Unless the app says otherwise it goes into a backup, and from there to another device. */
    operator fun get(name: String): String?
    operator fun set(name: String, value: String?)
    val names: Set<String>
    /** The same for what is secret, which is who is signed in: that is in no backup, whatever the app says. */
    fun secret(name: String): String?
    fun secret(name: String, value: String?)
    /** Returns when all of that is on the disk: the app may be gone in a moment. False where it is not. */
    suspend fun written(): Boolean

    /** Whether this app is being developed. */
    val development: Boolean
    /** It knows that it has no connection: nobody will answer a moment from now either. */
    val cut: Boolean
    /** Whether anything of the app is in view. While nothing is, nobody leaves a screen: the phone is being turned, or is in a pocket. */
    val inView: StateFlow<Boolean>

    /** Starts the node that this app carries for an application. null where it cannot: the app then talks to the origin itself. */
    suspend fun carry(origin: String, app: String, scopes: String, peers: String, named: String): Node?
    /** Tells where it is as it moves, if the person allows that; until `still`. */
    fun locate(tell: (Double, Double) -> Unit)
    fun still()
}

internal class Android(private val context: Context) : Device {
    private val kept = context.getSharedPreferences("appd", Context.MODE_PRIVATE)
    private val locator = Locator(context)

    override fun get(name: String): String? = kept.all[name]?.toString()
    override val names: Set<String> get() = kept.all.keys.toSet()
    override fun set(name: String, value: String?) = kept.edit().apply { if (value == null) remove(name) else putString(name, value) }.apply()
    // `apply` has it written in a moment. A `commit` returns once everything before it is written too, and has nothing of its own to write here.
    override suspend fun written() = withContext(Dispatchers.IO) { kept.edit().commit() } && sealing?.await() ?: true

    // (The Keystore takes a moment: it is asked once, beside the main thread where the app has a node, and whatever is written is written there.)
    private val sealed = Sealed(context, "appd.safe", "appd-session")
    private val secrets: MutableMap<String, String> by lazy {
        runCatching { sealed.read()?.let { Json.decodeFromString<Map<String, String>>(String(it)) } }.onFailure { Log.w("appd", "nobody is signed in, because the Keystore does not open it", it) }.getOrNull().orEmpty().toMutableMap()
    }
    private val beside = CoroutineScope(Dispatchers.IO.limitedParallelism(1))
    private var sealing: Deferred<Boolean>? = null
    override fun secret(name: String): String? = secrets[name]
    override fun secret(name: String, value: String?) {
        if (secrets[name] == value) return
        if (value == null) secrets -= name else secrets[name] = value
        val all = Json.encodeToString(secrets.toMap()).toByteArray()
        sealing = beside.async { runCatching { sealed.write(all) }.onFailure { Log.w("appd", "whoever is signed in is so until the app is closed, because the Keystore does not keep it", it) }.isSuccess }
    }

    override val development = Node.development(context)
    override val cut get() = runCatching { context.getSystemService(ConnectivityManager::class.java).activeNetwork == null }.getOrDefault(false)

    override val inView = MutableStateFlow(true)
    init {
        val started = mutableSetOf<Activity>()
        (context as? Application)?.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityStarted(activity: Activity) { started += activity; inView.value = true }
            override fun onActivityStopped(activity: Activity) { started -= activity; inView.value = started.isNotEmpty() }
            override fun onActivityCreated(activity: Activity, state: Bundle?) = Unit
            override fun onActivityResumed(activity: Activity) = Unit
            override fun onActivityPaused(activity: Activity) = Unit
            override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) = Unit
            override fun onActivityDestroyed(activity: Activity) = Unit
        })
    }

    override suspend fun carry(origin: String, app: String, scopes: String, peers: String, named: String) = withContext(Dispatchers.IO) { secrets; Node.start(context, origin, app, scopes, peers, named) }
    override fun locate(tell: (Double, Double) -> Unit) = locator.start(tell)
    override fun still() = locator.stop()
}
