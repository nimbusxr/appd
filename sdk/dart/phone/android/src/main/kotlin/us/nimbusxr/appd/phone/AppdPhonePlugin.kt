package us.nimbusxr.appd.phone

import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.view.View
import us.nimbusxr.appd.visit.Visiting
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.android.FlutterFragment
import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.embedding.engine.plugins.activity.ActivityAware
import io.flutter.embedding.engine.plugins.activity.ActivityPluginBinding
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.StandardMethodCodec
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** What `lib/appd_phone.dart` asks of an Android phone. */
class AppdPhonePlugin : FlutterPlugin, ActivityAware {
    private var activity: Activity? = null
    private var ways = emptyList<MethodChannel>()

    override fun onAttachedToEngine(engine: FlutterPlugin.FlutterPluginBinding) {
        val to = engine.binaryMessenger; val context = engine.applicationContext
        val phone = MethodChannel(to, "appd/phone").apply {
            setMethodCallHandler { call, result ->
                when (call.method) {
                    "about" -> result.success(mapOf("folder" to folder(context).path, "says" to says(context), "development" to if (develops(context)) "yes" else "", "id" to context.packageName))
                    "visit" -> Visiting.open(activity ?: context, call.argument<String>("to") ?: "", result::success)
                    "came" -> result.success(Visiting.came())
                    "owner" -> activity.let { if (it == null) result.success("none") else owner(it, call.arguments as? String ?: "", result) }
                    else -> result.notImplemented()
                }
            }
        }
        val safe = MethodChannel(to, "appd/safe", StandardMethodCodec.INSTANCE, to.makeBackgroundTaskQueue()).apply {
            setMethodCallHandler { call, result ->
                when (call.method) {
                    "read" -> result.success(read(context))
                    "write" -> { write(context, call.arguments as? String ?: ""); result.success(null) }
                    else -> result.notImplemented()
                }
            }
        }
        ways = listOf(phone, safe)
    }
    override fun onDetachedFromEngine(engine: FlutterPlugin.FlutterPluginBinding) { ways.forEach { it.setMethodCallHandler(null) }; ways = emptyList() }

    /** Never in a backup: a copy on another device would be a second one that says it is this. */
    private fun folder(context: Context): File = context.noBackupFilesDir.also { File(it, "edge").mkdirs() }
    private fun says(context: Context) = "${context.applicationInfo.loadLabel(context.packageManager)} for Android ${context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: ""}".trim()

    /** It was built to be debugged: nobody was given this one. */
    private fun develops(context: Context) = context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0

    // ---- the owner -------------------------------------------------------------------------------
    private fun owner(activity: Activity, reason: String, result: MethodChannel.Result) {
        // An emulator without a lock has no owner, and an app somebody is still working on may be used on one.
        if (!activity.getSystemService(KeyguardManager::class.java).isDeviceSecure) return result.success(if (Build.HARDWARE == "ranchu" && develops(activity)) "yes" else "noLock")
        BiometricPrompt.Builder(activity).setTitle(reason).setAllowedAuthenticators(BIOMETRIC_STRONG or DEVICE_CREDENTIAL).build()
            .authenticate(CancellationSignal(), activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(it: BiometricPrompt.AuthenticationResult) = result.success("yes")
                override fun onAuthenticationError(code: Int, why: CharSequence) = result.success("no")
            })
    }
    /**
     * Android draws a frame around whatever has the focus while keys are what was used last, and it would be around the whole app: after the phone's own window,
     * say, where somebody typed their number. What has the focus is something on the screen, which Flutter shows.
     *
     * Android decides so when the focus comes, which for a new window is in its first frame. The view is there by the time that the window is shown.
     */
    override fun onAttachedToActivity(binding: ActivityPluginBinding) {
        activity = binding.activity
        val window = binding.activity.window.decorView
        fun none() { for (id in listOf(FlutterActivity.FLUTTER_VIEW_ID, FlutterFragment.FLUTTER_VIEW_ID)) window.findViewById<View>(id)?.defaultFocusHighlightEnabled = false }
        // (Of a window that is shown already, as where a part of an app is made with Flutter, the view comes next.)
        if (window.isAttachedToWindow) window.post(::none) else window.addOnAttachStateChangeListener(object : View.OnAttachStateChangeListener {
            override fun onViewAttachedToWindow(shown: View) { shown.removeOnAttachStateChangeListener(this); none() }
            override fun onViewDetachedFromWindow(gone: View) {}
        })
    }
    override fun onReattachedToActivityForConfigChanges(binding: ActivityPluginBinding) = onAttachedToActivity(binding)
    override fun onDetachedFromActivityForConfigChanges() { activity = null }
    override fun onDetachedFromActivity() { activity = null }

    // ---- secrets ---------------------------------------------------------------------------------
    // They are sealed with a key that is in this device's Keystore and cannot leave it: no other app can open them, and a copy of the file is of
    // no use elsewhere. (What is thrown here is an error where it was asked for.)
    private fun file(context: Context) = File(context.noBackupFilesDir, "appd.safe")
    private fun held() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.getKey("appd-flutter", null) as SecretKey?
    private fun read(context: Context): String {
        val file = file(context); if (!file.exists()) return ""
        val sealed = file.readBytes()
        return Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.DECRYPT_MODE, held(), GCMParameterSpec(128, sealed, 0, 12)); String(doFinal(sealed, 12, sealed.size - 12)) }
    }
    private fun write(context: Context, all: String) {
        val with = held() ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(KeyGenParameterSpec.Builder("appd-flutter", KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT).setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
            generateKey()
        }
        val sealed = Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.ENCRYPT_MODE, with); iv + doFinal(all.toByteArray()) }
        // Written beside it first: half of it is nothing.
        val part = File(context.noBackupFilesDir, "appd.safe.part").apply { writeBytes(sealed) }
        check(part.renameTo(file(context))) { "it could not be written" }
    }
}
