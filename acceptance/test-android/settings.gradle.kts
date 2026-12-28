// The apps that only scenarios on Android open, on appd's SDK and a UI library, each from where it is kept.
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
apply(from = "../../starters/compose/appd.settings.gradle.kts")
rootProject.name = "starter"
