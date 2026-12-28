package us.nimbusxr.appd

import android.app.Activity
import android.app.KeyguardManager
import android.content.pm.ApplicationInfo
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume

/**
 * Whether whoever holds this device is its owner: their face or finger, or how they unlock it.
 *
 * What a person shows with it is as good as their word at a counter, so a phone left unlocked on a
 * table is not enough to show it.
 */
object Owner {
    /** What came of asking: [NoLock] where this device has no lock, and so no way to tell, [None] where the app has no way to ask. */
    enum class Answer { Yes, No, NoLock, None }

    /** Asks them. The reason is what the device tells them it asks for. For `AppdApp.owner`. */
    fun ask(activity: Activity): suspend (reason: String) -> Answer = { reason ->
        // An emulator without a lock has no owner, and an app somebody is still working on may be used on one. With a lock it asks as a phone does.
        val locked = activity.getSystemService(KeyguardManager::class.java).isDeviceSecure
        if (!locked && Build.HARDWARE == "ranchu" && activity.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0) Answer.Yes
        else if (!locked) Answer.NoLock
        else suspendCancellableCoroutine { waiting ->
            val stop = CancellationSignal()
            waiting.invokeOnCancellation { stop.cancel() }
            BiometricPrompt.Builder(activity).setTitle(reason).setAllowedAuthenticators(BIOMETRIC_STRONG or DEVICE_CREDENTIAL).build()
                .authenticate(stop, activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                    override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) { if (waiting.isActive) waiting.resume(Answer.Yes) }
                    override fun onAuthenticationError(code: Int, why: CharSequence) { if (waiting.isActive) waiting.resume(Answer.No) }
                })
        }
    }
}
