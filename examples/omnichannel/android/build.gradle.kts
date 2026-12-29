// (The libraries that settings.gradle.kts includes take their plugins from here, in the same versions.)
plugins {
    id("com.android.application") version "9.5.3"
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"
    id("org.jetbrains.kotlin.plugin.serialization") version "2.5.0" apply false
}

android {
    namespace = "dev.appd.hartwell"
    compileSdk = 37
    defaultConfig {
        applicationId = "dev.appd.hartwell"
        minSdk = 30
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"
        // What appd's device host is built for (build.sh).
        ndk { abiFilters += System.getenv("ANDROID_ABI") ?: "arm64-v8a" }
    }
    buildFeatures { compose = true }
    buildTypes { release { isMinifyEnabled = true; proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt")) } }
}

dependencies {
    implementation(project(":appd-compose"))
    // It goes on with no connection.
    implementation(project(":appd-node"))
    // It scans.
    implementation(project(":appd-camera"))
    implementation("androidx.activity:activity-compose:1.13.1")
}
