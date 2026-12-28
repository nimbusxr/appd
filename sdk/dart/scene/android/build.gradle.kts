plugins { id("com.android.library"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "us.nimbusxr.appd.scene"; compileSdk = 36
    defaultConfig { minSdk = 30 }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
kotlin {
    compilerOptions { jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 }
    // The scene itself is that of the SDK for Android.
    sourceSets["main"].kotlin.srcDir("../../../android/scene/src/view/kotlin")
}
