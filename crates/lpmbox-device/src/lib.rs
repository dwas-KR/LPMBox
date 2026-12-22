use adb_client::usb::{find_all_connected_adb_devices, ADBUSBDevice};
use adb_client::{ADBDeviceExt, RebootType};
use lpmbox_core::{app_paths, LpmError, PreloaderDetectResult, Result, RomRegion};
use nusb::transfer::{Buffer, Bulk, In, Out};
use nusb::Endpoint;
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::thread;
use std::time::{Duration, Instant};
use std::sync::mpsc;

#[cfg(windows)]
mod preloader_windows;

mod slot_a_workflow;
pub use slot_a_workflow::{SlotAStageRoute, run_current_slot_a_stage_v2};
mod partition_edl;
pub use partition_edl::{verify_partition_mtk_device, request_partition_preloader_edl, prepare_partition_preloader_serial, request_partition_preloader_edl_for_serial, recover_partition_after_failure};
pub mod lenovo_cn_rom;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const ADB_UNAUTHORIZED_GUIDE: &str =
    "[안내] PC(노트북)와 연결한 태블릿의 잠금 해제 → 메시지 창 왼쪽 중간 체크 박스 체크 → 오른쪽 하단 Allow(허용)를 터치해주세요.";

const PRELOADER_TOKENS: &[&str] = &[
    "MediaTek PreLoader USB VCOM (Android)",
    "MediaTek PreLoader USB VCOM",
    "MediaTek PreLoader USB",
    "MediaTek PreLoader",
    "PreLoader",
    "MediaTek",
    "MediaTek USB",
    "PreLoader USB",
];

const PRELOADER_POLL_INTERVAL_MS: u64 = 20;
const PRELOADER_REBOOT_RETRY: Duration = Duration::from_secs(5);
const PRELOADER_REBOOT_GRACE: Duration = Duration::from_secs(15);
const PRELOADER_BOOT_GRACE: Duration = Duration::from_secs(35);
const PRELOADER_MAX_REBOOTS: u32 = 2;

const ADB_SERVER_ADDR: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5037);
const ADB_SERVER_PROBE_TIMEOUT: Duration = Duration::from_millis(150);
const ADB_WAIT_TIMEOUT: Duration = Duration::from_secs(120);
const SLOT_A_ADB_WAIT_TIMEOUT: Duration = Duration::from_secs(80);
const ADB_POLL_INTERVAL: Duration = Duration::from_secs(1);
const ADB_CONNECT_RETRY_ATTEMPTS: usize = 3;
const ADB_CONNECT_RETRY_BACKOFF: Duration = Duration::from_millis(150);
const SPINNER_FRAMES: [&str; 4] = ["│", "╱", "━", "╲"];
const INTERNAL_SPINNER_PREFIX: &str = "\u{001e}LPMBOX_SPINNER\u{001f}";

