plugins { id("com.android.library"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "us.nimbusxr.appd.camera"; compileSdk = 36
    defaultConfig { minSdk = 30 }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
kotlin {
    compilerOptions { jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 }
    // The camera itself is that of the SDK for Android.
    sourceSets["main"].kotlin.srcDir("../../../android/camera/src/view/kotlin")
}
// In the versions of `sdk/android/camera`.
dependencies {
    implementation("androidx.camera:camera-camera2:1.7.0")
    implementation("androidx.camera:camera-lifecycle:1.7.0")
    implementation("androidx.camera:camera-view:1.7.0")
    implementation("com.google.zxing:core:3.5.3")
    constraints { implementation("androidx.lifecycle:lifecycle-livedata:2.11.1"); implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0") }
}
