// (The libraries that settings.gradle.kts includes take their plugins from here, in the same versions.)
plugins {
    id("com.android.application") version "9.5.3"
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"
    id("org.jetbrains.kotlin.plugin.serialization") version "2.5.0" apply false
}

android {
    namespace = "dev.appd.starter"
    compileSdk = 37
    defaultConfig { minSdk = 30; targetSdk = 37 }
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":appd-camera"))
    implementation(project(":appd-compose"))
    implementation(project(":appd-node"))
    implementation(project(":appd-scene"))
}
