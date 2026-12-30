plugins {
    id("com.android.application")
}

android {
    namespace = "dev.omnilet.demo"
    compileSdk = 35
    buildToolsVersion = "35.0.0"

    defaultConfig {
        applicationId = "dev.omnilet.demo"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            val requestedAbi = providers.gradleProperty("omniletAbi").orNull
            if (requestedAbi != null) {
                abiFilters += requestedAbi
            } else {
                abiFilters += listOf("x86_64", "arm64-v8a")
            }
        }
    }

    buildTypes {
        getByName("debug") {
            isMinifyEnabled = false
        }
    }

    flavorDimensions += "engine"
    productFlavors {
        create("standard") {
            dimension = "engine"
            versionNameSuffix = "-standard"
        }
        create("lite") {
            dimension = "engine"
            versionNameSuffix = "-lite"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets["main"].assets.srcDir("../../../examples/demo-app")
    sourceSets["main"].jniLibs.srcDir("src/main/jniLibs")

    val runtimeDist = rootProject.file("../../runtime/dist")
    val runtimeAssetsDir = layout.buildDirectory.dir("generated/omniletRuntimeAssets")
    val copyRuntimeAssets = tasks.register<Copy>("copyRuntimeAssets") {
        from(runtimeDist) {
            include("omnilet-runtime.js")
        }
        into(runtimeAssetsDir)
    }
    val fixturePackageDir = providers.gradleProperty("omniletPackageDir").orNull
    val hmiPackageDir = providers.gradleProperty("omniletHmiDir").orNull
    val fixtureAssetsRoot = layout.buildDirectory.dir("generated/omniletFixtureAssets")
    val stageFixturePackage = tasks.register("stageFixturePackage") {
        doLast {
            val root = fixtureAssetsRoot.get().asFile
            root.deleteRecursively()
            if (fixturePackageDir != null) {
                val src = file(fixturePackageDir)
                if (!src.isDirectory) {
                    throw GradleException("omniletPackageDir not found: $src")
                }
                copy {
                    from(src)
                    into(root.resolve("package"))
                }
            }
            if (hmiPackageDir != null) {
                val src = file(hmiPackageDir)
                if (!src.isDirectory) {
                    throw GradleException("omniletHmiDir not found: $src")
                }
                copy {
                    from(src)
                    into(root.resolve("hmi"))
                }
            }
        }
    }
    val fontAssetRoot = layout.buildDirectory.dir("generated/omniletFontAssets")
    val stageFontAsset = tasks.register<Copy>("stageFontAsset") {
        from(rootProject.file("../../crates/omnilet-hmi-render/assets/fonts")) {
            include("NotoSansCJKsc-*.otf")
        }
        into(fontAssetRoot.map { it.dir("omnilet-fonts") })
    }
    sourceSets["main"].assets.srcDir(runtimeAssetsDir.get().asFile)
    sourceSets["main"].assets.srcDir(fixtureAssetsRoot.get().asFile)
    sourceSets["main"].assets.srcDir(fontAssetRoot.get().asFile)
    tasks.named("preBuild") {
        dependsOn(copyRuntimeAssets, stageFixturePackage, stageFontAsset)
    }
    tasks.matching { it.name.startsWith("merge") && it.name.endsWith("Assets") }.configureEach {
        dependsOn(stageFontAsset)
    }
}