const FASTBOOT_USB_CLASS: u8 = 0xFF;
const FASTBOOT_USB_SUBCLASS: u8 = 0x42;
const FASTBOOT_USB_PROTOCOL: u8 = 0x03;
const ADB_USB_PROTOCOL: u8 = 0x01;
const ADB_CNXN: u32 = 0x4e58_4e43;
const ADB_AUTH: u32 = 0x4854_5541;
const ADB_MAX_PAYLOAD: usize = 1024 * 1024;
const ADB_REPLY_TIMEOUT: Duration = Duration::from_millis(1500);
const ADB_RESTART_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Debug, Clone)]
pub struct AdbDeviceProbe {
    pub android_version: Option<String>,
    pub android_major: Option<u32>,
    pub platform: String,
    pub model: String,
    pub region: RomRegion,
    pub current_slot: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DashboardDeviceInfo {
    pub connected: bool,
    pub country_code: String,
    pub locale: String,
    pub serial_number: String,
    pub original_rom: String,
    pub model_name: String,
    pub product_device: String,
    pub platform: String,
    pub installed_rom: String,
    pub firmware_version: String,
    pub widevine_level: String,
    pub android_version: String,
    pub slot_suffix: String,
    pub hardware_info: String,
    pub battery_level: Option<u8>,
    pub uptime_display: String,
    pub ap_chipset: String,
    pub ota_status: String,
}

impl Default for DashboardDeviceInfo {
    fn default() -> Self {
        Self {
            connected: false,
            country_code: "알 수 없음".to_string(),
            locale: "알 수 없음".to_string(),
            serial_number: "알 수 없음".to_string(),
            original_rom: "알 수 없음".to_string(),
            model_name: "알 수 없음".to_string(),
            product_device: "알 수 없음".to_string(),
            platform: "알 수 없음".to_string(),
            installed_rom: "알 수 없음".to_string(),
            firmware_version: "알 수 없음".to_string(),
            widevine_level: "알 수 없음".to_string(),
            android_version: "알 수 없음".to_string(),
            slot_suffix: "알 수 없음".to_string(),
            hardware_info: "알 수 없음".to_string(),
            battery_level: None,
            uptime_display: "알 수 없음".to_string(),
            ap_chipset: "알 수 없음".to_string(),
            ota_status: "알 수 없음".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
enum AdbUsbState {
    Ready,
    Unauthorized,
    ServerBlocking,
    NoDevice,
    Error(String),
}

pub fn terminate_adb_fastboot_processes() {
    if cfg!(windows) {
        let _ = hidden_command_output("taskkill", &["/F", "/IM", "adb.exe"]);
        let _ = hidden_command_output("taskkill", &["/F", "/IM", "fastboot.exe"]);
    }
}

pub fn probe_adb_device_for_convert_wipe<F>(on_log: F) -> Result<AdbDeviceProbe>
where F: FnMut(String) {
    probe_adb_device_for_convert_wipe_inner(false, on_log)
}

pub fn probe_adb_device_for_android14_supported_rom<F>(on_log: F) -> Result<AdbDeviceProbe>
where F: FnMut(String) {
    probe_adb_device_for_convert_wipe_inner(true, on_log)
}
pub fn probe_adb_device_for_android14_convert_trial<F>(on_log: F) -> Result<AdbDeviceProbe>
where F: FnMut(String) {
    probe_adb_device_for_android14_supported_rom(on_log)
}

fn android_major_permitted_for_probe(major: u32, allow_android14_convert_trial: bool) -> bool {
    major > 14 || (allow_android14_convert_trial && major == 14)
}

#[cfg(test)]
mod android14_convert_probe_policy_tests {
    use super::*;

    #[test]
    fn original_adb_probe_rejects_android_14_and_older() {
        for major in [9, 12, 13, 14] {
            assert!(!android_major_permitted_for_probe(major, false));
        }
        for major in [15, 16, 17] {
            assert!(android_major_permitted_for_probe(major, false));
        }
    }

    #[test]
    fn experimental_probe_allows_only_android_14_extra() {
        assert!(!android_major_permitted_for_probe(13, true));
        assert!(android_major_permitted_for_probe(14, true));
        assert!(android_major_permitted_for_probe(15, true));
    }
}

fn probe_adb_device_for_convert_wipe_inner<F>(
    allow_android14_convert_trial: bool,
    mut on_log: F,
) -> Result<AdbDeviceProbe>
where F: FnMut(String) {
    prepare_adb_usb_environment();

    on_log(spinner_log(
        "adb_detect_start",
        "[ADB] 기기 감지 │",
    ));

    on_log(ADB_UNAUTHORIZED_GUIDE.to_string());

    wait_for_adb_device_ready(&mut on_log)?;

    on_log(spinner_log(
        "adb_detect_start",
        "[ADB] 기기 감지 완료",
    ));

    let android_version = empty_to_none(adb_shell_checked("getprop ro.build.version.release")?);
    let android_major = android_version
        .as_deref()
        .and_then(|value| value.split('.').next())
        .and_then(|value| value.parse::<u32>().ok());

    if let Some(major) = android_major {
        on_log(format!("[ADB] Android 버전: {major}"));

        if !android_major_permitted_for_probe(major, allow_android14_convert_trial) {
            return Err(LpmError::Adb(format!(
                "Android {major} 기기는 이 작업의 지원 범위가 아닙니다. Android 14 이상 ROM 작업은 모델·플랫폼·지역 검사 후 허용됩니다."
            )));
        }
        if major == 14 && allow_android14_convert_trial {
            on_log(
                "[ADB] Android 14 기기 확인: 지원되는 MT6897/MT6835 모델·플랫폼·ROM 지역 조합인지 이후 단계에서 검증합니다."
                .to_string()
            );
        }
    } else {
        on_log("[ADB] Android 버전 감지 실패".to_string());
    }

    let platform = adb_shell_checked("getprop ro.vendor.mediatek.platform")?
        .trim()
        .to_string();

    if platform.is_empty() || !platform.to_uppercase().starts_with("MT") {
        return Err(LpmError::Adb(format!(
            "MediaTek platform 감지 실패 또는 MTK 기기가 아닙니다: {platform}"
        )));
    }

    on_log(format!("[ADB] platform: {platform}"));

    let mut model = adb_shell_checked("getprop ro.product.model")?
        .trim()
        .to_string();

    if model.is_empty() {
        model = adb_shell_checked("getprop ro.vendor.config.lgsi.hw.version")
            .unwrap_or_default()
            .trim()
            .to_string();
    }

    if model.is_empty() {
        model = "UNKNOWN".to_string();
    }

    on_log(format!("[ADB] model: {model}"));

    let region_raw = adb_shell_checked("getprop ro.config.zui.region")?;
    let region = normalize_region(&region_raw);

    on_log(format!("[ADB] region: {}", region_label(region)));

    let firmware_version = ["ro.build.display.id",
                            "ro.build.version.incremental",
                            "ro.build.id"]
        .iter()
        .find_map(|prop| {
            let value = adb_shell_checked(&format!("getprop {prop}")).ok()?;
            let trimmed = value.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        })
        .unwrap_or_else(|| "UNKNOWN".to_string());

    on_log(format!("[ADB] 펌웨어 버전: {firmware_version}"));

    if let Some(marker) = detect_seller_rom_marker() {
        on_log(format!("[ADB] 셀러롬 패턴 감지: {marker}"));
        return Err(LpmError::SellerRomDetected(model));
    }

    let current_slot = adb_get_slot_suffix_checked().ok().flatten();

    Ok(AdbDeviceProbe {
        android_version,
        android_major,
        platform,
        model,
        region,
        current_slot,
    })
}

const SELLER_ROM_MARKERS: &[&str] = &["TB373FU_PRC", "TB336FU_PRC"];
const SELLER_ROM_PROPS: &[&str] = &[
    "ro.build.version.incremental",
    "ro.vendor_dlkm.build.version.incremental",
    "ro.vendor.build.version.incremental",
    "ro.system.build.version.incremental",
    "ro.build.display.id",
    "ro.odm_dlkm.build.version.incremental",
    "ro.system_ext.build.version.incremental",
];

fn detect_seller_rom_marker() -> Option<String> {
    for key in SELLER_ROM_PROPS {
        let Ok(raw) = adb_shell_checked(&format!("getprop {key}")) else {
            continue;
        };
        let value = raw.trim();
        if value.is_empty() {
            continue;
        }
        for marker in SELLER_ROM_MARKERS {
            if value.contains(marker) {
                return Some((*marker).to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod seller_rom_marker_tests {
    use super::SELLER_ROM_MARKERS;

    fn first_marker_in(value: &str) -> Option<&'static str> {
        SELLER_ROM_MARKERS
            .iter()
            .copied()
            .find(|marker| value.contains(marker))
    }

    #[test]
    fn genuine_prc_build_ids_are_not_flagged() {
        for value in [
            "TB335FC_CN_OPEN_USER_M1317.3_W_ZUXOS_1.5.10.172_ST_260429",
            "TB375FC_CN_OPEN_USER_M21.814_A16_ZUXOS_1.5.10.103_ST_260525",
            "ZUI_18.5.10.035_STV",
            "",
        ] {
            assert_eq!(first_marker_in(value), None, "{value}");
        }
    }

    #[test]
    fn seller_markers_match_as_substring() {
        assert_eq!(first_marker_in("TB373FU_PRC"), Some("TB373FU_PRC"));
        assert_eq!(
            first_marker_in("TB373FU_PRC_someone_rebrand_build_123"),
            Some("TB373FU_PRC"),
        );
        assert_eq!(first_marker_in("TB336FU_PRC"), Some("TB336FU_PRC"));
    }
}

pub fn run_current_slot_a_stage<F>(on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    run_current_slot_a_stage_with_adb_timeout(SLOT_A_ADB_WAIT_TIMEOUT, on_log)
}

pub fn run_current_slot_a_stage_with_adb_timeout<F>(
    adb_timeout: Duration,
    mut on_log: F,
) -> Result<()>
where
    F: FnMut(String),
{
    on_log(spinner_log(
        "adb_slot_detect",
        "[ADB] 기기를 감지하고 있습니다... │",
    ));

    wait_for_adb_device_ready_until(&mut on_log, adb_timeout)?;

    on_log(spinner_log(
        "adb_slot_detect",
        "[ADB] 기기 감지 완료",
    ));

    on_log(spinner_log(
        "adb_slot_set",
        "[ADB] ADB 명령어로 Slot 설정 중... │",
    ));

    let running_slot = adb_get_slot_suffix_checked()?;
    on_log(format!(
        "[ADB] ro.boot.slot_suffix (현재 실행 슬롯): {}",
        running_slot.as_deref().unwrap_or("UNKNOWN")
    ));

    let next_boot_slot = adb_shell_checked("bootctl get-active-boot-slot")
        .ok()
        .and_then(|raw| parse_bootctl_slot(&raw));
    let mut bootctl_ok = next_boot_slot == Some(0);

    if bootctl_ok {
        on_log("[ADB] Boot Control HAL 다음 부팅 슬롯 A 확인. 중복 변경 생략".into());
    } else {
        let is_ab = adb_shell_checked("bootctl get-number-slots")
            .ok()
            .is_some_and(|raw| raw.trim() == "2");
        let a_bootable = adb_shell_checked("bootctl is-slot-bootable 0")
            .ok()
            .is_some_and(|raw| raw.trim() == "1");

        if is_ab && a_bootable {
            for attempt in 1..=2 {
                let write_result = adb_shell_checked("bootctl set-active-boot-slot 0");
                let verified = adb_shell_checked("bootctl get-active-boot-slot")
                    .ok()
                    .and_then(|raw| parse_bootctl_slot(&raw));
                if verified == Some(0) {
                    bootctl_ok = true;
                    on_log(format!("[ADB] Boot Control HAL 슬롯 A 설정 및 재조회 성공 ({attempt}/2)"));
                    break;
                }
                match write_result {
                    Ok(output) => on_log(format!(
                        "[ADB] 슬롯 A 설정 결과를 검증할 수 없습니다 ({attempt}/2): {}",
                        if output.trim().is_empty() { "반환값 없음" } else { output.trim() }
                    )),
                    Err(err) => on_log(format!("[ADB] 슬롯 A 설정 실패 ({attempt}/2): {err}")),
                }
                if attempt < 2 {
                    thread::sleep(Duration::from_secs(1));
                }
            }
        } else {
            on_log("[ADB] A/B 슬롯 수 또는 슬롯 A 부팅 가능 여부를 HAL로 확인할 수 없어 ADB 슬롯 변경을 생략합니다.".into());
        }
    }
    if bootctl_ok {
        on_log(spinner_log("adb_slot_set", "[ADB] Boot Control HAL 슬롯 A 확인 완료"));
    } else {
        on_log(spinner_log(
            "adb_slot_set",
            "[ADB] HAL 슬롯 A 설정 미검증(ADB 권한 제한 가능). 기존 Fastboot 검증으로 진행합니다.",
        ));
    }

    on_log("[ADB] bootloader 모드 설정".to_string());
    adb_reboot_checked("bootloader")?;

    thread::sleep(Duration::from_secs(2));

    on_log(spinner_log(
        "fastboot_detect",
        "[Fastboot] 기기 감지 중... │",
    ));
    wait_for_fastboot_device(Duration::from_secs(60))?;
    on_log(spinner_log(
        "fastboot_detect",
        "[Fastboot] 기기 감지 완료",
    ));

    let current_slot = fastboot_get_current_slot().ok().flatten();

    if let Some(slot) = &current_slot {
        on_log(format!("[Fastboot] current-slot: {slot}"));
    } else {
        on_log("[Fastboot] current-slot 감지 실패, A로 설정합니다.".to_string());
    }

    run_fastboot_set_active_a_sequence(&mut on_log, true)?;

    on_log(spinner_log(
        "fastboot_reboot_bootloader",
        "[Fastboot] bootloader 재진입 후 Fastboot 재감지 중... │",
    ));

    let _ = fastboot_reboot_bootloader();

    thread::sleep(Duration::from_secs(2));

    wait_for_fastboot_device(Duration::from_secs(60))?;

    on_log(spinner_log(
        "fastboot_reboot_bootloader",
        "[Fastboot] bootloader 재진입 후 Fastboot 재감지 완료",
    ));

    run_fastboot_set_active_a_sequence(&mut on_log, false)?;

    let final_slot = fastboot_get_current_slot()?.unwrap_or_else(|| "UNKNOWN".to_string());

    on_log(format!("[Fastboot] current-slot 재확인: {final_slot}"));

    if final_slot != "_a" {
        let _ = fastboot_reboot();
        return Err(LpmError::Fastboot(format!(
            "slot A 변경 검증 실패 / 최종 current-slot={final_slot}. A/B 지원, 부트로더 잠금 또는 OEM 정책을 확인해주세요. 안전을 위해 ROM 설치를 중단했습니다."
        )));
    }

    on_log("[Fastboot] 확인 완료".to_string());
    on_log(spinner_log(
        "fastboot_stabilize",
        "[Fastboot] 안정화를 위해 5초 대기합니다... │",
    ));

    thread::sleep(Duration::from_secs(5));

    on_log(spinner_log(
        "fastboot_stabilize",
        "[Fastboot] 안정화 대기 완료",
    ));

    Ok(())
}

pub fn trigger_rom_install_reboot_commands<F>(mut on_log: F)
where
    F: FnMut(String),
{
    on_log(spinner_log(
        "reboot_device",
        "[ADB] adb reboot 1회 실행 중... │",
    ));

    let adb_reboot_ok = adb_reboot_checked("system").is_ok();

    on_log(spinner_log(
        "reboot_device",
        if adb_reboot_ok {
            "[ADB] adb reboot 1회 실행 완료"
        } else {
            "[ADB] adb reboot 1회 실행 실패, Fastboot 명령을 계속 시도합니다."
        },
    ));

    if adb_reboot_ok {
        on_log("[Fastboot] ADB 재부팅 명령 성공: 불필요한 fastboot reboot 생략".to_string());
        return;
    }

    on_log(spinner_log(
        "reboot_device",
        "[Fastboot] fastboot reboot 1회 실행 중... │",
    ));

    let fastboot_reboot_ok = fastboot_reboot().is_ok();

    on_log(spinner_log(
        "reboot_device",
        if fastboot_reboot_ok {
            "[Fastboot] fastboot reboot 1회 실행 완료"
        } else {
            "[Fastboot] fastboot reboot 1회 실행 실패, PreLoader 감지를 계속합니다."
        },
    ));
}

const LPMBOX_HELPER_APK: &[u8] = include_bytes!("../assets/lpmbox-helper.apk");
const HELPER_REMOTE_PATH: &str = "/data/local/tmp/lpmbox-helper.apk";
const HELPER_MAIN_CLASS: &str = "kr.lpmbox.helper.Main";
const HELPER_PACKAGE_NAME: &str = "kr.lpmbox.helper";

const OTA_PACKAGES: &[&str] = &[
    "com.lenovo.ota",
    "com.tblenovo.lenovowhatsnew",
    "com.lenovo.tbengine",
    "com.tblenovo.center",
];

#[derive(Debug, Clone)]
enum HelperUninstallOutcome {
    Removed,
    AlreadyAbsent,
    Failed(String),
}

fn uninstall_system_packages_via_helper<F>(
    packages: &[&str],
    on_log: &mut F,
) -> Result<Vec<(String, HelperUninstallOutcome)>>
where
    F: FnMut(String),
{
    on_log(format!(
        "[OTA] 보조 모듈 전송: {HELPER_REMOTE_PATH} ({} bytes)",
        LPMBOX_HELPER_APK.len()
    ));
    adb_push_checked(LPMBOX_HELPER_APK, HELPER_REMOTE_PATH)?;

    let pkgs_joined = packages.join(" ");
    let shell_cmd = format!(
        "CLASSPATH={HELPER_REMOTE_PATH} app_process /system/bin {HELPER_MAIN_CLASS} uninstall {pkgs_joined}"
    );
    on_log(format!("[OTA] 보조 모듈 실행: uninstall {pkgs_joined}"));
    let raw_output = adb_shell_checked(&shell_cmd);

    cleanup_helper_traces(on_log);

    let output = raw_output?;

    let mut results: Vec<(String, HelperUninstallOutcome)> = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        on_log(format!("[OTA] 보조 모듈 > {trimmed}"));
        let mut parts = trimmed.splitn(2, ' ');
        let pkg = parts.next().unwrap_or("").to_string();
        let rest = parts.next().unwrap_or("").trim();
        if pkg.is_empty() {
            continue;
        }
        let outcome = if rest.starts_with("OK (already-absent)") {
            HelperUninstallOutcome::AlreadyAbsent
        } else if rest.starts_with("OK") {
            HelperUninstallOutcome::Removed
        } else if let Some(reason) = rest.strip_prefix("FAIL") {
            HelperUninstallOutcome::Failed(reason.trim().to_string())
        } else {
            HelperUninstallOutcome::Failed(rest.to_string())
        };
        results.push((pkg, outcome));
    }

    Ok(results)
}

fn cleanup_helper_traces<F>(on_log: &mut F)
where
    F: FnMut(String),
{
    match adb_shell_checked(&format!("rm -f {HELPER_REMOTE_PATH}")) {
        Ok(_) => on_log(format!("[OTA] 임시 파일 삭제: {HELPER_REMOTE_PATH}")),
        Err(err) => on_log(format!(
            "[OTA] 임시 파일 삭제 실패 (수동 삭제 권장): {HELPER_REMOTE_PATH} / {err}"
        )),
    }

    let check = adb_shell_checked(&format!("pm list packages {HELPER_PACKAGE_NAME}"))
        .unwrap_or_default();
    let installed = check
        .lines()
        .any(|l| l.trim() == format!("package:{HELPER_PACKAGE_NAME}"));
    if installed {
        on_log(format!(
            "[OTA] 보조 모듈 패키지 흔적 발견 → 제거 ({HELPER_PACKAGE_NAME})"
        ));
        match adb_shell_checked(&format!("pm uninstall {HELPER_PACKAGE_NAME}")) {
            Ok(output) if adb_shell_reports_success(&output) => {
                on_log(format!("[OTA] 보조 모듈 패키지 제거 완료: {HELPER_PACKAGE_NAME}"));
            }
            Ok(output) => on_log(format!(
                "[OTA] 보조 모듈 패키지 제거 확인 필요: {}",
                output.trim()
            )),
            Err(err) => on_log(format!("[OTA] 보조 모듈 패키지 제거 실패: {err}")),
        }
    } else {
        on_log("[OTA] 보조 모듈 패키지 흔적 없음 확인".to_string());
    }
}

#[derive(Debug, Clone)]
enum PackageRemovalOutcome {
    RemovedViaPm,
    AlreadyAbsent,
    Disabled { detail: String },
    Failed { detail: String },
}

fn adb_shell_reports_success(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("Success"))
}

fn package_present_for_user_zero(package: &str) -> bool {
    let out = adb_shell_checked(&format!("pm list packages --user 0 {package}"))
        .unwrap_or_default();
    let needle = format!("package:{package}");
    out.lines().any(|line| line.trim() == needle)
}

fn uninstall_user_zero_package(package: &str) -> PackageRemovalOutcome {
    let uninstall = adb_shell_checked(&format!("pm uninstall --user 0 {package}"));
    let last_detail = match &uninstall {
        Ok(output) if adb_shell_reports_success(output) => {
            return PackageRemovalOutcome::RemovedViaPm;
        }
        Ok(output) => output.trim().to_string(),
        Err(err) => err.to_string(),
    };

    if !package_present_for_user_zero(package) {
        return PackageRemovalOutcome::AlreadyAbsent;
    }

    let disable = adb_shell_checked(&format!("pm disable-user --user 0 {package}"));
    match disable {
        Ok(output) if !output.to_ascii_lowercase().contains("failure") => {
            PackageRemovalOutcome::Disabled {
                detail: output.trim().to_string(),
            }
        }
        Ok(output) => PackageRemovalOutcome::Failed {
            detail: format!("제거={last_detail} / 비활성화={}", output.trim()),
        },
        Err(err) => PackageRemovalOutcome::Failed {
            detail: format!("제거={last_detail} / 비활성화={err}"),
        },
    }
}

pub fn disable_ota_updates<F>(mut on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    prepare_adb_usb_environment();

    on_log(spinner_log("ota_adb_detect", "[OTA] USB ADB 기기 감지 중... │"));
    on_log(ADB_UNAUTHORIZED_GUIDE.to_string());
    wait_for_adb_device_ready(&mut on_log)?;
    on_log(spinner_log("ota_adb_detect", "[OTA] USB ADB 기기 감지 완료"));

    let mut cleanup = RoutineCleanup::with_usb_data_off(&mut on_log);

    on_log("[OTA] 업데이트 자동 동작을 비활성화합니다.".to_string());

    let settings = [
        ("global", "ota_disable_automatic_update", "1"),
        ("global", "setup_wizard_privacy_auto_update", "0"),
        ("global", "setup_wizard_privacy_ota_key", "0"),
        ("system", "ota_network_permission", "0"),
        ("secure", "lenovo_ota_new_version_found", "0"),
    ];

    for (scope, key, value) in settings {
        let command = format!("settings put {scope} {key} {value}");

        match adb_shell_checked(&command) {
            Ok(_) => on_log(format!("[OTA] 설정 적용: {scope} {key}={value}")),
            Err(err) => on_log(format!("[OTA] 설정 적용 실패: {scope} {key} / {err}")),
        }
    }

    on_log("[OTA] 업데이트 관련 패키지를 제거합니다.".to_string());

    let helper_results = match uninstall_system_packages_via_helper(OTA_PACKAGES, &mut on_log) {
        Ok(results) => results,
        Err(err) => {
            on_log(format!(
                "[OTA] 보조 모듈 경로 실패 (shell 폴백으로 전환): {err}"
            ));
            Vec::new()
        }
    };

    for package in OTA_PACKAGES {
        let helper_outcome = helper_results
            .iter()
            .find(|(pkg, _)| pkg.as_str() == *package);

        match helper_outcome {
            Some((_, HelperUninstallOutcome::Removed)) => {
                on_log(format!("[OTA] 패키지 완전 제거: {package}"));
                continue;
            }
            Some((_, HelperUninstallOutcome::AlreadyAbsent)) => {
                on_log(format!("[OTA] 패키지 user 0에 이미 없음: {package}"));
                continue;
            }
            Some((_, HelperUninstallOutcome::Failed(reason))) => {
                on_log(format!(
                    "[OTA] 1차 제거 실패 ({reason}), 보조 경로 시도: {package}"
                ));
            }
            None => {
                on_log(format!("[OTA] 1차 결과 없음, 보조 경로 시도: {package}"));
            }
        }

        match uninstall_user_zero_package(package) {
            PackageRemovalOutcome::RemovedViaPm => {
                on_log(format!("[OTA] 패키지 제거 (pm uninstall): {package}"));
            }
            PackageRemovalOutcome::AlreadyAbsent => {
                on_log(format!("[OTA] 패키지 user 0에 이미 없음: {package}"));
            }
            PackageRemovalOutcome::Disabled { detail } => {
                if detail.is_empty() {
                    on_log(format!("[OTA] 패키지 비활성화: {package}"));
                } else {
                    on_log(format!("[OTA] 패키지 비활성화: {package} / {detail}"));
                }
            }
            PackageRemovalOutcome::Failed { detail } => {
                on_log(format!("[OTA] 패키지 처리 확인 필요: {package} / {detail}"));
            }
        }
    }

    cleanup.restore_usb_mode(&mut on_log);
    drop(cleanup);
    let _ = kill_adb_server_direct();
    Ok(())
}

pub fn enable_ota_updates<F>(mut on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    prepare_adb_usb_environment();

    on_log(spinner_log("ota_adb_detect", "[OTA] USB ADB 기기 감지 중... │"));
    on_log(ADB_UNAUTHORIZED_GUIDE.to_string());
    wait_for_adb_device_ready(&mut on_log)?;
    on_log(spinner_log("ota_adb_detect", "[OTA] USB ADB 기기 감지 완료"));

    let region_raw = adb_shell_checked("getprop ro.config.zui.region").unwrap_or_default();
    let region = region_raw.trim().to_ascii_uppercase();
    if !region.is_empty() {
        on_log(format!("[OTA] 기기에 설치된 ROM 타입: {region}"));
    }

    on_log("[OTA] 업데이트 관련 패키지를 복원합니다.".to_string());

    for package in OTA_PACKAGES {
        let install_command = format!("cmd package install-existing --user 0 {package}");
        match adb_shell_checked(&install_command) {
            Ok(output) => {
                let trimmed = output.trim();
                if trimmed.is_empty() {
                    on_log(format!("[OTA] 패키지 복원: {package}"));
                } else {
                    on_log(format!("[OTA] 패키지 복원: {package} / {trimmed}"));
                }
            }
            Err(err) => on_log(format!("[OTA] 패키지 복원 확인 필요: {package} / {err}")),
        }
    }

    for package in OTA_PACKAGES {
        let enable_command = format!("pm enable --user 0 {package}");
        match adb_shell_checked(&enable_command) {
            Ok(output) => {
                let trimmed = output.trim();
                if trimmed.is_empty() {
                    on_log(format!("[OTA] 패키지 활성화: {package}"));
                } else {
                    on_log(format!("[OTA] 패키지 활성화: {package} / {trimmed}"));
                }
            }
            Err(err) => on_log(format!("[OTA] 패키지 활성화 확인 필요: {package} / {err}")),
        }
    }

    on_log("[OTA] 설정 → 시스템 업데이트에서 OTA 상태를 확인해주세요.".to_string());

    let _ = kill_adb_server_direct();
    Ok(())
}

fn prepare_adb_usb_environment() {
    configure_stable_adb_vendor_keys();
    terminate_adb_fastboot_processes();

    if adb_server_running() {
        let _ = kill_adb_server_direct();
    }
}

fn configure_stable_adb_vendor_keys() {
    let Ok(key_path) = AdbManager::ensure_key_path() else {
        return;
    };

    let Some(key_dir) = key_path.parent() else {
        return;
    };

    unsafe {
        std::env::set_var("ADB_VENDOR_KEYS", key_dir);
    }
}

fn adb_usb_candidate_exists() -> Result<bool> {
    let devices = find_all_connected_adb_devices()
        .map_err(|err| LpmError::Adb(format!("ADB USB 기기 검색 실패: {err}")))?;

    Ok(!devices.is_empty())
}

fn wait_for_adb_device_ready<F>(on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    if !adb_usb_candidate_exists()? {
        return Err(LpmError::Adb(
            "NO_USB_ADB_DEVICE: 태블릿 확인에 실패했습니다, 올바른 데이터 케이블을 사용해주세요."
                .to_string(),
        ));
    }

    wait_for_adb_device_ready_until(on_log, ADB_WAIT_TIMEOUT)
}

fn wait_for_adb_device_ready_until<F>(on_log: &mut F, timeout: Duration) -> Result<()>
where
    F: FnMut(String),
{
    let deadline = Instant::now() + timeout;
    let mut spinner_index = 0usize;
    let mut current_state = "ADB USB 기기 감지 대기 중입니다.".to_string();

    loop {
        let frame = SPINNER_FRAMES[spinner_index % SPINNER_FRAMES.len()];
        spinner_index = spinner_index.wrapping_add(1);

        on_log(spinner_log(
            "adb_usb",
            &format!("[ADB] USB ADB 권한 요청/감지 중... {frame}"),
        ));

        if adb_usb_candidate_exists().unwrap_or(false) {
            current_state = match probe_adb_usb_state_once() {
                AdbUsbState::Ready => {
                    on_log(spinner_log("adb_usb", "[ADB] USB ADB 연결 완료"));
                    return Ok(());
                }

                AdbUsbState::NoDevice => "ADB USB 기기 감지 대기 중입니다.".to_string(),

                AdbUsbState::Unauthorized => "태블릿 화면의 USB 디버깅 허용을 확인하세요.".to_string(),

                AdbUsbState::ServerBlocking => {
                    let _ = kill_adb_server_direct();
                    "외부 adb server가 USB ADB 인터페이스를 점유 중입니다.".to_string()
                }

                AdbUsbState::Error(err) => err,
            };
        }

        if Instant::now() >= deadline {
            if current_state.contains("감지 대기") {
                return Err(LpmError::Adb(
                    "NO_USB_ADB_DEVICE: 태블릿 확인에 실패했습니다, 올바른 데이터 케이블을 사용해주세요."
                        .to_string(),
                ));
            }

            return Err(LpmError::Adb(format!(
                "ADB 기기 감지 시간 초과. 마지막 상태: {current_state}"
            )));
        }

        thread::sleep(ADB_POLL_INTERVAL);
    }
}

fn probe_adb_usb_state_once() -> AdbUsbState {
    let mut adb = AdbManager::new();

    match adb.check_device_state() {
        Ok(state) => state,
        Err(err) => AdbUsbState::Error(err.to_string()),
    }
}

fn spinner_log(key: &str, message: &str) -> String {
    format!("{INTERNAL_SPINNER_PREFIX}{key}|{message}")
}

fn adb_shell_checked(command: &str) -> Result<String> {
    let mut adb = AdbManager::new();

    match adb.check_device_state()? {
        AdbUsbState::Ready => adb.shell(command),
        AdbUsbState::Unauthorized => Err(LpmError::Adb(ADB_UNAUTHORIZED_GUIDE.to_string())),
        AdbUsbState::ServerBlocking => Err(LpmError::Adb(
            "외부 adb server가 USB ADB 인터페이스를 점유 중입니다.".to_string(),
        )),
        AdbUsbState::NoDevice => Err(LpmError::Adb(
            "USB ADB 기기를 찾지 못했습니다.".to_string(),
        )),
        AdbUsbState::Error(err) => Err(LpmError::Adb(err)),
    }
}

fn adb_push_checked(source: impl Read, remote_path: &str) -> Result<()> {
    let mut adb = AdbManager::new();

    match adb.check_device_state()? {
        AdbUsbState::Ready => adb.push(source, remote_path),
        AdbUsbState::Unauthorized => Err(LpmError::Adb(ADB_UNAUTHORIZED_GUIDE.to_string())),
        AdbUsbState::ServerBlocking => Err(LpmError::Adb(
            "외부 adb server가 USB ADB 인터페이스를 점유 중입니다.".to_string(),
        )),
        AdbUsbState::NoDevice => Err(LpmError::Adb(
            "USB ADB 기기를 찾지 못했습니다.".to_string(),
        )),
        AdbUsbState::Error(err) => Err(LpmError::Adb(err)),
    }
}

fn parse_bootctl_slot(value: &str) -> Option<u8> {
    match value.trim() {
        "0" => Some(0),
        "1" => Some(1),
        _ => None,
    }
}

pub fn read_running_slot_for_lk_backup<F>(mut on_log: F) -> Result<String>
where F: FnMut(String) {
    wait_for_adb_device_ready_until(&mut on_log, Duration::from_secs(120))?;
    let slot = adb_get_slot_suffix_checked()?
        .ok_or_else(|| LpmError::Adb(
            "ro.boot.slot_suffix가 _a/_b로 확인되지 않아 LK 리드백을 중단합니다.".into()
        ))?;
    on_log(format!("[LK] Android ro.boot.slot_suffix={slot}, 대상 파티션=lk{slot}"));
    Ok(format!("lk{slot}"))
}

fn adb_get_slot_suffix_checked() -> Result<Option<String>> {
    let value = adb_shell_checked("getprop ro.boot.slot_suffix")?;

    match value.trim() {
        "_a" | "a" => Ok(Some("_a".to_string())),
        "_b" | "b" => Ok(Some("_b".to_string())),
        _ => Ok(None),
    }
}

pub fn adb_reboot_checked(target: &str) -> Result<()> {
    let mut adb = AdbManager::new();

    match adb.check_device_state()? {
        AdbUsbState::Ready => adb.reboot(target),
        AdbUsbState::Unauthorized => Err(LpmError::Adb(ADB_UNAUTHORIZED_GUIDE.to_string())),
        AdbUsbState::ServerBlocking => Err(LpmError::Adb(
            "외부 adb server가 USB ADB 인터페이스를 점유 중입니다.".to_string(),
        )),
        AdbUsbState::NoDevice => Err(LpmError::Adb(
            "USB ADB 기기를 찾지 못했습니다.".to_string(),
        )),
        AdbUsbState::Error(err) => Err(LpmError::Adb(err)),
    }
}

const CABLE_TEST_REMOTE_PATH: &str = "/data/local/tmp/lpmbox_cable_test.bin";
const CABLE_TEST_DUMP_BYTES: u64 = 2_147_483_648;
const CABLE_TEST_FREE_BYTES: u64 = CABLE_TEST_DUMP_BYTES + 512 * 1024 * 1024;
const USB_MODE_NONE: &str = "none";

fn parse_usb_functions(raw: &str) -> Option<String> {
    let functions = raw
        .trim()
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("adb"))
        .collect::<Vec<_>>();
    if functions.is_empty() {
        return Some(USB_MODE_NONE.to_string());
    }
    functions
        .iter()
        .all(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then(|| functions.join(","))
}

fn adb_usb_functions() -> Result<String> {
    let raw = adb_shell_checked("svc usb getFunctions 2>&1")?;
    parse_usb_functions(&raw).ok_or(LpmError::Adb(raw))
}

fn adb_switch_usb_functions(functions: &str) -> Result<()> {
    let _ = adb_shell_checked(&format!("svc usb setFunctions {functions}"));
    thread::sleep(Duration::from_secs(5));
    wait_for_adb_device_ready_until(&mut |_| {}, Duration::from_secs(15))?;
    let current = adb_usb_functions()?;
    if current == functions {
        Ok(())
    } else {
        Err(LpmError::Adb(format!("sys.usb: {current} != {functions}")))
    }
}

#[derive(Default)]
pub struct RoutineCleanup {
    usb_mode: Option<String>,
}

impl RoutineCleanup {
    pub fn with_usb_data_off<F>(mut on_log: F) -> Self
    where
        F: FnMut(String),
    {
        on_log("[USB] 작업 시작 — 현재 USB 모드 확인".to_string());
        let usb_mode = match adb_usb_functions() {
            Ok(mode) if mode == USB_MODE_NONE => {
                on_log("[USB] 이미 데이터 전송 안 함 모드입니다.".to_string());
                return Self::default();
            }
            Ok(mode) => {
                on_log(format!("[USB] 작업 전 USB 모드: {mode} — 작업 완료 시 자동 복원"));
                Some(mode)
            }
            Err(_) => {
                on_log("[USB] 이전 USB 모드 확인 실패 — 자동 복원은 생략됩니다".to_string());
                None
            }
        };
        on_log("[USB] 데이터 전송 안 함 모드로 전환".to_string());
        if let Err(err) = adb_switch_usb_functions(USB_MODE_NONE) {
            on_log(format!("[USB] setFunctions none 전환 실패 (계속 진행): {err}"));
        }
        Self { usb_mode }
    }

    pub fn restore_usb_mode<F>(&mut self, mut on_log: F)
    where
        F: FnMut(String),
    {
        let Some(mode) = self.usb_mode.take() else {
            return;
        };
        on_log(format!("[USB] 태블릿이 연결되면 작업 전 USB 모드로 되돌립니다: {mode}"));
        match wait_for_adb_device_ready_until(&mut on_log, ADB_WAIT_TIMEOUT)
            .and_then(|()| adb_switch_usb_functions(&mode))
        {
            Ok(()) => on_log(format!("[USB] 작업 전 USB 모드로 되돌렸습니다: {mode}")),
            Err(err) => on_log(format!(
                "[USB] USB 모드를 되돌리지 못했습니다. 태블릿 알림창에서 USB 모드를 직접 선택해주세요: {err}"
            )),
        }
    }
}

impl Drop for RoutineCleanup {
    fn drop(&mut self) {
        if !matches!(probe_adb_usb_state_once(), AdbUsbState::Ready) {
            return;
        }
        if let Some(mode) = self.usb_mode.take() {
            let _ = adb_switch_usb_functions(&mode);
        }
        let _ = delete_cable_test_dump();
    }
}

fn delete_cable_test_dump() -> Result<()> {
    let output = adb_shell_checked(&format!("rm -f {CABLE_TEST_REMOTE_PATH} 2>&1"))?;
    if output.is_empty() {
        Ok(())
    } else {
        Err(LpmError::Adb(output))
    }
}

fn parse_df_available_bytes(output: &str) -> Option<u64> {
    let kilobytes = output.lines().last()?.split_whitespace().nth(3)?;
    kilobytes.parse::<u64>().ok()?.checked_mul(1024)
}

struct CableTestDump<F: FnMut(u64, u64)> {
    sent: u64,
    on_progress: F,
}

impl<F: FnMut(u64, u64)> Read for CableTestDump<F> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let len = (CABLE_TEST_DUMP_BYTES - self.sent).min(buf.len() as u64);
        buf[..len as usize].fill(0);
        self.sent += len;
        (self.on_progress)(self.sent, CABLE_TEST_DUMP_BYTES);
        Ok(len as usize)
    }
}

pub fn run_cable_integrity_test<F, G>(mut on_log: F, on_progress: G) -> Result<()>
where
    F: FnMut(String),
    G: FnMut(u64, u64),
{
    on_log("[케이블] USB 데이터 전송 안 함 모드로 전환".to_string());
    if let Err(err) = adb_switch_usb_functions(USB_MODE_NONE) {
        on_log(format!("[케이블] USB 모드 전환 실패 (계속 진행): {err}"));
    }

    on_log("[케이블] 태블릿에 남아있는 이전 테스트 덤프 삭제".to_string());
    if let Err(err) = delete_cable_test_dump() {
        on_log(format!("[케이블] 이전 덤프 삭제 실패 (계속 진행): {err}"));
    }
    thread::sleep(Duration::from_secs(5));

    let available = adb_shell_checked("df -k /data/local/tmp")
        .ok()
        .and_then(|output| parse_df_available_bytes(&output));
    if let Some(available) = available.filter(|bytes| *bytes < CABLE_TEST_FREE_BYTES) {
        on_log(format!(
            "[케이블] 태블릿 저장 공간이 부족해 케이블 전송 테스트를 건너뜁니다 (남은 공간 {} MB)",
            available / 1024 / 1024
        ));
        return Ok(());
    }

    on_log("[케이블] 2GB 덤프 파일 태블릿 전송 시작".to_string());
    let sent = adb_push_checked(CableTestDump { sent: 0, on_progress }, CABLE_TEST_REMOTE_PATH);
    if sent.is_ok() {
        on_log("[케이블] 2GB 전송 완료 — 5초 대기".to_string());
        thread::sleep(Duration::from_secs(5));
        on_log("[케이블] 케이블 전송 테스트 통과".to_string());
    } else {
        on_log("[케이블] 케이블 전송 테스트 실패".to_string());
    }

    match delete_cable_test_dump() {
        Ok(()) => on_log("[케이블] 태블릿의 덤프 파일 삭제 완료".to_string()),
        Err(err) => on_log(format!("[케이블] 태블릿의 덤프 파일 삭제 실패 (계속 진행): {err}")),
    }

    sent.map_err(|err| {
        LpmError::Install(format!(
            "{err}\n[케이블 안내] 사용 중인 USB 케이블이 데이터 전송에 적합하지 않습니다. 태블릿 박스에 동봉된 케이블 또는 다이소/쿠팡의 A-to-C 데이터 케이블로 교체 후 재시도해 주세요."
        ))
    })
}

#[cfg(test)]
mod cable_and_usb_mode_tests {
    use super::*;

    #[test]
    fn usb_functions_are_read_without_adb() {
        for (raw, expected) in [
            ("", Some("none")),
            ("adb", Some("none")),
            ("none,adb", Some("none")),
            (" mtp,adb \r\n", Some("mtp")),
            ("adb, ptp", Some("ptp")),
            ("rndis,mtp,adb", Some("rndis,mtp")),
            ("audio_source", Some("audio_source")),
            ("mtp;rm -rf /", None),
            ("mtp`id`,adb", None),
            ("Error communicating with UsbManager", None),
        ] {
            assert_eq!(parse_usb_functions(raw).as_deref(), expected, "{raw}");
        }
    }

    #[test]
    fn free_space_comes_from_the_available_column() {
        let output = "Filesystem      1K-blocks     Used Available Use% Mounted on\n\
                      /dev/block/dm-50 237190500 41262216 195928284  18% /data";
        assert_eq!(parse_df_available_bytes(output), Some(195_928_284 * 1024));
        assert_eq!(parse_df_available_bytes("df: /data: No such file or directory"), None);
        assert_eq!(parse_df_available_bytes(""), None);
    }

    #[test]
    fn dump_is_exactly_two_gigabytes_and_reports_every_byte() {
        let mut last = 0;
        let mut dump = CableTestDump { sent: 0, on_progress: |done, total| {
            assert!(done >= last && done <= total && total == CABLE_TEST_DUMP_BYTES);
            last = done;
        } };
        let mut buf = vec![1u8; 8 * 1024 * 1024 - 1];
        let mut read = 0u64;
        loop {
            let len = dump.read(&mut buf).unwrap();
            if len == 0 {
                break;
            }
            read += len as u64;
        }
        assert!(buf.iter().all(|byte| *byte == 0));
        assert_eq!(read, CABLE_TEST_DUMP_BYTES);
        assert_eq!(last, CABLE_TEST_DUMP_BYTES);
    }
}

struct AdbManager {
    device: Option<ADBUSBDevice>,
    serial: Option<String>,
}

impl AdbManager {
    fn new() -> Self {
        Self {
            device: None,
            serial: None,
        }
    }

    fn ensure_key_path() -> Result<PathBuf> {
        let path = app_paths::adb_key_path();

        if path.exists() {
            return Ok(path);
        }

        let parent = path.parent().ok_or_else(|| {
            LpmError::Adb(format!("ADB key parent 경로가 없습니다: {}", path.display()))
        })?;

        std::fs::create_dir_all(parent)?;

        let private_key = rsa::RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048)
            .map_err(|err| LpmError::Adb(format!("ADB RSA key 생성 실패: {err}")))?;

        let pem = private_key
            .to_pkcs8_pem(LineEnding::LF)
            .map_err(|err| LpmError::Adb(format!("ADB RSA key PEM 변환 실패: {err}")))?;

        std::fs::write(&path, pem.as_bytes())?;

        Ok(path)
    }

    fn connect_device(&mut self) -> Result<&mut ADBUSBDevice> {
        if self.device.is_none() {
            let key_path = Self::ensure_key_path()?;
            let mut last_error: Option<String> = None;

            for attempt in 0..ADB_CONNECT_RETRY_ATTEMPTS {
                match ADBUSBDevice::autodetect_with_custom_private_key(key_path.clone()) {
                    Ok(device) => {
                        let mut stdout = Vec::new();

                        let _ = device.shell_command(
                            "getprop ro.serialno",
                            Some(&mut stdout as &mut dyn Write),
                            None,
                        );

                        let serial = String::from_utf8_lossy(&stdout).trim().to_string();

                        if !serial.is_empty() {
                            self.serial = Some(serial);
                        }

                        self.device = Some(device);

                        return Ok(self.device.as_mut().expect("ADB device just stored"));
                    }

                    Err(err) => {
                        last_error = Some(err.to_string());

                        if attempt + 1 < ADB_CONNECT_RETRY_ATTEMPTS {
                            thread::sleep(ADB_CONNECT_RETRY_BACKOFF);
                        }
                    }
                }
            }

            return Err(LpmError::Adb(
                last_error.unwrap_or_else(|| "ADB USB 직접 연결 실패".to_string()),
            ));
        }

        Ok(self.device.as_mut().expect("ADB device cached"))
    }

    fn drop_device(&mut self) {
        self.device = None;
    }

    fn check_device_state(&mut self) -> Result<AdbUsbState> {
        let devices = find_all_connected_adb_devices()
            .map_err(|err| LpmError::Adb(format!("ADB USB 기기 검색 실패: {err}")))?;

        if devices.is_empty() {
            self.drop_device();
            return Ok(AdbUsbState::NoDevice);
        }

        if self.device.is_none()
            && let Err(err) = ensure_adb_answers()
        {
            return Ok(AdbUsbState::Error(err.to_string()));
        }

        match self.connect_device() {
            Ok(_) => Ok(AdbUsbState::Ready),

            Err(_) => {
                self.drop_device();

                if adb_server_running() {
                    Ok(AdbUsbState::ServerBlocking)
                } else {
                    Ok(AdbUsbState::Unauthorized)
                }
            }
        }
    }

    fn shell(&mut self, command: &str) -> Result<String> {
        let device = self.connect_device()?;

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = device.shell_command(
            command,
            Some(&mut stdout as &mut dyn Write),
            Some(&mut stderr as &mut dyn Write),
        );

        match result {
            Ok(_) => Ok(String::from_utf8_lossy(&stdout).trim().to_string()),
            Err(err) => {
                self.drop_device();

                let stderr_text = String::from_utf8_lossy(&stderr).trim().to_string();

                if stderr_text.is_empty() {
                    Err(LpmError::Adb(format!("ADB shell 실패 `{command}`: {err}")))
                } else {
                    Err(LpmError::Adb(format!(
                        "ADB shell 실패 `{command}`: {err} / stderr={stderr_text}"
                    )))
                }
            }
        }
    }

    fn push(&mut self, mut source: impl Read, remote_path: &str) -> Result<()> {
        let device = self.connect_device()?;
        device
            .push(&mut source, remote_path)
            .map_err(|err| {
                self.drop_device();
                LpmError::Adb(format!("ADB push 실패 ({remote_path}): {err}"))
            })
    }

    fn reboot(&mut self, target: &str) -> Result<()> {
        let reboot_type = match target {
            "bootloader" => RebootType::Bootloader,
            "recovery" => RebootType::Recovery,
            "sideload" => RebootType::Sideload,
            "fastboot" => RebootType::Fastboot,
            _ => RebootType::System,
        };

        let device = self.connect_device()?;

        let result = device
            .reboot(reboot_type)
            .map_err(|err| LpmError::Adb(format!("ADB reboot 실패: {err}")));

        self.drop_device();

        match result {
            Ok(_) => Ok(()),
            Err(err) => {
                let text = err.to_string().to_ascii_lowercase();

                if is_adbd_dropped_after_reboot(&text) {
                    Ok(())
                } else {
                    Err(err)
                }
            }
        }
    }
}

fn is_adbd_dropped_after_reboot(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();

    lower.contains("pipe")
        || lower.contains("broken pipe")
        || lower.contains("no device")
        || lower.contains("device disconnected")
        || lower.contains("unexpected eof")
        || lower.contains("end of file")
        || lower.contains("input/output error")
        || lower.contains("i/o error")
        || lower.contains("closed")
        || lower.contains("reset")
}

pub fn adb_server_running() -> bool {
    TcpStream::connect_timeout(&ADB_SERVER_ADDR.into(), ADB_SERVER_PROBE_TIMEOUT).is_ok()
}

pub fn kill_adb_server_direct() -> Result<()> {
    let mut stream = TcpStream::connect_timeout(&ADB_SERVER_ADDR.into(), Duration::from_secs(2))
        .map_err(|err| LpmError::Adb(format!("adb server 연결 실패: {err}")))?;

    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| LpmError::Adb(format!("adb server write timeout 설정 실패: {err}")))?;

    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| LpmError::Adb(format!("adb server read timeout 설정 실패: {err}")))?;

