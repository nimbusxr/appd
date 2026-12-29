// The appd SDK for Android. It draws nothing: `starters/compose` is a library that draws with it.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.serialization")
}

android {
    namespace = "us.nimbusxr.appd"
    compileSdk = 37
    defaultConfig { minSdk = 30 }
    // What starts appd's edge host, where the app has one (node/).
    sourceSets["main"].java.srcDir("../../framework/edge/phone/java")
    // How somebody gets to an address outside and back: the same in the SDKs for Flutter and React Native.
    sourceSets["main"].kotlin.directories += "src/visit/kotlin"
    // The tests need no Android: what is asked of it there does nothing (`Log`, say).
    testOptions { unitTests.isReturnDefaultValues = true }
}

dependencies {
    api("org.jetbrains.kotlinx:kotlinx-serialization-json:1.12.0")
    api("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    implementation("com.squareup.okhttp3:okhttp:4.12.1")
    testImplementation("junit:junit:4.13.2")
}

tasks.withType<Test>().configureEach { inputs.files("../schemas/conditions.json", "../schemas/visits.json") }
