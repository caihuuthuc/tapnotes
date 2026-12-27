plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "io.tapnotes.app"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "io.tapnotes.app"
        minSdk = 26
        targetSdk = 37
        // The number of commits, so that every release can update the one before it.
        versionCode = providers.exec { commandLine("git", "rev-list", "--count", "HEAD") }
            .standardOutput.asText.get().trim().toInt()
        versionName = "1.0"
    }

    buildTypes {
        debug {
            // x86_64 is the emulator.
            ndk {
                abiFilters += listOf("arm64-v8a", "x86_64")
            }
        }
        release {
            ndk {
                abiFilters += "arm64-v8a"
            }
            // Off: shrinking only the library packages crashed at launch (IllegalAccessError),
            // and shrinking everything needs keep rules for JNA and the UniFFI bindings.
            optimization {
                enable = false
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    buildFeatures {
        compose = true
    }
    testOptions.unitTests {
        isIncludeAndroidResources = true
        all {
            // The tests run the real Rust code, built for this PC: cargo build -p tapnotes-ffi
            val target = System.getenv("CARGO_TARGET_DIR") ?: "target"
            val library = rootDir.parentFile.resolve(target).resolve("debug")
            it.systemProperty("jna.library.path", library.path)
            it.inputs.files(library.resolve("tapnotes_ffi.dll")).withPropertyName("rustLibrary")
        }
    }
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    // JNA as an AAR, so the APK gets its Android native library.
    implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")
    debugImplementation(libs.androidx.compose.ui.tooling)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    testImplementation(platform(libs.androidx.compose.bom))
    testImplementation(libs.androidx.compose.ui.test.junit4)
    testImplementation(libs.junit)
    testImplementation(libs.robolectric)
    // The plain jar, for its Windows native library.
    testImplementation("net.java.dev.jna:jna:${libs.versions.jna.get()}")
}