    let payload = b"host:kill";
    let header = format!("{:04x}", payload.len());

    stream
        .write_all(header.as_bytes())
        .and_then(|_| stream.write_all(payload))
        .map_err(|err| LpmError::Adb(format!("adb server kill 요청 실패: {err}")))?;

    let mut reply = [0u8; 4];

    match stream.read_exact(&mut reply) {
        Ok(()) => match &reply {
            b"OKAY" => Ok(()),
            b"FAIL" => Err(LpmError::Adb(
                "adb server가 host:kill 요청을 거부했습니다.".to_string(),
            )),
            other => Err(LpmError::Adb(format!(
                "adb server host:kill 응답이 예상과 다릅니다: {other:?}"
            ))),
        },

        Err(err)
            if matches!(
                err.kind(),
                std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::ConnectionReset
            ) =>
        {
            Ok(())
        }

        Err(err) => Err(LpmError::Adb(format!(
            "adb server host:kill 응답 읽기 실패: {err}"
        ))),
    }
}

struct NativeFastbootDevice {
    _interface: nusb::Interface,
    ep_in: Endpoint<Bulk, In>,
    ep_out: Endpoint<Bulk, Out>,
}

impl NativeFastbootDevice {
    fn open() -> Result<Self> {
        Self::open_protocol(FASTBOOT_USB_PROTOCOL)
    }

