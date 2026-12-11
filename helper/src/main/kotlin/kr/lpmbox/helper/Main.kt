/*
 * LPMBox OTA 제거용 보조 모듈 — Lenovo OTA 패키지를 user 0 에서 완전 제거한다.
 *
 * ADB shell 명령으로는 PackageInstaller 에 DELETE_SYSTEM_APP(0x4) 플래그를 넘길 수 없어
 * `pm uninstall --user 0` 이 Lenovo 시스템 앱에서 "only root can delete system app" 로 거부된다.
 * 이 모듈은 /data/local/tmp 에 복사된 뒤 `app_process` 로 shell UID 로 로드되어,
 * Android 프레임워크의 IPackageInstaller 바인더를 직접 호출해 DELETE_SYSTEM_APP 플래그로 제거한다.
 * 설치(install) 가 아니라 CLASSPATH 임시 로드이므로 PackageManager 에 흔적이 남지 않는다.
 *
 * 호출 방법:
 *     adb push lpmbox-helper.apk /data/local/tmp/lpmbox-helper.apk
 *     adb shell CLASSPATH=/data/local/tmp/lpmbox-helper.apk app_process /system/bin \
 *         kr.lpmbox.helper.Main uninstall com.lenovo.ota com.tblenovo.lenovowhatsnew com.lenovo.tbengine
 *     adb shell rm /data/local/tmp/lpmbox-helper.apk
 *
 * 출력: 패키지별 한 줄 "<pkg> OK" 또는 "<pkg> FAIL <reason>"
 */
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

    /** PackageManager 의 숨겨진 플래그: 시스템 앱을 user 0 에서 제거 (shell UID 에게 허용됨) */
    private const val DELETE_SYSTEM_APP = 0x00000004

    /** PackageInstaller 호출자 식별자 — app_process 는 shell UID 로 돌므로 "com.android.shell" 사용 */
    private const val INSTALLER_PACKAGE = "com.android.shell"

    /** uninstall 호출 후 Android 가 반영할 시간 */
    private const val POST_UNINSTALL_SETTLE_MS = 1500L

    @JvmStatic
    fun main(args: Array<String>) {
        val exitCode = try {
            dispatch(args)
        } catch (t: Throwable) {
            System.err.println("lpmbox-helper: fatal ${t.stackTraceToString()}")
            1
        }
        // app_process 는 non-daemon 쓰레드가 남으면 종료를 안 하므로 명시적 exit.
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

    /**
     * 한 패키지를 user 0 에서 제거한다.
     *   1) 패키지 메타를 읽어 시스템 앱 여부로 flags 결정
     *   2) PackageInstaller.uninstall() 호출 (결과 Intent 는 더미 Binder 로 흘려보냄)
     *   3) 짧게 기다린 뒤 ApplicationInfo 로 user 0 에 아직 남았는지 확인
     */
    private fun uninstallOne(
        pm: PackageManager,
        installer: PackageInstaller,
        packageName: String,
    ): Boolean {
        val info: ApplicationInfo = try {
            pm.getApplicationInfo(packageName, PackageManager.MATCH_UNINSTALLED_PACKAGES)
        } catch (e: PackageManager.NameNotFoundException) {
            // user 0 에 원래 없었거나 이미 지워진 상태 — 성공으로 간주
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
            // user 0 에서 installed=false 로 꺼져 있으면 flags 에 FLAG_INSTALLED 비트가 떨어진다
            // 다만 일부 API 레벨은 이 비트를 노출하지 않으므로, MATCH_UNINSTALLED_PACKAGES 없이
            // 기본 쿼리로 못 찾히면 user 0 에서 제거된 것으로 본다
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

    /**
     * shell UID 권한으로 PackageInstaller 인스턴스를 만든다.
     * - ServiceManager.getService("package") 로 IPackageManager 바인더 획득
     * - 거기서 IPackageInstaller 바인더 얻기
     * - SDK 버전별로 다른 PackageInstaller 생성자 호출
     */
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

        // Android 12 (API 31) 이상은 (IPackageInstaller, String, String, int) 생성자
        // 그 이전은 (IPackageInstaller, String, int) 생성자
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

    /**
     * 결과 콜백이 필요 없을 때 넘기는 더미 IntentSender.
     * IntentSender(IBinder) 는 hidden constructor 라 reflection 으로 불러야 한다.
     * PackageInstaller 는 결과를 이 Binder 로 보내지만 우리는 수신 안 함 —
     * 대신 uninstallOne() 에서 getApplicationInfo 로 상태를 직접 확인한다.
     */
    @SuppressLint("DiscouragedPrivateApi")
    private fun disposableIntentSender(): IntentSender {
        val dummy = object : Binder() { /* no-op */ }
        return IntentSender::class.java
            .getConstructor(IBinder::class.java)
            .newInstance(dummy)
    }

    /**
     * ActivityThread.systemMain() 을 통해 system Context 를 얻는다.
     * app_process 환경에서는 Activity 가 없으므로 이게 유일한 Context 획득 경로.
     * Looper 가 없으면 미리 준비한다.
     */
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
