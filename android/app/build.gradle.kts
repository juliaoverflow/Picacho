// Picacho's Android app: a NativeActivity that loads libpicacho.so (src/android.rs).
// The Rust library is built by scripts/build-android.sh into src/main/jniLibs.

import com.android.build.api.variant.FilterConfiguration

plugins {
    id("com.android.application")
}

// The version comes from Cargo.toml, so the APK always matches the crate.
val cargoVersion: String = run {
    val manifest = rootProject.file("../Cargo.toml").readText()
    Regex("""(?m)^version\s*=\s*"([^"]+)"""").find(manifest)!!.groupValues[1]
}

// versionCode: MMmmpp + a two-digit pre-release slot (99 for a release, N for
// -beta.N / -rc.N), times ten plus an ABI digit (F-Droid's convention).
// So 0.2.0-beta.1 < 0.2.0 < 0.2.1-beta.1, and each ABI's APK has its own code.
val baseVersionCode: Int = run {
    val match = Regex("""^(\d+)\.(\d+)\.(\d+)(?:-[A-Za-z]+\.?(\d+))?""").find(cargoVersion)
        ?: error("Cannot parse the version $cargoVersion")
    val (major, minor, patch, pre) = match.destructured
    val preSlot = if (pre.isEmpty()) 99 else pre.toInt().coerceIn(1, 98)
    ((major.toInt() * 100 + minor.toInt()) * 100 + patch.toInt()) * 100 + preSlot
}
// The rolling beta (PICACHO_CHANNEL=beta) is its own app, "Picacho Beta",
// installed beside the release. It has no version number: its versionName is
// "Beta Build" and its versionCode the CI run number (PICACHO_BUILD_NUMBER),
// which only grows.
val beta: Boolean = System.getenv("PICACHO_CHANNEL") == "beta"
val versionBase: Int = if (beta) {
    System.getenv("PICACHO_BUILD_NUMBER")?.toIntOrNull() ?: error("A beta build needs PICACHO_BUILD_NUMBER")
} else {
    baseVersionCode
}
val abiDigits = mapOf("armeabi-v7a" to 1, "arm64-v8a" to 2, "x86" to 3, "x86_64" to 4)
val abis = (findProperty("picacho.abis") as String? ?: "arm64-v8a,x86_64").split(",")

android {
    namespace = "tech.pinal.picacho"
    compileSdk = 36

    defaultConfig {
        applicationId = if (beta) "tech.pinal.picacho.beta" else "tech.pinal.picacho"
        minSdk = 26
        targetSdk = 36
        versionName = if (beta) "Beta Build" else cargoVersion
        versionCode = versionBase * 10
        manifestPlaceholders["appLabel"] = if (beta) "Picacho Beta" else "Picacho"
        // The accounts Picacho's sources show as in the system's apps
        // (Bridge.java): of this app's own type, so the beta's are apart.
        resValue("string", "bridge_account_type", applicationId!!)
        resValue("string", "bridge_account_label", if (beta) "Picacho Beta" else "Picacho")
    }

    // Release signing comes from the environment (CI secrets); without it
    // the release APK is signed with the debug key so it still installs.
    val keystore = System.getenv("PICACHO_KEYSTORE")
    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = file(keystore)
                storePassword = System.getenv("PICACHO_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("PICACHO_KEY_ALIAS")
                keyPassword = System.getenv("PICACHO_KEY_PASSWORD")
            }
        }
    }

    // Two builds of the same app: "fdroid", free software only (published
    // to F-Droid and GitHub), and "play", which adds Google's ML Kit for
    // translating mail on the device where Google Play services are
    // installed, and its GenAI summarization (Gemini Nano) for summarizing
    // mail on phones with AICore (src/play/java/.../Translation.java and
    // Summarize.java; src/fdroid has the same classes without them).
    // The account type and name the bridge's accounts have (resValue above).
    buildFeatures {
        resValues = true
    }

    flavorDimensions += "store"
    productFlavors {
        create("fdroid") {
            dimension = "store"
        }
        create("play") {
            dimension = "store"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    splits {
        abi {
            isEnable = true
            reset()
            include(*abis.toTypedArray())
            isUniversalApk = false
        }
    }

    packaging {
        // The Rust library is already stripped by its release profile; keep
        // debug symbols out of the APK either way.
        jniLibs.keepDebugSymbols.clear()
    }

    // F-Droid's index lists dependency metadata Google signs into APKs; leave it out.
    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }
}

androidComponents {
    onVariants { variant ->
        variant.outputs.forEach { output ->
            val abi = output.filters.find { it.filterType == FilterConfiguration.FilterType.ABI }?.identifier
            val digit = abiDigits[abi] ?: 0
            output.versionCode.set(versionBase * 10 + digit)
        }
    }
}

dependencies {
    // Translating mail on the device (src/play/java/.../Translation.java).
    "playImplementation"("com.google.mlkit:translate:17.0.3")
    // Summarizing mail with Gemini Nano (src/play/java/.../Summarize.java).
    "playImplementation"("com.google.mlkit:genai-summarization:1.0.0-beta1")
    // Writing help's rewriting and proofreading (src/manage/compose_assist).
    "playImplementation"("com.google.mlkit:genai-rewriting:1.0.0-beta1")
    "playImplementation"("com.google.mlkit:genai-proofreading:1.0.0-beta1")
    // Writing help's suggested replies, through Gemini Nano's Prompt API. It
    // brings genai-common 1.0.0-beta5 for the features above too (a superset
    // of beta1's: its callbacks' methods only became default ones), and
    // kotlinx-coroutines, which needs kotlin-stdlib 2.x (the BOM below).
    "playImplementation"("com.google.mlkit:genai-prompt:1.0.0-beta5")
    // Its androidx dependencies bring kotlin-stdlib (which has the jdk7/jdk8
    // classes in it) beside kotlin-stdlib-jdk7/jdk8 1.6 (which have the same
    // classes): the BOM puts all three at one version, where the jdk7/jdk8
    // artifacts are empty. 2.4.0 is the stdlib genai-prompt is built with.
    "playImplementation"(platform("org.jetbrains.kotlin:kotlin-bom:2.4.0"))
    "playImplementation"("com.google.android.gms:play-services-base:18.11.1")
}
