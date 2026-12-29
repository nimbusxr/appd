// A piece that shows what the camera sees and reads codes there: by itself, so that an app without a camera has no word about one.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "us.nimbusxr.appd.camera"
    compileSdk = 37
    defaultConfig { minSdk = 30 }
    buildFeatures { compose = true }
    // The camera as a view, without a word of Compose: what draws its screens otherwise (Flutter, say) takes that folder alone.
    sourceSets["main"].kotlin.directories.add("src/view/kotlin")
}

dependencies {
    api(project(":appd-blocks"))
    // (Maven Central wants each package to say its versions itself, or what they are from, and not to lean on what another one says.)
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
    // What reads a code does so on the device itself. (Google's ML Kit reads more of what is bent or blurred, and tells Google how
    // it is used.)
    implementation("androidx.camera:camera-camera2:1.7.0")
    implementation("androidx.camera:camera-lifecycle:1.7.0")
    implementation("androidx.camera:camera-view:1.7.0")
    implementation("com.google.zxing:core:3.5.3")
}
