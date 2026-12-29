// A piece that shows things in three dimensions: by itself, so that an app without one has no word about it. It draws with OpenGL ES, which every phone has.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "us.nimbusxr.appd.scene"
    compileSdk = 37
    defaultConfig { minSdk = 30 }
    buildFeatures { compose = true }
    // The scene as a view, without a word of Compose: what draws its screens otherwise (Flutter, say) takes that folder alone.
    sourceSets["main"].kotlin.directories.add("src/view/kotlin")
}

dependencies {
    api(project(":appd-blocks"))
    // (Maven Central wants each package to say its versions itself, or what they are from, and not to lean on what another one says.)
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.foundation:foundation")
    testImplementation("junit:junit:4.13.2")
}
