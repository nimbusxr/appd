plugins {
    kotlin("multiplatform") version "2.5.0"
    kotlin("plugin.serialization") version "2.5.0"
}
group = "us.nimbusxr.appd"
kotlin {
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)
    wasmWasi { nodejs() }
    sourceSets.commonMain.dependencies { api("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0") }
}