    fn open_protocol(protocol: u8) -> Result<Self> {
        use nusb::MaybeFuture;

        let devices = nusb::list_devices()
            .wait()
            .map_err(|err| LpmError::Fastboot(format!("USB 기기 목록 읽기 실패: {err}")))?
            .collect::<Vec<_>>();

        for dev_info in devices {
            let Ok(device) = dev_info.open().wait() else {
                continue;
            };

            for config in device.configurations() {
                for iface in config.interfaces() {
                    for alt in iface.alt_settings() {
                        if alt.class() != FASTBOOT_USB_CLASS
                            || alt.subclass() != FASTBOOT_USB_SUBCLASS
                            || alt.protocol() != protocol
                        {
                            continue;
                        }

                        let mut in_addr: u8 = 0;
                        let mut out_addr: u8 = 0;

                        for ep in alt.endpoints() {
                            match ep.direction() {
                                nusb::transfer::Direction::In => in_addr = ep.address(),
                                nusb::transfer::Direction::Out => out_addr = ep.address(),
                            }
                        }

                        if in_addr == 0 || out_addr == 0 {
                            continue;
                        }

                        let interface = device.claim_interface(iface.interface_number()).wait()
                            .map_err(|err| {
                                LpmError::Fastboot(format!("Fastboot USB 인터페이스 열기 실패: {err}"))
                            })?;

                        let ep_in = interface.endpoint::<Bulk, In>(in_addr).map_err(|err| {
                            LpmError::Fastboot(format!("Fastboot USB IN endpoint 열기 실패: {err}"))
                        })?;

                        let ep_out = interface.endpoint::<Bulk, Out>(out_addr).map_err(|err| {
                            LpmError::Fastboot(format!("Fastboot USB OUT endpoint 열기 실패: {err}"))
                        })?;

                        return Ok(Self {
                            _interface: interface,
                            ep_in,
                            ep_out,
                        });
                    }
                }
            }
        }

        Err(LpmError::Fastboot("Fastboot 기기 감지 실패".to_string()))
    }

