import com.android.build.api.dsl.ApplicationExtension
import com.android.build.gradle.AppExtension
import org.gradle.api.DefaultTask
import org.gradle.api.Plugin
import org.gradle.api.Project
import org.gradle.kotlin.dsl.configure
import org.gradle.kotlin.dsl.getByType

const val TASK_GROUP = "rust"

open class Config {
  lateinit var rootDirRel: String
}

open class RustPlugin : Plugin<Project> {
  private lateinit var config: Config

  override fun apply(project: Project) =
      with(project) {
        config = extensions.create("rust", Config::class.java)

        val defaultAbiList = listOf("arm64-v8a", "armeabi-v7a", "x86", "x86_64")
        val abiList = (findProperty("abiList") as? String)?.split(',') ?: defaultAbiList

        val defaultArchList = listOf("arm64", "arm", "x86", "x86_64")
        val archList = (findProperty("archList") as? String)?.split(',') ?: defaultArchList

        val targetsList =
            (findProperty("targetList") as? String)?.split(',')
                ?: listOf("aarch64", "armv7", "i686", "x86_64")

        extensions.configure<ApplicationExtension> {
          if (!flavorDimensions.contains("abi")) {
            flavorDimensions.add("abi")
          }
          productFlavors {
            val universalFlavor = findByName("universal") ?: create("universal")
            universalFlavor.apply {
              dimension = "abi"
              ndk { abiFilters += abiList }
            }
            abiList.forEachIndexed { index, arch ->
              val archFlavor = findByName(arch) ?: create(arch)
              archFlavor.apply {
                dimension = "abi"
                ndk { abiFilters.add(abiList[index]) }
              }
            }
          }
        }

        afterEvaluate {
          val appExtension = extensions.getByType(AppExtension::class.java)
          appExtension.applicationVariants.all {
            val variant = this
            val buildType = variant.buildType.name
            val isRelease = buildType == "release"

            val channelFlavor = variant.productFlavors.find { it.dimension == "channel" }?.name
            val abiFlavor =
                variant.productFlavors.find { it.dimension == "abi" }?.name ?: "universal"
            val flavorForEnv =
                channelFlavor
                    ?: System.getenv("WAYPOINTS_FLAVOR")
                    ?: if (isRelease) "stable" else "development"

            val variantSuffix =
                variant.name.replace(abiFlavor, "", ignoreCase = true).replaceFirstChar {
                  it.uppercase()
                }

            val universalBuildTask =
                tasks
                    .maybeCreate(
                        "rustBuildUniversal$variantSuffix",
                        DefaultTask::class.java,
                    )
                    .apply {
                      group = TASK_GROUP
                      description =
                          "Build dynamic library in $buildType mode for variant ${variant.name}"
                    }

            for (targetPair in targetsList.withIndex()) {
              val targetName = targetPair.value
              val targetArch = archList[targetPair.index]
              val targetArchCapitalized = targetArch.replaceFirstChar { it.uppercase() }

              val targetBuildTask =
                  project.tasks
                      .maybeCreate(
                          "rustBuild$targetArchCapitalized$variantSuffix",
                          BuildTask::class.java,
                      )
                      .apply {
                        group = TASK_GROUP
                        description =
                            "Build dynamic library in $buildType mode for $targetArch (${variant.name})"
                        rootDirRel = config.rootDirRel
                        target = targetName
                        release = isRelease
                        this.channelFlavor = flavorForEnv
                      }

              universalBuildTask.dependsOn(targetBuildTask)

              if (abiFlavor == targetArch || abiFlavor == "universal") {
                tasks
                    .matching { task ->
                      val name = task.name
                      (name.startsWith("merge") &&
                          (name.endsWith("JniLibFolders") || name.endsWith("NativeLibs"))) &&
                          name.contains(variant.name, ignoreCase = true)
                    }
                    .configureEach {
                      dependsOn(targetBuildTask)
                    }
              }
            }
          }
        }
      }
}
