package dev.appd.library

import android.app.Application
import android.os.Bundle
import com.facebook.react.PackageList
import com.facebook.react.ReactActivity
import com.facebook.react.ReactActivityDelegate
import com.facebook.react.ReactApplication
import com.facebook.react.ReactHost
import com.facebook.react.ReactNativeApplicationEntryPoint.loadReactNative
import com.facebook.react.defaults.DefaultReactActivityDelegate
import com.facebook.react.defaults.DefaultReactHost.getDefaultReactHost
import com.swmansion.rnscreens.fragment.restoration.RNScreensFragmentFactory

/** All that is written in Kotlin: an activity with the screens of index.js in it. */
class Library : Application(), ReactApplication {
    // (The JavaScript is in the app, as it is in a released one.)
    override val reactHost: ReactHost by lazy { getDefaultReactHost(applicationContext, PackageList(this).packages, useDevSupport = false) }

    override fun onCreate() {
        super.onCreate()
        loadReactNative(this)
    }
}

class MainActivity : ReactActivity() {
    override fun getMainComponentName() = "library"
    override fun createReactActivityDelegate(): ReactActivityDelegate = DefaultReactActivityDelegate(this, mainComponentName, true)

    override fun onCreate(savedInstanceState: Bundle?) {
        // (Android may end the app behind somebody's back and begin it anew: then its screens are drawn again, and not taken from what it kept.)
        supportFragmentManager.fragmentFactory = RNScreensFragmentFactory()
        super.onCreate(savedInstanceState)
    }
}