    fn bulk_write(&mut self, data: Vec<u8>) -> Result<()> {
        self.ep_out.submit(Buffer::from(data));
        let completion = pollster::block_on(self.ep_out.next_complete());
        completion
            .status
            .map_err(|err| LpmError::Fastboot(format!("Fastboot USB write 실패: {err}")))?;
        Ok(())
    }

    fn bulk_read(&mut self) -> Result<Vec<u8>> {
        self.ep_in.submit(Buffer::new(4096));
        let completion = pollster::block_on(self.ep_in.next_complete());
        completion
            .status
            .map_err(|err| LpmError::Fastboot(format!("Fastboot USB read 실패: {err}")))?;

        let len = completion.actual_len;
        let mut out = completion.buffer.into_vec();
        out.truncate(len);
        Ok(out)
    }

    fn command(&mut self, command: &str) -> Result<String> {
        self.bulk_write(command.as_bytes().to_vec())?;

        loop {
            let data = self.bulk_read()?;

            if data.len() < 4 {
                return Err(LpmError::Fastboot("Fastboot 응답이 너무 짧습니다.".to_string()));
            }

            let status = std::str::from_utf8(&data[..4]).unwrap_or("");
            let payload = std::str::from_utf8(&data[4..]).unwrap_or("").trim();

            match status {
                "OKAY" => return Ok(payload.to_string()),
                "FAIL" => {
                    return Err(LpmError::Fastboot(format!(
                        "Fastboot 명령 실패 `{command}`: {payload}"
                    )));
                }
                "INFO" => continue,
                "DATA" => return Ok(payload.to_string()),
                _ => {
                    return Err(LpmError::Fastboot(format!(
                        "Fastboot 알 수 없는 응답 `{status}` / 명령 `{command}`"
                    )));
                }
            }
        }
    }

    fn getvar(&mut self, variable: &str) -> Result<String> {
        self.command(&format!("getvar:{variable}"))
    }

    fn get_slot_suffix(&mut self) -> Result<Option<String>> {
        match self.getvar("current-slot") {
            Ok(slot) => Ok(normalize_fastboot_slot(&slot).map(str::to_string)),
            Err(_) => Ok(None),
        }
    }

    fn set_active_a(&mut self) -> Result<()> {
        self.command("set_active:a").map(|_| ())
    }

    fn reboot(&mut self) -> Result<()> {
        self.command("reboot").map(|_| ())
    }

    fn reboot_bootloader(&mut self) -> Result<()> {
        self.command("reboot-bootloader").map(|_| ())
    }
}

fn adb_answers(usb: &mut NativeFastbootDevice) -> bool {
    let banner = b"host::lpmbox\0";
    let header = [
        ADB_CNXN,
        0x0100_0000,
        ADB_MAX_PAYLOAD as u32,
        banner.len() as u32,
        banner.iter().map(|byte| u32::from(*byte)).sum(),
        !ADB_CNXN,
    ];
    let header = header.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>();
    for data in [header, banner.to_vec()] {
        if usb.ep_out.transfer_blocking(data.into(), ADB_REPLY_TIMEOUT).status.is_err() {
            return false;
        }
    }

    let packet = usb.ep_in.max_packet_size();
    loop {
        let reply = usb.ep_in.transfer_blocking(Buffer::new(packet), ADB_REPLY_TIMEOUT);
        let Ok(reply) = reply.into_result() else {
            return false;
        };
        let word = |index: usize| {
            reply.get(index * 4..index * 4 + 4)
                .and_then(|bytes| bytes.try_into().ok())
                .map_or(0, u32::from_le_bytes)
        };
        let payload = (word(3) as usize).min(ADB_MAX_PAYLOAD);
        if reply.len() == 24 && payload > 0 {
            let _ = usb.ep_in.transfer_blocking(
                Buffer::new(payload.next_multiple_of(packet)),
                ADB_REPLY_TIMEOUT,
            );
        }
        if matches!(word(0), ADB_CNXN | ADB_AUTH) {
            return true;
        }
    }
}

fn ensure_adb_answers() -> Result<()> {
    let Ok(mut usb) = NativeFastbootDevice::open_protocol(ADB_USB_PROTOCOL) else {
        return Ok(());
    };
    if adb_answers(&mut usb) {
        return Ok(());
    }

    let filler = vec![0u8; 16 * 1024];
    for _ in 0..=ADB_MAX_PAYLOAD / filler.len() {
        if usb.ep_out.transfer_blocking(filler.clone().into(), ADB_REPLY_TIMEOUT).status.is_err() {
            break;
        }
    }
    drop(usb);

    let deadline = Instant::now() + ADB_RESTART_TIMEOUT;
    while Instant::now() < deadline {
        thread::sleep(Duration::from_millis(500));
        if NativeFastbootDevice::open_protocol(ADB_USB_PROTOCOL)
            .is_ok_and(|mut usb| adb_answers(&mut usb))
        {
            return Ok(());
        }
    }
    Err(LpmError::Adb(
        "태블릿이 ADB 요청에 응답하지 않습니다. USB 케이블을 뽑았다가 다시 연결해주세요.".to_string(),
    ))
}

fn hidden_command_output(program: &str, args: &[&str]) -> Option<Output> {
    let mut command = Command::new(program);
    command.args(args);

    #[cfg(windows)]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command.output().ok()
}

fn wait_for_fastboot_device(timeout: Duration) -> Result<()> {
    let deadline = Instant::now() + timeout;

    loop {
        if fastboot_has_device() {
            thread::sleep(Duration::from_secs(2));

            if fastboot_has_device() {
                return Ok(());
            }

            thread::sleep(Duration::from_secs(2));
        } else {
            thread::sleep(Duration::from_secs(2));
        }

        if Instant::now() >= deadline {
            return Err(LpmError::Fastboot("Fastboot 기기 감지 실패".to_string()));
        }
    }
}

pub fn fastboot_has_device() -> bool {
    NativeFastbootDevice::open().is_ok()
}

fn fastboot_get_current_slot() -> Result<Option<String>> {
    let mut device = NativeFastbootDevice::open()?;
    device.get_slot_suffix()
}

pub fn fastboot_reboot() -> Result<()> {
    let mut device = NativeFastbootDevice::open()?;
    device.reboot()
}

pub fn fastboot_reboot_bootloader() -> Result<()> {
    let mut device = NativeFastbootDevice::open()?;
    device.reboot_bootloader()
}

pub fn reboot_from_fastboot_if_present<F: FnMut(String)>(mut on_log: F) -> bool {
    if !fastboot_has_device() {
        return false;
    }
    on_log("[Fastboot] 루틴 시작 전 기기가 fastboot 상태 — 시스템으로 재부팅합니다.".to_string());
    match fastboot_reboot() {
        Ok(()) => {
            on_log("[Fastboot] fastboot reboot 실행 완료, ADB 재감지까지 잠시 대기합니다.".to_string());
            let _ = wait_for_adb_device_ready_until(&mut on_log, ADB_WAIT_TIMEOUT);
            true
        }
        Err(err) => {
            on_log(format!("[Fastboot] fastboot reboot 실패(무시하고 진행): {err}"));
            false
        }
    }
}

fn normalize_fastboot_slot(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "a" | "_a" => Some("_a"),
        "b" | "_b" => Some("_b"),
        _ => None,
    }
}

fn slot_support_diagnostic(slot_count: &str, has_slot_boot: &str) -> Result<()> {
    if slot_count.trim() == "1" || has_slot_boot.trim().eq_ignore_ascii_case("no") {
        return Err(LpmError::Fastboot(format!(
            "A/B 슬롯 미지원 또는 정보 불일치: slot-count={}, has-slot:boot={}. 슬롯 A 변경을 강제하지 않고 ROM 설치를 중단합니다.",
            slot_count.trim(), has_slot_boot.trim()
        )));
    }
    Ok(())
}

fn run_fastboot_set_active_a_sequence<F>(
    on_log: &mut F,
    allow_retry_after_reboot: bool,
) -> Result<()>
where
    F: FnMut(String),
{
    let mut device = NativeFastbootDevice::open()?;
    let slot_count = device.getvar("slot-count")
        .unwrap_or_else(|_| "unknown".to_string());
    let has_slot_boot = device.getvar("has-slot:boot")
        .unwrap_or_else(|_| "unknown".to_string());
    on_log(format!(
        "[Fastboot] A/B 정보: slot-count={}, has-slot:boot={}",
        slot_count.trim(), has_slot_boot.trim()
    ));
    slot_support_diagnostic(&slot_count, &has_slot_boot)?;

    let before = device.get_slot_suffix()?.ok_or_else(|| {
        LpmError::Fastboot(format!(
            "current-slot 조회 불가: slot-count={}, has-slot:boot={}. 슬롯 확인 없이 변경하지 않습니다.",
            slot_count.trim(), has_slot_boot.trim()
        ))
    })?;
    on_log(format!("[Fastboot] 설정 전 current-slot: {before}"));
    if before == "_a" {
        on_log(spinner_log("fastboot_slot_a",
            "[Fastboot] 이미 슬롯 A입니다. 중복 변경을 생략합니다."));
        return Ok(());
    }

    on_log(spinner_log("fastboot_slot_a",
        "[Fastboot] slot A 변경 요청 중... │"));
    if let Err(err) = device.set_active_a() {
        drop(device);
        let verified = fastboot_get_current_slot().ok().flatten();
        if verified.as_deref() == Some("_a") {
            on_log("[Fastboot] 명령 응답은 오류였으나 current-slot=A가 확인되어 진행합니다.".to_string());
            return Ok(());
        }
        on_log(format!(
            "[Fastboot] 슬롯 A 전환 요청 실패: {err} / 확인된 슬롯: {}",
            verified.as_deref().unwrap_or("UNKNOWN")
        ));
        if allow_retry_after_reboot {
            on_log("[Fastboot] 재부팅 후 두 번째 슬롯 전환을 시도합니다. A 확인 전에는 플래싱을 시작하지 않습니다.".to_string());
            return Ok(());
        }
        on_log("[Fastboot] 두 번째 전환 응답도 실패했습니다. 명령 오류만으로 결과를 판정하지 않고, 다음 단계에서 current-slot을 최종 확인합니다.".to_string());
        return Ok(());
    }
    thread::sleep(Duration::from_millis(350));
    drop(device);
    let after = fastboot_get_current_slot()?
        .unwrap_or_else(|| "UNKNOWN".to_string());
    if after == "_a" {
        on_log(spinner_log("fastboot_slot_a",
            "[Fastboot] slot A 변경 및 current-slot 검증 완료"));
    } else {
        on_log(format!(
            "[Fastboot] 명령 수락 후 current-slot={after}. bootloader 재진입 후 다시 검증하며, 최종 슬롯이 A가 아니면 ROM 설치를 중단합니다."
        ));
    }
    Ok(())
}

fn normalize_region(value: &str) -> RomRegion {
    match value.trim().to_uppercase().as_str() {
        "PRC" | "CN" => RomRegion::Prc,
        "ROW" => RomRegion::Row,
        _ => RomRegion::Unknown,
    }
}

fn region_label(region: RomRegion) -> &'static str {
    match region {
        RomRegion::Prc => "PRC(중국 내수롬)",
        RomRegion::Row => "ROW(글로벌롬)",
        RomRegion::Unknown => "Unknown",
    }
}

