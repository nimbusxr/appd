package us.nimbusxr.appd.ui

import android.app.Activity
import android.app.AlertDialog
import android.content.DialogInterface
import android.content.res.Configuration
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume

/**
 * How an app asks whether somebody agrees to a sentence, before their device signs something for them:
 *
 *     app.agree = Agree.asks(activity, yes = "I agree", no = "Not now")
 *
 * It is the device's own question, in a window over everything that the app shows; what a component would open meanwhile waits until it is
 * answered. An answer counts from half a second after it is there, or a finger that was about to press something else would have given it; and a
 * yes not while another app lies over it.
 */
object Agree {
    fun asks(activity: Activity, yes: String, no: String): suspend (sentence: String) -> Boolean = { sentence ->
        suspendCancellableCoroutine { said ->
            val dark = activity.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
            val says = { agrees: Boolean -> if (said.isActive) said.resume(agrees) }
            val question = AlertDialog.Builder(activity, if (dark) android.R.style.Theme_DeviceDefault_Dialog_Alert else android.R.style.Theme_DeviceDefault_Light_Dialog_Alert)
                .setMessage(sentence).setPositiveButton(yes) { _, _ -> says(true) }.setNegativeButton(no) { _, _ -> says(false) }.setOnDismissListener { says(false) }.create()
            question.setCanceledOnTouchOutside(false)
            question.show()
            question.getButton(DialogInterface.BUTTON_POSITIVE).filterTouchesWhenObscured = true
            for (one in listOf(DialogInterface.BUTTON_NEGATIVE, DialogInterface.BUTTON_POSITIVE)) question.getButton(one).apply { isEnabled = false; postDelayed({ isEnabled = true }, 500) }
            said.invokeOnCancellation { activity.runOnUiThread { question.dismiss() } }
        }
    }
}
