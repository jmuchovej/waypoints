import java.io.File
import javax.inject.Inject
import org.apache.tools.ant.taskdefs.condition.Os
import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.file.ProjectLayout
import org.gradle.api.logging.LogLevel
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Optional
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations

abstract class BuildTask : DefaultTask() {
  @get:Inject abstract val execOperations: ExecOperations

  @get:Inject abstract val projectLayout: ProjectLayout

  @Input var rootDirRel: String? = null

  @Input var target: String? = null

  @Input var release: Boolean? = null

  @Input @Optional var channelFlavor: String? = null

  @TaskAction
  fun assemble() {
    val executable = findCargoExecutable()
    try {
      runTauriCli(executable)
    } catch (e: Exception) {
      if (Os.isFamily(Os.FAMILY_WINDOWS)) {
        // Try different Windows-specific extensions
        val fallbacks =
            listOf(
                "$executable.exe",
                "$executable.cmd",
                "$executable.bat",
            )

        var lastException: Exception = e
        for (fallback in fallbacks) {
          try {
            runTauriCli(fallback)
            return
          } catch (fallbackException: Exception) {
            lastException = fallbackException
          }
        }
        throw lastException
      } else {
        throw e
      }
    }
  }

  fun findCargoExecutable(): String {
    System.getenv("CARGO")
        ?.takeIf { File(it).exists() }
        ?.let {
          return it
        }

    val pathDirs = (System.getenv("PATH") ?: "").split(File.pathSeparatorChar)
    for (dir in pathDirs) {
      val cargoFile = File(dir, if (Os.isFamily(Os.FAMILY_WINDOWS)) "cargo.exe" else "cargo")
      if (cargoFile.exists() && cargoFile.canExecute()) {
        return cargoFile.absolutePath
      }
    }
    return "cargo"
  }

  fun runTauriCli(executable: String) {
    val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
    val target = target ?: throw GradleException("target cannot be null")
    val release = release ?: throw GradleException("release cannot be null")
    val tauriArgs = listOf("tauri", "android", "android-studio-script")

    val flavor =
        System.getenv("WAYPOINTS_FLAVOR")
            ?: channelFlavor
            ?: (if (release) "stable" else "development")
    val isBuild = release || System.getenv("WAYPOINTS_BUILD") == "1"

    execOperations
        .exec {
          workingDir(File(projectLayout.projectDirectory.asFile, rootDirRel))
          executable(executable)
          args(tauriArgs)
          environment("WAYPOINTS_FLAVOR", flavor)
          if (isBuild) {
            environment("WAYPOINTS_BUILD", "1")
          }
          if (logger.isEnabled(LogLevel.DEBUG)) {
            args("-vv")
          } else if (logger.isEnabled(LogLevel.INFO)) {
            args("-v")
          }
          if (release) {
            args("--release")
          }
          args(listOf("--target", target))
        }
        .assertNormalExitValue()
  }
}
