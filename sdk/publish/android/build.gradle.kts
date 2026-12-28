// (The libraries that settings.gradle.kts includes take their plugins from here, in the versions the apps have. The one for applications brings the one
// for libraries.)
plugins {
    id("com.android.application") version "9.5.3" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0" apply false
    id("org.jetbrains.kotlin.plugin.serialization") version "2.5.0" apply false
}
