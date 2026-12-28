plugins { id("com.android.library"); id("org.jetbrains.kotlin.android") }

android {
    namespace = "us.nimbusxr.appd.node"; compileSdk = 36
    defaultConfig { minSdk = 30 }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
kotlin { compilerOptions { jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 } }
// The edge host, built by ../build.sh, and what it needs of Android.
apply(from = "../../../../framework/edge/phone/android.gradle")
