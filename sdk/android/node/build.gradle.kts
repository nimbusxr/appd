// For an app that goes on with no connection: appd's edge host (framework/edge/), as a library inside the app. The app names this module, and that is all.
plugins { id("com.android.library") }

android {
    namespace = "us.nimbusxr.appd.node"
    compileSdk = 37
    defaultConfig { minSdk = 30; consumerProguardFiles("../../../framework/edge/phone/keep.pro") }
    // Built by the app's build.sh, for the processors it is for.
    sourceSets["main"].jniLibs.directories.add("native")
}

dependencies { api(project(":appd")) }

// What the edge host needs of Android to check a certificate, and that the app may talk to its own node without HTTPS.
apply(from = "../../../framework/edge/phone/network.gradle")
