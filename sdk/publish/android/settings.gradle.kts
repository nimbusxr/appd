// The libraries for Android with no app around them: for pack.mjs, which publishes them.
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
apply(from = "../../../starters/compose/appd.settings.gradle.kts")
rootProject.name = "publish"
