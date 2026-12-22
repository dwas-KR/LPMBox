import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEVICE = (ROOT / "crates/lpmbox-device/src/lib.rs").read_text(encoding="utf-8")
PORTS = (ROOT / "crates/lpmbox-device/src/preloader_windows.rs").read_text(encoding="utf-8")
MAIN = (ROOT / "crates/lpmbox-gui/src/main.rs").read_text(encoding="utf-8")

class PreloaderFastWatchTests(unittest.TestCase):
    def test_six_reboot_flows_arm_monitor_first(self):
        self.assertEqual(MAIN.count("PreloaderWatch::start(45)"),4)
        self.assertEqual(MAIN.count("let detect = preloader_watch.wait();"),4)
        needle = "lpmbox_device::trigger_rom_install_reboot_commands("
        for m in re.finditer(re.escape(needle),MAIN):
            before=MAIN[max(0,m.start()-750):m.start()]
            self.assertIn("let preloader_watch = lpmbox_device::PreloaderWatch::start(45)", before)
            self.assertIn("if !preloader_watch.is_armed()", before)
            self.assertIn("안전을 위해 재부팅을 취소", before)

    def test_native_ports_only_and_no_slow_subprocess_polling(self):
        self.assertIn("SetupDiGetClassDevsW", PORTS)
        self.assertIn("SetupDiEnumDeviceInfo", PORTS)
        self.assertIn("DIGCF_PRESENT", PORTS)
        self.assertIn("SPDRP_HARDWAREID", PORTS)
        self.assertIn("PortName", PORTS)
        self.assertIn("PID_2000", PORTS)
        self.assertIn("PRELOADER_POLL_INTERVAL_MS: u64 = 20", DEVICE)
        self.assertNotIn("run_and_find_preloader", DEVICE)
        self.assertNotIn("pnputil /enum-devices /connected", DEVICE)

    def test_old_driver_versions_are_not_accepted(self):
        self.assertIn("const MTK_DRIVER_VERSION: [u32; 3] = [5, 23, 7];", DEVICE)
        self.assertIn("if mtk_driver_version_is_current(value) {", DEVICE)
        self.assertIn(".ge(MTK_DRIVER_VERSION)", DEVICE)

    def test_watcher_scans_at_once_while_adb_reboot_runs_in_background(self):
        start = DEVICE.split("impl PreloaderWatch {",1)[1].split("pub fn is_armed",1)[0]
        self.assertLess(start.index("let _ = ready_tx.send(());"),
                        start.index("detect_preloader_until_timeout(timeout_secs, &watched)"))
        watch = DEVICE.split("fn detect_preloader_until_timeout(",1)[1].split("#[cfg(test)]",1)[0]
        self.assertLess(watch.index("detect_preloader_once();\n        if result.detected"),
                        watch.index("rounds.step("))
        self.assertIn('thread::spawn(|| adb_reboot_checked("").is_ok())',watch)

    def test_preloader_comes_before_brom_and_both_are_detected(self):
        self.assertIn('BROM_HARDWARE_ID: &str = "VID_0E8D&PID_0003"',PORTS)
        once = DEVICE.split("pub fn detect_preloader_once()",1)[1].split("#[derive",1)[0]
        self.assertLess(once.index("present.preloader"),once.index("present.brom"))
        self.assertEqual(once.count("detected: true"),2)

    def test_fastboot_fallback_only_after_adb_reboot_failure(self):
        reboot = DEVICE.split("pub fn trigger_rom_install_reboot_commands",1)[1].split(
            "pub fn disable_ota_updates",1)[0]
        self.assertIn("if adb_reboot_ok {",reboot)
        self.assertLess(reboot.index("if adb_reboot_ok {"),reboot.index("fastboot_reboot().is_ok()"))

    def test_failure_logs_include_port_diagnostics_and_safe_guidance(self):
        self.assertEqual(MAIN.count("[Port] PreLoader 검사 상세:"),4)
        self.assertEqual(MAIN.count("플래싱은 시작되지 않았습니다."),4)
        self.assertIn("detect.method.as_deref()",MAIN)

    def test_live_rear_usb_preloader_capture_is_recorded(self):
        self.assertIn("감시 시작 후 {elapsed}ms에 PreLoader 인식", DEVICE)
        self.assertIn("Duration::from_millis(1600)", DEVICE)
        self.assertEqual(MAIN.count("[Port] 실기기 PreLoader 감지:"),4)
        self.assertIn('if label.to_ascii_uppercase().contains(&format!("({port})"))', PORTS)

    def test_no_new_flash_spft_worker_steps(self):
        self.assertEqual(MAIN.count("lpmbox_spft::execute_firmware_download_streaming("),3)
        self.assertEqual(MAIN.count("lpmbox_spft::PrearmedProinfoReadback::start("),1)
        self.assertEqual(MAIN.count("lpmbox_spft::execute_proinfo_readback_streaming("),0)

if __name__=="__main__":
    unittest.main()
