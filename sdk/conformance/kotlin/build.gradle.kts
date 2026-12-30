plugins { kotlin("multiplatform") version "2.5.0" }
kotlin {
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)
    wasmWasi { nodejs(); binaries.executable() }
    sourceSets.commonMain.dependencies { implementation("us.nimbusxr.appd:component:1.0.0"); implementation("us.nimbusxr.appd:pieces:1.0.0") }
}
