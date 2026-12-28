// What an app's settings.gradle.kts applies to build against appd from its folder: where appd's modules are, and where what they need comes from.
// Then `implementation(project(":appd-compose"))` is all the app names.
val here = buildscript.sourceFile!!.parentFile

dependencyResolutionManagement {
    repositories {
        google(); mavenCentral()
        // Where the authors of rustls keep the one library of theirs that is for Android; nothing else is taken from there.
        exclusiveContent {
            forRepository { maven("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/") }
            filter { includeModule("org.rustls", "rustls-platform-verifier") }
        }
    }
}
for ((name, at) in listOf("appd" to "sdk/android", "appd-blocks" to "sdk/android/blocks", "appd-node" to "sdk/android/node", "appd-camera" to "sdk/android/camera", "appd-scene" to "sdk/android/scene", "appd-compose" to "starters/compose")) {
    include(":$name")
    project(":$name").projectDir = here.resolve("../../$at").canonicalFile
}
