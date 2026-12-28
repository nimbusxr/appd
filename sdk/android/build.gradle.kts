// The appd SDK for Android. It draws nothing: `starters/compose` is a library that draws with it.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.serialization")
}

android {
    namespace = "us.nimbusxr.appd"
    compileSdk = 37
    defaultConfig { minSdk = 30; consumerProguardFiles("../../framework/edge/phone/keep.pro") }
    // appd's edge host (framework/edge/), built by the app's build.sh for the processors it is for, and the class that starts it.
    sourceSets["main"].jniLibs.srcDir("build/native")
    sourceSets["main"].java.srcDir("../../framework/edge/phone/java")
    // The tests need no Android: what is asked of it there does nothing (`Log`, say).
    testOptions { unitTests.isReturnDefaultValues = true }
}

dependencies {
    api("org.jetbrains.kotlinx:kotlinx-serialization-json:1.12.0")
    api("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    implementation("com.squareup.okhttp3:okhttp:4.12.1")
    testImplementation("junit:junit:4.13.2")
}

tasks.withType<Test>().configureEach { inputs.files("../schemas/conditions.json") }

// What the device host needs of Android to check a certificate, and that the app may talk to its own node without HTTPS.
apply(from = "../../framework/edge/phone/network.gradle")
