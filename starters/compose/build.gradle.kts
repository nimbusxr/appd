// A Jetpack Compose library that draws what components say is on a screen, on the appd SDK for Android.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "us.nimbusxr.appd.ui"
    compileSdk = 37
    defaultConfig { minSdk = 30 }
    buildFeatures { compose = true }
}

dependencies {
    api(project(":appd"))
    // What a component draws itself, in building blocks.
    api(project(":appd-blocks"))
    api(platform("androidx.compose:compose-bom:2026.09.00"))
    api("androidx.compose.material3:material3")
    // (`setContent`, which every app says: it names this library and no other.)
    api("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
    // Where the screen folds.
    implementation("androidx.window:window:1.5.0")
    // What makes the squares of a code that is shown.
    implementation("com.google.zxing:core:3.5.3")
    implementation("com.squareup.okhttp3:okhttp:4.12.1")
}
