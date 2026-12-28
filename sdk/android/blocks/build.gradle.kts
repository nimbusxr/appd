// Draws what a component made of blocks, in Jetpack Compose, on the appd SDK for Android.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "us.nimbusxr.appd.blocks"
    compileSdk = 37
    defaultConfig { minSdk = 30 }
    buildFeatures { compose = true }
    testOptions { unitTests.isReturnDefaultValues = true }
}

dependencies {
    api(project(":appd"))
    api(platform("androidx.compose:compose-bom:2026.09.00"))
    // The platform's own switches, sliders and fields.
    implementation("androidx.compose.material3:material3")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
    implementation("com.squareup.okhttp3:okhttp:4.12.1")
    // What Compose brings along by itself, in the versions that an app of today has: so each is there once, and tested as it runs.
    constraints {
        api("androidx.activity:activity-compose:1.13.1")
        api("androidx.core:core-ktx:1.19.0")
        api("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
        api("androidx.tracing:tracing:1.3.0")
    }
    testImplementation("junit:junit:4.13.2")
}

// What the test goes through is said once, for both phones.
tasks.withType<Test>().configureEach { inputs.files("../../schemas/widths.json", "../../schemas/conditions.json", "../../schemas/typed.json", "../../schemas/days.json") }