fn empty_to_none(value: String) -> Option<String> {
    let value = value.trim().to_string();

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

pub fn read_dashboard_device_info() -> Result<DashboardDeviceInfo> {
    let mut adb = AdbManager::new();

    ensure_dashboard_adb_ready(&mut adb)?;

    let country_code = dashboard_getprop(&mut adb, "gsm.product.countrycode");
    let locale = dashboard_getprop(&mut adb, "persist.sys.locale");

    let mut serial_number = dashboard_getprop(&mut adb, "ro.odm.lenovo.gsn");
    if serial_number.is_empty() {
        serial_number = dashboard_getprop(&mut adb, "ro.boot.sn");
    }
    if serial_number.is_empty() {
        serial_number = dashboard_getprop(&mut adb, "ro.boot.gsn");
    }
    if serial_number.is_empty() {
        serial_number = dashboard_getprop(&mut adb, "ro.serialno");
    }

    let original_rom_raw = dashboard_getprop(&mut adb, "ro.boot.region");
    let product_display = dashboard_getprop(&mut adb, "ro.product.display");
    let product_device = dashboard_getprop(&mut adb, "ro.product.device");
    let platform = dashboard_getprop(&mut adb, "ro.vendor.mediatek.platform");
    let installed_rom_raw = dashboard_getprop(&mut adb, "ro.config.zui.region");
    let build_display_id = dashboard_getprop(&mut adb, "ro.build.display.id");

    let widevine_prop = dashboard_getprop(&mut adb, "sys.lenovo.widevine_security_level");
    let android_version = dashboard_getprop(&mut adb, "ro.build.version.release");
    let slot_suffix = dashboard_getprop(&mut adb, "ro.boot.slot_suffix");
    let hw_board_id = dashboard_getprop(&mut adb, "ro.boot.hwboardid");

    let ap_chipset_raw = dashboard_getprop(&mut adb, "ro.vendor.config.lgsi.cpuinfo");

    let drm_widevine_dump = adb
        .shell("dumpsys android.hardware.drm.IDrmFactory/widevine")
        .unwrap_or_default();

    let battery_level = dashboard_read_battery_level(&mut adb);
    let uptime_display = dashboard_read_uptime_display(&mut adb);
    let has_ota_package = dashboard_has_package(&mut adb, "com.lenovo.ota");

    Ok(DashboardDeviceInfo {
        connected: true,
        country_code: dashboard_country_code_label(&country_code),
        locale: dashboard_display_value(&locale),
        serial_number: dashboard_display_value(&serial_number),
        original_rom: dashboard_rom_label(&original_rom_raw),
        model_name: dashboard_model_label(&product_display, &product_device),
        product_device: dashboard_display_value(&product_device),
        platform: dashboard_display_value(&platform),
        installed_rom: dashboard_rom_label(&installed_rom_raw),
        firmware_version: dashboard_firmware_version_label(&build_display_id),
        widevine_level: dashboard_widevine_label(&widevine_prop, &drm_widevine_dump),
        android_version: dashboard_display_value(&android_version),
        slot_suffix: dashboard_slot_label(&slot_suffix),
        hardware_info: dashboard_hwboard_label(&hw_board_id),
        battery_level,
        uptime_display,
        ap_chipset: dashboard_ap_chipset_label(&ap_chipset_raw, &platform),
        ota_status: dashboard_ota_status_label(&installed_rom_raw, has_ota_package),
    })
}

fn ensure_dashboard_adb_ready(adb: &mut AdbManager) -> Result<()> {
    match adb.check_device_state()? {
        AdbUsbState::Ready => Ok(()),

        AdbUsbState::ServerBlocking => {
            let _ = kill_adb_server_direct();
            thread::sleep(Duration::from_millis(200));

            match adb.check_device_state()? {
                AdbUsbState::Ready => Ok(()),
                AdbUsbState::Unauthorized => Err(LpmError::Adb(ADB_UNAUTHORIZED_GUIDE.to_string())),
                AdbUsbState::ServerBlocking => Err(LpmError::Adb(
                    "외부 adb server가 USB ADB 인터페이스를 점유 중입니다.".to_string(),
                )),
                AdbUsbState::NoDevice => Err(LpmError::Adb(
                    "USB ADB 기기를 찾지 못했습니다.".to_string(),
                )),
                AdbUsbState::Error(err) => Err(LpmError::Adb(err)),
            }
        }

        AdbUsbState::Unauthorized => Err(LpmError::Adb(ADB_UNAUTHORIZED_GUIDE.to_string())),

        AdbUsbState::NoDevice => Err(LpmError::Adb(
            "USB ADB 기기를 찾지 못했습니다.".to_string(),
        )),

        AdbUsbState::Error(err) => Err(LpmError::Adb(err)),
    }
}

fn dashboard_getprop(adb: &mut AdbManager, name: &str) -> String {
    adb.shell(&format!("getprop {name}"))
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn dashboard_has_package(adb: &mut AdbManager, package_name: &str) -> bool {
    let output = adb
        .shell(&format!("pm list packages -e {package_name}"))
        .unwrap_or_default();

    output.lines().any(|line| {
        let line = line.trim();
        line == format!("package:{package_name}") || line.contains(package_name)
    })
}

fn dashboard_ap_chipset_label(ap_chipset_raw: &str, platform: &str) -> String {
    let ap_chipset_raw = ap_chipset_raw.trim();
    let platform = platform.trim();

    if !ap_chipset_raw.is_empty() {
        ap_chipset_raw.to_string()
    } else if !platform.is_empty() {
        platform.to_string()
    } else {
        "알 수 없음".to_string()
    }
}

fn dashboard_ota_status_label(installed_rom_raw: &str, has_ota_package: bool) -> String {
    match normalize_region(installed_rom_raw) {
        RomRegion::Row => {
            if has_ota_package {
                "차단 필요".to_string()
            } else {
                "차단 완료".to_string()
            }
        }
        RomRegion::Prc => {
            if has_ota_package {
                "사용 중".to_string()
            } else {
                "사용하지 않음".to_string()
            }
        }
        RomRegion::Unknown => {
            if has_ota_package {
                "감지됨".to_string()
            } else {
                "알 수 없음".to_string()
            }
        }
    }
}

fn dashboard_display_value(value: &str) -> String {
    let value = value.trim();

    if value.is_empty() {
        "알 수 없음".to_string()
    } else {
        value.to_string()
    }
}

fn dashboard_country_code_label(value: &str) -> String {
    let value = value.trim();

    if value.is_empty() {
        "NO SET".to_string()
    } else {
        value.to_string()
    }
}

fn dashboard_widevine_label(prop_value: &str, drm_dump: &str) -> String {
    let prop = prop_value.trim().to_uppercase();

    let default_security_line = drm_dump
        .lines()
        .find(|line| line.to_lowercase().contains("default_security_level"))
        .unwrap_or("")
        .to_uppercase();

    let prop_l1 = prop == "1" || prop == "L1" || prop.contains("LEVEL_1");
    let prop_l3 = prop == "3" || prop == "L3" || prop.contains("LEVEL_3");

    let dump_l1 = default_security_line.contains("L1")
        || default_security_line.contains("LEVEL_1")
        || default_security_line.contains("HW_SECURE");

    let dump_l3 = default_security_line.contains("L3")
        || default_security_line.contains("LEVEL_3")
        || default_security_line.contains("SW_SECURE");

    if prop_l1 || dump_l1 {
        "L1".to_string()
    } else if prop_l3 || dump_l3 || !prop.is_empty() || !default_security_line.is_empty() {
        "L3".to_string()
    } else {
        "알 수 없음".to_string()
    }
}

fn dashboard_slot_label(value: &str) -> String {
    let value = value.trim().trim_start_matches('_');

    if value.is_empty() {
        "알 수 없음".to_string()
    } else {
        value.to_uppercase()
    }
}

fn dashboard_hwboard_label(value: &str) -> String {
    let value = value.trim();

    if value.is_empty() {
        return "알 수 없음".to_string();
    }

    if let Some(pair) = extract_hw_memory_storage_pair(value) {
        return pair;
    }

    "알 수 없음".to_string()
}

fn extract_hw_memory_storage_pair(value: &str) -> Option<String> {
    let normalized = value.replace(['-', '.'], "_");

    for token in normalized.split('_') {
        if let Some((ram, storage)) = token.split_once('+') {
            let ram = ram.trim();
            let storage = storage.trim();

            let valid_ram = ["6", "8", "12", "16"].contains(&ram);
            let valid_storage = ["128", "256", "512"].contains(&storage);

            if valid_ram && valid_storage {
                return Some(format!("{ram}+{storage}"));
            }
        }
    }

    None
}

fn dashboard_read_battery_level(adb: &mut AdbManager) -> Option<u8> {
    let output = adb.shell("dumpsys battery").ok()?;

    for line in output.lines() {
        let line = line.trim();

        if let Some(value) = line.strip_prefix("level:")
            && let Ok(level) = value.trim().parse::<u8>() {
                return Some(level.min(100));
            }
    }

    None
}

fn dashboard_read_uptime_display(adb: &mut AdbManager) -> String {
    let output = adb.shell("cat /proc/uptime").unwrap_or_default();

    let first_value = output
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim();

    let Ok(total_seconds) = first_value.parse::<f64>() else {
        return "알 수 없음".to_string();
    };

    format_uptime_seconds_display(total_seconds)
}

fn format_uptime_seconds_display(total_seconds: f64) -> String {
    let safe_seconds = if total_seconds.is_finite() && total_seconds >= 0.0 {
        total_seconds
    } else {
        0.0
    };

    let whole_seconds = safe_seconds.floor() as u64;

    let days = whole_seconds / 86_400;
    let hours = (whole_seconds % 86_400) / 3_600;
    let minutes = (whole_seconds % 3_600) / 60;

    format!("{days}일 {hours}시간 {minutes}분")
}

fn dashboard_model_label(product_display: &str, product_device: &str) -> String {
    let product_display = product_display.trim();
    let product_device = product_device.trim();

    match (product_display.is_empty(), product_device.is_empty()) {
        (true, true) => "알 수 없음".to_string(),
        (false, true) => product_display.to_string(),
        (true, false) => product_device.to_string(),
        (false, false) => {
            if product_display.contains(product_device) {
                product_display.to_string()
            } else {
                format!("{product_display} ({product_device})")
            }
        }
    }
}

fn dashboard_rom_label(value: &str) -> String {
    match normalize_region(value) {
        RomRegion::Prc => "PRC(중국 내수롬)".to_string(),
        RomRegion::Row => "ROW(글로벌롬)".to_string(),
        RomRegion::Unknown => {
            let value = value.trim();

            if value.is_empty() {
                "알 수 없음".to_string()
            } else {
                value.to_string()
            }
        }
    }
}

fn dashboard_firmware_version_label(build_display_id: &str) -> String {
    let build_display_id = build_display_id.trim();

    if build_display_id.is_empty() {
        return "알 수 없음".to_string();
    }

    extract_zui_version_segment(build_display_id)
        .unwrap_or_else(|| build_display_id.to_string())
}

fn extract_zui_version_segment(value: &str) -> Option<String> {
    for prefix in ["ZUI_", "ZUXOS_", "ZUX1_"] {
        if let Some(start) = value.find(prefix) {
            let tail = &value[start..];

            if let Some(end) = tail.find("_ST") {
                return Some(tail[..end + 3].to_string());
            }
        }
    }

    None
}

pub struct PreloaderWatch {
    monitor: thread::JoinHandle<PreloaderDetectResult>,
    armed: bool,
    _owner: Arc<()>,
}

impl PreloaderWatch {
    pub fn start(timeout_secs: u64) -> Self {
        let (ready_tx, ready_rx) = mpsc::sync_channel::<()>(1);
        let owner = Arc::new(());
        let watched = Arc::downgrade(&owner);
        let monitor = thread::spawn(move || {

            let _ = ready_tx.send(());
            let started = Instant::now();
            let mut found = detect_preloader_until_timeout(timeout_secs, &watched);
            if found.detected {
                let elapsed = started.elapsed().as_millis();
                let mode = found.method.take().unwrap_or_default();
                found.method = Some(format!("{mode}; 감시 시작 후 {elapsed}ms에 PreLoader 인식"));
            }
            found
        });
        let armed = ready_rx.recv_timeout(Duration::from_millis(1600)).is_ok();
        Self { monitor, armed, _owner: owner }
    }

    pub fn is_armed(&self) -> bool {
        self.armed
    }

    pub fn wait(self) -> PreloaderDetectResult {
        self.monitor.join().unwrap_or_else(|_| PreloaderDetectResult {
            detected: false,
            display_name: None,
            method: Some("PreLoader 감시 작업이 예기치 않게 종료되었습니다".to_string()),
            checked_tokens: preloader_tokens(),
        })
    }
}

pub fn detect_preloader_once() -> PreloaderDetectResult {
    let checked_tokens = preloader_tokens();
    #[cfg(windows)]
    {
        let present = preloader_windows::scan_present_mtk_ports();
        if let Some(display_name) = present.preloader {
            return PreloaderDetectResult {
                detected: true,
                display_name: Some(display_name),
                method: Some("Windows SetupAPI / Ports / USB VID_0E8D PID_2000 / COM".to_string()),
                checked_tokens,
            };
        }
        if let Some(brom_name) = present.brom {
            return PreloaderDetectResult {
                detected: true,
                display_name: Some(brom_name.clone()),
                method: Some(format!(
                    "Windows SetupAPI / USB VID_0E8D PID_0003 (MediaTek USB Port - BROM 복구 모드): {brom_name}"
                )),
                checked_tokens,
            };
        }
    }
    PreloaderDetectResult {
        detected: false,
        display_name: None,
        method: if cfg!(windows) { None } else {
            Some("Windows 전용 감지".to_string())
        },
        checked_tokens,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum PreloaderStep {
    Wait,
    Reboot,
    GiveUp,
}

struct PreloaderRounds {
    timeout: Duration,
    deadline: Duration,
    next_reboot: Duration,
    reboots: u32,
}

impl PreloaderRounds {
    fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            deadline: timeout,
            next_reboot: PRELOADER_REBOOT_RETRY,
            reboots: 0,
        }
    }

    fn step(&mut self, now: Duration, rebooted: bool, reboot_pending: bool) -> PreloaderStep {
        if rebooted {
            self.reboots += 1;
            self.deadline = now + self.timeout;
        }
        let can_reboot = self.reboots < PRELOADER_MAX_REBOOTS;
        let mut limit = self.deadline;
        if can_reboot {
            limit += PRELOADER_BOOT_GRACE;
        }
        if reboot_pending {
            limit += PRELOADER_REBOOT_GRACE;
        }
        if now >= limit {
            return PreloaderStep::GiveUp;
        }
        if reboot_pending || !can_reboot || now < self.next_reboot {
            return PreloaderStep::Wait;
        }
        self.next_reboot = now + PRELOADER_REBOOT_RETRY;
        PreloaderStep::Reboot
    }
}

fn detect_preloader_until_timeout(timeout_secs: u64, watched: &Weak<()>) -> PreloaderDetectResult {
    if !cfg!(windows) {
        return detect_preloader_once();
    }

    let started = Instant::now();
    let mut rounds = PreloaderRounds::new(Duration::from_secs(timeout_secs));
    let mut pending: Option<thread::JoinHandle<bool>> = None;

    loop {
        let result = detect_preloader_once();
        if result.detected || watched.strong_count() == 0 {
            return result;
        }

        let rebooted = pending
            .take_if(|attempt| attempt.is_finished())
            .is_some_and(|attempt| attempt.join().unwrap_or(false));
        match rounds.step(started.elapsed(), rebooted, pending.is_some()) {
            PreloaderStep::Wait => {}
            PreloaderStep::Reboot => {
                pending = Some(thread::spawn(|| adb_reboot_checked("").is_ok()));
            }
            PreloaderStep::GiveUp => {
                return PreloaderDetectResult {
                    method: Some(format!(
                        "{}초 감시 종료 (adb reboot {}회 자동 재시도): 현재 연결된 PreLoader/USB Port 가 없습니다. 과거에 등록된 COM 포트는 감지 대상으로 인정하지 않습니다.",
                        started.elapsed().as_secs(),
                        rounds.reboots,
                    )),
                    ..result
                };
            }
        }

        thread::sleep(Duration::from_millis(PRELOADER_POLL_INTERVAL_MS));
    }
}

#[cfg(test)]
mod preloader_rounds_tests {
    use super::*;

    struct Random(u64);

    impl Random {
        fn between(&mut self, low: u64, high: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            low + self.0 % (high - low)
        }
    }

    struct Tablet {
        preloader_from: u64,
        preloader_until: u64,
        seen_by_pc: bool,
        adb_from: u64,
    }

    impl Tablet {
        fn rebooted_at(now: u64, seen_by_pc: bool, random: &mut Random) -> Self {
            let preloader_from = now + random.between(6_000, 13_000);
            let preloader_until = preloader_from + random.between(800, 3_000);
            Self {
                preloader_from,
                preloader_until,
                seen_by_pc,
                adb_from: preloader_until + random.between(12_000, 55_000),
            }
        }
    }

    #[test]
    fn random_tablets_are_caught_or_released_within_three_rounds() {
        let mut random = Random(0x4c50_4d42_4f58);
        let mut caught_after_first_window = 0;
        for run in 0..5_000 {
            let visible_window = random.between(1, 5);
            let mut window = 1;
            let mut tablet = Tablet::rebooted_at(0, visible_window == 1, &mut random);
            let mut rounds = PreloaderRounds::new(Duration::from_secs(45));
            let mut pending: Option<(u64, bool)> = None;
            let mut now = 0;
            let caught = loop {
                let in_window = (tablet.preloader_from..tablet.preloader_until).contains(&now);
                if in_window && tablet.seen_by_pc {
                    break true;
                }
                let rebooted = pending.take_if(|(done, _)| *done <= now).is_some_and(|(_, ok)| ok);
                match rounds.step(Duration::from_millis(now), rebooted, pending.is_some()) {
                    PreloaderStep::Wait => {}
                    PreloaderStep::Reboot => {
                        let accepted = now >= tablet.adb_from;
                        if accepted {
                            window += 1;
                            tablet = Tablet::rebooted_at(now, visible_window == window, &mut random);
                        }
                        pending = Some((now + random.between(20, 4_000), accepted));
                    }
                    PreloaderStep::GiveUp => break false,
                }
                now += PRELOADER_POLL_INTERVAL_MS;
            };
            assert_eq!(caught, visible_window <= 3, "run {run}: window {visible_window}, {now}ms");
            assert!(rounds.reboots <= PRELOADER_MAX_REBOOTS && now <= 220_000, "run {run}: {now}ms");
            if caught && visible_window > 1 {
                assert!(now > 24_000, "run {run}: {now}ms");
                caught_after_first_window += 1;
            }
        }
        assert!(caught_after_first_window > 1_000);
    }

    #[test]
    fn a_tablet_that_never_returns_ends_the_watch() {
        let mut rounds = PreloaderRounds::new(Duration::from_secs(45));
        let at = Duration::from_secs;
        assert_eq!(rounds.step(at(4), false, false), PreloaderStep::Wait);
        assert_eq!(rounds.step(at(5), false, false), PreloaderStep::Reboot);
        assert_eq!(rounds.step(at(9), false, false), PreloaderStep::Wait);
        assert_eq!(rounds.step(at(45), false, false), PreloaderStep::Reboot);
        assert_eq!(rounds.step(at(80), false, true), PreloaderStep::Wait);
        assert_eq!(rounds.step(at(80), false, false), PreloaderStep::GiveUp);
        assert_eq!(rounds.step(at(95), false, true), PreloaderStep::GiveUp);
        assert_eq!(rounds.reboots, 0);
    }
}

fn preloader_tokens() -> Vec<String> {
    PRELOADER_TOKENS
        .iter()
        .map(|token| (*token).to_string())
        .collect()
}

const MTK_DRIVER_URL: &str = "https://mediatekdriver.com/wp-content/uploads/MediaTek-SP-Driver-v5.2307.zip";
const MTK_DRIVER_ZIP_SHA256: &str =
    "6c8c9c07dee3fd76ec22b26be924de47e2eceb4729d82d98ce5e50c13f7bf0be";
const MTK_DRIVER_PACKAGE_DIR_NAME: &str = "MediaTek-SP-Driver-v5.2307";
const MTK_DRIVER_INSTALLER_FILE_NAME: &str = "MediaTek SP Driver Setup.exe";
const MTK_DRIVER_REVISION_MARKER: &str = ".lpmbox_mtk_driver_v5.2307";
const MTK_DRIVER_VERSION: [u32; 3] = [5, 23, 7];
const UNINSTALL_ROOTS: &[&str] = &[
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
];
#[cfg(windows)]
static MTK_DRIVER_PACKAGE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub fn missing_vc_runtimes() -> Vec<&'static str> {
    if cfg!(not(windows)) {
        return Vec::new();
    }
    let programs = uninstall_values("DisplayName");
    ["x86", "x64"]
        .into_iter()
        .filter(|arch| !vc_runtime_files_valid(arch) || !vc_runtime_registered(&programs, arch))
        .collect()
}

fn uninstall_values(name: &str) -> String {
    UNINSTALL_ROOTS
        .iter()
        .filter_map(|root| hidden_command_output("reg.exe", &["query", root, "/s", "/v", name]))
        .map(|output| String::from_utf8_lossy(&output.stdout).to_ascii_lowercase())
        .collect()
}

fn vc_runtime_files_valid(arch: &str) -> bool {
    let (system, machines): (&str, &[u16]) = match arch {
        "x86" => ("SysWOW64", &[0x014c]),
        _ => ("System32", &[0x8664, 0xaa64]),
    };
    let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or(r"C:\Windows".into()));
    ["vcruntime140.dll", "msvcp140.dll"].iter().all(|dll| {
        pe_machine(&windows.join(system).join(dll))
            .is_some_and(|machine| machines.contains(&machine))
    })
}

