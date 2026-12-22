package kr.lpmbox.helper

import android.annotation.SuppressLint
import android.content.Context
import android.content.IntentSender
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.os.Binder
import android.os.Build
import android.os.IBinder
import android.os.Looper
import kotlin.system.exitProcess

object Main {

    private const val DELETE_SYSTEM_APP = 0x00000004

    private const val INSTALLER_PACKAGE = "com.android.shell"

    private const val POST_UNINSTALL_SETTLE_MS = 1500L

    @JvmStatic
    fun main(args: Array<String>) {
        val exitCode = try {
            dispatch(args)
        } catch (t: Throwable) {
            System.err.println("lpmbox-helper: fatal ${t.stackTraceToString()}")
            1
        }
        exitProcess(exitCode)
    }

    private fun dispatch(args: Array<String>): Int {
        if (args.isEmpty()) return usage()
        return when (args[0]) {
            "uninstall" -> runUninstall(args.drop(1))
            "version" -> { println("1"); 0 }
            else -> usage()
        }
    }

    private fun usage(): Int {
        System.err.println("usage: lpmbox-helper (uninstall <package>... | version)")
        return 2
    }

    private fun runUninstall(packages: List<String>): Int {
        if (packages.isEmpty()) return usage()
        var allOk = true
        val pm = systemContext().packageManager
        val installer = openPrivilegedInstaller(userId = 0)
        for (pkg in packages) {
            val ok = try {
                uninstallOne(pm, installer, pkg)
            } catch (t: Throwable) {
                println("$pkg FAIL ${t.javaClass.simpleName}: ${t.message}")
                false
            }
            if (!ok) allOk = false
        }
        return if (allOk) 0 else 1
    }

    private fun uninstallOne(
        pm: PackageManager,
        installer: PackageInstaller,
        packageName: String,
    ): Boolean {
        val info: ApplicationInfo = try {
            pm.getApplicationInfo(packageName, PackageManager.MATCH_UNINSTALLED_PACKAGES)
        } catch (e: PackageManager.NameNotFoundException) {
            println("$packageName OK (already-absent)")
            return true
        }

        val flags = if ((info.flags and ApplicationInfo.FLAG_SYSTEM) != 0) DELETE_SYSTEM_APP else 0
        val sender = disposableIntentSender()

        PackageInstaller::class.java
            .getMethod(
                "uninstall",
                String::class.java,
                Int::class.javaPrimitiveType,
                IntentSender::class.java
            )
            .invoke(installer, packageName, flags, sender)

        Thread.sleep(POST_UNINSTALL_SETTLE_MS)

        val stillInstalled = try {
            val fresh = pm.getApplicationInfo(packageName, 0)
            fresh.packageName == packageName
        } catch (e: PackageManager.NameNotFoundException) {
            false
        }

        if (stillInstalled) {
            println("$packageName FAIL still-installed-after-uninstall")
            return false
        }
        println("$packageName OK")
        return true
    }

    @SuppressLint("PrivateApi", "DiscouragedPrivateApi")
    private fun openPrivilegedInstaller(userId: Int): PackageInstaller {
        val serviceManager = Class.forName("android.os.ServiceManager")
        val packageBinder = serviceManager
            .getMethod("getService", String::class.java)
            .invoke(null, "package") as IBinder

        val iPackageManagerStub = Class.forName("android.content.pm.IPackageManager\$Stub")
        val iPackageManagerClass = Class.forName("android.content.pm.IPackageManager")
        val iPackageManager = iPackageManagerStub
            .getMethod("asInterface", IBinder::class.java)
            .invoke(null, packageBinder)

        val iPackageInstallerClass = Class.forName("android.content.pm.IPackageInstaller")
        val iPackageInstallerStub = Class.forName("android.content.pm.IPackageInstaller\$Stub")

        val installerRaw = iPackageManagerClass
            .getMethod("getPackageInstaller")
            .invoke(iPackageManager)

        val installerBinder = iPackageInstallerClass
            .getMethod("asBinder")
            .invoke(installerRaw) as IBinder

        val privilegedInstaller = iPackageInstallerStub
            .getMethod("asInterface", IBinder::class.java)
            .invoke(null, installerBinder)

        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            PackageInstaller::class.java
                .getConstructor(
                    iPackageInstallerClass,
                    String::class.java,
                    String::class.java,
                    Int::class.javaPrimitiveType
                )
                .newInstance(privilegedInstaller, INSTALLER_PACKAGE, null, userId)
        } else {
            PackageInstaller::class.java
                .getConstructor(
                    iPackageInstallerClass,
                    String::class.java,
                    Int::class.javaPrimitiveType
                )
                .newInstance(privilegedInstaller, INSTALLER_PACKAGE, userId)
        }
    }

    @SuppressLint("DiscouragedPrivateApi")
    private fun disposableIntentSender(): IntentSender {
        val dummy = object : Binder() {}
        return IntentSender::class.java
            .getConstructor(IBinder::class.java)
            .newInstance(dummy)
    }

    @SuppressLint("PrivateApi")
    private fun systemContext(): Context {
        if (Looper.getMainLooper() == null) {
            @Suppress("DEPRECATION")
            Looper.prepareMainLooper()
        }
        val activityThreadClass = Class.forName("android.app.ActivityThread")
        val activityThread = activityThreadClass
            .getMethod("systemMain")
            .invoke(null)
        return activityThreadClass
            .getMethod("getSystemContext")
            .invoke(activityThread) as Context
    }
}
