package us.nimbusxr.appd.reactnative

import android.app.KeyguardManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.Bundle
import android.os.CancellationSignal
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.savedstate.SavedStateRegistry
import androidx.savedstate.SavedStateRegistryOwner
import us.nimbusxr.appd.visit.Visiting
import com.facebook.react.bridge.LifecycleEventListener
import com.facebook.react.bridge.Promise
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.UiThreadUtil
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** What Android has and React Native itself does not hand on: see `src/NativeAppdDevice.ts`. */
class AppdDevice(private val context: ReactApplicationContext) : NativeAppdDeviceSpec(context), LifecycleEventListener {
    private fun written(bytes: ByteArray) = Base64.encodeToString(bytes, Base64.NO_WRAP)
    private val file = context.getSharedPreferences("appd", Context.MODE_PRIVATE)

    /** Sealed with a key that is in this device's Keystore and cannot leave it: a copy of the file is of no use elsewhere. */
    private val key: SecretKey by lazy {
        KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.getKey("appd", null) as SecretKey? ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(KeyGenParameterSpec.Builder("appd", KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT).setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
            generateKey()
        }
    }
    private fun cipher() = Cipher.getInstance("AES/GCM/NoPadding")

    override fun random(count: Double): String = written(ByteArray(count.toInt()).also { SecureRandom().nextBytes(it) })

    override fun kept(name: String): String {
        val sealed = file.getString(name, null)?.let { Base64.decode(it, Base64.NO_WRAP) } ?: return ""
        // (Restored onto another device, nothing can open it: then nothing was kept.)
        return runCatching { String(cipher().apply { init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, sealed, 0, 12)) }.doFinal(sealed, 12, sealed.size - 12)) }.getOrDefault("")
    }

    /** It is on the disk when this returns: a change is sent after it was written down, and a node has only this key. */
    override fun keep(name: String, value: String): Boolean {
        if (value.isEmpty()) return file.edit().remove(name).commit()
        val cipher = cipher().apply { init(Cipher.ENCRYPT_MODE, key) }
        return file.edit().putString(name, written(cipher.iv + cipher.doFinal(value.toByteArray()))).commit()
    }

    private val debuggable = context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0
    override fun development() = debuggable

    override fun id(): String = context.packageName
    override fun visit(to: String, back: String, promise: Promise) { UiThreadUtil.runOnUiThread { Visiting.open(context.currentActivity ?: context, to) { promise.resolve(it.orEmpty()) } } }
    override fun came() = Visiting.came().orEmpty()

    /** Android keeps it with the activity, and hands it to the one that comes in its place. */
    @Volatile private var where = ""
    private var registry: SavedStateRegistry? = null
    private val asked = mutableListOf<Promise>()

    override fun initialize() { super.initialize(); context.addLifecycleEventListener(this) }
    override fun invalidate() { context.removeLifecycleEventListener(this); super.invalidate() }
    override fun onHostResume() {
        val now = (context.currentActivity as? SavedStateRegistryOwner)?.savedStateRegistry
        if (now != null && now !== registry) {
            registry = now
            where = now.consumeRestoredStateForKey("appd")?.getString("where").orEmpty()
            now.unregisterSavedStateProvider("appd")
            now.registerSavedStateProvider("appd") { Bundle().apply { putString("where", where) } }
        }
        asked.forEach { it.resolve(where) }
        asked.clear()
    }
    override fun onHostPause() {}
    override fun onHostDestroy() {}

    override fun remember(where: String) { this.where = where }
    override fun was(promise: Promise) {
        UiThreadUtil.runOnUiThread {
            asked += promise
            // (Not before there is an activity: until then nobody knows.)
            if (context.currentActivity != null) onHostResume()
        }
    }

    override fun owner(reason: String, promise: Promise) {
        val activity = context.currentActivity ?: return promise.resolve("no")
        // An emulator without a lock has no owner, and an app somebody is still working on may be used on one. With a lock it asks as a phone does.
        if (!activity.getSystemService(KeyguardManager::class.java).isDeviceSecure) return promise.resolve(if (Build.HARDWARE == "ranchu" && debuggable) "yes" else "none")
        activity.runOnUiThread {
            BiometricPrompt.Builder(activity).setTitle(reason).setAllowedAuthenticators(BIOMETRIC_STRONG or DEVICE_CREDENTIAL).build()
                .authenticate(CancellationSignal(), activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                    override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) = promise.resolve("yes")
                    override fun onAuthenticationError(code: Int, why: CharSequence) = promise.resolve("no")
                })
        }
    }
}