fn pe_machine(path: &Path) -> Option<u16> {
    let bytes = std::fs::read(path).ok()?;
    let header = u32::from_le_bytes(bytes.get(60..64)?.try_into().ok()?) as usize;
    let machine = bytes.get(header..)?.strip_prefix(b"PE\0\0")?.first_chunk()?;
    Some(u16::from_le_bytes(*machine))
}

fn vc_runtime_bundles(cache_paths: &str, arch: &str) -> Vec<PathBuf> {
    cache_paths
        .lines()
        .filter_map(|line| line.split_once("reg_sz"))
        .map(|(_, path)| path.trim())
        .filter(|path| path.ends_with(&format!(r"\vc_redist.{arch}.exe")))
        .map(PathBuf::from)
        .collect()
}

fn vc_runtime_registered(programs: &str, arch: &str) -> bool {
    programs.is_empty()
        || programs.contains(&format!("redistributable ({arch}) - 14."))
        || programs.contains(&format!("{arch} minimum runtime - 14."))
}

pub fn install_vc_runtime<F>(arch: &str, mut on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    install_vc_runtime_impl(arch, &mut on_log)
}

#[cfg(not(windows))]
fn install_vc_runtime_impl<F>(_arch: &str, on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    on_log(
        "[Runtime] Microsoft Visual C++ 런타임 설치는 Windows에서만 지원됩니다."
            .to_string(),
    );
    Err(LpmError::Install(
        "Microsoft Visual C++ 런타임 설치는 Windows에서만 지원됩니다.".to_string(),
    ))
}

#[cfg(windows)]
fn install_vc_runtime_impl<F>(arch: &str, on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    let installer = app_paths::vc_redist_path(arch);
    std::fs::create_dir_all(app_paths::tool_download_dir())?;

    on_log(format!("[Runtime] Microsoft Visual C++ {arch} 설치 파일을 다운로드합니다."));
    download_file(
        "Microsoft Visual C++ 런타임",
        &format!("https://aka.ms/vc14/vc_redist.{arch}.exe"),
        &installer,
    )?;
    if !signed_by_microsoft(&installer)? {
        let _ = std::fs::remove_file(&installer);
        return Err(LpmError::Install(
            "Microsoft Visual C++ 런타임 파일 서명 검증 실패: Microsoft 서명을 확인하지 못했습니다."
                .to_string(),
        ));
    }

    on_log(format!(
        "[Runtime] Microsoft Visual C++ {arch} 설치 파일을 실행합니다: {}",
        installer.display()
    ));
    let run = |file: &Path, action: &str| {
        run_elevated_file(file, &format!("-ArgumentList '{action} /passive /norestart'"))
    };
    let registered = vc_runtime_registered(&uninstall_values("DisplayName"), arch);
    let mut code = run(&installer, if registered { "/repair" } else { "/install" })?;
    for bundle in vc_runtime_bundles(&uninstall_values("BundleCachePath"), arch) {
        if code == 1638 && signed_by_microsoft(&bundle)? {
            on_log(format!(
                "[Runtime] 더 새로운 Microsoft Visual C++ {arch} 런타임이 이미 설치되어 있어 그 버전을 복구합니다."
            ));
            code = run(&bundle, "/repair")?;
        }
    }
    match code {
        0 | 1638 => {}
        1641 | 3010 => on_log(
            "[Runtime] Microsoft Visual C++ 런타임 설치가 완료되었습니다. Windows 재시작이 필요할 수 있습니다."
                .to_string(),
        ),
        1223 => {
            return Err(LpmError::Install(
                "Microsoft Visual C++ 런타임 설치가 관리자 권한 확인 창에서 취소되었습니다."
                    .to_string(),
            ));
        }
        other => {
            return Err(LpmError::Install(format!(
                "Microsoft Visual C++ 런타임 설치 명령이 실패했습니다. exit_code={other}"
            )));
        }
    }

    if vc_runtime_files_valid(arch) {
        Ok(())
    } else {
        Err(LpmError::Install(format!(
            "Microsoft Visual C++ 런타임 설치 완료를 확인하지 못했습니다: {arch}. Windows를 재시작한 뒤 다시 시도해주세요. 계속 실패하면 Windows 설정의 앱 목록에서 Microsoft Visual C++ 런타임을 제거한 뒤 다시 설치해주세요."
        )))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn check_mtk_driver_installed() -> Result<bool> {
    check_mtk_driver_installed_impl()
}

#[cfg(not(windows))]
fn check_mtk_driver_installed_impl() -> Result<bool> {
    Ok(true)
}

#[cfg(windows)]
fn check_mtk_driver_installed_impl() -> Result<bool> {
    Ok(mtk_driver_latest_version_installed())
}

fn mtk_driver_version_is_current(version: &str) -> bool {
    version
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0))
        .ge(MTK_DRIVER_VERSION)
}

