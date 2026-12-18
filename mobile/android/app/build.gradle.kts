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
            abiFilters += listOf("x86_64")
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
    val fixtureAssetsRoot = layout.buildDirectory.dir("generated/omniletFixtureAssets")
    val stageFixturePackage = tasks.register("stageFixturePackage") {
        doLast {
            if (fixturePackageDir != null) {
                val src = file(fixturePackageDir)
                if (!src.isDirectory) {
                    throw GradleException("omniletPackageDir not found: $src")
                }
                val dst = fixtureAssetsRoot.get().asFile.resolve("package")
                dst.deleteRecursively()
                copy {
                    from(src)
                    into(dst)
                }
            }
        }
    }
    sourceSets["main"].assets.srcDir(runtimeAssetsDir)
    sourceSets["main"].assets.srcDir(fixtureAssetsRoot)
    tasks.named("preBuild") {
        dependsOn(copyRuntimeAssets, stageFixturePackage)
    }
}
