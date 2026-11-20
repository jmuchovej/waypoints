import com.android.build.api.dsl.ApplicationExtension
import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import java.io.File
import java.io.FileInputStream
import java.util.Properties

plugins {
  id("com.android.application")
  id("org.jetbrains.kotlin.android")
  id("rust")
}

val tauriProperties =
    Properties().apply {
      val propFile = file("tauri.properties")
      if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
      }
    }

val keystoreProperties = 
  Properties().apply {
    val keystorePath = System.getenv("ANDROID_KEYSTORE_PATH")
    if (keystorePath != null) {
      val propFile = File(keystorePath)
      require(propFile.exists()) {
        "ANDROID_KEYSTORE_PATH points at $keystorePath, which does not exist."
      }
      propFile.inputStream().use { load(it) }
    }
  }

android {
  //noinspection GradleDependency
  compileSdk = libs.versions.compileSdk.get().toInt()
  ndkVersion = libs.versions.ndk.get()
  buildToolsVersion = libs.versions.buildTools.get()
  namespace = "so.waypoints"
  defaultConfig {
    manifestPlaceholders["usesCleartextTraffic"] = "false"
    applicationId = "so.waypoints"
    
    minSdk = libs.versions.minSdk.get().toInt()
    //noinspection OldTargetApi
    targetSdk = libs.versions.targetSdk.get().toInt()
    
    versionCode =
        (System.getenv("WAYPOINTS_BUILD_CODE")?.takeIf { it.isNotBlank() }
                ?: tauriProperties.getProperty("tauri.android.versionCode", "1"))
            .toInt()
    // Rendered the way TestFlight renders iOS's pair of fields — `0.1.0
    // (2026.10.10)` — so the two stores show the same thing. The prerelease
    // is dropped: the flavor already says which channel this is.
    versionName =
        System.getenv("WAYPOINTS_VERSION")
            ?.takeIf { it.isNotBlank() }
            ?.let { version ->
              val release = version.substringBefore('-').substringBefore('+')
              val build = version.substringAfter('+', "")
              if (build.isEmpty()) release else "$release ($build)"
            } ?: tauriProperties.getProperty("tauri.android.versionName", "1.0")
  }

  extensions.configure<ApplicationExtension> {
    flavorDimensions.add("channel")
    productFlavors {
      create("development") {
        dimension = "channel"
        applicationIdSuffix = ".dev"
      }
      create("preview") {
        dimension = "channel"
        applicationIdSuffix = ".preview"
      }
      create("nightly") {
        dimension = "channel"
        applicationIdSuffix = ".nightly"
      }
      create("stable") {
        dimension = "channel"
      }
    }
  }

  if (!keystoreProperties.isEmpty) {
    signingConfigs {
      create("release") {
        keyAlias = keystoreProperties["keyAlias"] as String
        keyPassword = keystoreProperties["password"] as String
        storeFile = file(keystoreProperties["storeFile"] as String)
        storePassword = keystoreProperties["password"] as String
      }
    }
  }

  buildTypes {
    getByName("debug") {
      applicationIdSuffix = ".debug"
      manifestPlaceholders["usesCleartextTraffic"] = "true"
      isDebuggable = true
      isJniDebuggable = true
      isMinifyEnabled = false
      packaging {
        jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
        jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
        jniLibs.keepDebugSymbols.add("*/x86/*.so")
        jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
      }
    }
    getByName("release") {
      isMinifyEnabled = true
      isShrinkResources = true
      proguardFiles(
          *fileTree(".") { include("**/*.pro") }
              .plus(getDefaultProguardFile("proguard-android-optimize.txt"))
              .toList()
              .toTypedArray()
      )
      signingConfigs.findByName("release")?.let {
        signingConfig = it
      }
    }
  }
  compileOptions {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
  }
  kotlin { compilerOptions { jvmTarget.set(JvmTarget.JVM_17) } }
  buildFeatures { buildConfig = true }
}

rust { rootDirRel = "../../../" }

dependencies {
  implementation("androidx.webkit:webkit:1.14.0")
  implementation("androidx.appcompat:appcompat:1.7.1")
  implementation("androidx.activity:activity-ktx:1.10.1")
  implementation("com.google.android.material:material:1.12.0")
  testImplementation("junit:junit:4.13.2")
  androidTestImplementation("androidx.test.ext:junit:1.1.4")
  androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

@Suppress("AvoidApplyPluginMethod") apply(from = "tauri.build.gradle.kts")
