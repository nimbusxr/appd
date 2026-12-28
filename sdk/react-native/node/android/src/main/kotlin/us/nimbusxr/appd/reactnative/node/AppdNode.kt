package us.nimbusxr.appd.reactnative.node

import com.facebook.react.BaseReactPackage
import com.facebook.react.bridge.NativeModule
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.module.model.ReactModuleInfo
import com.facebook.react.module.model.ReactModuleInfoProvider
import us.nimbusxr.appd.EdgeHost
import java.io.File

/** What a node needs of an Android phone: see `src/NativeAppdNode.ts`. */
class AppdNode(private val context: ReactApplicationContext) : NativeAppdNodeSpec(context) {
    override fun start(config: String): Double = EdgeHost.starts(context.applicationContext, config).toDouble()
    override fun folder(): String = File(context.noBackupFilesDir, "edge").apply { mkdirs() }.path
    override fun says(): String = "${context.applicationInfo.loadLabel(context.packageManager)} for Android ${context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: ""}".trim()
}

class AppdNodePackage : BaseReactPackage() {
    override fun getModule(name: String, reactContext: ReactApplicationContext): NativeModule? = if (name == NativeAppdNodeSpec.NAME) AppdNode(reactContext) else null
    override fun getReactModuleInfoProvider() = ReactModuleInfoProvider {
        mapOf(NativeAppdNodeSpec.NAME to ReactModuleInfo(NativeAppdNodeSpec.NAME, NativeAppdNodeSpec.NAME, false, false, false, true))
    }
}
