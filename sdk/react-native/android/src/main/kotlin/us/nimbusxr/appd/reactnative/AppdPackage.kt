package us.nimbusxr.appd.reactnative

import com.facebook.react.BaseReactPackage
import com.facebook.react.bridge.NativeModule
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.module.model.ReactModuleInfo
import com.facebook.react.module.model.ReactModuleInfoProvider

class AppdPackage : BaseReactPackage() {
    override fun getModule(name: String, reactContext: ReactApplicationContext): NativeModule? = if (name == NativeAppdDeviceSpec.NAME) AppdDevice(reactContext) else null
    override fun getReactModuleInfoProvider() = ReactModuleInfoProvider {
        mapOf(NativeAppdDeviceSpec.NAME to ReactModuleInfo(NativeAppdDeviceSpec.NAME, NativeAppdDeviceSpec.NAME, false, false, false, true))
    }
}
