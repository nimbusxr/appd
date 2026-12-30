plugins { kotlin("multiplatform") version "2.5.0" }
group = "us.nimbusxr.appd"
kotlin {
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)
    wasmWasi { nodejs() }
    // (The SDK beside it, whichever version stands here. Where it is published, sdk/publish/pack.mjs says which one it was released with.)
    sourceSets.commonMain.dependencies { api("us.nimbusxr.appd:component:${findProperty("appd.sdk") ?: "1.0.0"}") }
}
