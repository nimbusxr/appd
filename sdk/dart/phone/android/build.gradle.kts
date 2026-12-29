plugins { id("com.android.library"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "us.nimbusxr.appd.phone"; compileSdk = 36
    // (From there on a phone asks for its owner in one way.)
    defaultConfig { minSdk = 30 }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
kotlin {
    compilerOptions { jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 }
    // The way outside and back is that of the SDK for Android.
    sourceSets["main"].kotlin.srcDir("src/visit/kotlin")
}
