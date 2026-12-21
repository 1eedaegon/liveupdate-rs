import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.KotlinVersion
import org.gradle.testing.jacoco.tasks.JacocoCoverageVerification
import org.gradle.testing.jacoco.tasks.JacocoReport

plugins {
    id("com.android.library")
    id("jacoco")
}

android {
    namespace = "io.github.eedaegon.liveupdate"
    compileSdk = 37

    defaultConfig {
        minSdk = 26
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
        // What a host compiles against (LU-AAR-4). The plugin writes the AAR's own compileSdk unless told,
        // and the AAR asks nothing of a host's android.jar beyond API 36.
        aarMetadata {
            minCompileSdk = 36
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
        // The test package targets what a host does. Without this it would target minSdk, where Android applies
        // none of the rules a host is under: an exact alarm, for one, would need no permission.
        targetSdk = 36
    }

    buildTypes {
        debug {
            enableAndroidTestCoverage = true
            enableUnitTestCoverage = true
        }
    }

    // A directory, not a provider: the plugin takes no provider here from 9.0 on, and buildNativeTest is
    // made a dependency of the merge below.
    sourceSets.getByName("androidTest") {
        jniLibs.srcDir(layout.buildDirectory.dir("native-test-libs").get().asFile)
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
        // A host on Kotlin 2.2 reads the AAR's classes, and the standard library 2.2 that the README names runs
        // them, whichever compiler builds the AAR (LU-COMPAT-8).
        languageVersion = KotlinVersion.KOTLIN_2_2
        apiVersion = KotlinVersion.KOTLIN_2_2
    }
}

dependencies {
    // What a watch application brings for the Ongoing Activity (WearOngoing.kt). The AAR compiles against it
    // and does not bring it.
    compileOnly("androidx.wear:wear-ongoing:1.1.1")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20261213")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.wear:wear-ongoing:1.1.1")
}

// The Rust library of the instrumentation tests (android/native-test). Options:
//   -Pliveupdate.nativeAbis=x86_64        the ABIs to build (default: arm64-v8a,x86_64)
//   -Pliveupdate.nativeCoverage=true      build it with -C instrument-coverage (tests/android/run.sh)
// armeabi-v7a is for a device with a 32-bit userspace, as a Wear OS watch has, and is built only when named.
val nativeAbis = providers.gradleProperty("liveupdate.nativeAbis").orElse("arm64-v8a,x86_64")
val nativeCoverage = providers.gradleProperty("liveupdate.nativeCoverage").orElse("false")
val nativeTargets = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86_64" to "x86_64-linux-android",
)

val buildNativeTest = tasks.register<Exec>("buildNativeTest") {
    val nativeOutput = layout.buildDirectory.dir("native-test-libs")
    val cargoTarget = layout.buildDirectory.dir("native-test-target")
    val abis = nativeAbis.get().split(",").map(String::trim).filter(String::isNotEmpty)
    val coverage = nativeCoverage.get().toBoolean()
    require(abis.isNotEmpty() && abis.all(nativeTargets::containsKey)) { "unknown ABI in ${nativeAbis.get()}" }
    inputs.files(
        fileTree("native-test/src"),
        file("native-test/Cargo.toml"),
        file("native-test/Cargo.lock"),
        rootProject.fileTree("src"),
        rootProject.file("Cargo.toml"),
        rootProject.file("Cargo.lock"),
    )
    inputs.property("abis", abis)
    inputs.property("coverage", coverage)
    outputs.dir(nativeOutput)
    val output = nativeOutput.get().asFile
    doFirst { output.deleteRecursively() }
    environment("CARGO_TARGET_DIR", cargoTarget.get().asFile.absolutePath)
    if (coverage) {
        for (abi in abis) {
            val triple = nativeTargets.getValue(abi).uppercase().replace("-", "_")
            environment("CARGO_TARGET_${triple}_RUSTFLAGS", "-C instrument-coverage")
        }
    }
    commandLine(
        listOf("cargo", "ndk") +
            abis.flatMap { listOf("-t", it) } +
            listOf("-o", nativeOutput.get().asFile.absolutePath, "build", "--locked") +
            (if (coverage) listOf("--features", "coverage") else emptyList()) +
            listOf("--manifest-path", file("native-test/Cargo.toml").absolutePath),
    )
}

tasks.matching { it.name == "mergeDebugAndroidTestJniLibFolders" }.configureEach {
    dependsOn(buildNativeTest)
}

// Kotlin coverage of the unit tests and of the instrumentation run on a device. tests/android/run.sh
// runs the instrumentation and pulls its execution data to build/outputs/code_coverage/device/.
val coverageClasses = fileTree(layout.buildDirectory.dir("intermediates/built_in_kotlinc/debug/compileDebugKotlin/classes"))
val deviceCoverage = layout.buildDirectory.dir("outputs/code_coverage/device")
val coverageData = fileTree(layout.buildDirectory) {
    include("outputs/unit_test_code_coverage/**/*.exec", "outputs/code_coverage/device/*.ec")
}

tasks.register<JacocoReport>("coverageReport") {
    dependsOn("testDebugUnitTest")
    classDirectories.setFrom(coverageClasses)
    sourceDirectories.setFrom(files("src/main/java"))
    executionData.setFrom(coverageData)
    reports {
        xml.required.set(true)
        html.required.set(true)
    }
}

tasks.register<JacocoCoverageVerification>("coverageVerification") {
    dependsOn("coverageReport")
    classDirectories.setFrom(coverageClasses)
    executionData.setFrom(coverageData)
    val device = deviceCoverage
    doFirst {
        val pulled = device.get().asFile.listFiles { file -> file.extension == "ec" }.orEmpty()
        check(pulled.isNotEmpty()) {
            "No instrumentation coverage in ${device.get().asFile}: run tests/android/run.sh on an emulator first"
        }
    }
    violationRules {
        rule {
            limit {
                counter = "LINE"
                minimum = "0.95".toBigDecimal()
            }
        }
    }
}