#[cfg(windows)]
fn mtk_driver_latest_version_installed() -> bool {
    for root in UNINSTALL_ROOTS {
        let subkey = format!(r"{root}\MediaTek SP Driver_is1");
        let Some(output) = hidden_command_output(
            "reg.exe",
            &["query", &subkey, "/v", "DisplayVersion"],
        ) else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("DisplayVersion") {
                if let Some(idx) = trimmed.find("REG_SZ") {
                    let value = trimmed[idx + "REG_SZ".len()..].trim();
                    if mtk_driver_version_is_current(value) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod mtk_driver_detection_constants_tests {
    use super::*;

    #[test]
    fn uninstall_roots_cover_both_registry_views() {
        let roots = UNINSTALL_ROOTS;
        assert_eq!(roots.len(), 2);
        assert!(roots.iter().any(|r| !r.contains("WOW6432Node")),
            "native 64-bit uninstall view must be queried");
        assert!(roots.iter().any(|r| r.contains("WOW6432Node")),
            "32-bit installers register under WOW6432Node, must be queried too");
        for root in roots {
            assert!(root.starts_with(r"HKLM\SOFTWARE"),
                "uninstall root must sit under HKLM\\SOFTWARE: {root}");
            assert!(root.ends_with(r"\Uninstall"),
                "uninstall root must end at the Uninstall hive: {root}");
            assert!(!root.contains("HKLM:"),
                "reg.exe does not accept the PowerShell HKLM: prefix: {root}");
        }
    }

    #[test]
    fn only_drivers_older_than_5_2307_are_replaced() {
        for (version, current) in [
            ("5.16.32.04", false),
            ("5.23.06.99", false),
            ("5.23.07.02", true),
            ("5.23.7", true),
            ("5.24.01.00", true),
            ("6.0", true),
            ("10.1.0.0", true),
            ("", false),
            ("unknown", false),
        ] {
            assert_eq!(mtk_driver_version_is_current(version), current, "{version}");
        }
    }
}

#[cfg(test)]
mod vc_runtime_tests {
    use super::*;

    #[test]
    fn every_2015_to_2026_runtime_is_detected_per_architecture() {
        for name in [
            "Microsoft Visual C++ 2015 Redistributable (x86) - 14.0.24215",
            "Microsoft Visual C++ 2017 Redistributable (x86) - 14.16.27033",
            "Microsoft Visual C++ 2015-2019 Redistributable (x86) - 14.29.30139",
            "Microsoft Visual C++ 2015-2022 Redistributable (x86) - 14.44.35211",
            "Microsoft Visual C++ v14 Redistributable (x86) - 14.52.37025",
            "Microsoft Visual C++ v14 Redistributable (x86) - 14.52.37029",
            "Microsoft Visual C++ 2022 X86 Minimum Runtime - 14.52.37025",
        ] {
            let x86 = name.to_ascii_lowercase();
            assert!(vc_runtime_registered(&x86, "x86"), "{name}");
            assert!(!vc_runtime_registered(&x86, "x64"), "{name}");
            let x64 = x86.replace("x86", "x64");
            assert!(vc_runtime_registered(&x64, "x64") && !vc_runtime_registered(&x64, "x86"), "{name}");
        }
        for name in [
            "Microsoft Visual C++ 2013 Redistributable (x86) - 12.0.40664",
            "Microsoft Visual C++ 2013 x86 Minimum Runtime - 12.0.40664",
            "Microsoft Visual C++ 2022 X86 Debug Runtime - 14.52.37029",
            "Microsoft Visual C++ 2022 X86 Additional Runtime - 14.52.37025",
        ] {
            assert!(!vc_runtime_registered(&name.to_ascii_lowercase(), "x86"), "{name}");
        }
        assert!(vc_runtime_registered("", "x86"));
    }

    #[test]
    fn newer_installed_runtime_is_repaired_from_its_own_cache() {
        let output = r"
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{a88f8d56-9d66-4c09-a714-3c6d83981361}
    BundleCachePath    REG_SZ    C:\ProgramData\Package Cache\{a88f8d56-9d66-4c09-a714-3c6d83981361}\VC_redist.x86.exe
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{be2c4202-8de2-4274-95c7-ef71b2bfdcad}
    BundleCachePath    REG_SZ    C:\ProgramData\Package Cache\{be2c4202-8de2-4274-95c7-ef71b2bfdcad}\VC_redist.x64.exe
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{9dff3540-fc85-4ed5-ac84-9e3c7fd8bece}
    BundleCachePath    REG_SZ    C:\ProgramData\Package Cache\{9dff3540-fc85-4ed5-ac84-9e3c7fd8bece}\vcredist_x86.exe
"
        .to_ascii_lowercase();
        for (arch, key) in [
            ("x86", "a88f8d56-9d66-4c09-a714-3c6d83981361"),
            ("x64", "be2c4202-8de2-4274-95c7-ef71b2bfdcad"),
        ] {
            let bundle = format!(r"c:\programdata\package cache\{{{key}}}\vc_redist.{arch}.exe");
            assert_eq!(vc_runtime_bundles(&output, arch), [PathBuf::from(bundle)]);
        }
    }

    #[cfg(windows)]
    #[test]
    fn broken_or_wrong_architecture_files_are_not_accepted() {
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        assert_eq!(pe_machine(&windows.join(r"SysWOW64\reg.exe")), Some(0x014c));
        assert_eq!(pe_machine(&std::env::current_exe().unwrap()), Some(0x8664));
        assert_eq!(pe_machine(&windows.join("win.ini")), None);
        assert_eq!(pe_machine(&windows.join("missing.dll")), None);
    }

    #[cfg(windows)]
    #[test]
    fn only_microsoft_signed_files_are_accepted() {
        assert!(signed_by_microsoft(Path::new(r"C:\Windows\System32\reg.exe")).unwrap());
        assert!(!signed_by_microsoft(&std::env::current_exe().unwrap()).unwrap());
    }
}

pub fn prepare_mtk_driver_package<F>(mut on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    prepare_mtk_driver_package_impl(&mut on_log)
}

#[cfg(not(windows))]
fn prepare_mtk_driver_package_impl<F>(on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    on_log("[Driver] MTK 드라이버 파일 준비는 Windows에서만 지원됩니다.".to_string());
    Err(LpmError::Install(
        "MTK 드라이버 파일 준비는 Windows에서만 지원됩니다.".to_string(),
    ))
}

#[cfg(windows)]
fn prepare_mtk_driver_package_impl<F>(on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    let lock = MTK_DRIVER_PACKAGE_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().map_err(|_| {
        LpmError::Install(
            "MTK 드라이버 파일 준비 잠금을 가져오지 못했습니다.".to_string(),
        )
    })?;

    let driver_dir = app_paths::mtk_driver_dir();
    let zip_path = app_paths::mtk_driver_zip_path();
    let revision_marker = driver_dir.join(MTK_DRIVER_REVISION_MARKER);

    if revision_marker.is_file() && find_mtk_driver_installer(&driver_dir).is_some() {
        on_log(format!(
            "[Driver] MTK 드라이버 설치 파일 준비 완료: {}",
            driver_dir.display()
        ));
        return Ok(());
    }

    if let Some(parent) = zip_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    if driver_dir.exists() {
        std::fs::remove_dir_all(&driver_dir)?;
    }

    std::fs::create_dir_all(&driver_dir)?;

    if zip_path.exists() {
        std::fs::remove_file(&zip_path)?;
    }

    on_log("[Driver] MTK 드라이버 파일을 다운로드합니다.".to_string());
    download_verified("MTK 드라이버", MTK_DRIVER_URL, MTK_DRIVER_ZIP_SHA256, &zip_path)?;

    on_log(format!(
        "[Driver] MTK 드라이버 압축을 {} 경로에 해제합니다.",
        driver_dir.display()
    ));
    extract_mtk_driver_zip_file(&zip_path, &driver_dir)?;

    let installer = driver_dir.join(MTK_DRIVER_INSTALLER_FILE_NAME);
    if !installer.is_file() && find_mtk_driver_installer(&driver_dir).is_none() {
        return Err(LpmError::FileNotFound(format!(
            "MTK 드라이버 설치 파일을 찾지 못했습니다: {}",
            installer.display()
        )));
    }

    std::fs::write(&revision_marker, b"5.2307")?;

    on_log(format!(
        "[Driver] MTK 드라이버 설치 파일 준비 완료: {}",
        driver_dir.display()
    ));

    Ok(())
}

pub fn install_mtk_driver<F>(mut on_log: F) -> Result<()>
where
    F: FnMut(String),
{
    install_mtk_driver_impl(&mut on_log)
}

#[cfg(not(windows))]
fn install_mtk_driver_impl<F>(on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    on_log("[Driver] MTK 드라이버 설치는 Windows에서만 지원됩니다.".to_string());
    Err(LpmError::Install(
        "MTK 드라이버 설치는 Windows에서만 지원됩니다.".to_string(),
    ))
}

#[cfg(windows)]
fn install_mtk_driver_impl<F>(on_log: &mut F) -> Result<()>
where
    F: FnMut(String),
{
    let driver_dir = app_paths::mtk_driver_dir();

    prepare_mtk_driver_package_impl(on_log)?;

    let installer = driver_dir.join(MTK_DRIVER_INSTALLER_FILE_NAME);
    let installer = if installer.is_file() {
        installer
    } else {
        find_mtk_driver_installer(&driver_dir).ok_or_else(|| {
            LpmError::FileNotFound(format!(
                "MTK 드라이버 설치 파일을 찾지 못했습니다: {}",
                driver_dir.display()
            ))
        })?
    };

    on_log(format!(
        "[Driver] MTK 드라이버 설치 파일을 실행합니다: {}",
        installer.display()
    ));
    handle_elevated_exit(run_elevated_file(&installer, "")?)?;

    if check_mtk_driver_installed_impl()? {
        on_log("[Driver] MTK 드라이버 설치 감지 완료".to_string());
        Ok(())
    } else {
        Err(LpmError::Install(
            "MTK 드라이버 설치 완료를 확인하지 못했습니다. 설치 창을 완료한 뒤 다시 시도해주세요.".to_string(),
        ))
    }
}

#[cfg(windows)]
fn download_file(label: &str, url: &str, out_path: &Path) -> Result<()> {
    let response = ureq::get(url)
        .config()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .header("User-Agent", "Mozilla/5.0")
        .call()
        .map_err(|err| LpmError::Install(format!("{label} 다운로드 실패: {err}")))?;

    if !response.status().is_success() {
        return Err(LpmError::Install(format!(
            "{label} 다운로드 HTTP 오류: {}",
            response.status().as_u16()
        )));
    }

    let mut reader = response.into_body().into_reader();
    let mut file = std::fs::File::create(out_path)?;
    std::io::copy(&mut reader, &mut file)?;
    Ok(())
}

#[cfg(windows)]
fn download_verified(label: &str, url: &str, sha256: &str, out_path: &Path) -> Result<()> {
    download_file(label, url, out_path)?;

    if sha256_hex(&std::fs::read(out_path)?) != sha256 {
        let _ = std::fs::remove_file(out_path);
        return Err(LpmError::Install(format!(
            "{label} 파일 무결성 검증 실패: SHA-256 불일치"
        )));
    }

    Ok(())
}

#[cfg(windows)]
fn extract_mtk_driver_zip_file(zip_path: &Path, target_dir: &Path) -> Result<()> {
    let file = std::fs::File::open(zip_path)?;

    let mut archive = zip::ZipArchive::new(file).map_err(|err| {
        LpmError::Install(format!(
            "MTK 드라이버 ZIP 열기 실패: {} / {err}",
            zip_path.display()
        ))
    })?;

    for index in 0..archive.len() {
        let mut file = archive.by_index(index).map_err(|err| {
            LpmError::Install(format!(
                "MTK 드라이버 ZIP 항목 읽기 실패: {} / {err}",
                zip_path.display()
            ))
        })?;

        let Some(enclosed_name) = file.enclosed_name().map(|path| path.to_path_buf()) else {
            continue;
        };

        let relative_path = normalize_mtk_driver_zip_entry_path(&enclosed_name);

        if relative_path.as_os_str().is_empty() {
            continue;
        }

        let out_path = target_dir.join(relative_path);

        if file.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }

        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut out_file = std::fs::File::create(&out_path)?;
        std::io::copy(&mut file, &mut out_file)?;
    }

    Ok(())
}

#[cfg(windows)]
fn normalize_mtk_driver_zip_entry_path(path: &Path) -> PathBuf {
    let mut normalized = path.to_path_buf();

    loop {
        let mut components = normalized.components();

        let Some(first) = components.next() else {
            return PathBuf::new();
        };

        if first
            .as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(MTK_DRIVER_PACKAGE_DIR_NAME)
            || first
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case("MTK-Driver")
        {
            normalized = components.as_path().to_path_buf();
            continue;
        }

        return normalized;
    }
}

#[cfg(windows)]
fn find_mtk_driver_installer(root: &Path) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    collect_files_by_extension(root, "exe", &mut candidates);

    let preferred_names = [
        MTK_DRIVER_INSTALLER_FILE_NAME,
        "MTK Driver Setup.exe",
        "DriverInstall.exe",
        "DriverInstaller.exe",
        "InstallDriver.exe",
        "MTK_Driver_Installer.exe",
        "setup.exe",
    ];

    for preferred in preferred_names {
        if let Some(path) = candidates.iter().find(|path| file_name_eq(path, preferred)) {
            return Some(path.clone());
        }
    }

    if let Some(path) = candidates.iter().find(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| {
                let lower = name.to_ascii_lowercase();
                lower.contains("install") || lower.contains("driver")
            })
            .unwrap_or(false)
    }) {
        return Some(path.clone());
    }

    candidates.into_iter().next()
}

#[cfg(windows)]
fn collect_files_by_extension(root: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };

    for entry in entries.filter_map(|entry| entry.ok()) {
        let path = entry.path();

        if path.is_dir() {
            collect_files_by_extension(&path, extension, out);
            continue;
        }

        if path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.eq_ignore_ascii_case(extension))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

#[cfg(windows)]
fn file_name_eq(path: &Path, expected: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.eq_ignore_ascii_case(expected))
        .unwrap_or(false)
}

#[cfg(windows)]
fn run_elevated_file(path: &Path, arguments: &str) -> Result<i32> {
    let path_text = powershell_single_quote_escape(&path.to_string_lossy());
    let script = format!(
        "try {{ $p = Start-Process -FilePath '{path_text}' {arguments} -Verb RunAs -Wait -PassThru -ErrorAction Stop; if ($null -eq $p.ExitCode) {{ exit 1 }} else {{ exit $p.ExitCode }} }} catch {{ exit 1223 }}"
    );

    Ok(hidden_powershell(&script)?.status.code().unwrap_or(-1))
}

#[cfg(windows)]
fn signed_by_microsoft(path: &Path) -> Result<bool> {
    let path_text = powershell_single_quote_escape(&path.to_string_lossy());
    let script = format!(
        "$s = Get-AuthenticodeSignature -LiteralPath '{path_text}'; if ($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -match 'O=Microsoft Corporation') {{ exit 0 }}; exit 1"
    );

    Ok(hidden_powershell(&script)?.status.success())
}

#[cfg(windows)]
fn hidden_powershell(script: &str) -> Result<Output> {
    let mut command = Command::new("powershell");
    command
        .env_remove("PSModulePath")
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-Command")
        .arg(script);

    command.creation_flags(CREATE_NO_WINDOW);

    command.output().map_err(LpmError::Io)
}

#[cfg(windows)]
fn handle_elevated_exit(code: i32) -> Result<()> {
    match code {
        0 => Ok(()),
        1223 => Err(LpmError::Install(
            "MTK 드라이버 설치가 관리자 권한 확인 창에서 취소되었습니다.".to_string(),
        )),
        other => Err(LpmError::Install(format!(
            "MTK 드라이버 설치 명령이 실패했습니다. exit_code={other}"
        ))),
    }
}

#[cfg(windows)]
fn powershell_single_quote_escape(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(test)]
mod fastboot_slot_a_guard_tests {
    use super::*;

    #[test]
    fn recognizes_a_and_b_slot_suffixes() {
        assert_eq!(normalize_fastboot_slot("a"), Some("_a"));
        assert_eq!(normalize_fastboot_slot("_a"), Some("_a"));
        assert_eq!(normalize_fastboot_slot("b"), Some("_b"));
        assert_eq!(normalize_fastboot_slot("_b"), Some("_b"));
    }

    #[test]
    fn rejects_unknown_slots() {
        for invalid in ["", "unknown", "none", "ab", "c"] {
            assert_eq!(normalize_fastboot_slot(invalid), None);
        }
    }

    #[test]
    fn rejects_single_slot_devices() {
        assert!(slot_support_diagnostic("1", "unknown").is_err());
        assert!(slot_support_diagnostic("unknown", "no").is_err());
        assert!(slot_support_diagnostic("2", "yes").is_ok());
        assert!(slot_support_diagnostic("unknown", "unknown").is_ok());
    }
}

#[cfg(test)]
mod adb_bootctl_slot_tests {
    use super::*;
    #[test]
    fn accepts_only_known_bootctl_slots() {
        assert_eq!(parse_bootctl_slot("0"), Some(0));
        assert_eq!(parse_bootctl_slot(" 1\n"), Some(1));
        for invalid in ["", "unknown", "Permission denied", "2", "0 1"] {
            assert_eq!(parse_bootctl_slot(invalid), None);
        }
    }
    #[test]
    fn running_slot_property_is_read_only_evidence_not_a_write() {
        let source = include_str!("lib.rs");
        assert!(source.contains("getprop ro.boot.slot_suffix"));
        assert!(!source.contains(&["setprop", "ro.boot.slot_suffix"].join(" ")));
        assert!(source.contains("bootctl set-active-boot-slot 0"));
        assert!(source.contains("bootctl is-slot-bootable 0"));
        assert!(source.contains("bootctl get-active-boot-slot"));
    }
}
