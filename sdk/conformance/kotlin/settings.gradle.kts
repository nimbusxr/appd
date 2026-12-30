pluginManagement { repositories { mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { mavenCentral() } }
rootProject.name = "conformance"
includeBuild("../../kotlin")
// (Gradle calls a build by its folder, and there is one of that name already.)
includeBuild("../../../starters/pieces/kotlin") { name = "pieces" }
