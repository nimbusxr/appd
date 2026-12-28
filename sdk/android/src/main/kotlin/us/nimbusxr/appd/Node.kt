package us.nimbusxr.appd

import android.content.Context
import android.content.pm.ApplicationInfo
import android.util.Log
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.File
import java.io.IOException
import java.security.SecureRandom
import java.util.Base64
import kotlin.time.Duration.Companion.seconds

/**
 * The node this app carries for an application: the components its composition embeds on a device, a
 * copy of what this device reads, and what was done here while out of reach. The app talks to it
 * exactly as it would talk to the origin; while the origin can be reached it only passes things on.
 */
internal class Node(
    /** Where the app sends its requests: the node's own address for the application. */
    val base: String,
    /** Where the node says how it is doing. */
    private val status: String,
) {
    /** How the node is doing, as it says it. */
    suspend fun told(wire: Wire): JsonElement? = ask(wire, "GET")?.body

    /**
     * The session used here has ended, or is another one now: what this device was given for it is deleted. (Not on a device
     * the operator enrolled: that is for whoever comes to it next.)
     */
    suspend fun leave(wire: Wire) { ask(wire, "POST", "/leave") }

    private suspend fun ask(wire: Wire, method: String, about: String = ""): Reply? =
        try { wire.ask(Request.Builder().url(status + about).also(::say).method(method, if (method == "GET") null else "".toRequestBody(null)).build(), 3.seconds) } catch (_: IOException) { null }

    companion object {
        /** Whether this app is being developed: built to be debugged, which no app store takes. */
        fun development(context: Context) = context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0

        /**
         * Every app on a phone reaches the address the node listens at. It answers this one only, which says
         * this with each request, in `x-appd-word`: made anew each time the app starts, kept nowhere and told
         * to nobody.
         */
        val word: String = Base64.getEncoder().encodeToString(ByteArray(32).also { SecureRandom().nextBytes(it) })
        fun say(request: Request.Builder) { request.header("x-appd-word", word) }

        /**
         * The port to listen on, when something outside the app has to find the node: a script says it
         * in the link that opens a shell (`&edge=8791`). It counts for the first node the app starts;
         * the listener is one for all of them. The node answers whoever asks then, so this is for
         * development and does nothing in an app people have.
         */
        var port: Int? = null

        /**
         * Starts the node for an application at an origin, or finds the one already started. null when
         * it cannot be: the app then talks to the origin itself, as before. With `scopes`, it is a
         * device of the operator's rather than a person's, once they have enrolled its key. `peers`:
         * the other devices this one reaches directly, for when neither reaches the origin. `named`:
         * what the operator calls this device.
         */
        fun start(context: Context, origin: String, app: String, scopes: String, peers: String, named: String): Node? {
            if (!EdgeHost.carried) return null
            // Named for the application and where it is from: "library-example-com-443".
            val name = named.ifEmpty { "$app-${origin.substringAfterLast("/")}${if (scopes.isEmpty()) "" else "-enrolled"}" }.map { if (it.isLetterOrDigit() || it == '-') it else '-' }.joinToString("")
            // Never in a backup: a copy on another device would be a second one that says it is this.
            val data = File(context.noBackupFilesDir, "edge").apply { mkdirs() }
            val key = runCatching { key(context, name) }.onFailure { Log.w("appd", "no node, because the Keystore does not keep its key", it) }.getOrNull() ?: return null
            val version = context.packageManager.getPackageInfo(context.packageName, 0).versionName
            val config = buildJsonObject {
                put("node", name); put("origin", origin); put("app", app); put("data", data.path); put("key", key)
                // What this node calls itself when it asks the origin for what it should hold.
                put("says", "${context.applicationInfo.loadLabel(context.packageManager)} for Android ${version ?: ""}".trim())
                if (scopes.isNotEmpty()) put("scopes", scopes)
                if (peers.isNotEmpty()) put("peers", peers)
                put("word", word)
                if (development(context)) port?.let { put("port", it); put("anyone", true) }
            }
            val at = EdgeHost.starts(context.applicationContext, config.toString())
            return if (at > 0) Node("http://127.0.0.1:$at/@$name/", "http://127.0.0.1:$at/_edge/nodes/$name") else null
        }

        /**
         * The secret half of a node's key, which is what the origin knows this device by: see [Sealed].
         */
        private fun key(context: Context, node: String): String {
            val sealed = Sealed(context, "appd-$node.key", "appd-node")
            val secret = sealed.read() ?: ByteArray(32).also { SecureRandom().nextBytes(it) }.also(sealed::write)
            return Base64.getEncoder().encodeToString(secret)
        }
    }
}
