#![windows_subsystem = "windows"]

mod appearance;
mod log_cleanup;
mod cache_cleanup;
mod rom_lk;
mod country_flags;
mod partition_wizard;
mod cn_rom_catalog;
use partition_wizard::{PartitionWizard,PartitionWizardMsg,PartitionMode};
include!("gbst_shell.rs");
use iced::widget::Space;
use appearance::{AccentChoice, Appearance, ThemeChoice, system_prefers_dark};

use chrono::Local;
use image as image_crate;
use iced::widget::{button, column, container, pick_list, row, scrollable, text as raw_iced_text, text_input};
use iced::{window, Background, Color, Element, Font, Length, Size, Subscription, Task, Theme};
use lpmbox_core::{
    BlockedFirmwareCheck, FirmwareInfo, FlashPreparedOutput, InstallMode, LpmError, PatchPlan,
    PatchValidationResult, PatchedPartitionSnapshot, ProinfoLiveEvent, ProinfoReadbackResult,
    RequiredPartitionCheck, RomRegion, SpftProgress,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const WINDOW_WIDTH: f32 = 1085.0;
const WINDOW_HEIGHT: f32 = 745.0;
const APP_DISPLAY_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

const LOG_FONT: u32 = 12;
const NOTO_SANS_KR_FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansKR.otf");
const APP_ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon.png");
const LPM_FONT_FAMILY: &str = "Noto Sans KR";
const LPMBOX_RELEASES_URL: &str = "https://github.com/dwas-KR/LPMBox/releases";
const LPMBOX_RELEASES_API_URL: &str = "https://api.github.com/repos/dwas-KR/LPMBox/releases?per_page=20";
const MODEL_TB375FC_IMAGE_BYTES: &[u8] = include_bytes!("../assets/models/TB375FC.png");
const MODEL_TB365FC_IMAGE_BYTES: &[u8] = include_bytes!("../assets/models/TB365FC.png");
const MODEL_TB335FC_IMAGE_BYTES: &[u8] = include_bytes!("../assets/models/TB335FC.png");
const ROM_INSTALL_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/earth_refresh.png");
const ROM_UPDATE_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/earth_upload.png");
const FOLDER_SELECT_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/folder_select.png");
const FOLDER_CHECK_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/folder_check.png");
const TABLET_CHECK_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/tablet_check.png");
const TABLET_X_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/tablet_x.png");
const TABLET_FIX_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/tablet_fix.png");
const WARNING_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/waring.png");
const NAV_HOME_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_home.png");
const NAV_REFRESH_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_refresh.png");
const NAV_TAB_SETTINGS_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_tab_settings.png");
const NAV_LPMBOX_ROOT_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_lpmbox_root.png");
const NAV_LPMBOX_UNROOT_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_lpmbox_unroot.png");
const NAV_LPMBOX_INFO_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_lpmbox_info.png");
const NAV_FIRMWARE_DOWNLOAD_ICON_BYTES: &[u8] =
    include_bytes!("../assets/icons/nav_firmware_download.png");
const NAV_QNA_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_qna.png");
const NAV_SETTINGS_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_settings.png");
const NAV_LOG_ICON_BYTES: &[u8] = include_bytes!("../assets/icons/nav_log.png");
const BATTERY_RING_GREEN_BYTES: &[u8] =
    include_bytes!("../assets/icons/battery_ring_green.png");
const BATTERY_RING_GRAY_BYTES: &[u8] =
    include_bytes!("../assets/icons/battery_ring_gray.png");
const LOADING_PROGRESS_FRAME_01_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_01.png");
const LOADING_PROGRESS_FRAME_02_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_02.png");
const LOADING_PROGRESS_FRAME_03_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_03.png");
const LOADING_PROGRESS_FRAME_04_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_04.png");
const LOADING_PROGRESS_FRAME_05_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_05.png");
const LOADING_PROGRESS_FRAME_06_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_06.png");
const LOADING_PROGRESS_FRAME_07_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_07.png");
const LOADING_PROGRESS_FRAME_08_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_08.png");
const LOADING_PROGRESS_FRAME_09_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_09.png");
const LOADING_PROGRESS_FRAME_10_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_10.png");
const LOADING_PROGRESS_FRAME_11_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_11.png");
const LOADING_PROGRESS_FRAME_12_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_12.png");
const LOADING_PROGRESS_FRAME_13_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_13.png");
const LOADING_PROGRESS_FRAME_14_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_14.png");
const LOADING_PROGRESS_FRAME_15_BYTES: &[u8] =
    include_bytes!("../assets/icons/loading_progress_frame_15.png");

const LOADING_PROGRESS_FRAME_BYTES: [&[u8]; 15] = [
    LOADING_PROGRESS_FRAME_01_BYTES,
    LOADING_PROGRESS_FRAME_02_BYTES,
    LOADING_PROGRESS_FRAME_03_BYTES,
    LOADING_PROGRESS_FRAME_04_BYTES,
    LOADING_PROGRESS_FRAME_05_BYTES,
    LOADING_PROGRESS_FRAME_06_BYTES,
    LOADING_PROGRESS_FRAME_07_BYTES,
    LOADING_PROGRESS_FRAME_08_BYTES,
    LOADING_PROGRESS_FRAME_09_BYTES,
    LOADING_PROGRESS_FRAME_10_BYTES,
    LOADING_PROGRESS_FRAME_11_BYTES,
    LOADING_PROGRESS_FRAME_12_BYTES,
    LOADING_PROGRESS_FRAME_13_BYTES,
    LOADING_PROGRESS_FRAME_14_BYTES,
    LOADING_PROGRESS_FRAME_15_BYTES,
];

const LOADING_PROGRESS_SIZE: u32 = 74;
const LOADING_PROGRESS_ACTIVE_ALPHA_THRESHOLD: u8 = 220;

const SIDEBAR_RAIL_WIDTH: f32 = 80.0;
const SIDEBAR_EXPANDED_WIDTH: f32 = 232.0;
const EXPANDED_CONTENT_WIDTH: f32 = 1000.0;
const LOG_WRAP_CHARS: usize = 86;

const ROM_ROUTINE_CARD_WIDTH: f32 = 620.0;
const ROM_ROUTINE_HANDLE_WIDTH: f32 = 31.0;
const ROM_ROUTINE_HANDLE_RIGHT_PADDING: f32 = 0.0;
const ROM_ROUTINE_EXPAND_WIDTH: f32 = 330.0;

const ROM_HOVER_OPEN_DELAY_MS: u64 = 200;
const ROM_DIM_ALPHA: f32 = 0.50;
const UI_SPINNER_FRAMES: [&str; 4] = ["│", "╱", "━", "╲"];
const INTERNAL_SPINNER_PREFIX: &str = "\u{001e}LPMBOX_SPINNER\u{001f}";

static ACTIVE_LANGUAGE_INDEX: AtomicU8 = AtomicU8::new(1);

fn lpm_ui_display_text(content: String) -> String {
    if active_language_option() == LanguageOption::Arabic && !content.trim().is_empty() {
        format!("\u{2067}{}\u{2069}", content)
    } else {
        content
    }
}

fn text<'a>(content: impl Into<String>) -> iced::widget::Text<'a> {
    raw_iced_text(lpm_ui_display_text(lpm_translate_owned(content.into())))
}

fn active_language_option() -> LanguageOption {
    LanguageOption::from_index(ACTIVE_LANGUAGE_INDEX.load(Ordering::Relaxed))
}

fn set_active_language_option(language: LanguageOption) {
    ACTIVE_LANGUAGE_INDEX.store(language.index(), Ordering::Relaxed);
}

fn lpm_language_config_path() -> PathBuf {
    lpmbox_core::app_paths::language_config_path()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InitialLanguageSource {
    SavedConfig,
    WindowsOsLocale,
    DefaultEnglish,
}

impl InitialLanguageSource {
    fn label(self) -> &'static str {
        match self {
            InitialLanguageSource::SavedConfig => "저장된 언어 설정",
            InitialLanguageSource::WindowsOsLocale => "Windows OS 언어",
            InitialLanguageSource::DefaultEnglish => "기본값 English",
        }
    }
}

fn load_saved_language_code() -> Option<String> {
    std::fs::read_to_string(lpm_language_config_path())
        .ok()
        .map(|code| code.trim().to_string())
        .filter(|code| !code.is_empty())
}

fn save_language_option(language: LanguageOption) {
    let path = lpm_language_config_path();
    let _ = lpmbox_core::config_store::write_atomically(&path, language.code().as_bytes());
}

fn resolve_initial_language_option(
    saved_code: Option<&str>,
    os_locale: Option<&str>,
) -> (LanguageOption, InitialLanguageSource) {
    if let Some(language) = saved_code.and_then(LanguageOption::from_code) {
        return (language, InitialLanguageSource::SavedConfig);
    }

    if let Some(language) = os_locale.and_then(LanguageOption::from_locale) {
        return (language, InitialLanguageSource::WindowsOsLocale);
    }

    (LanguageOption::English, InitialLanguageSource::DefaultEnglish)
}

fn initial_language_option_with_source() -> (LanguageOption, InitialLanguageSource) {
    let saved_code = load_saved_language_code();
    let os_locale = sys_locale::get_locale();

    resolve_initial_language_option(saved_code.as_deref(), os_locale.as_deref())
}

fn detach_spinner_frame_owned(content: String) -> (String, Option<&'static str>) {
    let trimmed = content.trim_end();
    for frame in UI_SPINNER_FRAMES {
        if let Some(base) = trimmed.strip_suffix(frame) {
            return (base.trim_end().to_string(), Some(frame));
        }
    }
    (content, None)
}

fn lpm_option_rom_line(lang: LanguageOption, image_folder: bool, value: &str) -> String {
    let label = match (lang, image_folder) {
        (LanguageOption::English, true) => "Image folder ROM",
        (LanguageOption::Russian, true) => "ROM папки image",
        (LanguageOption::Japanese, true) => "imageフォルダーROM",
        (LanguageOption::TraditionalChinese, true) => "image 資料夾 ROM",
        (LanguageOption::Vietnamese, true) => "ROM thư mục image",
        (LanguageOption::Greek, true) => "ROM φακέλου image",
        (LanguageOption::Hindi, true) => "image फ़ोल्डर ROM",
        (LanguageOption::Georgian, true) => "image საქაღალდის ROM",
        (LanguageOption::Dutch, true) => "ROM van image-map",
        (LanguageOption::Arabic, true) => "ROM مجلد image",
        (LanguageOption::Spanish, true) => "ROM de carpeta image",
        (LanguageOption::Korean, true) => "image 폴더 롬",
        (LanguageOption::English, false) => "Installed ROM",
        (LanguageOption::Russian, false) => "Установленная ROM",
        (LanguageOption::Japanese, false) => "インストール済みROM",
        (LanguageOption::TraditionalChinese, false) => "已安裝 ROM",
        (LanguageOption::Vietnamese, false) => "ROM đã cài",
        (LanguageOption::Greek, false) => "Εγκατεστημένη ROM",
        (LanguageOption::Hindi, false) => "इंस्टॉल ROM",
        (LanguageOption::Georgian, false) => "დაყენებული ROM",
        (LanguageOption::Dutch, false) => "Geïnstalleerde ROM",
        (LanguageOption::Arabic, false) => "الروم المثبت",
        (LanguageOption::Spanish, false) => "ROM instalada",
        (LanguageOption::Korean, false) => "기기에 설치된 롬",
    };

    let rom = if value.trim().is_empty() || value.trim() == "감지 전" || value.trim() == "알 수 없음" {
        lpm_translate_owned("알 수 없음".to_string())
    } else {
        lpm_translate_for(lang, value.to_string())
    };

    format!("{label}: {rom}")
}

fn lpm_rom_option_text(lang: LanguageOption, key: &str) -> &'static str {
    match key {
        "data_wipe_title" => match lang {
            LanguageOption::English => "Factory reset",
            LanguageOption::Korean => "데이터 초기화",
            LanguageOption::Russian => "Сброс данных",
            LanguageOption::Japanese => "データ初期化",
            LanguageOption::TraditionalChinese => "清除資料",
            LanguageOption::Vietnamese => "Xóa dữ liệu",
            LanguageOption::Greek => "Διαγραφή δεδομένων",
            LanguageOption::Hindi => "डेटा रीसेट",
            LanguageOption::Georgian => "მონაცემების წაშლა",
            LanguageOption::Dutch => "Fabrieksreset",
            LanguageOption::Arabic => "مسح البيانات",
            LanguageOption::Spanish => "Restablecer datos",
        },
        "wipe_required" => match lang {
            LanguageOption::English => "A factory reset is required for stability.",
            LanguageOption::Korean => "안정성을 위해 데이터 초기화를 필수적으로 해야 합니다.",
            LanguageOption::Russian => "Для стабильности требуется сброс данных.",
            LanguageOption::Japanese => "安定性のため、データ初期化が必要です。",
            LanguageOption::TraditionalChinese => "為了穩定性，必須清除資料。",
            LanguageOption::Vietnamese => "Cần xóa dữ liệu để đảm bảo ổn định.",
            LanguageOption::Greek => "Για σταθερότητα απαιτείται διαγραφή δεδομένων.",
            LanguageOption::Hindi => "स्थिरता के लिए डेटा रीसेट आवश्यक है।",
            LanguageOption::Georgian => "სტაბილურობისთვის საჭიროა მონაცემების წაშლა.",
            LanguageOption::Dutch => "Voor stabiliteit is een fabrieksreset vereist.",
            LanguageOption::Arabic => "يلزم مسح البيانات لضمان الاستقرار.",
            LanguageOption::Spanish => "Es obligatorio restablecer los datos para garantizar la estabilidad.",
        },
        "wipe_if_enabled" => match lang {
            LanguageOption::English => "If enabled, the device will be wiped.",
            LanguageOption::Korean => "활성화할 경우 기기를 초기화합니다.",
            LanguageOption::Russian => "Если включено, устройство будет сброшено.",
            LanguageOption::Japanese => "有効にすると端末を初期化します。",
            LanguageOption::TraditionalChinese => "啟用時會清除裝置資料。",
            LanguageOption::Vietnamese => "Nếu bật, thiết bị sẽ bị xóa dữ liệu.",
            LanguageOption::Greek => "Αν ενεργοποιηθεί, τα δεδομένα της συσκευής θα διαγραφούν.",
            LanguageOption::Hindi => "चालू करने पर डिवाइस का सारा डेटा मिट जाएगा।",
            LanguageOption::Georgian => "ჩართვის შემთხვევაში მოწყობილობის მონაცემები წაიშლება.",
            LanguageOption::Dutch => "Als dit is ingeschakeld, wordt het apparaat gewist.",
            LanguageOption::Arabic => "عند التفعيل، سيتم مسح الجهاز.",
            LanguageOption::Spanish => "Si se activa, se restablecerá el dispositivo.",
        },
        "prc_install_wipe_required" => match lang {
            LanguageOption::English => "Installing PRC (China ROM) requires a factory reset.",
            LanguageOption::Korean => "PRC(중국 내수롬) 설치는 데이터 초기화가 필수입니다.",
            LanguageOption::Russian => "Установка PRC (китайской ROM) требует сброса данных.",
            LanguageOption::Japanese => "PRC（中国版ROM）のインストールにはデータ初期化が必要です。",
            LanguageOption::TraditionalChinese => "安裝 PRC（中國版 ROM）時必須清除資料。",
            LanguageOption::Vietnamese => "Cài PRC (ROM Trung Quốc) bắt buộc phải xóa dữ liệu.",
            LanguageOption::Greek => "Η εγκατάσταση PRC (κινεζική ROM) απαιτεί διαγραφή δεδομένων.",
            LanguageOption::Hindi => "PRC (चाइना ROM) इंस्टॉल करने के लिए डेटा रीसेट ज़रूरी है।",
            LanguageOption::Georgian => "PRC-ის (ჩინური ROM) დასაყენებლად საჭიროა მონაცემების წაშლა.",
            LanguageOption::Dutch => "Voor installatie van PRC (China-ROM) is een fabrieksreset vereist.",
            LanguageOption::Arabic => "يتطلب تثبيت PRC (ROM الصين) مسح البيانات.",
            LanguageOption::Spanish => "Instalar PRC (ROM china) requiere restablecer los datos.",
        },
        "country_title" => match lang {
            LanguageOption::English => "Country Code",
            LanguageOption::Korean => "국가 코드",
            LanguageOption::Russian => "Код страны",
            LanguageOption::Japanese => "国コード",
            LanguageOption::TraditionalChinese => "國家代碼",
            LanguageOption::Vietnamese => "Mã quốc gia",
            LanguageOption::Greek => "Κωδικός χώρας",
            LanguageOption::Hindi => "देश कोड",
            LanguageOption::Georgian => "ქვეყნის კოდი",
            LanguageOption::Dutch => "Landcode",
            LanguageOption::Arabic => "رمز البلد",
            LanguageOption::Spanish => "Código de país",
        },
        "country_locked" => match lang {
            LanguageOption::English => "The country code cannot be changed for PRC (China ROM).",
            LanguageOption::Korean => "PRC(중국 내수롬)은 국가 코드를 변경할 수 없습니다.",
            LanguageOption::Russian => "Для PRC (китайской ROM) код страны изменить нельзя.",
            LanguageOption::Japanese => "PRC（中国版ROM）では国コードを変更できません。",
            LanguageOption::TraditionalChinese => "PRC（中國版 ROM）無法變更國家代碼。",
            LanguageOption::Vietnamese => "Không thể đổi mã quốc gia cho PRC (ROM Trung Quốc).",
            LanguageOption::Greek => "Για PRC (κινεζική ROM) δεν μπορεί να αλλάξει ο κωδικός χώρας.",
            LanguageOption::Hindi => "PRC (चाइना ROM) पर देश कोड नहीं बदला जा सकता।",
            LanguageOption::Georgian => "PRC-ზე (ჩინური ROM) ქვეყნის კოდის შეცვლა შეუძლებელია.",
            LanguageOption::Dutch => "De landcode kan niet worden gewijzigd voor PRC (China-ROM).",
            LanguageOption::Arabic => "لا يمكن تغيير رمز البلد في PRC (ROM الصين).",
            LanguageOption::Spanish => "No se puede cambiar el código de país en PRC (ROM china).",
        },
        "country_change" => match lang {
            LanguageOption::English => "Change the country code on the device.",
            LanguageOption::Korean => "기기의 국가 코드를 변경합니다.",
            LanguageOption::Russian => "Изменить код страны на устройстве.",
            LanguageOption::Japanese => "端末の国コードを変更します。",
            LanguageOption::TraditionalChinese => "變更裝置上的國家代碼。",
            LanguageOption::Vietnamese => "Đổi mã quốc gia trên thiết bị.",
            LanguageOption::Greek => "Αλλαγή του κωδικού χώρας στη συσκευή.",
            LanguageOption::Hindi => "डिवाइस पर देश कोड बदलें।",
            LanguageOption::Georgian => "შეცვალეთ ქვეყნის კოდი მოწყობილობაზე.",
            LanguageOption::Dutch => "Wijzig de landcode op het apparaat.",
            LanguageOption::Arabic => "تغيير رمز البلد على الجهاز.",
            LanguageOption::Spanish => "Cambia el código de país del dispositivo.",
        },
        "detected_country" => match lang {
            LanguageOption::English => "Detected country code",
            LanguageOption::Korean => "감지된 국가 코드",
            LanguageOption::Russian => "Обнаруженный код страны",
            LanguageOption::Japanese => "検出された国コード",
            LanguageOption::TraditionalChinese => "偵測到的國家代碼",
            LanguageOption::Vietnamese => "Mã quốc gia đã phát hiện",
            LanguageOption::Greek => "Εντοπισμένος κωδικός χώρας",
            LanguageOption::Hindi => "पहचाना गया देश कोड",
            LanguageOption::Georgian => "აღმოჩენილი ქვეყნის კოდი",
            LanguageOption::Dutch => "Gedetecteerde landcode",
            LanguageOption::Arabic => "رمز البلد المكتشف",
            LanguageOption::Spanish => "Código de país detectado",
        },
        "selected_country" => match lang {
            LanguageOption::English => "Selected country code",
            LanguageOption::Korean => "선택한 국가 코드",
            LanguageOption::Russian => "Выбранный код страны",
            LanguageOption::Japanese => "選択した国コード",
            LanguageOption::TraditionalChinese => "已選擇的國家代碼",
            LanguageOption::Vietnamese => "Mã quốc gia đã chọn",
            LanguageOption::Greek => "Επιλεγμένος κωδικός χώρας",
            LanguageOption::Hindi => "चयनित देश कोड",
            LanguageOption::Georgian => "არჩეული ქვეყნის კოდი",
            LanguageOption::Dutch => "Geselecteerde landcode",
            LanguageOption::Arabic => "رمز البلد المحدد",
            LanguageOption::Spanish => "Código de país seleccionado",
        },
        "unavailable" => match lang {
            LanguageOption::English => "Unavailable",
            LanguageOption::Korean => "선택 불가",
            LanguageOption::Russian => "Недоступно",
            LanguageOption::Japanese => "選択不可",
            LanguageOption::TraditionalChinese => "無法選擇",
            LanguageOption::Vietnamese => "Không khả dụng",
            LanguageOption::Greek => "Μη διαθέσιμο",
            LanguageOption::Hindi => "उपलब्ध नहीं",
            LanguageOption::Georgian => "მიუწვდომელია",
            LanguageOption::Dutch => "Niet beschikbaar",
            LanguageOption::Arabic => "غير متاح",
            LanguageOption::Spanish => "No disponible",
        },
        "not_selected" => match lang {
            LanguageOption::English => "Not selected",
            LanguageOption::Korean => "선택 안 됨",
            LanguageOption::Russian => "Не выбрано",
            LanguageOption::Japanese => "未選択",
            LanguageOption::TraditionalChinese => "未選擇",
            LanguageOption::Vietnamese => "Chưa chọn",
            LanguageOption::Greek => "Δεν επιλέχθηκε",
            LanguageOption::Hindi => "चयनित नहीं",
            LanguageOption::Georgian => "არ არის არჩეული",
            LanguageOption::Dutch => "Niet geselecteerd",
            LanguageOption::Arabic => "غير محدد",
            LanguageOption::Spanish => "No seleccionado",
        },
        "unknown" => match lang {
            LanguageOption::English => "Unknown",
            LanguageOption::Korean => "알 수 없음",
            LanguageOption::Russian => "Неизвестно",
            LanguageOption::Japanese => "不明",
            LanguageOption::TraditionalChinese => "未知",
            LanguageOption::Vietnamese => "Không xác định",
            LanguageOption::Greek => "Άγνωστο",
            LanguageOption::Hindi => "अज्ञात",
            LanguageOption::Georgian => "უცნობია",
            LanguageOption::Dutch => "Onbekend",
            LanguageOption::Arabic => "غير معروف",
            LanguageOption::Spanish => "Desconocido",
        },
        "select" => match lang {
            LanguageOption::English => "Select",
            LanguageOption::Korean => "선택",
            LanguageOption::Russian => "Выбрать",
            LanguageOption::Japanese => "選択",
            LanguageOption::TraditionalChinese => "選擇",
            LanguageOption::Vietnamese => "Chọn",
            LanguageOption::Greek => "Επιλογή",
            LanguageOption::Hindi => "चुनें",
            LanguageOption::Georgian => "არჩევა",
            LanguageOption::Dutch => "Selecteren",
            LanguageOption::Arabic => "اختيار",
            LanguageOption::Spanish => "Seleccionar",
        },
        "back" => match lang {
            LanguageOption::English => "Back",
            LanguageOption::Korean => "이전 메뉴로 이동",
            LanguageOption::Russian => "Назад",
            LanguageOption::Japanese => "前のメニューへ",
            LanguageOption::TraditionalChinese => "返回",
            LanguageOption::Vietnamese => "Quay lại",
            LanguageOption::Greek => "Πίσω",
            LanguageOption::Hindi => "वापस",
            LanguageOption::Georgian => "უკან",
            LanguageOption::Dutch => "Terug",
            LanguageOption::Arabic => "رجوع",
            LanguageOption::Spanish => "Atrás",
        },
        "continue" => match lang {
            LanguageOption::English => "Continue",
            LanguageOption::Korean => "계속",
            LanguageOption::Russian => "Продолжить",
            LanguageOption::Japanese => "続行",
            LanguageOption::TraditionalChinese => "繼續",
            LanguageOption::Vietnamese => "Tiếp tục",
            LanguageOption::Greek => "Συνέχεια",
            LanguageOption::Hindi => "जारी रखें",
            LanguageOption::Georgian => "გაგრძელება",
            LanguageOption::Dutch => "Doorgaan",
            LanguageOption::Arabic => "متابعة",
            LanguageOption::Spanish => "Continuar",
        },
        "before_start" => match lang {
            LanguageOption::English => "Before you start",
            LanguageOption::Korean => "시작 전 확인",
            LanguageOption::Russian => "Перед началом",
            LanguageOption::Japanese => "開始前の確認",
            LanguageOption::TraditionalChinese => "開始前確認",
            LanguageOption::Vietnamese => "Kiểm tra trước khi bắt đầu",
            LanguageOption::Greek => "Πριν ξεκινήσετε",
            LanguageOption::Hindi => "शुरू करने से पहले",
            LanguageOption::Georgian => "დაწყებამდე",
            LanguageOption::Dutch => "Voordat u begint",
            LanguageOption::Arabic => "قبل البدء",
            LanguageOption::Spanish => "Antes de empezar",
        },
        _ => "",
    }
}

fn lpm_cn_rom_is_dark(theme: &Theme) -> bool {
    let bg = theme.palette().background;
    bg.r + bg.g + bg.b < 1.55
}

fn lpm_cn_rom_popup_container_style(theme: &Theme) -> container::Style {
    let c = shell_colors(theme);
    let dark = lpm_cn_rom_is_dark(theme);
    container::Style {
        background: Some(Background::Color(c.page)),
        text_color: Some(c.text),
        border: iced::Border {
            radius: 14.0.into(),
            width: 1.0,
            color: c.border,
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if dark { 0.45 } else { 0.14 }),
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 28.0,
        },
        ..container::Style::default()
    }
}

fn lpm_cn_rom_card_container_style(theme: &Theme) -> container::Style {
    let c = shell_colors(theme);
    let dark = lpm_cn_rom_is_dark(theme);
    container::Style {
        background: Some(Background::Color(c.panel)),
        text_color: Some(c.text),
        border: iced::Border {
            radius: 11.0.into(),

            width: if dark { 1.0 } else { 0.0 },
            color: if dark { c.border } else { Color::TRANSPARENT },
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if dark { 0.38 } else { 0.09 }),
            offset: iced::Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
        ..container::Style::default()
    }
}

fn lpm_rounded_primary_button_style(
    theme: &Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let c = shell_colors(theme);
    let hovered = matches!(status, iced::widget::button::Status::Hovered);
    iced::widget::button::Style {
        background: Some(Background::Color(if hovered {
            Color::from_rgba(c.accent.r, c.accent.g, c.accent.b, 0.87)
        } else {
            c.accent
        })),
        text_color: Color::WHITE,
        border: iced::Border {
            radius: 11.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..iced::widget::button::Style::default()
    }
}

fn lpm_rounded_secondary_button_style(
    theme: &Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let c = shell_colors(theme);
    let hovered = matches!(status, iced::widget::button::Status::Hovered);
    iced::widget::button::Style {
        background: Some(Background::Color(if hovered { c.tint } else { c.panel })),
        text_color: c.text,
        border: iced::Border {
            radius: 11.0.into(),
            width: 1.0,
            color: c.border,
        },
        ..iced::widget::button::Style::default()
    }
}

fn lpm_translate_fixed_or(ko_source: &str, en_fallback: &str) -> String {
    let lang = active_language_option();
    if lang.is_korean() {
        return ko_source.to_string();
    }
    lpmbox_core::language_catalog::translate_fixed(lang.code(), ko_source)
        .unwrap_or_else(|| en_fallback.to_string())
}

fn lpm_localized_lpm_error_message(err: &LpmError) -> String {
    match err {
        LpmError::SellerRomDetected(model) => {
            let template = lpmbox_core::error::SELLER_ROM_MESSAGE_TEMPLATE;
            lpm_translate_fixed_or(template, template).replace("{model}", model)
        }
        _ => err.to_string(),
    }
}

fn lpm_translate_owned(content: String) -> String {
    lpm_translate_for(active_language_option(), content)
}

fn lpm_translate_for(lang: LanguageOption, content: String) -> String {
    use lpmbox_core::language_catalog::{translate_fixed, translate_template};

    if lang.is_korean() {
        return translate_fixed(lang.code(), &content).unwrap_or(content);
    }

    let (content, spinner_frame) = detach_spinner_frame_owned(content);
    let translate_part = |part: &str| lpm_translate_for(lang, part.to_string());

    let localized = translate_fixed(lang.code(), &content)
        .or_else(|| translate_template(lang.code(), &content, translate_part))
        .unwrap_or_else(|| {
            if !contains_hangul(&content) {
                content
            } else if content.contains('\n') {
                content.split('\n').map(translate_part).collect::<Vec<_>>().join("\n")
            } else if let Some((mark, (head, tail))) = [" / ", ", ", ": ", "="]
                .into_iter()
                .find_map(|mark| Some((mark, content.rsplit_once(mark)?)))
            {
                format!("{}{mark}{}", translate_part(head), translate_part(tail))
            } else {
                content
            }
        });

    if let Some(frame) = spinner_frame {
        format!("{} {}", localized.trim_end(), frame)
    } else {
        localized
    }
}

fn contains_hangul(text: &str) -> bool {
    text.chars().any(|ch| matches!(ch, '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7af}' | '\u{d7b0}'..='\u{d7ff}'))
}

fn lpm_routine_version_log_text(
    lang: LanguageOption,
    firmware: Option<&FirmwareInfo>,
) -> String {
    let image_version = if let Some(info) = firmware {
        let model = info.model.trim();
        let region = match info.region {
            RomRegion::Prc => "PRC",
            RomRegion::Row => "ROW",
            RomRegion::Unknown => "UNKNOWN",
        };
        let raw_version = info
            .version
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("UNKNOWN");
        let version = raw_version.strip_suffix("_ST").unwrap_or(raw_version);

        format!("{model}_{region}_{version}")
    } else {
        "UNKNOWN_UNKNOWN_UNKNOWN".to_string()
    };

    match lang {
        LanguageOption::English => format!(
            "[LPMBOX] LPMBox program version: {APP_DISPLAY_VERSION} / Selected image folder: {image_version}"
        ),
        LanguageOption::Korean => format!(
            "[LPMBOX] LPMBOX 프로그램 버전: {APP_DISPLAY_VERSION} / 선택한 image 폴더: {image_version}"
        ),
        LanguageOption::Russian => format!(
            "[LPMBOX] Версия программы LPMBox: {APP_DISPLAY_VERSION} / Выбранная папка image: {image_version}"
        ),
        LanguageOption::Japanese => format!(
            "[LPMBOX] LPMBoxプログラムバージョン: {APP_DISPLAY_VERSION} / 選択したimageフォルダー: {image_version}"
        ),
        LanguageOption::TraditionalChinese => format!(
            "[LPMBOX] LPMBox 程式版本：{APP_DISPLAY_VERSION} / 已選擇的 image 資料夾：{image_version}"
        ),
        LanguageOption::Vietnamese => format!(
            "[LPMBOX] Phiên bản chương trình LPMBox: {APP_DISPLAY_VERSION} / Thư mục image đã chọn: {image_version}"
        ),
        LanguageOption::Greek => format!(
            "[LPMBOX] Έκδοση προγράμματος LPMBox: {APP_DISPLAY_VERSION} / Επιλεγμένος φάκελος image: {image_version}"
        ),
        LanguageOption::Hindi => format!(
            "[LPMBOX] LPMBox प्रोग्राम संस्करण: {APP_DISPLAY_VERSION} / चयनित image फ़ोल्डर: {image_version}"
        ),
        LanguageOption::Georgian => format!(
            "[LPMBOX] LPMBox პროგრამის ვერსია: {APP_DISPLAY_VERSION} / არჩეული image საქაღალდე: {image_version}"
        ),
        LanguageOption::Dutch => format!(
            "[LPMBOX] LPMBox-programmaversie: {APP_DISPLAY_VERSION} / Geselecteerde image-map: {image_version}"
        ),
        LanguageOption::Arabic => format!(
            "[LPMBOX] إصدار برنامج LPMBox: {APP_DISPLAY_VERSION} / مجلد image المحدد: {image_version}"
        ),
        LanguageOption::Spanish => format!(
            "[LPMBOX] Versión del programa LPMBox: {APP_DISPLAY_VERSION} / Carpeta image seleccionada: {image_version}"
        ),
    }
}

fn lpm_equal_button_width(labels: &[&str], min_width: f32, max_width: f32) -> f32 {
    let mut widest = min_width;
    for label in labels {
        let mut width = 32.0;
        for ch in label.chars() {
            width += if ch.is_ascii() { 7.0 } else { 11.0 };
        }
        if width > widest {
            widest = width;
        }
    }
    widest.clamp(min_width, max_width)
}

fn lpm_advanced_two_columns(window_width: f32) -> bool {
    window_width >= 1080.0 && window_width - SIDEBAR_EXPANDED_WIDTH >= 840.0
}

const ROM_FOLDER_LEFT_CARD_WIDTH: f32 = 378.0;
const ROM_FOLDER_RIGHT_COLUMN_WIDTH: f32 = 275.0;
const ROM_FOLDER_CARDS_GAP: f32 = 12.0;

fn lpm_firmware_summary_two_columns(window_width: f32, sidebar_width: f32) -> bool {
    let body_width = window_width - sidebar_width - 40.0 - 28.0;
    body_width >= ROM_FOLDER_LEFT_CARD_WIDTH + ROM_FOLDER_RIGHT_COLUMN_WIDTH + ROM_FOLDER_CARDS_GAP
}

fn lpm_rom_panel_can_center(
    has_firmware_info: bool,
    has_firmware_error: bool,
    window_width: f32,
    window_height: f32,
    sidebar_width: f32,
) -> bool {
    if !has_firmware_info {
        return true;
    }
    !has_firmware_error
        && window_height >= 720.0
        && lpm_firmware_summary_two_columns(window_width, sidebar_width)
}

fn lpm_rom_card_width(window_width: f32, sidebar_width: f32) -> f32 {
    (window_width - sidebar_width - 64.0).clamp(350.0, ROM_ROUTINE_CARD_WIDTH)
}

fn lpm_rom_card_height(lang: LanguageOption) -> f32 {
    match lang {
        LanguageOption::Korean | LanguageOption::English |
        LanguageOption::Japanese | LanguageOption::TraditionalChinese => 112.0,
        _ => 148.0,
    }
}

fn lpm_routine_title_size() -> u32 {
    match active_language_option() {
        LanguageOption::English | LanguageOption::Korean => 22,
        LanguageOption::Japanese | LanguageOption::TraditionalChinese => 21,
        _ => 19,
    }
}

fn lpm_routine_body_size() -> u32 {
    match active_language_option() {
        LanguageOption::English | LanguageOption::Korean => 13,
        _ => 12,
    }
}

fn lpm_slide_title_size() -> u32 {
    match active_language_option() {
        LanguageOption::English | LanguageOption::Korean => 13,
        _ => 12,
    }
}

fn lpm_slide_body_size() -> u32 {
    match active_language_option() {
        LanguageOption::English | LanguageOption::Korean => 11,
        _ => 10,
    }
}

fn lpm_omitted_log_message(count: usize) -> String {
    match active_language_option() {
        LanguageOption::English => format!("... {count} previous log lines were omitted for screen rendering performance. You can check the full contents by saving the log. ..."),
        LanguageOption::Korean => format!("... 이전 로그 {count}개는 화면 렌더링 성능을 위해 생략되었습니다. 전체 내용은 로그 저장으로 확인할 수 있습니다. ..."),
        LanguageOption::Russian => format!("... Предыдущие строки журнала ({count}) скрыты, чтобы экран работал быстрее. Весь текст можно посмотреть, сохранив журнал. ..."),
        LanguageOption::Japanese => format!("... 画面表示の負荷を抑えるため、以前のログ {count}行を省略しました。ログを保存すると全文を確認できます。 ..."),
        LanguageOption::TraditionalChinese => format!("... 為維持畫面顯示效能，已省略先前的 {count} 行日誌。儲存日誌後即可查看完整內容。 ..."),
        LanguageOption::Vietnamese => format!("... {count} dòng nhật ký trước đã được ẩn để tối ưu hiệu năng hiển thị. Có thể xem toàn bộ bằng cách lưu nhật ký. ..."),
        LanguageOption::Greek => format!("... {count} προηγούμενες γραμμές καταγραφής παραλείφθηκαν για καλύτερη απόδοση εμφάνισης. Μπορείτε να δείτε το πλήρες περιεχόμενο αποθηκεύοντας το αρχείο καταγραφής. ..."),
        LanguageOption::Hindi => format!("... पिछली {count} लॉग पंक्तियाँ स्क्रीन रेंडरिंग प्रदर्शन के लिए छोड़ी गईं। पूरा विवरण लॉग सहेजकर देखा जा सकता है। ..."),
        LanguageOption::Georgian => format!("... ეკრანზე სწრაფი ჩვენებისთვის ჟურნალის წინა {count} ხაზი გამოტოვებულია. სრული შინაარსის სანახავად შეინახეთ ჟურნალი. ..."),
        LanguageOption::Dutch => format!("... {count} vorige logregels zijn overgeslagen voor betere schermprestaties. De volledige inhoud is beschikbaar door het logboek op te slaan. ..."),
        LanguageOption::Arabic => format!("... لتحسين أداء العرض، تم إخفاء أسطر سابقة من السجل (عددها: {count}). يمكنك الاطلاع على المحتوى الكامل بحفظ السجل. ..."),
        LanguageOption::Spanish => format!("... Se omitieron {count} líneas de registro anteriores para mejorar el rendimiento de renderizado. Puede ver el contenido completo guardando el registro. ..."),
    }
}

const LOG_VISIBLE_MAX_LINES: usize = 500;
const DASHBOARD_REFRESH_INTERVAL: Duration = Duration::from_secs(3);
const DASHBOARD_MODEL_TIMEOUT_INTERVAL: Duration = Duration::from_millis(500);
const LIVE_EVENT_DRAIN_INTERVAL: Duration = Duration::from_millis(250);
const ROM_CHECK_LOADING_INTERVAL: Duration = Duration::from_millis(140);
const SIDEBAR_ANIM_INTERVAL: Duration = Duration::from_millis(16);
const ROM_SLIDE_ANIM_INTERVAL: Duration = Duration::from_millis(16);
const SIDEBAR_ANIM_FACTOR: f32 = 0.15;
const SIDEBAR_ANIM_THRESHOLD: f32 = 0.004;
const ROM_SLIDE_ANIM_FACTOR: f32 = 0.15;
const ROM_SLIDE_ANIM_THRESHOLD: f32 = 0.75;

const ROM_FOLDER_INFO_TITLE_FONT: u32 = 15;
const ROM_FOLDER_INFO_VALUE_FONT: u32 = 12;
const ROM_FOLDER_INFO_VALUE_MAX_CHARS: usize = 34;

const ROM_RIGHT_INFO_TITLE_FONT: u32 = 12;
const ROM_RIGHT_INFO_VALUE_FONT: u32 = 11;
const ROM_RIGHT_INFO_VALUE_MAX_CHARS: usize = 28;

const ROM_BOTTOM_BUTTON_FONT: u32 = 12;

const LPMBOX_MIN_BATTERY_LEVEL: u8 = 20;

const IMAGE_FOLDER_MARKER: &str = "vendor_boot-debug.img";

fn resolve_image_folder_selection(selected: &Path) -> Result<PathBuf, &'static str> {
    const NOT_FOUND: &str = "선택한 경로에 image 폴더가 없습니다. image 폴더 또는 그 상위 폴더를 선택해주세요.";
    if !selected.is_dir() {
        return Err(NOT_FOUND);
    }
    for candidate in selected.ancestors() {
        if candidate.is_dir() && candidate.join(IMAGE_FOLDER_MARKER).is_file() {
            return Ok(candidate.to_path_buf());
        }
    }
    if let Ok(entries) = std::fs::read_dir(selected) {
        for child in entries.flatten().map(|e| e.path()) {
            if child.is_dir() && child.join(IMAGE_FOLDER_MARKER).is_file() {
                return Ok(child);
            }
        }
    }
    Err(NOT_FOUND)
}

#[used]
static LPMBOX_RELEASE_SEAL: &[u8] =
    concat!("LPMBox::release-seal::v", env!("CARGO_PKG_VERSION")).as_bytes();

fn main() -> iced::Result {
    std::hint::black_box(LPMBOX_RELEASE_SEAL);
    #[cfg(target_os = "windows")]
    {
        let backend_chosen = std::env::var_os("WGPU_BACKEND").is_some_and(|value| !value.is_empty());
        if !backend_chosen {
            unsafe {
                std::env::set_var("WGPU_BACKEND", "dx12");
            }
        }
    }

    let _ = lpmbox_core::app_paths::ensure_runtime_directories();
    load_lpm_font();

    iced::application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .theme(App::theme)
        .title("LPMBox")
        .default_font(lpm_font())
        .window(window::Settings {
            size: Size::new(WINDOW_WIDTH, WINDOW_HEIGHT),
            resizable: true,
            min_size: Some(Size::new(820.0, 720.0)),
            icon: lpm_window_icon(),
            exit_on_close_request: false,
            ..window::Settings::default()
        })
        .centered()
        .run()
}

fn lpm_window_icon() -> Option<window::Icon> {
    window::icon::from_file_data(APP_ICON_PNG_BYTES, Some(image_crate::ImageFormat::Png)).ok()
}

#[derive(Debug, Clone)]
enum CnRomLookupState {
    InProgress,
    Fetched(lpmbox_device::lenovo_cn_rom::LenovoCnRomPackage),
    Failed,
}

fn load_lpm_font() {
    use iced::advanced::graphics::text::{cosmic_text::fontdb, font_system};

    let Ok(mut fonts) = font_system().write() else {
        return;
    };
    let db = fonts.raw().db_mut();
    for id in db.load_font_source(fontdb::Source::Binary(std::sync::Arc::new(NOTO_SANS_KR_FONT_BYTES))) {
        let Some(face) = db.face(id).cloned() else {
            continue;
        };
        for weight in [fontdb::Weight::NORMAL, fontdb::Weight::BOLD] {
            db.push_face_info(fontdb::FaceInfo { weight, ..face.clone() });
        }
        db.remove_face(id);
    }
}

fn lpm_font() -> Font {
    Font::with_name(LPM_FONT_FAMILY)
}

fn lpm_bold_font() -> Font {
    Font {
        weight: iced::font::Weight::Bold,
        ..Font::with_name(LPM_FONT_FAMILY)
    }
}

struct App {
    image_dir: Option<PathBuf>,
    busy: bool,
    log_lines: Vec<LogLine>,
    log_text_cache: String,
    log_display_rows_cache: Vec<String>,
    log_cache_dirty: bool,
    log_refresh_suspended: bool,

    cn_rom_popup_open: bool,
    cn_rom_password_copied: bool,
    cn_rom_lookup: std::collections::HashMap<&'static str, CnRomLookupState>,
    donate_popup: Option<&'static str>,
    donate_prompted_after_success: bool,

    rom_firmware_info: Option<FirmwareInfo>,
    rom_firmware_error: Option<String>,
    rom_mtk_driver_installed: Option<bool>,
    rom_mtk_driver_error: Option<String>,
    vc_runtime_missing: Vec<&'static str>,
    vc_runtime_popup_open: bool,
    mtk_driver_popup_closed: bool,
    install_error: Option<String>,

    live_rx: Option<Receiver<ProinfoLiveEvent>>,
    progress_line_indices: HashMap<String, usize>,
    active_spinners: HashMap<String, SpinnerState>,
    spinner_tick: usize,
    rom_check_loading_frame: usize,
    last_spft_stage: Option<String>,

    active_nav: NavPage,
    sidebar_expanded: bool,
    sidebar_anim: f32,
    sidebar_velocity: f32,
    window_size: (f32, f32),

    dashboard_info: lpmbox_device::DashboardDeviceInfo,
    fastboot_present: bool,
    dashboard_refreshing: bool,
    battery_progress_level: Option<u8>,
    battery_progress_handle: iced::widget::image::Handle,

    rom_show_routine_select: bool,
    rom_option_target: Option<RomSlideTarget>,
    running_rom_target: Option<RomSlideTarget>,
    rom_option_data_wipe: bool,
    rom_old_firmware_checked: bool,
    rom_old_firmware_accepted: bool,
    rom_option_country_code: Option<String>,
    rom_country_popup_open: bool,
    rom_country_draft: Option<String>,
    rom_country_skip_draft: bool,
    startup_disclaimer_open: bool,
    startup_disclaimer_checked: bool,
    external_adb_kill_in_flight: bool,
    external_adb_server_active: bool,

    dashboard_model_image: DashboardModelImage,
    dashboard_model_missing_since: Option<Instant>,
    model_tb375_handle: iced::widget::image::Handle,
    model_tb365_handle: iced::widget::image::Handle,
    model_tb335_handle: iced::widget::image::Handle,
    rom_install_icon_handle: iced::widget::image::Handle,
    rom_install_icon_dark_handle: iced::widget::image::Handle,
    rom_update_icon_handle: iced::widget::image::Handle,
    rom_update_icon_dark_handle: iced::widget::image::Handle,
    folder_select_icon_handle: iced::widget::image::Handle,
    folder_select_icon_dark_handle: iced::widget::image::Handle,
    folder_check_icon_handle: iced::widget::image::Handle,
    folder_check_icon_dark_handle: iced::widget::image::Handle,
    tablet_check_icon_handle: iced::widget::image::Handle,
    tablet_check_icon_dark_handle: iced::widget::image::Handle,
    tablet_x_icon_handle: iced::widget::image::Handle,
    tablet_x_icon_dark_handle: iced::widget::image::Handle,
    tablet_fix_icon_handle: iced::widget::image::Handle,
    tablet_fix_icon_dark_handle: iced::widget::image::Handle,
    warning_icon_handle: iced::widget::image::Handle,
    nav_home_handle: iced::widget::image::Handle,
    nav_refresh_handle: iced::widget::image::Handle,
    nav_tab_settings_handle: iced::widget::image::Handle,
    nav_root_handle: iced::widget::image::Handle,
    nav_unroot_handle: iced::widget::image::Handle,
    nav_about_handle: iced::widget::image::Handle,
    nav_firmware_download_handle: iced::widget::image::Handle,
    nav_qna_handle: iced::widget::image::Handle,
    nav_log_handle: iced::widget::image::Handle,
    nav_settings_handle: iced::widget::image::Handle,
    nav_dark_handles: Vec<(NavPage, iced::widget::image::Handle)>,
    loading_progress_handles: Vec<iced::widget::image::Handle>,
    loading_progress_dark_handles: Vec<iced::widget::image::Handle>,
    rom_install_hover_since: Option<Instant>,
    rom_update_hover_since: Option<Instant>,
    rom_reinstall_hover_since: Option<Instant>,
    rom_install_slide_width: f32,
    rom_update_slide_width: f32,
    rom_reinstall_slide_width: f32,
    rom_install_slide_velocity: f32,
    rom_update_slide_velocity: f32,
    rom_reinstall_slide_velocity: f32,

    rom_country_code_modal_open: bool,
    rom_selected_country_code: Option<&'static str>,
    rom_country_code_search: String,
    additional_country_reset_pending: bool,
    pending_country_reset: Option<String>,
    partition_wizard: Option<PartitionWizard>,
    settings_language: LanguageOption,
    appearance: Appearance,
    system_dark: bool,
    license_dialog_open: bool,
    log_cleanup_confirmation_open: bool,
    cache_cleanup_confirmation_open: bool,
    active_log_flow: Option<RuntimeFlowKind>,
    runtime_last_flow: Option<RuntimeFlowKind>,
    runtime_started_at: Option<Instant>,
    runtime_finished_elapsed: Option<Duration>,
    runtime_log_start_index: usize,
    runtime_last_outcome: Option<bool>,
    program_update_checking: bool,
    dashboard_update_notice: Option<ProgramUpdateCheckResult>,
}

#[derive(Debug, Clone)]
struct SpinnerState {
    line_index: usize,
    base_message: String,
}

#[derive(Debug, Clone)]
struct LogLine {
    timestamp: String,
    message: String,
}

#[derive(Debug, Clone)]
struct DashboardSnapshot {
    info: lpmbox_device::DashboardDeviceInfo,
    fastboot_present: bool,
}

#[derive(Debug, Clone)]
struct RomFirmwareCheckResult {
    firmware: FirmwareInfo,
    mtk_driver_installed: Option<bool>,
    mtk_driver_error: Option<String>,
    vc_runtime_missing: Vec<&'static str>,
}

#[derive(Debug, Clone)]
struct ProgramUpdateCheckResult {
    current_version: String,
    latest_version: String,
    update_available: bool,
    release_url: String,
    asset_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DashboardModelImage {
    Unknown,
    Tb375,
    Tb365,
    Tb335,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavPage {
    Dashboard,
    Rom,
    Driver,
    Root,
    Unroot,
    Reboot,
    FirmwareDownload,
    Qna,
    Log,
    Settings,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RomSlideTarget {
    Install,
    Update,
    Reinstall,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LanguageOption {
    English,
    Korean,
    Russian,
    Japanese,
    TraditionalChinese,
    Vietnamese,
    Greek,
    Hindi,
    Georgian,
    Dutch,
    Arabic,
    Spanish,
}

const LANGUAGE_OPTIONS: [LanguageOption; 12] = [
    LanguageOption::English,
    LanguageOption::Korean,
    LanguageOption::Russian,
    LanguageOption::Japanese,
    LanguageOption::TraditionalChinese,
    LanguageOption::Vietnamese,
    LanguageOption::Greek,
    LanguageOption::Hindi,
    LanguageOption::Georgian,
    LanguageOption::Dutch,
    LanguageOption::Arabic,
    LanguageOption::Spanish,
];

impl LanguageOption {
    fn is_korean(self) -> bool {
        matches!(self, LanguageOption::Korean)
    }

    fn index(self) -> u8 {
        self as u8
    }

    fn from_index(index: u8) -> Self {
        match index {
            0 => LanguageOption::English,
            1 => LanguageOption::Korean,
            2 => LanguageOption::Russian,
            3 => LanguageOption::Japanese,
            4 => LanguageOption::TraditionalChinese,
            5 => LanguageOption::Vietnamese,
            6 => LanguageOption::Greek,
            7 => LanguageOption::Hindi,
            8 => LanguageOption::Georgian,
            9 => LanguageOption::Dutch,
            10 => LanguageOption::Arabic,
            11 => LanguageOption::Spanish,
            _ => LanguageOption::Korean,
        }
    }

    fn code(self) -> &'static str {
        match self {
            LanguageOption::English => "en",
            LanguageOption::Korean => "ko",
            LanguageOption::Russian => "ru",
            LanguageOption::Japanese => "jp",
            LanguageOption::TraditionalChinese => "zh-TW",
            LanguageOption::Vietnamese => "vi",
            LanguageOption::Greek => "el",
            LanguageOption::Hindi => "hi",
            LanguageOption::Georgian => "ka",
            LanguageOption::Dutch => "nl",
            LanguageOption::Arabic => "ar",
            LanguageOption::Spanish => "es",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Some(LanguageOption::English),
            "ko" | "kr" | "ko-kr" | "korean" => Some(LanguageOption::Korean),
            "ru" | "russian" => Some(LanguageOption::Russian),
            "jp" | "ja" | "ja-jp" | "jp-jp" | "japanese" => Some(LanguageOption::Japanese),
            "zh" | "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" | "tw" => Some(LanguageOption::TraditionalChinese),
            "zh-cn" | "zh-sg" | "zh-hans" | "cn" => Some(LanguageOption::English),
            "vi" | "vi-vn" | "vietnamese" => Some(LanguageOption::Vietnamese),
            "el" | "el-gr" | "greek" => Some(LanguageOption::Greek),
            "hi" | "hi-in" | "hindi" => Some(LanguageOption::Hindi),
            "ka" | "ka-ge" | "georgian" => Some(LanguageOption::Georgian),
            "nl" | "nl-nl" | "dutch" => Some(LanguageOption::Dutch),
            "ar" | "arabic" => Some(LanguageOption::Arabic),
            "es" | "spanish" => Some(LanguageOption::Spanish),
            _ => None,
        }
    }

    fn from_locale(locale: &str) -> Option<Self> {
        let normalized = locale.trim().to_ascii_lowercase();
        if normalized.starts_with("zh-tw")
            || normalized.starts_with("zh_hk")
            || normalized.starts_with("zh-hk")
            || normalized.starts_with("zh-mo")
            || normalized.contains("hant")
        {
            return Some(LanguageOption::TraditionalChinese);
        }

        if normalized.starts_with("zh-cn")
            || normalized.starts_with("zh-sg")
            || normalized.contains("hans")
        {
            return Some(LanguageOption::English);
        }

        let primary = normalized
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("");

        match primary {
            "en" => Some(LanguageOption::English),
            "ko" => Some(LanguageOption::Korean),
            "ru" => Some(LanguageOption::Russian),
            "ja" | "jp" => Some(LanguageOption::Japanese),
            "vi" => Some(LanguageOption::Vietnamese),
            "el" => Some(LanguageOption::Greek),
            "hi" => Some(LanguageOption::Hindi),
            "ka" => Some(LanguageOption::Georgian),
            "nl" => Some(LanguageOption::Dutch),
            "ar" => Some(LanguageOption::Arabic),
            "es" => Some(LanguageOption::Spanish),
            _ => None,
        }
    }
}

impl std::fmt::Display for LanguageOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            LanguageOption::English => "English (en)",
            LanguageOption::Korean => "한국어 (ko)",
            LanguageOption::Russian => "Русский (ru)",
            LanguageOption::Japanese => "日本語 (jp)",
            LanguageOption::TraditionalChinese => "繁體中文 (zh-TW)",
            LanguageOption::Vietnamese => "Tiếng Việt (vi)",
            LanguageOption::Greek => "Ελληνικά (el)",
            LanguageOption::Hindi => "हिन्दी (hi)",
            LanguageOption::Georgian => "ქართული (ka)",
            LanguageOption::Dutch => "Nederlands (nl)",
            LanguageOption::Arabic => "العربية (ar)",
            LanguageOption::Spanish => "Español (es)",
        };

        f.write_str(label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RuntimeFlowKind {
    PrcRowInstall,
    RowUpdate,
    DeviceRecovery,
    CountryReset,
    OtaDisable,
    OtaEnable,
}

impl RuntimeFlowKind {
    fn label(self) -> &'static str {
        match self {
            RuntimeFlowKind::PrcRowInstall => "PRC ↔ ROW 설치",
            RuntimeFlowKind::RowUpdate => "ROW 업데이트",
            RuntimeFlowKind::DeviceRecovery => "기기 복구",
            RuntimeFlowKind::CountryReset => "국가 코드 재설정",
            RuntimeFlowKind::OtaDisable => "OTA 비활성화",
            RuntimeFlowKind::OtaEnable => "OTA 활성화",
        }
    }

    fn file_stem(self) -> &'static str {
        match self {
            RuntimeFlowKind::PrcRowInstall => "prc_row_install",
            RuntimeFlowKind::RowUpdate => "row_update",
            RuntimeFlowKind::DeviceRecovery => "device_recovery",
            RuntimeFlowKind::CountryReset => "country_reset",
            RuntimeFlowKind::OtaDisable => "ota_disable",
            RuntimeFlowKind::OtaEnable => "ota_enable",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct CountryEntry {
    code: &'static str,
}

const ROM_COUNTRY_COUNT: usize = 88;

const ROM_COUNTRY_CODES: &[CountryEntry; ROM_COUNTRY_COUNT] = &[
    CountryEntry { code: "AE" },
    CountryEntry { code: "AM" },
    CountryEntry { code: "AR" },
    CountryEntry { code: "AT" },
    CountryEntry { code: "AU" },
    CountryEntry { code: "AZ" },
    CountryEntry { code: "BE" },
    CountryEntry { code: "BG" },
    CountryEntry { code: "BH" },
    CountryEntry { code: "BR" },
    CountryEntry { code: "CA" },
    CountryEntry { code: "CH" },
    CountryEntry { code: "CL" },
    CountryEntry { code: "CN" },
    CountryEntry { code: "CO" },
    CountryEntry { code: "CR" },
    CountryEntry { code: "CY" },
    CountryEntry { code: "CZ" },
    CountryEntry { code: "DE" },
    CountryEntry { code: "DK" },
    CountryEntry { code: "EC" },
    CountryEntry { code: "EE" },
    CountryEntry { code: "EG" },
    CountryEntry { code: "ES" },
    CountryEntry { code: "FI" },
    CountryEntry { code: "FR" },
    CountryEntry { code: "GB" },
    CountryEntry { code: "GE" },
    CountryEntry { code: "GH" },
    CountryEntry { code: "GR" },
    CountryEntry { code: "GT" },
    CountryEntry { code: "HK" },
    CountryEntry { code: "HR" },
    CountryEntry { code: "HU" },
    CountryEntry { code: "ID" },
    CountryEntry { code: "IL" },
    CountryEntry { code: "IN" },
    CountryEntry { code: "IS" },
    CountryEntry { code: "IT" },
    CountryEntry { code: "JO" },
    CountryEntry { code: "JP" },
    CountryEntry { code: "KE" },
    CountryEntry { code: "KG" },
    CountryEntry { code: "KR" },
    CountryEntry { code: "KW" },
    CountryEntry { code: "KZ" },
    CountryEntry { code: "LB" },
    CountryEntry { code: "LT" },
    CountryEntry { code: "LV" },
    CountryEntry { code: "MA" },
    CountryEntry { code: "MD" },
    CountryEntry { code: "MX" },
    CountryEntry { code: "MY" },
    CountryEntry { code: "MZ" },
    CountryEntry { code: "NG" },
    CountryEntry { code: "NL" },
    CountryEntry { code: "NO" },
    CountryEntry { code: "NZ" },
    CountryEntry { code: "OM" },
    CountryEntry { code: "PA" },
    CountryEntry { code: "PE" },
    CountryEntry { code: "PH" },
    CountryEntry { code: "PK" },
    CountryEntry { code: "PL" },
    CountryEntry { code: "PT" },
    CountryEntry { code: "QA" },
    CountryEntry { code: "RO" },
    CountryEntry { code: "RS" },
    CountryEntry { code: "RU" },
    CountryEntry { code: "SA" },
    CountryEntry { code: "SE" },
    CountryEntry { code: "SG" },
    CountryEntry { code: "SI" },
    CountryEntry { code: "SK" },
    CountryEntry { code: "SV" },
    CountryEntry { code: "TH" },
    CountryEntry { code: "TJ" },
    CountryEntry { code: "TN" },
    CountryEntry { code: "TR" },
    CountryEntry { code: "TW" },
    CountryEntry { code: "TZ" },
    CountryEntry { code: "UA" },
    CountryEntry { code: "UG" },
    CountryEntry { code: "US" },
    CountryEntry { code: "UY" },
    CountryEntry { code: "UZ" },
    CountryEntry { code: "VE" },
    CountryEntry { code: "VN" },
];

const ROM_COUNTRY_NAMES_EN: [&str; ROM_COUNTRY_COUNT] = [
    "United Arab Emirates",
    "Armenia",
    "Argentina",
    "Austria",
    "Australia",
    "Azerbaijan",
    "Belgium",
    "Bulgaria",
    "Bahrain",
    "Brazil",
    "Canada",
    "Switzerland",
    "Chile",
    "China",
    "Colombia",
    "Costa Rica",
    "Cyprus",
    "Czechia",
    "Germany",
    "Denmark",
    "Ecuador",
    "Estonia",
    "Egypt",
    "Spain",
    "Finland",
    "France",
    "United Kingdom",
    "Georgia",
    "Ghana",
    "Greece",
    "Guatemala",
    "Hong Kong SAR China",
    "Croatia",
    "Hungary",
    "Indonesia",
    "Israel",
    "India",
    "Iceland",
    "Italy",
    "Jordan",
    "Japan",
    "Kenya",
    "Kyrgyzstan",
    "South Korea",
    "Kuwait",
    "Kazakhstan",
    "Lebanon",
    "Lithuania",
    "Latvia",
    "Morocco",
    "Moldova",
    "Mexico",
    "Malaysia",
    "Mozambique",
    "Nigeria",
    "Netherlands",
    "Norway",
    "New Zealand",
    "Oman",
    "Panama",
    "Peru",
    "Philippines",
    "Pakistan",
    "Poland",
    "Portugal",
    "Qatar",
    "Romania",
    "Serbia",
    "Russia",
    "Saudi Arabia",
    "Sweden",
    "Singapore",
    "Slovenia",
    "Slovakia",
    "El Salvador",
    "Thailand",
    "Tajikistan",
    "Tunisia",
    "Türkiye",
    "Taiwan",
    "Tanzania",
    "Ukraine",
    "Uganda",
    "United States",
    "Uruguay",
    "Uzbekistan",
    "Venezuela",
    "Vietnam",
];

const ROM_COUNTRY_NAMES_KO: [&str; ROM_COUNTRY_COUNT] = [
    "아랍에미리트",
    "아르메니아",
    "아르헨티나",
    "오스트리아",
    "오스트레일리아",
    "아제르바이잔",
    "벨기에",
    "불가리아",
    "바레인",
    "브라질",
    "캐나다",
    "스위스",
    "칠레",
    "중국",
    "콜롬비아",
    "코스타리카",
    "키프로스",
    "체코",
    "독일",
    "덴마크",
    "에콰도르",
    "에스토니아",
    "이집트",
    "스페인",
    "핀란드",
    "프랑스",
    "영국",
    "조지아",
    "가나",
    "그리스",
    "과테말라",
    "홍콩(중국 특별행정구)",
    "크로아티아",
    "헝가리",
    "인도네시아",
    "이스라엘",
    "인도",
    "아이슬란드",
    "이탈리아",
    "요르단",
    "일본",
    "케냐",
    "키르기스스탄",
    "대한민국",
    "쿠웨이트",
    "카자흐스탄",
    "레바논",
    "리투아니아",
    "라트비아",
    "모로코",
    "몰도바",
    "멕시코",
    "말레이시아",
    "모잠비크",
    "나이지리아",
    "네덜란드",
    "노르웨이",
    "뉴질랜드",
    "오만",
    "파나마",
    "페루",
    "필리핀",
    "파키스탄",
    "폴란드",
    "포르투갈",
    "카타르",
    "루마니아",
    "세르비아",
    "러시아",
    "사우디아라비아",
    "스웨덴",
    "싱가포르",
    "슬로베니아",
    "슬로바키아",
    "엘살바도르",
    "태국",
    "타지키스탄",
    "튀니지",
    "튀르키예",
    "대만",
    "탄자니아",
    "우크라이나",
    "우간다",
    "미국",
    "우루과이",
    "우즈베키스탄",
    "베네수엘라",
    "베트남",
];

const ROM_COUNTRY_NAMES_RU: [&str; ROM_COUNTRY_COUNT] = [
    "ОАЭ",
    "Армения",
    "Аргентина",
    "Австрия",
    "Австралия",
    "Азербайджан",
    "Бельгия",
    "Болгария",
    "Бахрейн",
    "Бразилия",
    "Канада",
    "Швейцария",
    "Чили",
    "Китай",
    "Колумбия",
    "Коста-Рика",
    "Кипр",
    "Чехия",
    "Германия",
    "Дания",
    "Эквадор",
    "Эстония",
    "Египет",
    "Испания",
    "Финляндия",
    "Франция",
    "Великобритания",
    "Грузия",
    "Гана",
    "Греция",
    "Гватемала",
    "Гонконг (САР)",
    "Хорватия",
    "Венгрия",
    "Индонезия",
    "Израиль",
    "Индия",
    "Исландия",
    "Италия",
    "Иордания",
    "Япония",
    "Кения",
    "Киргизия",
    "Республика Корея",
    "Кувейт",
    "Казахстан",
    "Ливан",
    "Литва",
    "Латвия",
    "Марокко",
    "Молдова",
    "Мексика",
    "Малайзия",
    "Мозамбик",
    "Нигерия",
    "Нидерланды",
    "Норвегия",
    "Новая Зеландия",
    "Оман",
    "Панама",
    "Перу",
    "Филиппины",
    "Пакистан",
    "Польша",
    "Португалия",
    "Катар",
    "Румыния",
    "Сербия",
    "Россия",
    "Саудовская Аравия",
    "Швеция",
    "Сингапур",
    "Словения",
    "Словакия",
    "Сальвадор",
    "Таиланд",
    "Таджикистан",
    "Тунис",
    "Турция",
    "Тайвань",
    "Танзания",
    "Украина",
    "Уганда",
    "Соединенные Штаты",
    "Уругвай",
    "Узбекистан",
    "Венесуэла",
    "Вьетнам",
];

const ROM_COUNTRY_NAMES_JA: [&str; ROM_COUNTRY_COUNT] = [
    "アラブ首長国連邦",
    "アルメニア",
    "アルゼンチン",
    "オーストリア",
    "オーストラリア",
    "アゼルバイジャン",
    "ベルギー",
    "ブルガリア",
    "バーレーン",
    "ブラジル",
    "カナダ",
    "スイス",
    "チリ",
    "中国",
    "コロンビア",
    "コスタリカ",
    "キプロス",
    "チェコ",
    "ドイツ",
    "デンマーク",
    "エクアドル",
    "エストニア",
    "エジプト",
    "スペイン",
    "フィンランド",
    "フランス",
    "イギリス",
    "ジョージア",
    "ガーナ",
    "ギリシャ",
    "グアテマラ",
    "中華人民共和国香港特別行政区",
    "クロアチア",
    "ハンガリー",
    "インドネシア",
    "イスラエル",
    "インド",
    "アイスランド",
    "イタリア",
    "ヨルダン",
    "日本",
    "ケニア",
    "キルギス",
    "韓国",
    "クウェート",
    "カザフスタン",
    "レバノン",
    "リトアニア",
    "ラトビア",
    "モロッコ",
    "モルドバ",
    "メキシコ",
    "マレーシア",
    "モザンビーク",
    "ナイジェリア",
    "オランダ",
    "ノルウェー",
    "ニュージーランド",
    "オマーン",
    "パナマ",
    "ペルー",
    "フィリピン",
    "パキスタン",
    "ポーランド",
    "ポルトガル",
    "カタール",
    "ルーマニア",
    "セルビア",
    "ロシア",
    "サウジアラビア",
    "スウェーデン",
    "シンガポール",
    "スロベニア",
    "スロバキア",
    "エルサルバドル",
    "タイ",
    "タジキスタン",
    "チュニジア",
    "トルコ",
    "台湾",
    "タンザニア",
    "ウクライナ",
    "ウガンダ",
    "アメリカ合衆国",
    "ウルグアイ",
    "ウズベキスタン",
    "ベネズエラ",
    "ベトナム",
];

const ROM_COUNTRY_NAMES_ZH_TW: [&str; ROM_COUNTRY_COUNT] = [
    "阿拉伯聯合大公國",
    "亞美尼亞",
    "阿根廷",
    "奧地利",
    "澳洲",
    "亞塞拜然",
    "比利時",
    "保加利亞",
    "巴林",
    "巴西",
    "加拿大",
    "瑞士",
    "智利",
    "中國",
    "哥倫比亞",
    "哥斯大黎加",
    "賽普勒斯",
    "捷克",
    "德國",
    "丹麥",
    "厄瓜多",
    "愛沙尼亞",
    "埃及",
    "西班牙",
    "芬蘭",
    "法國",
    "英國",
    "喬治亞",
    "迦納",
    "希臘",
    "瓜地馬拉",
    "中國香港特別行政區",
    "克羅埃西亞",
    "匈牙利",
    "印尼",
    "以色列",
    "印度",
    "冰島",
    "義大利",
    "約旦",
    "日本",
    "肯亞",
    "吉爾吉斯",
    "南韓",
    "科威特",
    "哈薩克",
    "黎巴嫩",
    "立陶宛",
    "拉脫維亞",
    "摩洛哥",
    "摩爾多瓦",
    "墨西哥",
    "馬來西亞",
    "莫三比克",
    "奈及利亞",
    "荷蘭",
    "挪威",
    "紐西蘭",
    "阿曼",
    "巴拿馬",
    "秘魯",
    "菲律賓",
    "巴基斯坦",
    "波蘭",
    "葡萄牙",
    "卡達",
    "羅馬尼亞",
    "塞爾維亞",
    "俄羅斯",
    "沙烏地阿拉伯",
    "瑞典",
    "新加坡",
    "斯洛維尼亞",
    "斯洛伐克",
    "薩爾瓦多",
    "泰國",
    "塔吉克",
    "突尼西亞",
    "土耳其",
    "台灣",
    "坦尚尼亞",
    "烏克蘭",
    "烏干達",
    "美國",
    "烏拉圭",
    "烏茲別克",
    "委內瑞拉",
    "越南",
];

const ROM_COUNTRY_NAMES_VI: [&str; ROM_COUNTRY_COUNT] = [
    "Các Tiểu Vương quốc Ả Rập Thống nhất",
    "Armenia",
    "Argentina",
    "Áo",
    "Australia",
    "Azerbaijan",
    "Bỉ",
    "Bulgaria",
    "Bahrain",
    "Brazil",
    "Canada",
    "Thụy Sĩ",
    "Chile",
    "Trung Quốc",
    "Colombia",
    "Costa Rica",
    "Síp",
    "Séc",
    "Đức",
    "Đan Mạch",
    "Ecuador",
    "Estonia",
    "Ai Cập",
    "Tây Ban Nha",
    "Phần Lan",
    "Pháp",
    "Vương quốc Anh",
    "Georgia",
    "Ghana",
    "Hy Lạp",
    "Guatemala",
    "Đặc khu Hành chính Hồng Kông, Trung Quốc",
    "Croatia",
    "Hungary",
    "Indonesia",
    "Israel",
    "Ấn Độ",
    "Iceland",
    "Italy",
    "Jordan",
    "Nhật Bản",
    "Kenya",
    "Kyrgyzstan",
    "Hàn Quốc",
    "Kuwait",
    "Kazakhstan",
    "Li-băng",
    "Litva",
    "Latvia",
    "Ma-rốc",
    "Moldova",
    "Mexico",
    "Malaysia",
    "Mozambique",
    "Nigeria",
    "Hà Lan",
    "Na Uy",
    "New Zealand",
    "Oman",
    "Panama",
    "Peru",
    "Philippines",
    "Pakistan",
    "Ba Lan",
    "Bồ Đào Nha",
    "Qatar",
    "Romania",
    "Serbia",
    "Nga",
    "Ả Rập Xê-út",
    "Thụy Điển",
    "Singapore",
    "Slovenia",
    "Slovakia",
    "El Salvador",
    "Thái Lan",
    "Tajikistan",
    "Tunisia",
    "Thổ Nhĩ Kỳ",
    "Đài Loan",
    "Tanzania",
    "Ukraina",
    "Uganda",
    "Hoa Kỳ",
    "Uruguay",
    "Uzbekistan",
    "Venezuela",
    "Việt Nam",
];

const ROM_COUNTRY_NAMES_EL: [&str; ROM_COUNTRY_COUNT] = [
    "Ηνωμένα Αραβικά Εμιράτα",
    "Αρμενία",
    "Αργεντινή",
    "Αυστρία",
    "Αυστραλία",
    "Αζερμπαϊτζάν",
    "Βέλγιο",
    "Βουλγαρία",
    "Μπαχρέιν",
    "Βραζιλία",
    "Καναδάς",
    "Ελβετία",
    "Χιλή",
    "Κίνα",
    "Κολομβία",
    "Κόστα Ρίκα",
    "Κύπρος",
    "Τσεχία",
    "Γερμανία",
    "Δανία",
    "Ισημερινός",
    "Εσθονία",
    "Αίγυπτος",
    "Ισπανία",
    "Φινλανδία",
    "Γαλλία",
    "Ηνωμένο Βασίλειο",
    "Γεωργία",
    "Γκάνα",
    "Ελλάδα",
    "Γουατεμάλα",
    "Χονγκ Κονγκ ΕΔΠ Κίνας",
    "Κροατία",
    "Ουγγαρία",
    "Ινδονησία",
    "Ισραήλ",
    "Ινδία",
    "Ισλανδία",
    "Ιταλία",
    "Ιορδανία",
    "Ιαπωνία",
    "Κένυα",
    "Κιργιστάν",
    "Νότια Κορέα",
    "Κουβέιτ",
    "Καζακστάν",
    "Λίβανος",
    "Λιθουανία",
    "Λετονία",
    "Μαρόκο",
    "Μολδαβία",
    "Μεξικό",
    "Μαλαισία",
    "Μοζαμβίκη",
    "Νιγηρία",
    "Κάτω Χώρες",
    "Νορβηγία",
    "Νέα Ζηλανδία",
    "Ομάν",
    "Παναμάς",
    "Περού",
    "Φιλιππίνες",
    "Πακιστάν",
    "Πολωνία",
    "Πορτογαλία",
    "Κατάρ",
    "Ρουμανία",
    "Σερβία",
    "Ρωσία",
    "Σαουδική Αραβία",
    "Σουηδία",
    "Σιγκαπούρη",
    "Σλοβενία",
    "Σλοβακία",
    "Ελ Σαλβαδόρ",
    "Ταϊλάνδη",
    "Τατζικιστάν",
    "Τυνησία",
    "Τουρκία",
    "Ταϊβάν",
    "Τανζανία",
    "Ουκρανία",
    "Ουγκάντα",
    "Ηνωμένες Πολιτείες",
    "Ουρουγουάη",
    "Ουζμπεκιστάν",
    "Βενεζουέλα",
    "Βιετνάμ",
];

const ROM_COUNTRY_NAMES_HI: [&str; ROM_COUNTRY_COUNT] = [
    "संयुक्त अरब अमीरात",
    "आर्मेनिया",
    "अर्जेंटीना",
    "ऑस्ट्रिया",
    "ऑस्ट्रेलिया",
    "अज़रबैजान",
    "बेल्जियम",
    "बुल्गारिया",
    "बहरीन",
    "ब्राज़ील",
    "कनाडा",
    "स्विट्ज़रलैंड",
    "चिली",
    "चीन",
    "कोलंबिया",
    "कोस्टारिका",
    "साइप्रस",
    "चेकिया",
    "जर्मनी",
    "डेनमार्क",
    "इक्वाडोर",
    "एस्टोनिया",
    "मिस्र",
    "स्पेन",
    "फ़िनलैंड",
    "फ़्रांस",
    "यूनाइटेड किंगडम",
    "जॉर्जिया",
    "घाना",
    "यूनान",
    "ग्वाटेमाला",
    "हाँग काँग (चीन विशेष प्रशासनिक क्षेत्र)",
    "क्रोएशिया",
    "हंगरी",
    "इंडोनेशिया",
    "इज़राइल",
    "भारत",
    "आइसलैंड",
    "इटली",
    "जॉर्डन",
    "जापान",
    "केन्या",
    "किर्गिज़स्तान",
    "दक्षिण कोरिया",
    "कुवैत",
    "कज़ाखस्तान",
    "लेबनान",
    "लिथुआनिया",
    "लातविया",
    "मोरक्को",
    "मॉल्डोवा",
    "मैक्सिको",
    "मलेशिया",
    "मोज़ांबिक",
    "नाइजीरिया",
    "नीदरलैंड",
    "नॉर्वे",
    "न्यूज़ीलैंड",
    "ओमान",
    "पनामा",
    "पेरू",
    "फ़िलिपींस",
    "पाकिस्तान",
    "पोलैंड",
    "पुर्तगाल",
    "क़तर",
    "रोमानिया",
    "सर्बिया",
    "रूस",
    "सऊदी अरब",
    "स्वीडन",
    "सिंगापुर",
    "स्लोवेनिया",
    "स्लोवाकिया",
    "अल सल्वाडोर",
    "थाईलैंड",
    "ताजिकिस्तान",
    "ट्यूनीशिया",
    "तुर्किये",
    "ताइवान",
    "तंज़ानिया",
    "यूक्रेन",
    "युगांडा",
    "संयुक्त राज्य",
    "उरूग्वे",
    "उज़्बेकिस्तान",
    "वेनेज़ुएला",
    "वियतनाम",
];

const ROM_COUNTRY_NAMES_KA: [&str; ROM_COUNTRY_COUNT] = [
    "არაბთა გაერთიანებული საამიროები",
    "სომხეთი",
    "არგენტინა",
    "ავსტრია",
    "ავსტრალია",
    "აზერბაიჯანი",
    "ბელგია",
    "ბულგარეთი",
    "ბაჰრეინი",
    "ბრაზილია",
    "კანადა",
    "შვეიცარია",
    "ჩილე",
    "ჩინეთი",
    "კოლუმბია",
    "კოსტა-რიკა",
    "კვიპროსი",
    "ჩეხეთი",
    "გერმანია",
    "დანია",
    "ეკვადორი",
    "ესტონეთი",
    "ეგვიპტე",
    "ესპანეთი",
    "ფინეთი",
    "საფრანგეთი",
    "გაერთიანებული სამეფო",
    "საქართველო",
    "განა",
    "საბერძნეთი",
    "გვატემალა",
    "ჰონკონგის სპეციალური ადმინისტრაციული რეგიონი, ჩინეთი",
    "ხორვატია",
    "უნგრეთი",
    "ინდონეზია",
    "ისრაელი",
    "ინდოეთი",
    "ისლანდია",
    "იტალია",
    "იორდანია",
    "იაპონია",
    "კენია",
    "ყირგიზეთი",
    "სამხრეთ კორეა",
    "ქუვეითი",
    "ყაზახეთი",
    "ლიბანი",
    "ლიეტუვა",
    "ლატვია",
    "მაროკო",
    "მოლდოვა",
    "მექსიკა",
    "მალაიზია",
    "მოზამბიკი",
    "ნიგერია",
    "ნიდერლანდები",
    "ნორვეგია",
    "ახალი ზელანდია",
    "ომანი",
    "პანამა",
    "პერუ",
    "ფილიპინები",
    "პაკისტანი",
    "პოლონეთი",
    "პორტუგალია",
    "კატარი",
    "რუმინეთი",
    "სერბეთი",
    "რუსეთი",
    "საუდის არაბეთი",
    "შვედეთი",
    "სინგაპური",
    "სლოვენია",
    "სლოვაკეთი",
    "სალვადორი",
    "ტაილანდი",
    "ტაჯიკეთი",
    "ტუნისი",
    "თურქეთი",
    "ტაივანი",
    "ტანზანია",
    "უკრაინა",
    "უგანდა",
    "ამერიკის შეერთებული შტატები",
    "ურუგვაი",
    "უზბეკეთი",
    "ვენესუელა",
    "ვიეტნამი",
];

const ROM_COUNTRY_NAMES_NL: [&str; ROM_COUNTRY_COUNT] = [
    "Verenigde Arabische Emiraten",
    "Armenië",
    "Argentinië",
    "Oostenrijk",
    "Australië",
    "Azerbeidzjan",
    "België",
    "Bulgarije",
    "Bahrein",
    "Brazilië",
    "Canada",
    "Zwitserland",
    "Chili",
    "China",
    "Colombia",
    "Costa Rica",
    "Cyprus",
    "Tsjechië",
    "Duitsland",
    "Denemarken",
    "Ecuador",
    "Estland",
    "Egypte",
    "Spanje",
    "Finland",
    "Frankrijk",
    "Verenigd Koninkrijk",
    "Georgië",
    "Ghana",
    "Griekenland",
    "Guatemala",
    "Hongkong SAR van China",
    "Kroatië",
    "Hongarije",
    "Indonesië",
    "Israël",
    "India",
    "IJsland",
    "Italië",
    "Jordanië",
    "Japan",
    "Kenia",
    "Kirgizië",
    "Zuid-Korea",
    "Koeweit",
    "Kazachstan",
    "Libanon",
    "Litouwen",
    "Letland",
    "Marokko",
    "Moldavië",
    "Mexico",
    "Maleisië",
    "Mozambique",
    "Nigeria",
    "Nederland",
    "Noorwegen",
    "Nieuw-Zeeland",
    "Oman",
    "Panama",
    "Peru",
    "Filipijnen",
    "Pakistan",
    "Polen",
    "Portugal",
    "Qatar",
    "Roemenië",
    "Servië",
    "Rusland",
    "Saoedi-Arabië",
    "Zweden",
    "Singapore",
    "Slovenië",
    "Slowakije",
    "El Salvador",
    "Thailand",
    "Tadzjikistan",
    "Tunesië",
    "Turkije",
    "Taiwan",
    "Tanzania",
    "Oekraïne",
    "Oeganda",
    "Verenigde Staten",
    "Uruguay",
    "Oezbekistan",
    "Venezuela",
    "Vietnam",
];

const ROM_COUNTRY_NAMES_AR: [&str; ROM_COUNTRY_COUNT] = [
    "الإمارات العربية المتحدة",
    "أرمينيا",
    "الأرجنتين",
    "النمسا",
    "أستراليا",
    "أذربيجان",
    "بلجيكا",
    "بلغاريا",
    "البحرين",
    "البرازيل",
    "كندا",
    "سويسرا",
    "تشيلي",
    "الصين",
    "كولومبيا",
    "كوستاريكا",
    "قبرص",
    "التشيك",
    "ألمانيا",
    "الدانمرك",
    "الإكوادور",
    "إستونيا",
    "مصر",
    "إسبانيا",
    "فنلندا",
    "فرنسا",
    "المملكة المتحدة",
    "جورجيا",
    "غانا",
    "اليونان",
    "غواتيمالا",
    "هونغ كونغ الصينية (منطقة إدارية خاصة)",
    "كرواتيا",
    "هنغاريا",
    "إندونيسيا",
    "إسرائيل",
    "الهند",
    "آيسلندا",
    "إيطاليا",
    "الأردن",
    "اليابان",
    "كينيا",
    "قيرغيزستان",
    "كوريا الجنوبية",
    "الكويت",
    "كازاخستان",
    "لبنان",
    "ليتوانيا",
    "لاتفيا",
    "المغرب",
    "مولدوفا",
    "المكسيك",
    "ماليزيا",
    "موزمبيق",
    "نيجيريا",
    "هولندا",
    "النرويج",
    "نيوزيلندا",
    "عُمان",
    "بنما",
    "بيرو",
    "الفلبين",
    "باكستان",
    "بولندا",
    "البرتغال",
    "قطر",
    "رومانيا",
    "صربيا",
    "روسيا",
    "المملكة العربية السعودية",
    "السويد",
    "سنغافورة",
    "سلوفينيا",
    "سلوفاكيا",
    "السلفادور",
    "تايلاند",
    "طاجيكستان",
    "تونس",
    "تركيا",
    "تايوان",
    "تنزانيا",
    "أوكرانيا",
    "أوغندا",
    "الولايات المتحدة",
    "أورغواي",
    "أوزبكستان",
    "فنزويلا",
    "فيتنام",
];

const ROM_COUNTRY_NAMES_ES: [&str; ROM_COUNTRY_COUNT] = [
    "Emiratos Árabes Unidos",
    "Armenia",
    "Argentina",
    "Austria",
    "Australia",
    "Azerbaiyán",
    "Bélgica",
    "Bulgaria",
    "Baréin",
    "Brasil",
    "Canadá",
    "Suiza",
    "Chile",
    "China",
    "Colombia",
    "Costa Rica",
    "Chipre",
    "Chequia",
    "Alemania",
    "Dinamarca",
    "Ecuador",
    "Estonia",
    "Egipto",
    "España",
    "Finlandia",
    "Francia",
    "Reino Unido",
    "Georgia",
    "Ghana",
    "Grecia",
    "Guatemala",
    "RAE de Hong Kong (China)",
    "Croacia",
    "Hungría",
    "Indonesia",
    "Israel",
    "India",
    "Islandia",
    "Italia",
    "Jordania",
    "Japón",
    "Kenia",
    "Kirguistán",
    "Corea del Sur",
    "Kuwait",
    "Kazajistán",
    "Líbano",
    "Lituania",
    "Letonia",
    "Marruecos",
    "Moldavia",
    "México",
    "Malasia",
    "Mozambique",
    "Nigeria",
    "Países Bajos",
    "Noruega",
    "Nueva Zelanda",
    "Omán",
    "Panamá",
    "Perú",
    "Filipinas",
    "Pakistán",
    "Polonia",
    "Portugal",
    "Catar",
    "Rumanía",
    "Serbia",
    "Rusia",
    "Arabia Saudí",
    "Suecia",
    "Singapur",
    "Eslovenia",
    "Eslovaquia",
    "El Salvador",
    "Tailandia",
    "Tayikistán",
    "Túnez",
    "Turquía",
    "Taiwán",
    "Tanzania",
    "Ucrania",
    "Uganda",
    "Estados Unidos",
    "Uruguay",
    "Uzbekistán",
    "Venezuela",
    "Vietnam",
];

fn localized_country_name(index: usize, language: LanguageOption) -> &'static str {
    match language {
        LanguageOption::English => ROM_COUNTRY_NAMES_EN[index],
        LanguageOption::Korean => ROM_COUNTRY_NAMES_KO[index],
        LanguageOption::Russian => ROM_COUNTRY_NAMES_RU[index],
        LanguageOption::Japanese => ROM_COUNTRY_NAMES_JA[index],
        LanguageOption::TraditionalChinese => ROM_COUNTRY_NAMES_ZH_TW[index],
        LanguageOption::Vietnamese => ROM_COUNTRY_NAMES_VI[index],
        LanguageOption::Greek => ROM_COUNTRY_NAMES_EL[index],
        LanguageOption::Hindi => ROM_COUNTRY_NAMES_HI[index],
        LanguageOption::Georgian => ROM_COUNTRY_NAMES_KA[index],
        LanguageOption::Dutch => ROM_COUNTRY_NAMES_NL[index],
        LanguageOption::Arabic => ROM_COUNTRY_NAMES_AR[index],
        LanguageOption::Spanish => ROM_COUNTRY_NAMES_ES[index],
    }
}

#[derive(Debug, Clone)]
enum Message {
    Noop,
    SelectImageFolder,
    ImageFolderPicked(Option<PathBuf>),
    CheckFirmware,
    FirmwareChecked(Result<RomFirmwareCheckResult, String>),

    DashboardRefreshTick,
    DashboardLoaded((bool, Result<DashboardSnapshot, String>)),
    DashboardModelTimeoutTick,

    StartConvertWipe,
    StartRowUpdateKeepData,
    StartReinstallWipe,
    InstallMtkDriver,
    InstallVcRuntime(&'static str),
    CloseVcRuntimePopup,
    DrainLiveEvents,
    FollowWorkHistory,
    ExportLog,
    ClearLog,

    SelectNav(NavPage),
    SidebarHoverEnter,
    SidebarHoverExit,
    SidebarAnimTick,
    WindowResized(f32, f32),

    RomCardHoverEnter(RomSlideTarget),
    RomCardHoverExit(RomSlideTarget),
    RomSlideTick,
    RomCheckLoadingTick,
    RomProceedToRoutine,
    RomBackToImageInfo,
    RomOpenOptions(RomSlideTarget),
    RomBackToRoutineSelect,
    RomToggleDataWipe,
    RomCountrySelect,
    RomSelectCountry(String),
    RomCloseCountryPopup,
    RomContinueFromOptions,
    RomCountryCodeSearchChanged(String),
    AdditionalOpenCountryReset,
    PartitionWizard(PartitionWizardMsg),
    RomCountryStage(String),
    RomCountrySkip,
    RomCountryConfirm,
    DisclaimerToggled(bool),
    DisclaimerConfirm,
    RomOldFirmwareToggled(bool),
    RomOldFirmwareConfirm,
    DisclaimerExit,
    KillExternalAdbServer,
    ExternalAdbKillFinished(Result<(), String>),
    StartOtaDisable,
    StartOtaEnable,
    OpenFirmwareDownload,
    OpenCnRomPopup,
    CloseCnRomPopup,
    OpenCnRomDownloadUrl(&'static str),
    CnRomFetchFinished(
        &'static str,
        std::result::Result<lpmbox_device::lenovo_cn_rom::LenovoCnRomPackage, String>,
    ),
    CopyToClipboard(String),
    ClearCnRomCopiedState,
    OpenQna,
    OpenDeveloperYoutube,
    OpenDonate,
    OpenDonateLink(&'static str),
    CloseDonatePopup,
    OpenFeedback,
    OpenDownloadsFolder,
    OpenLogFolder,
    OpenSourceRepository,
    OpenLTBoxRepository,
    CheckProgramUpdate,
    ProgramUpdateChecked(Result<ProgramUpdateCheckResult, String>),
    DashboardProgramUpdateChecked(Result<ProgramUpdateCheckResult, String>),
    OpenProgramUpdateRelease,
    DismissProgramUpdateNotice,
    SettingsLanguageSelected(LanguageOption),
    SettingsThemeSelected(ThemeChoice),
    SettingsAccentSelected(AccentChoice),
    OpenLicenseDialog,
    CloseLicenseDialog,
    RequestSavedLogCleanup,
    CancelSavedLogCleanup,
    ConfirmSavedLogCleanup,
    RequestCacheCleanup,
    CancelCacheCleanup,
    ConfirmCacheCleanup,
    WindowCloseRequested(window::Id),
    RebootToSystem,
    RebootToFastboot,
    RebootToFastbootd,
}

const DONATE_MEMBERSHIP_URL: &str = "https://www.youtube.com/channel/UCe3U-W3fIYyIi4SZGK4zI8Q/join";
const DONATE_ONE_TIME_LINKS: [(&str, &str); 5] = [
    ("Toss", ""),
    ("KakaoPay", ""),
    ("GitHub Sponsors", "https://github.com/sponsors/dwas-KR"),
    ("Ko-fi", "https://ko-fi.com/dwas_kr"),
    ("PayPal", ""),
];

fn donate_one_time_links() -> impl Iterator<Item = (&'static str, &'static str)> {
    DONATE_ONE_TIME_LINKS.into_iter().filter(|(_, url)| !url.is_empty())
}

const LPM_EXPERIMENTAL_UI_ENABLED: bool = false;

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn lpm_approach_anim_value(current: f32, target: f32, factor: f32, threshold: f32) -> f32 {
    let delta = target - current;

    if delta.abs() <= threshold {
        target
    } else {
        current + delta * factor
    }
}

fn nav_page_title(page: NavPage) -> &'static str {
    match page {
        NavPage::Dashboard => "대시보드",
        NavPage::Rom => "image 폴더 선택",
        NavPage::Driver => "추가 옵션",
        NavPage::Root => "루팅",
        NavPage::Unroot => "언루팅",
        NavPage::Reboot => "기기 재부팅",
        NavPage::FirmwareDownload => "펌웨어 다운로드",
        NavPage::Qna => "QnA",
        NavPage::Log => "로그 관리",
        NavPage::Settings => "설정",
        NavPage::About => "정보",
    }
}

fn nav_page_subtitle(page: NavPage) -> &'static str {
    match page {
        NavPage::Dashboard => "LPMBox 작업 상태와 주요 기능을 한 화면에서 관리합니다.",
        NavPage::Rom => "image 폴더를 선택해주세요.",
        NavPage::Driver => "",
        NavPage::Root => "이 기기에 검증된 루팅 방법이 있는지 확인합니다.",
        NavPage::Unroot => "루팅 제거를 위한 지원 상태를 확인합니다.",
        NavPage::Reboot => "",
        NavPage::FirmwareDownload => "샤오신패드 펌웨어 다운로드 페이지로 이동합니다.",
        NavPage::Qna => "LPMBOX QnA 페이지로 이동합니다.",
        NavPage::Log => "작업 로그를 확인하고 텍스트 파일로 저장합니다.",
        NavPage::Settings => "LPMBOX 프로그램을 설정합니다.",
        NavPage::About => "프로젝트 및 라이선스 정보를 확인합니다.",
    }
}

impl App {
    fn theme(&self) -> Theme {
        self.appearance.as_theme(self.system_dark)
    }

    fn uses_dark_icon_palette(&self) -> bool {
        let background = self.theme().palette().background;
        background.r + background.g + background.b < 1.55
    }

    fn catalog(&self, key: &str) -> String {
        lpmbox_core::language_catalog::translate(self.settings_language.code(), key)
    }

    fn new() -> (Self, Task<Message>) {
        let (initial_language, initial_language_source) = initial_language_option_with_source();
        set_active_language_option(initial_language);

        let loading_frames = map_in_threads(
            LOADING_PROGRESS_FRAME_BYTES,
            load_loading_progress_active_dot_png,
        );
        let [
            [rom_install_icon_handle, rom_install_icon_dark_handle],
            [rom_update_icon_handle, rom_update_icon_dark_handle],
            [folder_select_icon_handle, folder_select_icon_dark_handle],
            [folder_check_icon_handle, folder_check_icon_dark_handle],
            [tablet_check_icon_handle, tablet_check_icon_dark_handle],
            [tablet_x_icon_handle, tablet_x_icon_dark_handle],
            [tablet_fix_icon_handle, tablet_fix_icon_dark_handle],
        ] = map_in_threads(
            [
                (ROM_INSTALL_ICON_BYTES, 150),
                (ROM_UPDATE_ICON_BYTES, 150),
                (FOLDER_SELECT_ICON_BYTES, 96),
                (FOLDER_CHECK_ICON_BYTES, 96),
                (TABLET_CHECK_ICON_BYTES, 92),
                (TABLET_X_ICON_BYTES, 92),
                (TABLET_FIX_ICON_BYTES, 92),
            ],
            |(bytes, size)| {
                [
                    smooth_png_handle(bytes, size, size),
                    dark_outline_png_handle(bytes, size, size),
                ]
            },
        );

    let mut app = Self {
        image_dir: None,
        busy: false,
        log_lines: Vec::new(),
        log_text_cache: build_log_text(&[]),
        log_display_rows_cache: build_log_display_rows(&[]),
        log_cache_dirty: false,
        log_refresh_suspended: false,

        cn_rom_popup_open: false,
        cn_rom_password_copied: false,
        cn_rom_lookup: std::collections::HashMap::new(),
        donate_popup: None,
        donate_prompted_after_success: false,

        rom_firmware_info: None,
        rom_firmware_error: None,
        rom_mtk_driver_installed: None,
        rom_mtk_driver_error: None,
        vc_runtime_missing: Vec::new(),
        vc_runtime_popup_open: false,
        mtk_driver_popup_closed: false,
        install_error: None,

        live_rx: None,
        progress_line_indices: HashMap::new(),
        active_spinners: HashMap::new(),
        spinner_tick: 0,
        rom_check_loading_frame: 0,
        last_spft_stage: None,

        active_nav: NavPage::Dashboard,
        sidebar_expanded: false,
        sidebar_anim: 0.0,
        sidebar_velocity: 0.0,
        window_size: (WINDOW_WIDTH, WINDOW_HEIGHT),

        dashboard_info: lpmbox_device::DashboardDeviceInfo::default(),
        fastboot_present: false,
        dashboard_refreshing: false,
        battery_progress_level: None,
        battery_progress_handle: build_battery_progress_handle(None),

        rom_show_routine_select: false,
        rom_option_target: None,
        running_rom_target: None,
        rom_option_data_wipe: true,
        rom_old_firmware_checked: false,
        rom_old_firmware_accepted: false,
        rom_option_country_code: None,
        rom_country_popup_open: false,
        rom_country_draft: None,
        rom_country_skip_draft: false,
        startup_disclaimer_open: true,
        startup_disclaimer_checked: false,
        external_adb_kill_in_flight: false,
        external_adb_server_active: lpmbox_device::adb_server_running(),

        dashboard_model_image: DashboardModelImage::Unknown,
        dashboard_model_missing_since: None,
        model_tb375_handle: iced::widget::image::Handle::from_bytes(MODEL_TB375FC_IMAGE_BYTES.to_vec()),
        model_tb365_handle: iced::widget::image::Handle::from_bytes(MODEL_TB365FC_IMAGE_BYTES.to_vec()),
        model_tb335_handle: iced::widget::image::Handle::from_bytes(MODEL_TB335FC_IMAGE_BYTES.to_vec()),
        rom_install_icon_handle,
        rom_install_icon_dark_handle,
        rom_update_icon_handle,
        rom_update_icon_dark_handle,
        folder_select_icon_handle,
        folder_select_icon_dark_handle,
        folder_check_icon_handle,
        folder_check_icon_dark_handle,
        tablet_check_icon_handle,
        tablet_check_icon_dark_handle,
        tablet_x_icon_handle,
        tablet_x_icon_dark_handle,
        tablet_fix_icon_handle,
        tablet_fix_icon_dark_handle,
        warning_icon_handle: smooth_png_handle(WARNING_ICON_BYTES, 96, 96),
        nav_home_handle: smooth_png_handle(NAV_HOME_ICON_BYTES, 21, 21),
        nav_refresh_handle: smooth_png_handle(NAV_REFRESH_ICON_BYTES, 21, 21),
        nav_tab_settings_handle: smooth_png_handle(NAV_TAB_SETTINGS_ICON_BYTES, 21, 21),
        nav_root_handle: smooth_png_handle(NAV_LPMBOX_ROOT_ICON_BYTES, 21, 21),
        nav_unroot_handle: smooth_png_handle(NAV_LPMBOX_UNROOT_ICON_BYTES, 21, 21),
        nav_about_handle: smooth_png_handle(NAV_LPMBOX_INFO_ICON_BYTES, 21, 21),
        nav_firmware_download_handle: smooth_png_handle(NAV_FIRMWARE_DOWNLOAD_ICON_BYTES, 21, 21),
        nav_qna_handle: smooth_png_handle(NAV_QNA_ICON_BYTES, 21, 21),
        nav_log_handle: smooth_png_handle(NAV_LOG_ICON_BYTES, 21, 21),
        nav_settings_handle: smooth_png_handle(NAV_SETTINGS_ICON_BYTES, 21, 21),
        nav_dark_handles: vec![
            (NavPage::Dashboard, light_nav_png_handle(NAV_HOME_ICON_BYTES,21,21)),
            (NavPage::Rom, light_nav_png_handle(NAV_REFRESH_ICON_BYTES,21,21)),
            (NavPage::Driver, light_nav_png_handle(NAV_TAB_SETTINGS_ICON_BYTES,21,21)),
            (NavPage::Root, light_nav_png_handle(NAV_LPMBOX_ROOT_ICON_BYTES,21,21)),
            (NavPage::Unroot, light_nav_png_handle(NAV_LPMBOX_UNROOT_ICON_BYTES,21,21)),
            (NavPage::Reboot, light_nav_png_handle(NAV_REFRESH_ICON_BYTES,21,21)),
            (NavPage::FirmwareDownload, light_nav_png_handle(NAV_FIRMWARE_DOWNLOAD_ICON_BYTES,21,21)),
            (NavPage::Qna, light_nav_png_handle(NAV_QNA_ICON_BYTES,21,21)),
            (NavPage::Log, dark_nav_png_handle_with_white_knockout(NAV_LOG_ICON_BYTES,21,21)),
            (NavPage::Settings, light_nav_png_handle(NAV_SETTINGS_ICON_BYTES,21,21)),
            (NavPage::About, light_nav_png_handle(NAV_LPMBOX_INFO_ICON_BYTES,21,21)),
        ],
        loading_progress_handles: build_loading_progress_handles(&loading_frames, false),
        loading_progress_dark_handles: build_loading_progress_handles(&loading_frames, true),

        rom_install_hover_since: None,
        rom_update_hover_since: None,
        rom_reinstall_hover_since: None,
        rom_install_slide_width: 0.0,
        rom_update_slide_width: 0.0,
        rom_reinstall_slide_width: 0.0,
        rom_install_slide_velocity: 0.0,
        rom_update_slide_velocity: 0.0,
        rom_reinstall_slide_velocity: 0.0,
        rom_country_code_modal_open: false,
        rom_selected_country_code: None,
        rom_country_code_search: String::new(),
        additional_country_reset_pending: false,
        pending_country_reset: None,
        partition_wizard: None,
        settings_language: initial_language,
        appearance: Appearance::load(),
        system_dark: system_prefers_dark(),
        license_dialog_open: false,
        log_cleanup_confirmation_open: false,
        cache_cleanup_confirmation_open: false,
        active_log_flow: None,
        runtime_last_flow: None,
        runtime_started_at: None,
        runtime_finished_elapsed: None,
        runtime_log_start_index: 0,
        runtime_last_outcome: None,
        program_update_checking: false,
        dashboard_update_notice: None,
    };

        app.push_log(format!(
            "[설정] 초기 언어 설정: {} / 기준: {}",
            initial_language,
            initial_language_source.label()
        ));
        app.push_log(format!(
            "[설정] 언어 설정 파일 경로: {}",
            lpm_language_config_path().display()
        ));

        (
            app,
            Task::perform(
                check_program_update_worker(APP_DISPLAY_VERSION.to_string()),
                Message::DashboardProgramUpdateChecked,
            ),
        )
    }

fn rom_external_adb_conflict(&mut self) -> bool {
    self.record_rom_external_adb_status(lpmbox_device::adb_server_running())
}

fn record_rom_external_adb_status(&mut self, server_active: bool) -> bool {
    self.external_adb_server_active = server_active;
    if server_active {
        self.push_log(self.catalog("lpm.adb.rom_blocked"));
    }
    server_active
}

fn animate_rom_slide_width(current: f32, velocity: &mut f32, target: f32) -> f32 {
    *velocity = 0.0;
    lpm_approach_anim_value(
        current,
        target,
        ROM_SLIDE_ANIM_FACTOR,
        ROM_SLIDE_ANIM_THRESHOLD,
    )
    .clamp(0.0, ROM_ROUTINE_EXPAND_WIDTH)
}

fn reset_rom_routine_slide_state(&mut self) {
    self.rom_install_hover_since = None;
    self.rom_update_hover_since = None;
    self.rom_reinstall_hover_since = None;

    self.rom_install_slide_width = 0.0;
    self.rom_update_slide_width = 0.0;
    self.rom_reinstall_slide_width = 0.0;
    self.rom_install_slide_velocity = 0.0;
    self.rom_update_slide_velocity = 0.0;
    self.rom_reinstall_slide_velocity = 0.0;
}

fn rom_routine_slide_target_widths(&self) -> (f32, f32, f32) {
    let install_should_open = self
        .rom_install_hover_since
        .map(|since| since.elapsed() >= Duration::from_millis(ROM_HOVER_OPEN_DELAY_MS))
        .unwrap_or(false);

    let update_should_open = self
        .rom_update_hover_since
        .map(|since| since.elapsed() >= Duration::from_millis(ROM_HOVER_OPEN_DELAY_MS))
        .unwrap_or(false);

    let reinstall_should_open = self
        .rom_reinstall_hover_since
        .map(|since| since.elapsed() >= Duration::from_millis(ROM_HOVER_OPEN_DELAY_MS))
        .unwrap_or(false);

    (
        if install_should_open { ROM_ROUTINE_EXPAND_WIDTH } else { 0.0 },
        if update_should_open { ROM_ROUTINE_EXPAND_WIDTH } else { 0.0 },
        if reinstall_should_open { ROM_ROUTINE_EXPAND_WIDTH } else { 0.0 },
    )
}

fn rom_routine_slide_settled(&self) -> bool {
    let hover_delay = Duration::from_millis(ROM_HOVER_OPEN_DELAY_MS);
    let hover_delay_pending = self
        .rom_install_hover_since
        .or(self.rom_update_hover_since)
        .or(self.rom_reinstall_hover_since)
        .map(|since| since.elapsed() < hover_delay)
        .unwrap_or(false);

    if hover_delay_pending {
        return false;
    }

    let (install_target, update_target, reinstall_target) = self.rom_routine_slide_target_widths();

    (self.rom_install_slide_width - install_target).abs() < 0.25
        && (self.rom_update_slide_width - update_target).abs() < 0.25
        && (self.rom_reinstall_slide_width - reinstall_target).abs() < 0.25
        && self.rom_install_slide_velocity.abs() < 2.0
        && self.rom_update_slide_velocity.abs() < 2.0
        && self.rom_reinstall_slide_velocity.abs() < 2.0
}

fn sidebar_anim_settled(&self) -> bool {
    (self.sidebar_anim - self.sidebar_anim_target()).abs() < 0.001
        && self.sidebar_velocity.abs() < 0.05
}

fn ui_animation_active(&self) -> bool {
    !self.sidebar_anim_settled()
        || (self.active_nav == NavPage::Rom && !self.rom_routine_slide_settled())
}

fn reset_rom_check_loading_stack(&mut self) {
    self.rom_check_loading_frame = 0;
}

fn subscription(&self) -> Subscription<Message> {
    let mut subscriptions = Vec::new();

    if !self.busy && !self.ui_animation_active() {
        subscriptions.push(
            iced::time::every(DASHBOARD_REFRESH_INTERVAL)
                .map(|_| Message::DashboardRefreshTick),
        );
    }

    if matches!(self.active_nav, NavPage::Dashboard | NavPage::Rom)
        && !self.busy
        && self.dashboard_model_missing_since.is_some()
    {
        subscriptions.push(
            iced::time::every(DASHBOARD_MODEL_TIMEOUT_INTERVAL)
                .map(|_| Message::DashboardModelTimeoutTick),
        );
    }

    if self.active_nav == NavPage::Rom
        && self.busy
        && self.image_dir.is_some()
        && self.rom_firmware_info.is_none()
    {
        subscriptions.push(
            iced::time::every(ROM_CHECK_LOADING_INTERVAL)
                .map(|_| Message::RomCheckLoadingTick),
        );
    }

    if self.partition_wizard.as_ref().is_some_and(|w|w.running) {
        subscriptions.push(
            iced::time::every(Duration::from_millis(160))
                .map(|_| Message::PartitionWizard(PartitionWizardMsg::Tick)),
        );
    }
    if self.live_rx.is_some() {
        subscriptions.push(
            iced::time::every(LIVE_EVENT_DRAIN_INTERVAL).map(|_| Message::DrainLiveEvents),
        );
        if matches!(self.active_nav, NavPage::Log | NavPage::Rom) {
            subscriptions.push(
                iced::time::every(Duration::from_millis(160))
                    .map(|_| Message::FollowWorkHistory),
            );
        }
    }

    if !self.sidebar_anim_settled() {
        subscriptions.push(
            iced::time::every(SIDEBAR_ANIM_INTERVAL).map(|_| Message::SidebarAnimTick),
        );
    }

    let rom_slide_settled = self.rom_routine_slide_settled();

    if self.active_nav == NavPage::Rom && !rom_slide_settled {
        subscriptions.push(
            iced::time::every(ROM_SLIDE_ANIM_INTERVAL).map(|_| Message::RomSlideTick),
        );
    }

    subscriptions.push(iced::event::listen_with(|event, _, id| {
        match event {
            iced::Event::Window(iced::window::Event::CloseRequested) =>
                Some(Message::WindowCloseRequested(id)),
            iced::Event::Window(iced::window::Event::Resized(size)) =>
                Some(Message::WindowResized(size.width, size.height)),
            _ => None,
        }
    }));

    Subscription::batch(subscriptions)
}

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
Message::Noop => Task::none(),
Message::FollowWorkHistory => {
    if self.live_rx.is_some()
        && matches!(self.active_nav, NavPage::Log | NavPage::Rom)
    {
        iced::widget::operation::snap_to_end(
            iced::widget::Id::new("lpmbox-rom-work-history")
        )
    } else {
        Task::none()
    }
}
Message::PartitionWizard(msg) => self.update_partition_wizard(msg),
Message::DisclaimerToggled(value) => {
    self.startup_disclaimer_checked = value;
    Task::none()
}
Message::DisclaimerConfirm => {
    if self.startup_disclaimer_checked {
        self.startup_disclaimer_open = false;
        self.push_log("[정보] 면책 조항을 확인하고 계속 진행했습니다.");
    }
    Task::none()
}
Message::RomOldFirmwareToggled(value) => {
    self.rom_old_firmware_checked = value;
    Task::none()
}
Message::RomOldFirmwareConfirm => {
    if self.rom_old_firmware_checked {
        self.rom_old_firmware_accepted = true;
        self.push_log("[Image] 구버전 펌웨어의 위험을 확인하고 계속 진행했습니다.");
    }
    Task::none()
}
Message::DisclaimerExit => {
    if self.busy {
        self.push_log("작업이 진행 중이어서 프로그램을 종료할 수 없습니다. 작업이 끝날 때까지 기다려 주세요.");
        return Task::none();
    }
    self.cleanup_before_process_exit();
    std::process::exit(0)
}
Message::KillExternalAdbServer => {
    if self.busy || self.external_adb_kill_in_flight { return Task::none(); }
    if !self.external_adb_server_active { return Task::none(); }
    self.external_adb_kill_in_flight = true;
    self.push_log("[ADB] 외부 ADB 서버 종료를 요청했습니다.");
    Task::perform(async {
        tokio::task::spawn_blocking(|| {
            lpmbox_device::kill_adb_server_direct().map_err(|e| e.to_string())
        }).await.unwrap_or_else(|e| Err(format!("ADB 종료 작업 오류: {e}")))
    }, Message::ExternalAdbKillFinished)
}
Message::ExternalAdbKillFinished(result) => {
    self.external_adb_kill_in_flight = false;
    self.external_adb_server_active = lpmbox_device::adb_server_running();
    match result {
        Ok(()) => self.push_log("[ADB] 외부 ADB 서버 종료가 완료되었습니다."),
        Err(error) => self.push_log(format!("[ADB] 외부 ADB 서버 종료 실패: {error}")),
    }
    self.update(Message::DashboardRefreshTick)
}

Message::DashboardRefreshTick => {
    if self.busy || self.dashboard_refreshing {
        return Task::none();
    }

    self.dashboard_refreshing = true;

    Task::perform(load_dashboard_snapshot_worker(), Message::DashboardLoaded)
}

Message::DashboardLoaded((external_adb_server_active, result)) => {
    self.dashboard_refreshing = false;
    self.external_adb_server_active = external_adb_server_active;

    let was_device_unknown = lpm_is_unknown_text(&self.dashboard_info.product_device);
    let previous_firmware = self.dashboard_info.firmware_version.clone();

    match result {
        Ok(snapshot) => {
            let model_image = Self::dashboard_model_image_from_info(&snapshot.info);
            let next_info = snapshot.info;
            let battery_level = next_info.battery_level;

            if self.battery_progress_level != battery_level {
                self.battery_progress_level = battery_level;
                self.battery_progress_handle = build_battery_progress_handle(battery_level);
            }

            self.dashboard_info = next_info;
            self.fastboot_present = snapshot.fastboot_present;

            if model_image == DashboardModelImage::Unknown {
                if self.dashboard_model_missing_since.is_none() {
                    self.dashboard_model_missing_since = Some(Instant::now());
                }
            } else {
                self.dashboard_model_image = model_image;
                self.dashboard_model_missing_since = None;
            }
        }

        Err(_err) => {
            {
                self.dashboard_info = lpmbox_device::DashboardDeviceInfo::default();
                self.fastboot_present = false;

                if self.battery_progress_level.is_some() {
                    self.battery_progress_level = None;
                    self.battery_progress_handle = build_battery_progress_handle(None);
                }
            }

            if self.dashboard_model_missing_since.is_none() {
                self.dashboard_model_missing_since = Some(Instant::now());
            }
        }
    }

let now_device_unknown = lpm_is_unknown_text(&self.dashboard_info.product_device);

if self.dashboard_info.firmware_version != previous_firmware {
    self.reset_old_firmware_consent();
}

self.return_to_rom_image_info_after_device_state_changed(
    was_device_unknown,
    now_device_unknown,
);

Task::none()
}

Message::DashboardModelTimeoutTick => {
    if let Some(missing_since) = self.dashboard_model_missing_since
        && missing_since.elapsed() >= Duration::from_secs(1) {
            self.dashboard_model_image = DashboardModelImage::Unknown;
        }

    Task::none()
}

Message::RomCardHoverEnter(target) => {
    let now = Instant::now();

    match target {
        RomSlideTarget::Install => {
            if self.rom_install_hover_since.is_none() {
                self.rom_install_hover_since = Some(now);
            }
            self.rom_update_hover_since = None;
            self.rom_reinstall_hover_since = None;
        }
        RomSlideTarget::Update => {
            if self.rom_update_hover_since.is_none() {
                self.rom_update_hover_since = Some(now);
            }
            self.rom_install_hover_since = None;
            self.rom_reinstall_hover_since = None;
        }
        RomSlideTarget::Reinstall => {
            if self.rom_reinstall_hover_since.is_none() {
                self.rom_reinstall_hover_since = Some(now);
            }
            self.rom_install_hover_since = None;
            self.rom_update_hover_since = None;
        }
    }

    Task::none()
}

Message::RomCardHoverExit(target) => {
    match target {
        RomSlideTarget::Install => {
            self.rom_install_hover_since = None;
        }
        RomSlideTarget::Update => {
            self.rom_update_hover_since = None;
        }
        RomSlideTarget::Reinstall => {
            self.rom_reinstall_hover_since = None;
        }
    }

    Task::none()
}

Message::RomCheckLoadingTick => {
    let frame_count = self.loading_progress_handles.len().max(1);

    if self.rom_check_loading_frame + 1 >= frame_count {
        self.rom_check_loading_frame = 0;
    } else {
        self.rom_check_loading_frame += 1;
    }

    Task::none()
}

Message::RomProceedToRoutine => {
    self.rom_show_routine_select = true;
    self.rom_option_target = None;
    self.running_rom_target = None;
    self.rom_country_popup_open = false;
    self.rom_country_code_modal_open = false;
    self.rom_country_code_search.clear();
    self.reset_rom_routine_slide_state();
    self.reset_rom_check_loading_stack();
    Task::none()
}

Message::RomBackToImageInfo => {
    self.rom_show_routine_select = false;
    self.rom_option_target = None;
    self.running_rom_target = None;
    self.rom_country_popup_open = false;
    self.rom_country_code_modal_open = false;
    self.rom_country_code_search.clear();
    self.reset_rom_routine_slide_state();
    self.reset_rom_check_loading_stack();
    Task::none()
}

Message::RomOpenOptions(target) => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    self.reset_rom_routine_slide_state();
    self.reset_rom_check_loading_stack();
    self.rom_option_target = Some(target);
    self.rom_country_popup_open = false;
    self.rom_country_code_search.clear();
    self.apply_rom_option_wipe_rule(target);
    Task::none()
}

Message::RomBackToRoutineSelect => {
    self.rom_option_target = None;
    self.rom_country_popup_open = false;
    self.rom_country_code_modal_open = false;
    self.rom_country_code_search.clear();
    self.reset_rom_routine_slide_state();
    self.reset_rom_check_loading_stack();
    Task::none()
}

Message::RomToggleDataWipe => {
    if !self.rom_option_wipe_forced() {
        self.rom_option_data_wipe = !self.rom_option_data_wipe;
    }

    Task::none()
}

Message::RomCountrySelect => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    if self.rom_country_code_locked_for_current_option() {
        return Task::none();
    }

    self.rom_country_popup_open = true;
    self.rom_country_draft = self.rom_option_country_code.clone();
    self.rom_country_skip_draft = self.rom_country_draft.is_none();
    self.rom_country_code_search.clear();
    Task::none()
}

Message::RomCountryStage(code) => {
    if !ROM_COUNTRY_CODES.iter().any(|entry| entry.code == code) { return Task::none(); }
    self.rom_country_draft = Some(code);
    self.rom_country_skip_draft = false;
    Task::none()
}
Message::RomCountrySkip => {
    if self.additional_country_reset_pending { return Task::none(); }
    self.rom_country_draft = None;
    self.rom_country_skip_draft = true;
    Task::none()
}
Message::RomCountryConfirm => {
    if self.busy || !self.rom_country_popup_open { return Task::none(); }
    if self.rom_country_skip_draft && !self.additional_country_reset_pending {
        self.rom_option_country_code = None;
        self.rom_country_popup_open = false;
        self.rom_country_code_modal_open = false;
        self.rom_country_code_search.clear();
        self.rom_country_draft = None;
        self.rom_country_skip_draft = false;
        self.push_log("[ROM 옵션] 국가 코드를 변경하지 않습니다.");
        return Task::none();
    }
    if let Some(code) = self.rom_country_draft.clone()
        && ROM_COUNTRY_CODES.iter().any(|entry| entry.code == code) {
            return self.update(Message::RomSelectCountry(code));
        }
    Task::none()
}
Message::RomSelectCountry(code) => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    if self.rom_country_code_locked_for_current_option() {
        return Task::none();
    }

    let start_additional_country_reset = self.additional_country_reset_pending;

    self.rom_option_country_code = Some(code.clone());
    self.rom_country_draft = None;
    self.rom_country_skip_draft = false;
    self.rom_country_popup_open = false;
    self.rom_country_code_modal_open = false;
    self.rom_country_code_search.clear();
    self.additional_country_reset_pending = false;

    if start_additional_country_reset {
        self.push_log(format!("[추가 옵션] 국가 코드를 선택했습니다: {code}"));
        return self.start_country_reset_flow(code);
    }

    self.push_log(format!("[ROM 옵션] 국가 코드를 선택했습니다: {code}"));
    Task::none()
}

Message::RomCloseCountryPopup => {
    self.rom_country_popup_open = false;
    self.rom_country_draft = None;
    self.rom_country_skip_draft = false;
    self.rom_country_code_search.clear();
    self.additional_country_reset_pending = false;
    Task::none()
}

Message::RomCountryCodeSearchChanged(value) => {
    self.rom_country_code_search = value;
    Task::none()
}

Message::RomContinueFromOptions => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }
    if self.rom_external_adb_conflict() {
        return Task::none();
    }

    self.active_nav = NavPage::Log;

    match self.rom_option_target {
        Some(RomSlideTarget::Install) => self.update(Message::StartConvertWipe),
        Some(RomSlideTarget::Update) => self.update(Message::StartRowUpdateKeepData),
        Some(RomSlideTarget::Reinstall) => self.update(Message::StartReinstallWipe),
        None => Task::none(),
    }
}

Message::RomSlideTick => {
    let (install_target_width, update_target_width, reinstall_target_width) =
        self.rom_routine_slide_target_widths();

    if self.rom_routine_slide_settled() {
        self.rom_install_slide_width = install_target_width;
        self.rom_update_slide_width = update_target_width;
        self.rom_reinstall_slide_width = reinstall_target_width;
        self.rom_install_slide_velocity = 0.0;
        self.rom_update_slide_velocity = 0.0;
        self.rom_reinstall_slide_velocity = 0.0;
        return Task::none();
    }

    self.rom_install_slide_width = Self::animate_rom_slide_width(
        self.rom_install_slide_width,
        &mut self.rom_install_slide_velocity,
        install_target_width,
    );

    self.rom_update_slide_width = Self::animate_rom_slide_width(
        self.rom_update_slide_width,
        &mut self.rom_update_slide_velocity,
        update_target_width,
    );

    self.rom_reinstall_slide_width = Self::animate_rom_slide_width(
        self.rom_reinstall_slide_width,
        &mut self.rom_reinstall_slide_velocity,
        reinstall_target_width,
    );

    Task::none()
}

Message::OpenDownloadsFolder => {
    let path = lpmbox_core::app_paths::tool_download_dir();
    match std::fs::create_dir_all(&path).and_then(|_| open::that(&path).map_err(std::io::Error::other)) {
        Ok(_) => {},
        Err(err) => self.push_log(format!("[설정] 다운로드 폴더 열기 실패: {err}")),
    }
    Task::none()
}
Message::OpenLogFolder => {
    let path = lpmbox_core::app_paths::log_dir();
    match std::fs::create_dir_all(&path).and_then(|_| open::that(&path).map_err(std::io::Error::other)) {
        Ok(_) => {},
        Err(err) => self.push_log(format!("[설정] 로그 폴더 열기 실패: {err}")),
    }
    Task::none()
}
Message::OpenSourceRepository => {
    if let Err(err) = open::that("https://github.com/dwas-KR/LPMBox") {
        self.push_log(format!("[설정] LPMBox GitHub 링크 열기 실패: {err}"));
    }
    Task::none()
}
Message::OpenLTBoxRepository => {
    if let Err(err) = open::that("https://github.com/jjhitel/LTBox") {
        self.push_log(format!("[설정] LTBox GitHub 링크 열기 실패: {err}"));
    }
    Task::none()
}
Message::SelectNav(page) => {
    if !LPM_EXPERIMENTAL_UI_ENABLED
        && matches!(page,NavPage::Root | NavPage::Unroot) {
        return Task::none();
    }
    if page==NavPage::Rom && !self.busy {
        self.partition_wizard=None;
        self.image_dir=None;
        self.rom_firmware_info=None;
        self.rom_firmware_error=None;
        self.rom_show_routine_select=false;
        self.rom_option_target=None;
        self.running_rom_target=None;
        self.rom_country_popup_open=false;
        self.rom_country_code_modal_open=false;
        self.runtime_started_at=None;
        self.reset_rom_routine_slide_state();
        self.reset_rom_check_loading_stack();
    }
    if page == NavPage::FirmwareDownload {
        return self.update(Message::OpenFirmwareDownload);
    }

    if page == NavPage::Qna {
        return self.update(Message::OpenQna);
    }

    if self.active_nav != page {
        self.reset_rom_check_loading_stack();
        self.additional_country_reset_pending = false;
    }

    self.active_nav = page;
    if page==NavPage::Log {
        return iced::widget::operation::snap_to_end(
            iced::widget::Id::new("lpmbox-rom-work-history")
        );
    }
    Task::none()
}

Message::AdditionalOpenCountryReset => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    self.active_nav = NavPage::Driver;
    self.rom_option_target = None;
    self.rom_option_country_code = None;
    self.rom_selected_country_code = None;
    self.rom_country_draft = None;
    self.rom_country_skip_draft = false;
    self.rom_country_popup_open = true;
    self.rom_country_code_modal_open = true;
    self.rom_country_code_search.clear();
    self.additional_country_reset_pending = true;
    self.push_log("[추가 옵션] 재설정할 국가 코드를 선택합니다.");
    Task::none()
}

Message::StartOtaDisable => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    self.active_nav = NavPage::Log;
    self.reset_flow_progress();
    self.active_log_flow = Some(RuntimeFlowKind::OtaDisable);
    self.runtime_last_flow = Some(RuntimeFlowKind::OtaDisable);
    self.runtime_started_at = Some(Instant::now());
    self.runtime_finished_elapsed = None;
    self.runtime_log_start_index = self.log_lines.len();
    self.runtime_last_outcome = None;
    self.push_log("[OTA] OTA(업데이트) 비활성화 작업을 시작합니다.");

    let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
    self.live_rx = Some(rx);

    thread::spawn(move || {
        run_ota_disable_flow(tx);
    });

    Task::none()
}

Message::StartOtaEnable => {
    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    self.active_nav = NavPage::Log;
    self.reset_flow_progress();
    self.active_log_flow = Some(RuntimeFlowKind::OtaEnable);
    self.runtime_last_flow = Some(RuntimeFlowKind::OtaEnable);
    self.runtime_started_at = Some(Instant::now());
    self.runtime_finished_elapsed = None;
    self.runtime_log_start_index = self.log_lines.len();
    self.runtime_last_outcome = None;
    self.push_log("[OTA] OTA(업데이트) 활성화 작업을 시작합니다.");

    let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
    self.live_rx = Some(rx);

    thread::spawn(move || {
        run_ota_enable_flow(tx);
    });

    Task::none()
}

Message::OpenFirmwareDownload => {
    if let Err(err) = open::that(
        "https://drive.google.com/drive/folders/1wTTNoS0H97fbvWI8wdRiERpo25q_712p?usp=sharing",
    ) {
        self.push_log(format!("[프로그램] 펌웨어 다운로드 링크 열기 실패: {err}"));
    }

    Task::none()
}

Message::OpenCnRomPopup => {
    self.cn_rom_popup_open = true;
    self.cn_rom_password_copied = false;
    self.cn_rom_lookup.clear();
    Task::batch(cn_rom_catalog::CATALOG.iter().map(|entry| {
        self.cn_rom_lookup
            .insert(entry.model, CnRomLookupState::InProgress);
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    lpmbox_device::lenovo_cn_rom::fetch_latest_cn_rom(entry.model, entry.mtm)
                })
                .await
                .unwrap_or_else(|err| Err(err.to_string()))
            },
            move |result| Message::CnRomFetchFinished(entry.model, result),
        )
    }))
}

Message::CloseCnRomPopup => {
    self.cn_rom_popup_open = false;
    self.cn_rom_password_copied = false;
    self.cn_rom_lookup.clear();
    Task::none()
}

Message::OpenCnRomDownloadUrl(model) => {
    let url = match self.cn_rom_lookup.get(model) {
        Some(CnRomLookupState::Fetched(latest)) => latest.download_url.clone(),
        _ => cn_rom_catalog::CATALOG
            .iter()
            .find(|entry| entry.model == model)
            .map(|entry| entry.download_url.to_string())
            .unwrap_or_default(),
    };
    self.push_log(format!("[프로그램] {model} CN ROM 다운로드 링크 열기: {url}"));
    if let Err(err) = open::that(&url) {
        self.push_log(format!(
            "[프로그램] PRC(중국 내수롬) 다운로드 링크 열기 실패: {err}"
        ));
    }
    Task::none()
}

Message::CnRomFetchFinished(model, result) => {
    match result {
        Ok(pkg) => {
            self.push_log(format!(
                "[프로그램] {model} 최신 CN ROM 조회 완료: {}",
                pkg.version
            ));
            self.cn_rom_lookup
                .insert(model, CnRomLookupState::Fetched(pkg));
        }
        Err(err) => {
            self.push_log(format!(
                "[프로그램] {model} 최신 CN ROM 조회 실패 ({err}) — LPMBox에 저장된 버전의 링크를 사용합니다."
            ));
            self.cn_rom_lookup.insert(model, CnRomLookupState::Failed);
        }
    }
    Task::none()
}

Message::CopyToClipboard(text) => {
    self.cn_rom_password_copied = true;
    Task::batch([
        iced::clipboard::write(text),
        Task::perform(
            async {
                tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
            },
            |_| Message::ClearCnRomCopiedState,
        ),
    ])
}

Message::ClearCnRomCopiedState => {
    self.cn_rom_password_copied = false;
    Task::none()
}

Message::OpenQna => {
    if let Err(err) = open::that(
        "https://dwas.tistory.com/category/%ED%94%84%EB%A1%9C%EA%B7%B8%EB%9E%A8/LPMBOX%20%2812.7%2C%2012.1%2C%2011%29",
    ) {
        self.push_log(format!("[프로그램] QnA 링크 열기 실패: {err}"));
    }

    Task::none()
}

Message::OpenDeveloperYoutube => {
    if let Err(err) = open::that("https://www.youtube.com/@dwas_KR?sub_confirmation=1") {
        self.push_log(format!("[설정] 개발자 유튜브 링크 열기 실패: {err}"));
    }

    Task::none()
}

Message::OpenDonate => {
    if donate_one_time_links().next().is_some() {
        self.donate_popup = Some("lpm.dashboard.donate_desc");
        Task::none()
    } else {
        self.update(Message::OpenDonateLink(DONATE_MEMBERSHIP_URL))
    }
}

Message::OpenDonateLink(url) => {
    if let Err(err) = open::that(url) {
        self.push_log(format!("[설정] 후원하기 링크 열기 실패: {err}"));
    }

    Task::none()
}

Message::CloseDonatePopup => {
    self.donate_popup = None;
    Task::none()
}

Message::OpenFeedback => {
    let feedback_url = if self.settings_language.is_korean() {
        "https://github.com/dwas-KR/LPMBox/issues/9"
    } else {
        "https://github.com/dwas-KR/LPMBox/issues/3"
    };

    if let Err(err) = open::that(feedback_url) {
        self.push_log(format!("[설정] 피드백 링크 열기 실패: {err}"));
    }

    Task::none()
}

Message::CheckProgramUpdate => {
    if self.program_update_checking {
        self.push_log("[Update] 이미 최신 릴리즈 확인이 진행 중입니다.");
        return Task::none();
    }

    self.program_update_checking = true;
    self.push_log("[Update] 최신 LPMBox 릴리즈를 확인합니다.");

    Task::perform(
        check_program_update_worker(APP_DISPLAY_VERSION.to_string()),
        Message::ProgramUpdateChecked,
    )
}

Message::ProgramUpdateChecked(result) => {
    self.program_update_checking = false;

    match result {
        Ok(info) => {
            if info.update_available {
                self.push_log(format!(
                    "[Update] 새 LPMBox 버전을 찾았습니다: 현재 {} → 최신 {}",
                    info.current_version, info.latest_version
                ));

                if let Some(asset_name) = &info.asset_name {
                    self.push_log(format!("[Update] 릴리즈 ZIP 파일: {asset_name}"));
                }

                self.push_log("[Update] 대시보드에 업데이트 안내 창을 표시합니다.");
                self.dashboard_update_notice = Some(info);
                self.active_nav = NavPage::Dashboard;
            } else {
                self.push_log(format!(
                    "[Update] 이미 최신 버전을 사용 중입니다: LPMBox {}",
                    info.current_version
                ));
            }
        }
        Err(err) => {
            self.push_log(format!("[Update] 업데이트 확인 실패: {err}"));
            self.push_log("[Update] 수동 확인을 위해 GitHub Releases 페이지를 엽니다.");

            if let Err(open_err) = open::that(LPMBOX_RELEASES_URL) {
                self.push_log(format!("[Update] GitHub Releases 페이지 열기 실패: {open_err}"));
            }
        }
    }

    Task::none()
}

Message::DashboardProgramUpdateChecked(result) => {
    if let Ok(info) = result
        && info.update_available {
            self.dashboard_update_notice = Some(info);

            if self.active_nav == NavPage::Dashboard {
                self.push_log("[Update] 새로운 업데이트 파일을 감지했습니다.");
            }
        }

    Task::none()
}

Message::OpenProgramUpdateRelease => {
    let release_url = self
        .dashboard_update_notice
        .as_ref()
        .map(|info| info.release_url.clone())
        .unwrap_or_else(|| LPMBOX_RELEASES_URL.to_string());

    self.dashboard_update_notice = None;

    if let Err(err) = open::that(&release_url) {
        self.push_log(format!("[Update] GitHub Releases 페이지 열기 실패: {err}"));
    }

    Task::none()
}

Message::DismissProgramUpdateNotice => {
    self.dashboard_update_notice = None;
    self.push_log("[Update] 이번 업데이트 안내를 다음에 다시 확인합니다.");
    Task::none()
}

Message::SettingsThemeSelected(theme) => {
    self.appearance.theme = theme;
    if let Err(err) = self.appearance.save() {
        self.push_log(format!("[설정] 테마 저장 실패: {err}"));
    }
    Task::none()
}
Message::SettingsAccentSelected(accent) => {
    self.appearance.accent = accent;
    if let Err(err) = self.appearance.save() {
        self.push_log(format!("[설정] 색상 저장 실패: {err}"));
    }
    Task::none()
}
Message::RequestCacheCleanup => {
    if !self.busy { self.cache_cleanup_confirmation_open = true; }
    Task::none()
}
Message::CancelCacheCleanup => {
    self.cache_cleanup_confirmation_open = false;
    Task::none()
}
Message::ConfirmCacheCleanup => {
    self.cache_cleanup_confirmation_open = false;
    if self.busy {
        self.push_log("[설정] 작업 중에는 다운로드 캐시를 정리할 수 없습니다.");
    } else {
        let root = lpmbox_core::app_paths::tool_download_dir();
        match cache_cleanup::clean_transient_downloads(&root) {
            Ok(report) => self.push_log(format!(
                "[설정] 완료되지 않은 다운로드 파일 {}개를 정리했습니다 ({} bytes). 펌웨어 ZIP 파일은 유지했습니다.",
                report.files_removed, report.bytes_freed)),
            Err(err) => self.push_log(format!("[설정] 다운로드 캐시 정리 실패: {err}")),
        }
    }
    Task::none()
}
Message::OpenLicenseDialog => {
    self.license_dialog_open = true;
    Task::none()
}
Message::CloseLicenseDialog => {
    self.license_dialog_open = false;
    Task::none()
}
Message::RequestSavedLogCleanup => {
    if !self.busy { self.log_cleanup_confirmation_open = true; }
    Task::none()
}
Message::CancelSavedLogCleanup => {
    self.log_cleanup_confirmation_open = false;
    Task::none()
}
Message::ConfirmSavedLogCleanup => {
    self.log_cleanup_confirmation_open = false;
    if self.busy {
        self.push_log("[설정] 작업 중에는 저장된 로그를 삭제할 수 없습니다.");
    } else {
        let root = lpmbox_core::app_paths::log_dir();
        match log_cleanup::remove_lpmbox_logs(&root, &root.join("diagnostics")) {
            Ok(report) => self.push_log(format!(
                "[설정] LPMBox 로그 파일 {}개를 삭제했습니다 ({} bytes). 다른 파일과 백업은 유지했습니다.",
                report.files_removed, report.bytes_freed)),
            Err(err) => self.push_log(format!("[설정] 로그 삭제 실패: {err}")),
        }
    }
    Task::none()
}
Message::SettingsLanguageSelected(language) => {
    self.settings_language = language;
    set_active_language_option(language);
    save_language_option(language);
    self.refresh_log_content();
    self.push_log(format!("[설정] 프로그램 언어를 선택했습니다: {language}"));
    self.push_log(format!(
        "[설정] 언어 설정 파일에 저장했습니다: {}",
        lpm_language_config_path().display()
    ));
    Task::none()
}

Message::WindowCloseRequested(id) => {
    if self.busy {
        self.push_log("작업이 진행 중이어서 프로그램을 종료할 수 없습니다. 작업이 끝날 때까지 기다려 주세요.");
        return Task::none();
    }
    self.cleanup_before_process_exit();
    window::close(id)
}

Message::RebootToSystem => {
    self.reboot_dispatch("시스템");
    Task::none()
}
Message::RebootToFastboot => {
    self.reboot_dispatch("Fastboot");
    Task::none()
}
Message::RebootToFastbootd => {
    self.reboot_dispatch("Fastbootd");
    Task::none()
}

Message::SidebarHoverEnter => {
    if self.window_is_compact() { self.sidebar_expanded = true; }
    Task::none()
}

Message::SidebarHoverExit => {
    self.sidebar_expanded = false;
    Task::none()
}
Message::WindowResized(width, height) => {
    if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
        let was_compact = self.window_is_compact();
        self.window_size = (width, height);
        if was_compact != self.window_is_compact() {
            self.sidebar_expanded = false;
            self.sidebar_anim = 0.0;
            self.sidebar_velocity = 0.0;
        }
    }
    Task::none()
}

Message::SidebarAnimTick => {
    let target = self.sidebar_anim_target();
    self.sidebar_anim = lpm_approach_anim_value(
        self.sidebar_anim,
        target,
        SIDEBAR_ANIM_FACTOR,
        SIDEBAR_ANIM_THRESHOLD,
    )
    .clamp(0.0, 1.0);
    self.sidebar_velocity = 0.0;

    Task::none()
}

            Message::SelectImageFolder => {
                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                self.pending_country_reset = None;
                let dialog_title = lpm_translate_owned("LPMBox image 폴더 선택".to_string());
                Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title(&dialog_title)
                            .pick_folder()
                            .await
                            .map(|handle| handle.path().to_path_buf())
                    },
                    Message::ImageFolderPicked,
                )
            }

            Message::ImageFolderPicked(picked) => {
                let pending_country_reset = self.pending_country_reset.take();
                let Some(folder) = picked else {
                    self.push_log("image 폴더 선택이 취소되었습니다.");
                    return Task::none();
                };

                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                let folder = match resolve_image_folder_selection(&folder) {
                    Ok(image) => image,
                    Err(message) => {
                        self.image_dir = None;
                        self.rom_firmware_info = None;
                        self.rom_firmware_error = Some(message.to_owned());
                        self.push_log(message);
                        return Task::none();
                    }
                };
                self.pending_country_reset = pending_country_reset;
                self.image_dir = Some(folder.clone());
                self.rom_firmware_info = None;
                self.rom_firmware_error = None;
                self.rom_mtk_driver_installed = None;
                self.rom_mtk_driver_error = None;
                self.rom_show_routine_select = false;
                self.rom_option_target = None;
                self.running_rom_target = None;
                self.rom_option_data_wipe = true;
                self.rom_option_country_code = None;
                self.rom_country_popup_open = false;
                self.rom_country_code_modal_open = false;
                self.rom_country_code_search.clear();
                self.reset_rom_routine_slide_state();
                self.reset_rom_check_loading_stack();

                self.busy = true;

                self.push_log(format!("image 폴더 선택됨: {}", folder.display()));
                self.push_log("펌웨어 정보 및 설치 환경 검사를 시작합니다.");

                Task::perform(check_firmware_worker(folder), Message::FirmwareChecked)
            }

            Message::CheckFirmware => {
                let Some(image_dir) = self.image_dir.clone() else {
                    self.push_log("먼저 image 폴더를 선택해주세요.");
                    return Task::none();
                };

                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                self.busy = true;
                self.rom_firmware_info = None;
                self.rom_firmware_error = None;
                self.rom_mtk_driver_installed = None;
                self.rom_mtk_driver_error = None;
                self.rom_show_routine_select = false;
                self.reset_rom_check_loading_stack();

                self.push_log("펌웨어 정보 및 설치 환경 검사를 시작합니다.");

                Task::perform(check_firmware_worker(image_dir), Message::FirmwareChecked)
            }

            Message::FirmwareChecked(result) => {
                self.busy = false;
                self.reset_rom_check_loading_stack();
                self.reset_old_firmware_consent();
                let pending_country_reset = self.pending_country_reset.take();

                match result {
                    Ok(check) => {
                        self.rom_mtk_driver_installed = check.mtk_driver_installed;
                        self.rom_mtk_driver_error = check.mtk_driver_error;
                        self.vc_runtime_popup_open = !check.vc_runtime_missing.is_empty();
                        self.vc_runtime_missing = check.vc_runtime_missing;
                        self.mtk_driver_popup_closed = false;
                        self.install_error = None;

                        let info = check.firmware;

                        self.push_firmware_result_logs(&info);
                        self.rom_firmware_info = Some(info);
                        self.rom_firmware_error = None;
                        self.rom_show_routine_select = false;

                        if self.rom_mtk_driver_installed == Some(false) {
                            self.start_mtk_driver_package_prepare_if_needed();
                        } else if let Some(country_code) = pending_country_reset
                            && !self.vc_runtime_popup_open
                        {
                            return self.start_country_reset_flow(country_code);
                        }
                    }

                    Err(err) => {
                        self.push_log(format!("오류: {err}"));
                        self.rom_firmware_info = None;
                        self.rom_firmware_error = Some(err);
                    }
                }

                Task::none()
            }

            Message::StartConvertWipe => {
                let Some(image_dir) = self.image_dir.clone() else {
                    self.push_log("먼저 image 폴더를 선택해주세요.");
                    return Task::none();
                };

                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                if self.rom_external_adb_conflict() {
                    return Task::none();
                }

                if self.rom_old_firmware_blocked() {
                    self.push_log(
                        "software fix에서 다운로드받은 최신 버전 펌웨어 파일로 시도해주세요",
                    );
                    return Task::none();
                }

                self.active_nav = NavPage::Log;
                self.running_rom_target = Some(RomSlideTarget::Install);
                self.reset_flow_progress();

                self.active_log_flow = Some(RuntimeFlowKind::PrcRowInstall);

                self.runtime_last_flow = Some(RuntimeFlowKind::PrcRowInstall);

                self.runtime_started_at = Some(Instant::now());

                self.runtime_finished_elapsed = None;

                self.runtime_log_start_index = self.log_lines.len();

                self.runtime_last_outcome = None;
                let routine_version_log = lpm_routine_version_log_text(
                    active_language_option(),
                    self.rom_firmware_info.as_ref(),
                );
                self.push_log(routine_version_log);
                self.push_log("1번 옵션을 시작합니다: PRC/ROW 펌웨어 설치 [데이터 초기화]");

let selected_country_code = self.rom_option_country_code.clone();

let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
self.live_rx = Some(rx);

thread::spawn(move || {
    run_flash_flow(InstallMode::ConvertWipe, image_dir, selected_country_code, tx);
});

                Task::none()
            }

    Message::StartRowUpdateKeepData => {
        let Some(image_dir) = self.image_dir.clone() else {
            self.push_log("먼저 image 폴더를 선택해주세요.");
            return Task::none();
        };

        if self.busy {
            self.push_log("이미 작업이 진행 중입니다.");
            return Task::none();
        }

        if self.rom_external_adb_conflict() {
            return Task::none();
        }

        if self.rom_old_firmware_blocked() {
            self.push_log(
                "software fix에서 다운로드받은 최신 버전 펌웨어 파일로 시도해주세요",
            );
            return Task::none();
        }

        self.active_nav = NavPage::Log;
        self.running_rom_target = Some(RomSlideTarget::Update);
        self.reset_flow_progress();

        self.active_log_flow = Some(RuntimeFlowKind::RowUpdate);

        self.runtime_last_flow = Some(RuntimeFlowKind::RowUpdate);

        self.runtime_started_at = Some(Instant::now());

        self.runtime_finished_elapsed = None;

        self.runtime_log_start_index = self.log_lines.len();

        self.runtime_last_outcome = None;
        let routine_version_log = lpm_routine_version_log_text(
            active_language_option(),
            self.rom_firmware_info.as_ref(),
        );
        self.push_log(routine_version_log);

        let mode = if self.rom_option_data_wipe || self.rom_option_wipe_forced() {
            self.push_log("2번 옵션을 시작합니다: ROW(글로벌) 펌웨어 업데이트 [데이터 초기화]");
            InstallMode::RowUpdateWipe
        } else {
            self.push_log("2번 옵션을 시작합니다: ROW(글로벌) 펌웨어 업데이트 [데이터 유지]");
            InstallMode::RowUpdateKeepData
        };

let selected_country_code = self.rom_option_country_code.clone();

let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
self.live_rx = Some(rx);

thread::spawn(move || {
    run_flash_flow(mode, image_dir, selected_country_code, tx);
});

        Task::none()
    }

Message::StartReinstallWipe => {
    let Some(image_dir) = self.image_dir.clone() else {
        self.push_log("먼저 image 폴더를 선택해주세요.");
        return Task::none();
    };

    if self.busy {
        self.push_log("이미 작업이 진행 중입니다.");
        return Task::none();
    }

    if self.rom_external_adb_conflict() {
        return Task::none();
    }

    if self.rom_old_firmware_blocked() {
        self.push_log(
            "software fix에서 다운로드받은 최신 버전 펌웨어 파일로 시도해주세요",
        );
        return Task::none();
    }

    self.active_nav = NavPage::Log;
    self.running_rom_target = Some(RomSlideTarget::Reinstall);
    self.reset_flow_progress();

    self.active_log_flow = Some(RuntimeFlowKind::DeviceRecovery);

    self.runtime_last_flow = Some(RuntimeFlowKind::DeviceRecovery);

    self.runtime_started_at = Some(Instant::now());

    self.runtime_finished_elapsed = None;

    self.runtime_log_start_index = self.log_lines.len();

    self.runtime_last_outcome = None;
    let routine_version_log = lpm_routine_version_log_text(
        active_language_option(),
        self.rom_firmware_info.as_ref(),
    );
    self.push_log(routine_version_log);
    self.push_log("3번 옵션을 시작합니다: 기기 복구 [데이터 초기화]");

    let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
    self.live_rx = Some(rx);

    thread::spawn(move || {
        run_reinstall_wipe_flow(image_dir, tx);
    });

    Task::none()
}

            Message::InstallMtkDriver => {
                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                self.reset_flow_progress();

                self.push_log("[Driver] MTK 드라이버 설치를 시작합니다.");

                let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
                self.live_rx = Some(rx);

                thread::spawn(move || {
                    run_mtk_driver_install_flow(tx);
                });

                Task::none()
            }

            Message::InstallVcRuntime(arch) => {
                if self.busy {
                    self.push_log("이미 작업이 진행 중입니다.");
                    return Task::none();
                }

                self.reset_flow_progress();

                self.push_log(format!("[Runtime] Microsoft Visual C++ {arch} 런타임 설치를 시작합니다."));

                let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
                self.live_rx = Some(rx);

                thread::spawn(move || {
                    run_vc_runtime_install_flow(arch, tx);
                });

                Task::none()
            }

            Message::CloseVcRuntimePopup => {
                self.vc_runtime_popup_open = false;
                Task::none()
            }

            Message::DrainLiveEvents => {
                let prior_log_count=self.log_lines.len();
                self.log_refresh_suspended = true;
                self.tick_active_spinners();

                let mut events = Vec::new();
                let mut disconnected = false;

                if let Some(rx) = &self.live_rx {
                    loop {
                        match rx.try_recv() {
                            Ok(event) => events.push(event),
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => {
                                disconnected = true;
                                break;
                            }
                        }
                    }
                }

                let mut finished = false;
                let had_worker_events = !events.is_empty();

                for event in events {
                    if self.handle_live_event(event) {
                        finished = true;
                    }
                }

                self.log_refresh_suspended = false;
                self.flush_log_content_if_needed();

                if finished || disconnected {
                    let completed_rom_target = self.running_rom_target.take();
                    let completed_log_flow = self.active_log_flow.take();

                    if should_report_interrupted_flow(
                        disconnected, finished, completed_log_flow.is_some(),
                        self.runtime_last_outcome,
                    ) {
                        self.runtime_last_outcome = Some(false);
                        self.push_log("[Error] 작업이 비정상적으로 종료되었습니다.");
                        self.push_common_failure_guidance();
                    }

                    if let Some(flow) = completed_log_flow
                        && let Err(err) = self.save_completed_flow_log_to_file(flow) {
                            self.push_log(format!("[Log] 작업 로그 자동 저장 실패: {err}"));
                        }

                    self.runtime_finished_elapsed = self.runtime_started_at.map(|at| at.elapsed());
                    self.busy = false;
                    self.live_rx = None;
                    self.progress_line_indices.clear();
                    self.active_spinners.clear();
                    self.spinner_tick = 0;
                    self.last_spft_stage = None;
                    self.reset_rom_check_loading_stack();

                    if completed_rom_target.is_some() {
                        self.rom_show_routine_select = false;
                        self.rom_option_target = None;
                        self.rom_country_popup_open = false;
                        self.rom_country_code_modal_open = false;
                        self.rom_country_code_search.clear();
                        self.reset_rom_routine_slide_state();
                    }
                }

                if matches!(self.active_nav, NavPage::Log | NavPage::Rom)
                    && (had_worker_events
                        || finished || disconnected
                        || self.log_lines.len()!=prior_log_count)
                {
                    return iced::widget::operation::snap_to_end(
                        iced::widget::Id::new("lpmbox-rom-work-history")
                    );
                }
                Task::none()
            }

            Message::ExportLog => {
                match self.export_log_to_file() {
                    Ok(_) => {}
                    Err(err) => self.push_log(format!("[Log] 텍스트 파일 저장 실패: {err}")),
                }

                Task::none()
            }

            Message::ClearLog => {
                self.log_lines.clear();
                self.runtime_log_start_index = 0;
                self.progress_line_indices.clear();
                self.active_spinners.clear();
                self.spinner_tick = 0;
                self.last_spft_stage = None;
                self.refresh_log_content();
                Task::none()
            }
        }
    }

fn view(&self) -> Element<'_, Message> {
    let page_title = if self.active_nav == NavPage::Log
        && self.partition_wizard.as_ref().is_some_and(|w|w.result.is_some()) {
        "작업 내역"
    } else if self.active_nav == NavPage::Driver
        && self.partition_wizard.is_some() {
        self.partition_wizard.as_ref().map(|w|w.name()).unwrap_or("추가 옵션")
    } else if self.active_nav == NavPage::Rom && self.rom_option_target.is_some() {
        "옵션 선택"
    } else if self.active_nav == NavPage::Rom && self.rom_show_routine_select {
        "작업 선택"
    } else if self.active_nav == NavPage::Rom && self.image_dir.is_some() {
        "선택한 image 폴더 정보"
    } else {
        nav_page_title(self.active_nav)
    };

    let page_subtitle = if self.active_nav == NavPage::Log
        && self.partition_wizard.as_ref().is_some_and(|w|w.result.is_some()) {
        "파티션 작업 결과 및 진행도를 확인합니다."
    } else if self.active_nav == NavPage::Log {
        ""
    } else if self.active_nav == NavPage::Driver
        && self.partition_wizard.is_some() {
        if self.partition_wizard.as_ref().is_some_and(|w|w.mode==PartitionMode::Dump) {
            ""
        } else {
            "MediaTek SP Flash Tool V6 · 단계별 파티션 작업"
        }
    } else if self.active_nav == NavPage::Rom && self.rom_option_target.is_some() {
        "ROM 작업을 진행하기 전 세부 옵션을 설정합니다."
    } else if self.active_nav == NavPage::Rom {
        ""
    } else {
        nav_page_subtitle(self.active_nav)
    };

    let rom_panel: Element<'_, Message> = if self.active_nav == NavPage::Rom {
        self.rom_image_folder_select_panel()
    } else {
        iced::widget::Space::new()
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(1.0))
            .into()
    };

    let accent_bar = || container(iced::widget::Space::new().width(Length::Fixed(4.0)).height(Length::Fixed(22.0)))
        .width(Length::Fixed(4.0))
        .height(Length::Fixed(22.0))
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(lpm_shell_palette(theme).accent)),
            border: iced::Border { radius: 2.0.into(), width: 0.0, color: Color::TRANSPARENT },
            ..container::Style::default()
        });

    let ota_header: Element<'_, Message> = row![
        accent_bar(),
        text("OTA(업데이트)").size(17).font(lpm_bold_font()),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center)
    .into();

    let ota_desc: Element<'_, Message> = text("업데이트 기능을 활성화하거나 비활성화합니다.")
        .size(12)
        .width(Length::Fill)
        .wrapping(iced::widget::text::Wrapping::Word)
        .into();

    let advanced_device_ready = !self.busy && self.dashboard_info.connected;
    let ota_enable = shell_action(
        lpm_translate_owned("활성화".to_string()),
        Message::StartOtaEnable,
        advanced_device_ready,
        false,
    );
    let ota_disable = shell_action(
        lpm_translate_owned("비활성화".to_string()),
        Message::StartOtaDisable,
        advanced_device_ready,
        false,
    );
    let ota_buttons: Element<'_, Message> = row![
        container(ota_enable).width(Length::FillPortion(1)),
        container(ota_disable).width(Length::FillPortion(1)),
    ]
    .spacing(10)
    .width(Length::Fill)
    .into();

    let ota_section: Element<'_, Message> = column![ota_header, ota_desc, ota_buttons]
        .spacing(12)
        .width(Length::Fill)
        .into();

    let country_header: Element<'_, Message> = row![
        accent_bar(),
        text("국가 코드 재설정").size(17).font(lpm_bold_font()),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center)
    .into();

    let country_desc: Element<'_, Message> = text("기기에 설정된 국가 코드를 변경합니다.")
        .size(12)
        .width(Length::Fill)
        .wrapping(iced::widget::text::Wrapping::Word)
        .into();

    let country_reset_btn = shell_action(
        lpm_translate_owned("재설정하기".to_string()),
        Message::AdditionalOpenCountryReset,
        advanced_device_ready,
        false,
    );
    let country_reset_button: Element<'_, Message> = container(country_reset_btn)
        .width(Length::Fill)
        .into();

    let country_reset_section: Element<'_, Message> = column![country_header, country_desc, country_reset_button]
        .spacing(12)
        .width(Length::Fill)
        .into();

    let ota_card = container(ota_section).width(Length::FillPortion(1))
        .padding(20).style(shell_panel_style);
    let country_card = container(country_reset_section).width(Length::FillPortion(1))
        .padding(20).style(shell_panel_style);
    let two_columns = lpm_advanced_two_columns(self.window_size.0);
    let device_cards: Element<'_, Message> = if two_columns {
        row![ota_card, country_card].spacing(14).width(Length::Fill).into()
    } else {
        column![ota_card, country_card].spacing(14).width(Length::Fill).into()
    };
    let driver_panel = container(scrollable(container(device_cards)
        .padding(22).width(Length::Fill)))
        .width(Length::Fill).height(Length::Fill);

    let main_body: Element<'_, Message> = match self.active_nav {
        NavPage::Dashboard => self.gbst_dashboard_panel(),
        NavPage::Rom => {
            if (self.busy && self.running_rom_target.is_some())
                || (!self.busy && self.runtime_started_at.is_some()
                    && self.runtime_last_flow.is_some_and(|flow| matches!(
                        flow, RuntimeFlowKind::PrcRowInstall | RuntimeFlowKind::RowUpdate
                            | RuntimeFlowKind::DeviceRecovery | RuntimeFlowKind::CountryReset
                    ))) {
                self.gbst_rom_execution_panel()
            } else if self.rom_show_routine_select
                || lpm_rom_panel_can_center(
                    self.rom_firmware_info.is_some(),
                    self.rom_firmware_error.is_some(),
                    self.window_size.0,
                    self.window_size.1,
                    self.gbst_sidebar_width(),
                )
            {
                container(rom_panel)
                    .width(Length::Fill).height(Length::Fill)
                    .padding(20).into()
            } else {
                container(iced::widget::scrollable(rom_panel)
                    .width(Length::Fill).height(Length::Fill))
                    .width(Length::Fill).height(Length::Fill)
                    .padding(20).into()
            }
        }
        NavPage::Driver => if self.partition_wizard.is_some() {
            self.partition_wizard_panel()
        } else { driver_panel.into() },
        NavPage::Root | NavPage::Unroot => {
            let is_root = self.active_nav == NavPage::Root;
            let title = self.catalog(if is_root { "lpm.nav.root" } else { "lpm.nav.unroot" });
            let body = self.catalog(if is_root { "lpm.root.unavailable" }
                else { "lpm.unroot.unavailable" });
            container(column![
                text(title).size(20).font(lpm_bold_font()),
                shell_muted(body, 14),
                shell_action(self.catalog("lpm.advanced.back"), Message::SelectNav(NavPage::Driver),
                    true, false)
            ].spacing(18).width(Length::Fill).padding(28))
                .width(Length::Fill).height(Length::Fill).padding(20)
                .style(shell_main_style).into()
        }
        NavPage::FirmwareDownload => self.gbst_settings_panel(),
        NavPage::Qna => self.gbst_settings_panel(),
        NavPage::Log => {
            if let Some(w)=self.partition_wizard.as_ref().filter(|w|w.result.is_some()) {
                self.partition_execute_step(w)
            } else if self.runtime_last_flow.is_some_and(|flow| matches!(
                flow,
                RuntimeFlowKind::PrcRowInstall
                    | RuntimeFlowKind::RowUpdate
                    | RuntimeFlowKind::DeviceRecovery
                    | RuntimeFlowKind::CountryReset
            )) && (self.runtime_started_at.is_some())
                && (!self.busy || self.active_log_flow == self.runtime_last_flow)
            {
                self.gbst_rom_execution_panel()
            } else {
                container(self.gbst_log_panel())
                    .width(Length::Fill).height(Length::Fill)
                    .padding(16).into()
            }
        }
        NavPage::Reboot => self.reboot_panel_view(),
        NavPage::Settings => self.gbst_settings_panel(),
        NavPage::About => self.gbst_about_panel(),
    };
    let page_column = if matches!(self.active_nav, NavPage::Dashboard | NavPage::About) {
        column![container(main_body).width(Length::Fill).height(Length::Fill)
            .style(shell_main_style)]
            .height(Length::Fill).spacing(0)
    } else {
        column![
            self.gbst_page_header(page_title,page_subtitle),
            container(main_body).width(Length::Fill)
                .height(Length::Fill).style(shell_main_style)
        ].height(Length::Fill).spacing(0)
    };
    let main = container(page_column).width(Length::Fill).height(Length::Fill);
    let row_area: Element<'_, Message> = row![self.gbst_sidebar(), main]
        .width(Length::Fill).height(Length::Fill).into();
    let frame: Element<'_, Message> = column![row_area,self.gbst_footer()]
        .width(Length::Fill).height(Length::Fill).spacing(0).into();
    let mut layers: Vec<Element<'_, Message>> = vec![frame];
    if self.should_show_dashboard_update_notice() {
        layers.push(self.dashboard_update_notice_view());
    }
    if let Some(body_key) = self.donate_popup.filter(|_| !self.busy) {
        layers.push(self.donate_popup_view(body_key));
    }
    if self.license_dialog_open {
        layers.push(self.gbst_license_popup());
    }
    if self.log_cleanup_confirmation_open {
        layers.push(self.gbst_confirm_cleanup_popup(true));
    }
    if self.cache_cleanup_confirmation_open {
        layers.push(self.gbst_confirm_cleanup_popup(false));
    }
    if self.rom_country_popup_open {
        layers.push(self.rom_country_popup_view());
    }
    if self.vc_runtime_popup_open && !self.busy {
        layers.push(self.vc_runtime_popup_view());
    } else if self.rom_should_show_mtk_driver_popup() {
        layers.push(self.rom_mtk_driver_popup_view());
    }
    if self.cn_rom_popup_open {
        layers.push(self.cn_rom_popup_view());
    }
    if self.startup_disclaimer_open {
        layers.push(self.startup_disclaimer_dialog());
    }
    iced::widget::Stack::with_children(layers)
        .width(Length::Fill).height(Length::Fill).into()
}

fn nav_icon_handle(&self, page: NavPage) -> iced::widget::image::Handle {
    match page {
        NavPage::Dashboard => self.nav_home_handle.clone(),
        NavPage::Rom => self.nav_refresh_handle.clone(),
        NavPage::Driver => self.nav_tab_settings_handle.clone(),
        NavPage::Root => self.nav_root_handle.clone(),
        NavPage::Unroot => self.nav_unroot_handle.clone(),
        NavPage::Reboot => self.nav_refresh_handle.clone(),
        NavPage::FirmwareDownload => self.nav_firmware_download_handle.clone(),
        NavPage::Qna => self.nav_qna_handle.clone(),
        NavPage::Log => self.nav_log_handle.clone(),
        NavPage::Settings => self.nav_settings_handle.clone(),
        NavPage::About => self.nav_about_handle.clone(),
    }
}

fn reboot_panel_view(&self) -> Element<'_, Message> {
    let adb_ready = self.dashboard_info.connected && !self.busy;

    let sys_ready = (self.dashboard_info.connected || self.fastboot_present) && !self.busy;
    let sys = shell_action(
        lpm_translate_owned("시스템으로 재부팅".to_string()),
        Message::RebootToSystem, sys_ready, false);
    let fb = shell_action(
        lpm_translate_owned("Fastboot 모드로 재부팅".to_string()),
        Message::RebootToFastboot, adb_ready, false);
    let fbd = shell_action(
        lpm_translate_owned("Fastbootd 모드로 재부팅".to_string()),
        Message::RebootToFastbootd, adb_ready, false);

    let stack = column![sys, fb, fbd]
        .spacing(14)
        .width(Length::Fixed(420.0))
        .align_x(iced::Alignment::Center);

    container(stack)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(24)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .into()
}

fn reboot_dispatch(&mut self, target_label: &str) {
    let target_key = target_label.to_string();
    self.push_log(format!("[Reboot] {target_key} 모드 재부팅 요청"));
    std::thread::spawn(move || {
        let result = match target_key.as_str() {
            "시스템" => {
                if lpmbox_device::fastboot_has_device() {
                    lpmbox_device::fastboot_reboot()
                        .map_err(|e| format!("fastboot reboot 실패: {e}"))
                } else {
                    lpmbox_device::adb_reboot_checked("")
                        .map_err(|e| format!("adb reboot 실패: {e}"))
                }
            }
            "Fastboot" => lpmbox_device::adb_reboot_checked("bootloader")
                .map_err(|e| format!("adb reboot bootloader 실패: {e}")),
            "Fastbootd" => lpmbox_device::adb_reboot_checked("fastboot")
                .map_err(|e| format!("adb reboot fastboot 실패: {e}")),
            _ => Err(format!("알 수 없는 재부팅 대상: {target_key}")),
        };
        if let Err(err) = result {
            eprintln!("[Reboot] {target_key} → {err}");
        }
    });
}

fn window_is_compact(&self) -> bool {
    self.window_size.0 < 1080.0
}
fn sidebar_anim_target(&self) -> f32 {
    if self.window_is_compact() && self.sidebar_expanded { 1.0 } else { 0.0 }
}

fn rom_image_folder_select_panel(&self) -> Element<'_, Message> {
    let old_firmware = self
        .rom_firmware_info
        .as_ref()
        .filter(|_| self.rom_old_firmware_blocked());

    let content: Element<'_, Message> = if let Some(info) = old_firmware {
        column![self.rom_select_folder_card(), self.rom_old_firmware_panel(info)]
            .spacing(14)
            .width(Length::Fill)
            .align_x(iced::Alignment::Center)
            .into()
    } else if let Some(image_dir) = &self.image_dir {
        self.rom_after_folder_selected_panel(image_dir.display().to_string())
    } else if let Some(error) = &self.rom_firmware_error {
        column![self.rom_select_folder_card(), self.rom_firmware_error_panel(error)]
            .spacing(14)
            .width(Length::Fill)
            .align_x(iced::Alignment::Center)
            .into()
    } else {
        container(self.rom_select_folder_card())
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .into()
    };

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .padding(iced::Padding {
            top: 24.0,
            right: 10.0,
            bottom: 24.0,
            left: 10.0,
        })
        .into()
}

fn rom_select_folder_card(&self) -> Element<'_, Message> {
    let select_card_content = container(
        column![
            iced::widget::image(if self.uses_dark_icon_palette() {
                self.folder_select_icon_dark_handle.clone()
            } else {
                self.folder_select_icon_handle.clone()
            })
                .width(Length::Fixed(90.0))
                .height(Length::Fixed(90.0)),

            text("image 폴더를 선택해주세요.")
                .size(13)
                .font(lpm_font())
                .width(Length::Fixed(280.0))
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(20)
        .width(Length::Shrink)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(320.0))
    .height(Length::Fixed(190.0))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(lpm_nav_rom_select_card_style);

    button(select_card_content)
        .padding(0)
        .on_press(Message::SelectImageFolder)
        .style(lpm_nav_flat_button_style)
        .into()
}

fn rom_after_folder_selected_panel(&self, image_dir_text: String) -> Element<'_, Message> {
let dark_icons = self.uses_dark_icon_palette();
let progress_handles = if dark_icons {
    &self.loading_progress_dark_handles
} else {
    &self.loading_progress_handles
};
let loading_handle = progress_handles
    .get(self.rom_check_loading_frame % progress_handles.len().max(1))
    .cloned()
    .unwrap_or_else(|| {
        if dark_icons {
            dark_outline_png_handle(
                LOADING_PROGRESS_FRAME_01_BYTES,
                LOADING_PROGRESS_SIZE,
                LOADING_PROGRESS_SIZE,
            )
        } else {
            smooth_png_handle(
                LOADING_PROGRESS_FRAME_01_BYTES,
                LOADING_PROGRESS_SIZE,
                LOADING_PROGRESS_SIZE,
            )
        }
    });

let loading_image = iced::widget::image(loading_handle)
    .width(Length::Fixed(LOADING_PROGRESS_SIZE as f32))
    .height(Length::Fixed(LOADING_PROGRESS_SIZE as f32));

    let driver_install_button: Element<'_, Message> =
        if self.rom_mtk_driver_installed == Some(false) {
            button(text("드라이버 설치").size(12))
                .on_press(Message::InstallMtkDriver)
                .into()
        } else {
            iced::widget::Space::new()
                .width(Length::Fixed(0.0))
                .height(Length::Fixed(1.0))
                .into()
        };

    let retry_controls: Element<'_, Message> = if self.busy {
        iced::widget::Space::new()
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(1.0))
            .into()
    } else if self.rom_firmware_error.is_some() {
        row![
            button(text("재선택").size(12))
                .on_press(Message::SelectImageFolder),
            button(text("다시 검사").size(12))
                .on_press(Message::CheckFirmware),
            driver_install_button,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        row![
            button(text("다시 검사").size(12))
                .on_press(Message::CheckFirmware),
            driver_install_button,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    };

    let validation_panel = container(
        column![
            loading_image,

            text("펌웨어 버전, 플랫폼, 모델명, 필수 partition 유효성, MTK 드라이버 및 Microsoft Visual C++ 런타임 설치 유무를 검사합니다.")
                .size(12)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),

            retry_controls,
        ]
        .spacing(12)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .padding(24)
    .style(lpm_nav_rom_step_card_style);

    let mut sections = column![].spacing(10).width(Length::Fill);

    if self.rom_firmware_info.is_none() {
        sections = sections.push(validation_panel);
    }

    if let Some(error) = &self.rom_firmware_error {
        sections = sections.push(self.rom_firmware_error_panel(error));
    }

    if let Some(info) = &self.rom_firmware_info {
        if self.rom_show_routine_select {
            if self.rom_option_target.is_some() {
                sections = sections.push(self.rom_options_panel(info));
            } else {
                sections = sections.push(self.rom_routine_select_panel(info));
            }
        } else {
            sections = sections.push(self.rom_image_info_dashboard_panel(info, image_dir_text));
        }
    }

    let routine_select_page = self.rom_firmware_info.is_some()
        && self.rom_show_routine_select
        && self.rom_option_target.is_none();

    let section_panel = container(sections)
        .width(Length::Fill).max_width(700.0)
        .height(if routine_select_page { Length::Fill } else { Length::Shrink })
        .padding(if self.rom_option_target.is_some() || routine_select_page {
            0
        } else {
            14
        });

    if self.rom_option_target.is_some() || routine_select_page {
        section_panel.into()
    } else {
        section_panel.style(lpm_nav_rom_step_panel_style).into()
    }
}

fn rom_image_info_dashboard_panel(
    &self,
    info: &FirmwareInfo,
    _image_dir_text: String,
) -> Element<'static, Message> {
    let validation_state = self.lpm_rom_folder_validation_state(info);
    let can_go_next = LpmRomFolderValidationState {
        mtk_driver_missing: false,
        vc_runtime_missing: false,
        ..validation_state
    }
    .can_continue();

    let folder_problem = validation_state.image_model_bad || validation_state.blocked_firmware;
    let connected_problem = validation_state.connected_device_unknown
        || validation_state.connected_device_bad
        || validation_state.connected_device_image_mismatch;
    let battery_problem = validation_state.battery_low;

    let folder_version = info
        .version
        .clone()
        .unwrap_or_else(|| "알 수 없음".to_string());

    let folder_type = region_label(info.region).to_string();

    let connected_model = lpm_clean_display_value(&self.dashboard_info.product_device);
    let connected_country = lpm_clean_display_value(&self.dashboard_info.country_code);

    let battery_text = self
        .dashboard_info
        .battery_level
        .map(|value| format!("{value}%"))
        .unwrap_or_else(|| "알 수 없음".to_string());

    let uptime_text = lpm_clean_display_value(&self.dashboard_info.uptime_display);

    let dark_icons = self.uses_dark_icon_palette();
    let tablet_handle = match (dark_icons, connected_problem) {
        (true, true) => self.tablet_x_icon_dark_handle.clone(),
        (true, false) => self.tablet_check_icon_dark_handle.clone(),
        (false, true) => self.tablet_x_icon_handle.clone(),
        (false, false) => self.tablet_check_icon_handle.clone(),
    };
    let folder_handle = if dark_icons {
        self.folder_check_icon_dark_handle.clone()
    } else {
        self.folder_check_icon_handle.clone()
    };

    let folder_icon_widget: Element<'static, Message> = if validation_state.image_model_bad {
        container(
            column![
                text("올바른 image 폴더를\n선택해주세요.")
                    .size(10)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
                iced::widget::image(folder_handle.clone())
                    .width(Length::Fixed(80.0))
                    .height(Length::Fixed(80.0)),
            ]
            .spacing(6)
            .align_x(iced::Alignment::Center),
        )
        .width(Length::Fixed(118.0))
        .height(Length::Fixed(124.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .into()
    } else {
        container(
            iced::widget::image(folder_handle.clone())
                .width(Length::Fixed(105.0))
                .height(Length::Fixed(105.0)),
        )
        .width(Length::Fixed(118.0))
        .height(Length::Fixed(124.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .into()
    };

    let folder_icon_line = row![
        folder_icon_widget,
        container(iced::widget::Space::new())
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(130.0))
            .style(lpm_nav_divider_style),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    let left_text_column = column![
        self.rom_folder_info_item("모델명", info.model.clone()),
        self.rom_folder_info_item("펌웨어 버전", folder_version),
        self.rom_folder_info_item("펌웨어 유형", folder_type),
    ]
    .spacing(12)
    .width(Length::Fixed(150.0));

    let left_card_inner = container(
        row![folder_icon_line, left_text_column]
            .spacing(16)
            .align_y(iced::Alignment::Center)
            .width(Length::Shrink),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let left_card = container(left_card_inner)
        .width(Length::Fixed(ROM_FOLDER_LEFT_CARD_WIDTH))
        .height(Length::Fixed(262.0))
        .padding(14)
        .style(move |theme: &Theme| lpm_nav_rom_status_card_style(theme, folder_problem));

    let tablet_icon_line = row![
        container(
            iced::widget::image(tablet_handle)
                .width(Length::Fixed(68.0))
                .height(Length::Fixed(68.0)),
        )
        .width(Length::Fixed(86.0))
        .height(Length::Fixed(78.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center),
        container(iced::widget::Space::new())
            .width(Length::Fixed(1.2))
            .height(Length::Fixed(73.0))
            .style(lpm_nav_divider_style),
    ]
    .spacing(0)
    .align_y(iced::Alignment::Center);

    let tablet_text_column = column![
        self.rom_info_item("연결한 기기", connected_model),
        self.rom_info_item("국가 코드", connected_country),
    ]
    .spacing(10)
    .width(Length::Fixed(128.0));

    let right_top_inner = container(
        row![tablet_icon_line, tablet_text_column]
            .spacing(7)
            .align_y(iced::Alignment::Center)
            .width(Length::Shrink),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let right_top = container(right_top_inner)
        .width(Length::Fixed(275.0))
        .height(Length::Fixed(126.0))
        .padding(10)
        .style(move |theme: &Theme| lpm_nav_rom_status_card_style(theme, connected_problem));

    let battery_icon_line = row![
        container(
            iced::widget::image(self.battery_progress_handle.clone())
                .width(Length::Fixed(68.0))
                .height(Length::Fixed(68.0)),
        )
        .width(Length::Fixed(86.0))
        .height(Length::Fixed(78.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center),
        container(iced::widget::Space::new())
            .width(Length::Fixed(1.2))
            .height(Length::Fixed(73.0))
            .style(lpm_nav_divider_style),
    ]
    .spacing(0)
    .align_y(iced::Alignment::Center);

    let battery_text_column = column![
        self.rom_info_item("배터리 잔량", battery_text),
        self.rom_info_item("가동 시간", uptime_text),
    ]
    .spacing(10)
    .width(Length::Fixed(128.0));

    let right_bottom_inner = container(
        row![battery_icon_line, battery_text_column]
            .spacing(7)
            .align_y(iced::Alignment::Center)
            .width(Length::Shrink),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let right_bottom = container(right_bottom_inner)
        .width(Length::Fixed(275.0))
        .height(Length::Fixed(126.0))
        .padding(10)
        .style(move |theme: &Theme| lpm_nav_rom_status_card_style(theme, battery_problem));

    let right_column = column![right_top, right_bottom]
        .spacing(10)
        .width(Length::Fixed(275.0));

    let info_area: Element<'static, Message> =
        if !lpm_firmware_summary_two_columns(self.window_size.0, self.gbst_sidebar_width()) {
            column![left_card, right_column]
                .spacing(12)
                .width(Length::Fill)
                .align_x(iced::Alignment::Center)
                .into()
        } else {
            row![left_card, right_column]
                .spacing(12)
                .width(Length::Shrink)
                .align_y(iced::Alignment::Center)
                .into()
        };

    let reselect_label = lpm_translate_owned("폴더 재선택".to_string());
    let next_step_label = lpm_translate_owned("다음 단계로 이동".to_string());
    let bottom_button_width = lpm_equal_button_width(&[reselect_label.as_str(), next_step_label.as_str()], 96.0, 190.0);

    let reselect_button = button(
        container(text(reselect_label).size(ROM_BOTTOM_BUTTON_FONT)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center),
    )
    .width(Length::Fixed(bottom_button_width))
    .height(Length::Fixed(48.0))
    .padding(0.0)
    .on_press(Message::SelectImageFolder);

    let next_step_button: Element<'static, Message> = if can_go_next {
        button(
            container(text(next_step_label).size(ROM_BOTTOM_BUTTON_FONT)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
        )
        .width(Length::Fixed(bottom_button_width))
        .height(Length::Fixed(48.0))
        .padding(0.0)
        .on_press(if validation_state.can_continue() {
            Message::RomProceedToRoutine
        } else {
            Message::CheckFirmware
        })
        .into()
    } else {
        button(
            container(text(next_step_label).size(ROM_BOTTOM_BUTTON_FONT)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
        )
        .width(Length::Fixed(bottom_button_width))
        .height(Length::Fixed(48.0))
        .padding(0.0)
        .style(lpm_nav_disabled_next_button_style)
        .into()
    };

    let bottom_buttons = row![
        reselect_button,
        next_step_button,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    let bottom_bar = container(bottom_buttons)
        .width(Length::Fill)
        .padding([4.0, 0.0])
        .align_x(iced::alignment::Horizontal::Center);

    let validation_log_text = self.lpm_rom_folder_validation_log_text(info);
    let validation_font_size = match active_language_option() {
        LanguageOption::Korean => 11.5,
        LanguageOption::Arabic => 10.0,
        _ => 10.5,
    };
    let validation_alignment = if active_language_option() == LanguageOption::Arabic {
        iced::alignment::Horizontal::Right
    } else {
        iced::alignment::Horizontal::Left
    };
    let mut validation_rows = column![].spacing(2).width(Length::Fill);

    for line in validation_log_text.lines().filter(|line| !line.trim().is_empty()) {
        validation_rows = validation_rows.push(
            text(line.to_string())
                .size(validation_font_size)
                .width(Length::Fill)
                .align_x(validation_alignment)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        );
    }

    let validation_log = container(validation_rows)
        .width(Length::Fill).max_width(560.0)
        .padding([8.0, 12.0])
        .style(lpm_nav_rom_validation_log_style);

    container(
        column![
            container(info_area)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
            container(bottom_bar)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
            container(validation_log)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
        ]
        .spacing(12)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(0)
    .into()
}

fn rom_folder_info_item(&self, title: &'static str, value: String) -> Element<'static, Message> {
    let value_text = if value.trim().is_empty() {
        lpm_translate_owned("알 수 없음".to_string())
    } else {
        lpm_translate_owned(compact_text(value.trim(), ROM_FOLDER_INFO_VALUE_MAX_CHARS))
    };
    let title_text = lpm_translate_owned(title.to_string());

    container(
        column![
            text(title_text)
                .size(ROM_FOLDER_INFO_TITLE_FONT)
                .font(lpm_bold_font())
                .wrapping(iced::widget::text::Wrapping::Word),
            text(value_text)
                .size(ROM_FOLDER_INFO_VALUE_FONT)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(2),
    )
    .width(Length::Fill)
    .into()
}

fn rom_info_item(&self, title: &'static str, value: String) -> Element<'static, Message> {
    let value_text = if value.trim().is_empty() {
        lpm_translate_owned("알 수 없음".to_string())
    } else {
        lpm_translate_owned(compact_text(value.trim(), ROM_RIGHT_INFO_VALUE_MAX_CHARS))
    };
    let title_text = if active_language_option() == LanguageOption::Russian && title == "연결한 기기" {
        "Подключённое\nустройство".to_string()
    } else {
        lpm_translate_owned(title.to_string())
    };
    let title_size = if active_language_option() == LanguageOption::Russian {
        11
    } else {
        ROM_RIGHT_INFO_TITLE_FONT
    };

    container(
        column![
            text(title_text)
                .size(title_size)
                .font(lpm_bold_font())
                .wrapping(iced::widget::text::Wrapping::Word),
            text(value_text)
                .size(ROM_RIGHT_INFO_VALUE_FONT)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(2),
    )
    .width(Length::Fill)
    .into()
}

fn lpm_rom_folder_validation_state(
    &self,
    info: &FirmwareInfo,
) -> LpmRomFolderValidationState {
    let image_model_bad = !is_supported_lpmbox_model(&info.model);

    let connected_device = self.dashboard_info.product_device.trim();
    let connected_device_unknown = lpm_is_unknown_text(connected_device);

    let connected_device_bad =
        !connected_device_unknown && !is_supported_lpmbox_model(connected_device);

    let image_model = normalize_lenovo_model_for_compare(&info.model);
    let connected_model = normalize_lenovo_model_for_compare(connected_device);
    let connected_device_image_mismatch = !connected_device_unknown
        && !connected_device_bad
        && !image_model_bad
        && !is_same_or_convertible_lpmbox_model_pair(&connected_model, &image_model);

let battery_low = self
    .dashboard_info
    .battery_level
    .map(|level| level <= LPMBOX_MIN_BATTERY_LEVEL)
    .unwrap_or(false);

let blocked_firmware = info.blocked_firmware_check.blocked;
let mtk_driver_missing = self.rom_mtk_driver_installed == Some(false);

LpmRomFolderValidationState {
    image_model_bad,
    connected_device_unknown,
    connected_device_bad,
    connected_device_image_mismatch,
    battery_low,
    blocked_firmware,
    mtk_driver_missing,
    vc_runtime_missing: !self.vc_runtime_missing.is_empty(),
}
}

fn lpm_rom_folder_validation_issue_lines(
    &self,
    info: &FirmwareInfo,
) -> Vec<String> {
    let state = self.lpm_rom_folder_validation_state(info);
    let lang = active_language_option();
    let mut lines = Vec::new();

    if state.image_model_bad {
        lines.push(match lang {
            LanguageOption::Korean => "LPMBOX에서 지원하지 않는 image 폴더입니다.",
            LanguageOption::English => "This image folder is not supported by LPMBox.",
            LanguageOption::Russian => "Эта папка image не поддерживается LPMBox.",
            LanguageOption::Japanese => "このimageフォルダーはLPMBoxでサポートされていません。",
            LanguageOption::TraditionalChinese => "此 image 資料夾不受 LPMBox 支援。",
            LanguageOption::Vietnamese => "Thư mục image này không được LPMBox hỗ trợ.",
            LanguageOption::Greek => "Αυτός ο φάκελος image δεν υποστηρίζεται από το LPMBox.",
            LanguageOption::Hindi => "यह image फ़ोल्डर LPMBox द्वारा समर्थित नहीं है।",
            LanguageOption::Georgian => "ეს image საქაღალდე LPMBox-ის მიერ მხარდაჭერილი არ არის.",
            LanguageOption::Dutch => "Deze image-map wordt niet ondersteund door LPMBox.",
            LanguageOption::Arabic => "مجلد image هذا غير مدعوم في LPMBox.",
            LanguageOption::Spanish => "Esta carpeta image no es compatible con LPMBox.",
        }.to_string());
    }

    if state.blocked_firmware {
        lines.push(match lang {
            LanguageOption::Korean => "선택한 image 폴더의 펌웨어 버전에 심각한 버그가 있습니다.",
            LanguageOption::English => "The firmware version in the selected image folder has a serious bug.",
            LanguageOption::Russian => "Версия прошивки в выбранной папке image содержит серьёзную ошибку.",
            LanguageOption::Japanese => "選択したimageフォルダーのファームウェアバージョンには重大な不具合があります。",
            LanguageOption::TraditionalChinese => "已選擇的 image 資料夾中的韌體版本存在嚴重錯誤。",
            LanguageOption::Vietnamese => "Phiên bản firmware trong thư mục image đã chọn có lỗi nghiêm trọng.",
            LanguageOption::Greek => "Η έκδοση firmware στον επιλεγμένο φάκελο image έχει σοβαρό σφάλμα.",
            LanguageOption::Hindi => "चयनित image फ़ोल्डर के फ़र्मवेयर संस्करण में गंभीर त्रुटि है।",
            LanguageOption::Georgian => "არჩეული image საქაღალდის firmware-ის ვერსიას სერიოზული ხარვეზი აქვს.",
            LanguageOption::Dutch => "De firmwareversie in de geselecteerde image-map bevat een ernstige fout.",
            LanguageOption::Arabic => "يحتوي إصدار البرنامج الثابت في مجلد image المحدد على خلل خطير.",
            LanguageOption::Spanish => "La versión de firmware de la carpeta image seleccionada tiene un error grave.",
        }.to_string());
    }

    if state.connected_device_unknown {
        lines.push(match lang {
            LanguageOption::Korean => "기기가 연결되어 있지 않거나 ADB가 감지되지 않습니다.\n1) 케이블을 PC 후면 USB 포트에 꽂아주세요. 노트북은 상관없습니다.\n2) 올바른 데이터 케이블을 사용해주세요. Q&A를 참고하세요.",
            LanguageOption::English => "The device is not connected or ADB was not detected.\n1) Connect the cable to a rear USB port on the PC. This is not required for laptops.\n2) Use a proper data cable. See the Q&A.",
            LanguageOption::Russian => "Устройство не подключено, или ADB не обнаружен.\n1) Подключите кабель к USB-порту на задней панели ПК. На ноутбуке подойдёт любой порт.\n2) Используйте кабель, который поддерживает передачу данных. Подробнее — в Q&A.",
            LanguageOption::Japanese => "端末が接続されていないか、ADBが検出されません。\n1) USBケーブルをPC背面のUSBポートに接続してください。ノートPCの場合はどのポートでもかまいません。\n2) データ転送に対応したUSBケーブルを使用してください。詳しくはQ&Aをご覧ください。",
            LanguageOption::TraditionalChinese => "裝置未連接，或未偵測到 ADB。\n1) 請將 USB 線插入桌機後方的 USB 連接埠。筆電可使用任一連接埠。\n2) 請使用支援資料傳輸的 USB 線。詳情請參閱 Q&A。",
            LanguageOption::Vietnamese => "Thiết bị chưa được kết nối hoặc không phát hiện được ADB.\n1) Hãy cắm cáp vào cổng USB phía sau PC. Không cần thực hiện với laptop.\n2) Hãy dùng cáp dữ liệu phù hợp. Xem Q&A.",
            LanguageOption::Greek => "Η συσκευή δεν είναι συνδεδεμένη ή δεν εντοπίστηκε ADB.\n1) Συνδέστε το καλώδιο σε πίσω θύρα USB του υπολογιστή. Δεν απαιτείται για laptop.\n2) Χρησιμοποιήστε κατάλληλο καλώδιο δεδομένων. Δείτε το Q&A.",
            LanguageOption::Hindi => "डिवाइस कनेक्ट नहीं है या ADB नहीं मिला।\n1) केबल को PC के पीछे वाले USB पोर्ट में लगाएँ। लैपटॉप के लिए यह ज़रूरी नहीं है।\n2) सही डेटा केबल का उपयोग करें। Q&A देखें।",
            LanguageOption::Georgian => "მოწყობილობა დაკავშირებული არ არის ან ADB ვერ აღმოჩნდა.\n1) კაბელი შეაერთეთ PC-ის უკანა USB პორტში. ლეპტოპისთვის ეს საჭირო არ არის.\n2) გამოიყენეთ კაბელი, რომელიც მონაცემთა გადაცემას უჭერს მხარს. იხილეთ Q&A.",
            LanguageOption::Dutch => "Het apparaat is niet aangesloten of ADB is niet gedetecteerd.\n1) Sluit de kabel aan op een USB-poort aan de achterkant van de pc. Dit is niet nodig bij laptops.\n2) Gebruik een geschikte datakabel. Zie de Q&A.",
            LanguageOption::Arabic => "الجهاز غير متصل أو لم يتم اكتشاف ADB.\n1) وصّل الكابل بمنفذ USB خلفي في الكمبيوتر. في الكمبيوتر المحمول يمكنك استخدام أي منفذ.\n2) استخدم كابل بيانات مناسبًا. راجع Q&A.",
            LanguageOption::Spanish => "El dispositivo no está conectado o no se detectó ADB.\n1) Conecte el cable a un puerto USB trasero del PC. No es necesario en portátiles.\n2) Use un cable de datos adecuado. Consulte la sección Q&A.",
        }.to_string());
    } else if state.connected_device_bad {
        let device = lpm_clean_display_value(&self.dashboard_info.product_device);

        lines.push(match lang {
            LanguageOption::Korean => format!("연결한 기기({device})에서는 LPMBox를 사용할 수 없습니다."),
            LanguageOption::English => format!("The connected device ({device}) cannot be used with LPMBox."),
            LanguageOption::Russian => format!("Подключённое устройство ({device}) нельзя использовать с LPMBox."),
            LanguageOption::Japanese => format!("接続した端末（{device}）ではLPMBoxを使用できません。"),
            LanguageOption::TraditionalChinese => format!("已連接裝置（{device}）無法使用 LPMBox。"),
            LanguageOption::Vietnamese => format!("Không thể dùng LPMBox với thiết bị đang kết nối ({device})."),
            LanguageOption::Greek => format!("Η συνδεδεμένη συσκευή ({device}) δεν μπορεί να χρησιμοποιηθεί με το LPMBox."),
            LanguageOption::Hindi => format!("कनेक्ट किए गए डिवाइस ({device}) पर LPMBox का उपयोग नहीं किया जा सकता।"),
            LanguageOption::Georgian => format!("დაკავშირებულ მოწყობილობაზე ({device}) LPMBox-ის გამოყენება შეუძლებელია."),
            LanguageOption::Dutch => format!("Het aangesloten apparaat ({device}) kan niet met LPMBox worden gebruikt."),
            LanguageOption::Arabic => format!("لا يمكن استخدام LPMBox مع الجهاز المتصل ({device})."),
            LanguageOption::Spanish => format!("El dispositivo conectado ({device}) no se puede usar con LPMBox."),
        });
    } else if state.connected_device_image_mismatch {
        let device = lpm_clean_display_value(&self.dashboard_info.product_device);
        let image = lpm_clean_display_value(&info.model);

        lines.push(match lang {
            LanguageOption::Korean => format!("연결한 기기({device})와 선택한 image 폴더({image})가 호환되지 않습니다."),
            LanguageOption::English => format!("The connected device ({device}) is not compatible with the selected image folder ({image})."),
            LanguageOption::Russian => format!("Подключённое устройство ({device}) несовместимо с выбранной папкой image ({image})."),
            LanguageOption::Japanese => format!("接続した端末（{device}）と選択したimageフォルダー（{image}）には互換性がありません。"),
            LanguageOption::TraditionalChinese => format!("已連接裝置（{device}）與已選擇的 image 資料夾（{image}）不相容。"),
            LanguageOption::Vietnamese => format!("Thiết bị đã kết nối ({device}) không tương thích với thư mục image đã chọn ({image})."),
            LanguageOption::Greek => format!("Η συνδεδεμένη συσκευή ({device}) δεν είναι συμβατή με τον επιλεγμένο φάκελο image ({image})."),
            LanguageOption::Hindi => format!("कनेक्ट किया गया डिवाइस ({device}) चयनित image फ़ोल्डर ({image}) के साथ संगत नहीं है।"),
            LanguageOption::Georgian => format!("დაკავშირებული მოწყობილობა ({device}) არჩეულ image საქაღალდესთან ({image}) თავსებადი არ არის."),
            LanguageOption::Dutch => format!("Het aangesloten apparaat ({device}) is niet compatibel met de geselecteerde image-map ({image})."),
            LanguageOption::Arabic => format!("الجهاز المتصل ({device}) غير متوافق مع مجلد image المحدد ({image})."),
            LanguageOption::Spanish => format!("El dispositivo conectado ({device}) no es compatible con la carpeta image seleccionada ({image})."),
        });
    }

    if state.battery_low {
        lines.push(match lang {
            LanguageOption::Korean => "기기의 배터리가 부족합니다.",
            LanguageOption::English => "The device battery level is too low.",
            LanguageOption::Russian => "Уровень заряда устройства слишком низкий.",
            LanguageOption::Japanese => "端末のバッテリー残量が不足しています。",
            LanguageOption::TraditionalChinese => "裝置電量不足。",
            LanguageOption::Vietnamese => "Mức pin của thiết bị quá thấp.",
            LanguageOption::Greek => "Η στάθμη μπαταρίας της συσκευής είναι πολύ χαμηλή.",
            LanguageOption::Hindi => "डिवाइस की बैटरी बहुत कम है।",
            LanguageOption::Georgian => "მოწყობილობის ბატარეის დონე ძალიან დაბალია.",
            LanguageOption::Dutch => "Het batterijniveau van het apparaat is te laag.",
            LanguageOption::Arabic => "مستوى بطارية الجهاز منخفض جدًا.",
            LanguageOption::Spanish => "El nivel de batería del dispositivo es demasiado bajo.",
        }.to_string());
    }

    if state.vc_runtime_missing {
        lines.push(match lang {
            LanguageOption::Korean => "Microsoft Visual C++ {arch} 런타임 설치가 필요합니다.",
            LanguageOption::English => "Microsoft Visual C++ {arch} Runtime installation is required.",
            LanguageOption::Russian => "Требуется установка среды выполнения Microsoft Visual C++ {arch}.",
            LanguageOption::Japanese => "Microsoft Visual C++ {arch} ランタイムのインストールが必要です。",
            LanguageOption::TraditionalChinese => "需要安裝 Microsoft Visual C++ {arch} 執行階段。",
            LanguageOption::Vietnamese => "Cần cài đặt Microsoft Visual C++ Runtime {arch}.",
            LanguageOption::Greek => "Απαιτείται εγκατάσταση του Microsoft Visual C++ Runtime {arch}.",
            LanguageOption::Hindi => "Microsoft Visual C++ {arch} Runtime इंस्टॉल करना आवश्यक है।",
            LanguageOption::Georgian => "საჭიროა Microsoft Visual C++ {arch} Runtime-ის დაყენება.",
            LanguageOption::Dutch => "Installatie van Microsoft Visual C++ Runtime {arch} is vereist.",
            LanguageOption::Arabic => "يلزم تثبيت Microsoft Visual C++ {arch} Runtime.",
            LanguageOption::Spanish => "Se requiere instalar Microsoft Visual C++ Runtime {arch}.",
        }.replace("{arch}", &self.vc_runtime_missing.join(" / ")));
    }

    if state.mtk_driver_missing {
        lines.push(match lang {
            LanguageOption::Korean => "MTK 드라이버 설치가 필요합니다.",
            LanguageOption::English => "MTK driver installation is required.",
            LanguageOption::Russian => "Требуется установка драйвера MTK.",
            LanguageOption::Japanese => "MTKドライバーのインストールが必要です。",
            LanguageOption::TraditionalChinese => "需要安裝 MTK 驅動程式。",
            LanguageOption::Vietnamese => "Cần cài đặt driver MTK.",
            LanguageOption::Greek => "Απαιτείται εγκατάσταση του προγράμματος οδήγησης MTK.",
            LanguageOption::Hindi => "MTK ड्राइवर इंस्टॉलेशन आवश्यक है।",
            LanguageOption::Georgian => "საჭიროა MTK დრაივერის დაყენება.",
            LanguageOption::Dutch => "Installatie van het MTK-stuurprogramma is vereist.",
            LanguageOption::Arabic => "يلزم تثبيت تعريف MTK.",
            LanguageOption::Spanish => "Se requiere instalar el controlador MTK.",
        }.to_string());
    }

    if state.vc_runtime_missing || state.mtk_driver_missing {
        lines.extend(self.install_error.clone().map(lpm_translate_owned));
    }

    lines
}

fn lpm_rom_folder_validation_action_text(
    &self,
    state: LpmRomFolderValidationState,
) -> String {
    let lang = active_language_option();
    let mut actions = Vec::new();

    if state.image_model_bad {
        actions.push(match lang {
            LanguageOption::Korean => "올바른 image 폴더를 다시 선택",
            LanguageOption::English => "reselect the correct image folder",
            LanguageOption::Russian => "заново выберите правильную папку image",
            LanguageOption::Japanese => "正しいimageフォルダーを再選択",
            LanguageOption::TraditionalChinese => "重新選擇正確的 image 資料夾",
            LanguageOption::Vietnamese => "chọn lại đúng thư mục image",
            LanguageOption::Greek => "επιλέξτε ξανά τον σωστό φάκελο image",
            LanguageOption::Hindi => "सही image फ़ोल्डर फिर से चुनें",
            LanguageOption::Georgian => "ხელახლა აირჩიეთ სწორი image საქაღალდე",
            LanguageOption::Dutch => "selecteer de juiste image-map opnieuw",
            LanguageOption::Arabic => "إعادة اختيار مجلد image الصحيح",
            LanguageOption::Spanish => "vuelva a seleccionar la carpeta image correcta",
        });
    }

    if state.blocked_firmware {
        actions.push(match lang {
            LanguageOption::Korean => "다른 버전 파일로 다시 시도",
            LanguageOption::English => "try again with a different version file",
            LanguageOption::Russian => "повторите попытку с файлом другой версии",
            LanguageOption::Japanese => "別バージョンのファイルで再試行",
            LanguageOption::TraditionalChinese => "使用其他版本檔案重試",
            LanguageOption::Vietnamese => "thử lại bằng tệp phiên bản khác",
            LanguageOption::Greek => "δοκιμάστε ξανά με αρχείο άλλης έκδοσης",
            LanguageOption::Hindi => "किसी दूसरे संस्करण की फ़ाइल से फिर प्रयास करें",
            LanguageOption::Georgian => "სხვა ვერსიის ფაილით სცადეთ თავიდან",
            LanguageOption::Dutch => "probeer het opnieuw met een bestand van een andere versie",
            LanguageOption::Arabic => "المحاولة مرة أخرى باستخدام ملف إصدار آخر",
            LanguageOption::Spanish => "inténtelo de nuevo con un archivo de otra versión",
        });
    }

    if state.connected_device_unknown {
        actions.push(match lang {
            LanguageOption::Korean => "기기를 연결",
            LanguageOption::English => "connect the device",
            LanguageOption::Russian => "подключите устройство",
            LanguageOption::Japanese => "端末を接続",
            LanguageOption::TraditionalChinese => "連接裝置",
            LanguageOption::Vietnamese => "kết nối thiết bị",
            LanguageOption::Greek => "συνδέστε τη συσκευή",
            LanguageOption::Hindi => "डिवाइस कनेक्ट करें",
            LanguageOption::Georgian => "დააკავშირეთ მოწყობილობა",
            LanguageOption::Dutch => "sluit het apparaat aan",
            LanguageOption::Arabic => "توصيل الجهاز",
            LanguageOption::Spanish => "conecte el dispositivo",
        });
    } else if state.connected_device_bad {
        actions.push(match lang {
            LanguageOption::Korean => "지원되는 기기를 연결",
            LanguageOption::English => "connect a supported device",
            LanguageOption::Russian => "подключите поддерживаемое устройство",
            LanguageOption::Japanese => "対応端末を接続",
            LanguageOption::TraditionalChinese => "連接受支援的裝置",
            LanguageOption::Vietnamese => "kết nối thiết bị được hỗ trợ",
            LanguageOption::Greek => "συνδέστε υποστηριζόμενη συσκευή",
            LanguageOption::Hindi => "समर्थित डिवाइस कनेक्ट करें",
            LanguageOption::Georgian => "დააკავშირეთ მხარდაჭერილი მოწყობილობა",
            LanguageOption::Dutch => "sluit een ondersteund apparaat aan",
            LanguageOption::Arabic => "توصيل جهاز مدعوم",
            LanguageOption::Spanish => "conecte un dispositivo compatible",
        });
    } else if state.connected_device_image_mismatch {
        actions.push(match lang {
            LanguageOption::Korean => "기기에 맞는 image 폴더를 선택",
            LanguageOption::English => "select an image folder that matches the device",
            LanguageOption::Russian => "выберите папку image, подходящую для устройства",
            LanguageOption::Japanese => "端末に合うimageフォルダーを選択",
            LanguageOption::TraditionalChinese => "選擇符合裝置的 image 資料夾",
            LanguageOption::Vietnamese => "chọn thư mục image phù hợp với thiết bị",
            LanguageOption::Greek => "επιλέξτε φάκελο image που ταιριάζει στη συσκευή",
            LanguageOption::Hindi => "डिवाइस से मेल खाने वाला image फ़ोल्डर चुनें",
            LanguageOption::Georgian => "აირჩიეთ მოწყობილობის შესაბამისი image საქაღალდე",
            LanguageOption::Dutch => "selecteer een image-map die bij het apparaat past",
            LanguageOption::Arabic => "اختيار مجلد image المتوافق مع الجهاز",
            LanguageOption::Spanish => "seleccione una carpeta image compatible con el dispositivo",
        });
    }

    if state.battery_low {
        actions.push(match lang {
            LanguageOption::Korean => "25% 이상 충전 후 다시 시도",
            LanguageOption::English => "charge to at least 25% and try again",
            LanguageOption::Russian => "зарядите минимум до 25% и повторите попытку",
            LanguageOption::Japanese => "25%以上充電してから再試行",
            LanguageOption::TraditionalChinese => "充電至 25% 以上後重試",
            LanguageOption::Vietnamese => "sạc lên ít nhất 25% rồi thử lại",
            LanguageOption::Greek => "φορτίστε τουλάχιστον στο 25% και δοκιμάστε ξανά",
            LanguageOption::Hindi => "कम से कम 25% चार्ज करके फिर प्रयास करें",
            LanguageOption::Georgian => "დატენეთ მინიმუმ 25%-მდე და სცადეთ თავიდან",
            LanguageOption::Dutch => "laad het apparaat op tot minstens 25% en probeer het opnieuw",
            LanguageOption::Arabic => "الشحن إلى 25% على الأقل ثم المحاولة مرة أخرى",
            LanguageOption::Spanish => "cargue al menos al 25% e inténtelo de nuevo",
        });
    }

    if state.vc_runtime_missing {
        actions.push(match lang {
            LanguageOption::Korean => "Microsoft Visual C++ 런타임을 설치",
            LanguageOption::English => "install the Microsoft Visual C++ Runtime",
            LanguageOption::Russian => "установите среду выполнения Microsoft Visual C++",
            LanguageOption::Japanese => "Microsoft Visual C++ ランタイムをインストール",
            LanguageOption::TraditionalChinese => "安裝 Microsoft Visual C++ 執行階段",
            LanguageOption::Vietnamese => "cài đặt Microsoft Visual C++ Runtime",
            LanguageOption::Greek => "εγκαταστήστε το Microsoft Visual C++ Runtime",
            LanguageOption::Hindi => "Microsoft Visual C++ Runtime इंस्टॉल करें",
            LanguageOption::Georgian => "დააყენეთ Microsoft Visual C++ Runtime",
            LanguageOption::Dutch => "installeer Microsoft Visual C++ Runtime",
            LanguageOption::Arabic => "تثبيت Microsoft Visual C++ Runtime",
            LanguageOption::Spanish => "instale Microsoft Visual C++ Runtime",
        });
    }

    if state.mtk_driver_missing {
        actions.push(match lang {
            LanguageOption::Korean => "MTK 드라이버를 설치",
            LanguageOption::English => "install the MTK driver",
            LanguageOption::Russian => "установите драйвер MTK",
            LanguageOption::Japanese => "MTKドライバーをインストール",
            LanguageOption::TraditionalChinese => "安裝 MTK 驅動程式",
            LanguageOption::Vietnamese => "cài đặt driver MTK",
            LanguageOption::Greek => "εγκαταστήστε το πρόγραμμα οδήγησης MTK",
            LanguageOption::Hindi => "MTK ड्राइवर इंस्टॉल करें",
            LanguageOption::Georgian => "დააყენეთ MTK დრაივერი",
            LanguageOption::Dutch => "installeer het MTK-stuurprogramma",
            LanguageOption::Arabic => "تثبيت تعريف MTK",
            LanguageOption::Spanish => "instale el controlador MTK",
        });
    }

    if actions.is_empty() {
        String::new()
    } else {
        match lang {
            LanguageOption::Korean => format!("{}해주세요.", actions.join(", ")),
            LanguageOption::English => format!("Please {}.", actions.join(", ")),
            LanguageOption::Russian => format!("Что сделать: {}.", actions.join(", ")),
            LanguageOption::Japanese => format!("{}してください。", actions.join("、")),
            LanguageOption::TraditionalChinese => format!("請{}。", actions.join("、")),
            LanguageOption::Vietnamese => format!("Vui lòng {}.", actions.join(", ")),
            LanguageOption::Greek => format!("Παρακαλώ {}.", actions.join(", ")),
            LanguageOption::Hindi => format!("कृपया {}।", actions.join(", ")),
            LanguageOption::Georgian => format!("გთხოვთ, {}.", actions.join(", ")),
            LanguageOption::Dutch => format!("Voer het volgende uit: {}.", actions.join(", ")),
            LanguageOption::Arabic => format!("يرجى {}.", actions.join("، ")),
            LanguageOption::Spanish => format!("Por favor, {}.", actions.join(", ")),
        }
    }
}

fn lpm_rom_folder_validation_log_text(
    &self,
    info: &FirmwareInfo,
) -> String {
    let state = self.lpm_rom_folder_validation_state(info);
    let issue_lines = self.lpm_rom_folder_validation_issue_lines(info);

    if issue_lines.is_empty() {
        return match active_language_option() {
            LanguageOption::Korean => "다음 단계로 진행해주세요.",
            LanguageOption::English => "Proceed to the next step.",
            LanguageOption::Russian => "Перейдите к следующему шагу.",
            LanguageOption::Japanese => "次のステップへ進んでください。",
            LanguageOption::TraditionalChinese => "請前往下一步。",
            LanguageOption::Vietnamese => "Hãy chuyển sang bước tiếp theo.",
            LanguageOption::Greek => "Προχωρήστε στο επόμενο βήμα.",
            LanguageOption::Hindi => "अगले चरण पर जाएँ।",
            LanguageOption::Georgian => "გადადით შემდეგ ეტაპზე.",
            LanguageOption::Dutch => "Ga verder naar de volgende stap.",
            LanguageOption::Arabic => "انتقل إلى الخطوة التالية.",
            LanguageOption::Spanish => "Continúe con el siguiente paso.",
        }
        .to_string();
    }

    let numbered = issue_lines.len() > 1;
    let mut output = Vec::new();

    for (issue_index, issue) in issue_lines.iter().enumerate() {
        for (line_index, line) in issue.lines().filter(|line| !line.trim().is_empty()).enumerate() {
            if numbered && line_index == 0 {
                output.push(format!("{}) {}", issue_index + 1, line.trim()));
            } else if numbered {
                output.push(format!("   {}", line.trim()));
            } else {
                output.push(line.trim().to_string());
            }
        }
    }

    let action = self.lpm_rom_folder_validation_action_text(state);
    if !action.is_empty()
        && !(issue_lines.len() == 1
            && (state.connected_device_unknown
                || state.mtk_driver_missing
                || state.vc_runtime_missing))
    {
        output.push(action);
    }

    output.join("\n")
}

fn rom_firmware_error_panel(&self, error: &str) -> Element<'static, Message> {
    container(
        column![
            text("펌웨어 검사 실패")
                .size(14)
                .font(lpm_bold_font()),
            text(error.to_string()).size(12),
            text("image 폴더 안에 flash.xml, scatter, DA 파일이 올바르게 있는지 확인해주세요.")
                .size(12),
        ]
        .spacing(5),
    )
    .width(Length::Fill)
    .padding(12)
    .style(lpm_nav_rom_error_card_style)
    .into()
}

fn rom_old_firmware_blocked(&self) -> bool {
    !self.rom_old_firmware_accepted
        && self.rom_firmware_info.as_ref().is_some_and(|info| {
            needs_old_firmware_consent(
                &self.dashboard_info.firmware_version,
                info.version.as_deref(),
                info.region,
            )
        })
}

fn reset_old_firmware_consent(&mut self) {
    self.rom_old_firmware_checked = false;
    self.rom_old_firmware_accepted = false;
}

fn rom_old_firmware_panel(&self, info: &FirmwareInfo) -> Element<'_, Message> {
    let checked = self.rom_old_firmware_checked;
    let template = lpm_translate_owned(
        "선택한 펌웨어 {VER}는 구버전 파일입니다. 태블릿의 보안을 위해 Software Fix에서 {MODEL} 최신 버전 펌웨어를 다운로드 받은 후 다시 시도해주세요.".to_string()
    );
    let body = template
        .replace("{VER}", info.version.as_deref().unwrap_or("").trim_end_matches("_ST"))
        .replace("{MODEL}", &info.model);
    container(
        column![
            text("구버전 펌웨어 주의").size(14).font(lpm_bold_font()),
            raw_iced_text(body).size(12),
            text("구버전을 설치하면 태블릿이 켜지지 않거나 재부팅을 반복할 수 있습니다. 문제가 생기면 최신 버전 펌웨어로 기기 복구를 실행해주세요.")
                .size(12),
            iced::widget::checkbox(checked)
                .label(lpm_translate_owned("구버전 펌웨어 사용에 따른 위험을 감수하고 계속 진행합니다.".to_string()))
                .on_toggle(Message::RomOldFirmwareToggled)
                .size(20)
                .text_size(14),
            shell_action(self.catalog("lpm.disclaimer.continue"),
                Message::RomOldFirmwareConfirm, checked, true),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(12)
    .style(lpm_nav_rom_error_card_style)
    .into()
}

fn rom_routine_select_panel(&self, info: &FirmwareInfo) -> Element<'static, Message> {
    let restore_only_mode = lpm_is_unknown_text(&self.dashboard_info.product_device);
    let installed_rom = normalize_rom_label_for_option(&self.dashboard_info.installed_rom);
    let image_rom = match info.region {
        RomRegion::Prc => "PRC",
        RomRegion::Row => "ROW",
        RomRegion::Unknown => "",
    };

    let install_disabled = restore_only_mode
        || installed_rom.is_empty()
        || image_rom.is_empty()
        || installed_rom == image_rom;

    let row_update_disabled = restore_only_mode
        || installed_rom != "ROW"
        || !matches!(info.region, RomRegion::Row);

    let install_message = if install_disabled {
        Message::Noop
    } else {
        Message::RomOpenOptions(RomSlideTarget::Install)
    };

    let row_update_message = if row_update_disabled {
        Message::Noop
    } else {
        Message::RomOpenOptions(RomSlideTarget::Update)
    };

    let row_update_description = if restore_only_mode {
        "기기가 연결되어 있지 않아 실행할 수 없습니다."
    } else if installed_rom == "ROW" && matches!(info.region, RomRegion::Row) {
        "ROW(글로벌롬) 버전을 업데이트합니다."
    } else if installed_rom == "PRC" {
        "기기가 PRC(중국 내수롬)이므로 불가능합니다."
    } else if matches!(info.region, RomRegion::Prc) {
        "image 폴더 유형이 PRC(중국 내수롬)이므로 불가능합니다."
    } else {
        "ROM 타입을 확인할 수 없어 업데이트 실행을 보류합니다."
    };

    let install_description = if restore_only_mode {
        "기기가 연결되어 있지 않아 설치를 실행할 수 없습니다."
    } else if installed_rom == "ROW" && matches!(info.region, RomRegion::Prc) {
        "ROW(글로벌롬) 기기에 PRC(중국 내수롬)을 설치합니다."
    } else if installed_rom == "PRC" && matches!(info.region, RomRegion::Row) {
        "PRC(중국 내수롬) 기기에 ROW(글로벌롬)을 설치합니다."
    } else if installed_rom == "ROW" && matches!(info.region, RomRegion::Row) {
        "ROW(글로벌롬) 업데이트로 진행해 주세요."
    } else if installed_rom == "PRC" && matches!(info.region, RomRegion::Prc) {
        "PRC(중국 내수롬) 업데이트는 지원하지 않습니다."
    } else {
        "ROM 타입을 확인할 수 없어 설치 실행을 보류합니다."
    };

    let reinstall_description = "기기가 켜지지 않거나, 무한 재부팅 등 다양한 오류를 고칩니다.";

    let dark_icons = self.uses_dark_icon_palette();
    let install_icon = if dark_icons {
        self.rom_install_icon_dark_handle.clone()
    } else {
        self.rom_install_icon_handle.clone()
    };
    let update_icon = if dark_icons {
        self.rom_update_icon_dark_handle.clone()
    } else {
        self.rom_update_icon_handle.clone()
    };
    let repair_icon = if dark_icons {
        self.tablet_fix_icon_dark_handle.clone()
    } else {
        self.tablet_fix_icon_handle.clone()
    };

    let install_row = self.rom_routine_slide_row(
        install_icon,
        self.warning_icon_handle.clone(),
        RomSlideTarget::Install,
        "PRC ↔ ROW 설치",
        install_description,
        "PRC ↔ ROW 설치 루틴",
        "중국 내수롬과 글로벌롬을 자유롭게 변경 가능",
        "데이터 초기화가 필수이기 때문에",
        "시작하기 전 데이터 백업 후 진행해주세요.",
        install_message,
        install_disabled,
    );

    let update_row = self.rom_routine_slide_row(
        update_icon,
        self.warning_icon_handle.clone(),
        RomSlideTarget::Update,
        "ROW(글로벌롬) 업데이트",
        row_update_description,
        "ROW(글로벌롬) 업데이트 루틴",
        "글로벌롬 펌웨어 버전을 업데이트합니다.",
        "기기에 설치된 버전보다 낮을 경우/초기화 O.",
        "기기에 설치된 버전보다 높은 경우/초기화 X.",
        row_update_message,
        row_update_disabled,
    );

    let reinstall_row = self.rom_routine_slide_row(
        repair_icon,
        self.warning_icon_handle.clone(),
        RomSlideTarget::Reinstall,
        "기기 복구",
        reinstall_description,
        "기기 복구 루틴",
        "'The current system is not compatible',",
        "'Red state that restarts every 5 seconds',",
        "'펌웨어 설치 실패' 등 기기를 복구합니다.",
        Message::StartReinstallWipe,
        false,
    );

    let back_button = container(
        button(text("이전 메뉴로 이동").size(11))
            .on_press(Message::RomBackToImageInfo),
    )
    .width(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center);

    let routine_group = column![
        back_button,
        install_row,
        update_row,
        reinstall_row,
    ]
    .spacing(12)
    .width(Length::Fill)
    .align_x(iced::Alignment::Center);

    container(routine_group)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([42.0, 0.0])
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .into()
}

fn apply_rom_option_wipe_rule(&mut self, target: RomSlideTarget) {
    if self
        .rom_firmware_info
        .as_ref()
        .map(|info| target == RomSlideTarget::Install && matches!(info.region, RomRegion::Prc))
        .unwrap_or(false)
    {
        self.rom_option_country_code = None;
        self.rom_selected_country_code = None;
        self.rom_country_popup_open = false;
        self.rom_country_code_modal_open = false;
        self.rom_country_code_search.clear();
    }

    self.rom_option_data_wipe = self.rom_option_wipe_forced()
        || self.rom_firmware_info.as_ref().is_some_and(|info| {
            firmware_version_is_lower(
                info.version.as_deref(),
                &self.dashboard_info.firmware_version,
            )
        });
}

fn rom_option_wipe_forced(&self) -> bool {
    self.rom_option_target
        .zip(self.rom_firmware_info.as_ref())
        .is_some_and(|(target, info)| self.rom_option_force_wipe_reason(target, info).is_some())
}

fn rom_country_code_locked_for_current_option(&self) -> bool {
    matches!(self.rom_option_target, Some(RomSlideTarget::Install))
        && self
            .rom_firmware_info
            .as_ref()
            .map(|info| matches!(info.region, RomRegion::Prc))
            .unwrap_or(false)
}

fn rom_option_force_wipe_reason(
    &self,
    target: RomSlideTarget,
    info: &FirmwareInfo,
) -> Option<&'static str> {
    if target == RomSlideTarget::Install && info.region == RomRegion::Prc {
        return Some("prc_install_wipe_required");
    }

    let forced = target != RomSlideTarget::Update
        || normalize_rom_label_for_option(&self.dashboard_info.original_rom) == "PRC"
            && firmware_version_is_lower(
                info.version.as_deref(),
                &self.dashboard_info.firmware_version,
            );

    forced.then_some("wipe_required")
}

fn rom_options_panel(&self, info: &FirmwareInfo) -> Element<'static, Message> {
    let lang = active_language_option();
    let target = self.rom_option_target.unwrap_or(RomSlideTarget::Install);
    let force = self.rom_option_force_wipe_reason(target, info);
    let wipe_locked = force.is_some();
    let wipe_enabled = wipe_locked || self.rom_option_data_wipe;

    let detected_country = {
        let value = self.dashboard_info.country_code.trim();

        if value.is_empty() || value == "감지 전" || value == "알 수 없음" {
            lpm_rom_option_text(lang, "unknown").to_string()
        } else {
            value.to_string()
        }
    };

    let country_code_locked = target == RomSlideTarget::Install && matches!(info.region, RomRegion::Prc);

    let selected_country = if country_code_locked {
        lpm_rom_option_text(lang, "unavailable").to_string()
    } else {
        self.rom_option_country_code
            .clone()
            .unwrap_or_else(|| lpm_rom_option_text(lang, "not_selected").to_string())
    };

    let wipe_description = lpm_rom_option_text(lang, force.unwrap_or("wipe_if_enabled"));

    let country_description = if country_code_locked {
        lpm_rom_option_text(lang, "country_locked")
    } else {
        lpm_rom_option_text(lang, "country_change")
    };

    let image_rom_label = region_label(info.region).to_string();
    let installed_rom_label = {
        let value = self.dashboard_info.installed_rom.trim();

        if value.is_empty() || value == "감지 전" || value == "알 수 없음" {
            lpm_rom_option_text(lang, "unknown").to_string()
        } else {
            value.to_string()
        }
    };
    let preflight_image_rom_text = lpm_option_rom_line(lang, true, &image_rom_label);
    let preflight_installed_rom_text = lpm_option_rom_line(lang, false, &installed_rom_label);
    let detected_country_text = format!("{}: {detected_country}", lpm_rom_option_text(lang, "detected_country"));
    let selected_country_text = format!("{}: {selected_country}", lpm_rom_option_text(lang, "selected_country"));

    let wipe_group = row![
        column![
            text(lpm_rom_option_text(lang, "data_wipe_title"))
                .size(20)
                .font(lpm_bold_font())
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            text(wipe_description)
                .size(12)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(4)
        .width(Length::Fill),
        self.rom_toggle_switch(wipe_enabled, wipe_locked),
    ]
    .spacing(14)
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);

    let country_button_content = container(
        text(lpm_rom_option_text(lang, "select"))
            .size(12)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center),
    )
    .width(Length::Shrink)
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let country_button = button(country_button_content)
        .width(Length::Shrink)
        .height(Length::Fixed(42.0))
        .padding([4.0, 12.0]);

    let country_button = if country_code_locked {
        country_button.style(lpm_nav_disabled_next_button_style)
    } else {
        country_button.on_press(Message::RomCountrySelect)
    };

    let country_group = row![
        column![
            text(lpm_rom_option_text(lang, "country_title"))
                .size(19)
                .font(lpm_bold_font())
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            text(country_description)
                .size(12)
                .wrapping(iced::widget::text::Wrapping::Word),
            text(detected_country_text)
                .size(11)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(4)
        .width(Length::Fill),
        column![
            container(country_button)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
            text(selected_country_text)
                .size(10)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),
        ]
        .spacing(7)
        .width(Length::Fixed(150.0))
        .align_x(iced::Alignment::Center),
    ]
    .spacing(14)
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);

    let preflight_group = column![
        text(lpm_rom_option_text(lang, "before_start"))
            .size(18)
            .font(lpm_bold_font())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        text(preflight_image_rom_text)
            .size(11)
            .wrapping(iced::widget::text::Wrapping::Word),
        text(preflight_installed_rom_text)
            .size(11)
            .wrapping(iced::widget::text::Wrapping::Word),
    ]
    .spacing(4)
    .width(Length::Fill);

    let mut option_content = column![wipe_group, country_group, preflight_group]
        .spacing(20).width(Length::Fill)
        .align_x(iced::Alignment::Center);
    if self.external_adb_server_active {
        option_content = option_content.push(
            container(
                text(self.catalog("lpm.adb.rom_blocked"))
                    .size(12).width(Length::Fill)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                    .style(shell_warning_text_style)
            ).padding(12).width(Length::Fill).style(shell_warning_inner_style)
        );
    }

    let option_card = container(option_content)
    .width(Length::Fill).max_width(590.0)
    .height(Length::Shrink)
    .padding([24.0, 24.0])
    .style(lpm_nav_rom_option_card_style);

    container(
        column![
            button(text(lpm_rom_option_text(lang, "back")).size(11))
                .on_press(Message::RomBackToRoutineSelect),

            option_card,

            row![
                iced::widget::Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(1.0)),

                button(text(lpm_rom_option_text(lang, "continue")).size(12))
                    .on_press(Message::RomContinueFromOptions),
            ]
            .spacing(8)
            .width(Length::Fill),
        ]
        .spacing(12)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .padding([22.0, 0.0])
    .align_x(iced::alignment::Horizontal::Center)
    .into()
}

fn should_show_dashboard_update_notice(&self) -> bool {
    self.active_nav == NavPage::Dashboard
        && self.dashboard_update_notice.as_ref().map(|info| info.update_available).unwrap_or(false)
}

fn dashboard_update_notice_view(&self) -> Element<'_, Message> {
    let version_label = self
        .dashboard_update_notice
        .as_ref()
        .map(|info| {
            format!(
                "{} {}  →  {} {}",
                self.catalog("lpm.update.notice.current"),
                info.current_version,
                self.catalog("lpm.update.notice.latest"),
                info.latest_version
            )
        })
        .unwrap_or_else(|| self.catalog("lpm.update.notice.detected"));

    let popup_content = container(
        column![
            text(self.catalog("lpm.update.notice.title"))
                .size(19)
                .font(lpm_bold_font())
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),
            text(self.catalog("lpm.update.notice.description"))
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),
            text(version_label)
                .size(11)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),
            row![
                button(
                    container(
                        text(self.catalog("lpm.update.notice.install"))
                            .size(12)
                            .wrapping(iced::widget::text::Wrapping::Word)
                            .align_x(iced::alignment::Horizontal::Center),
                    )
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
                    .padding([2.0, 6.0]),
                )
                .width(Length::FillPortion(3))
                .height(Length::Fixed(48.0))
                .padding(0.0)
                .style(lpm_nav_settings_move_button_style)
                .on_press(Message::OpenProgramUpdateRelease),
                button(
                    container(
                        text(self.catalog("lpm.update.notice.later"))
                            .size(12)
                            .wrapping(iced::widget::text::Wrapping::Word)
                            .align_x(iced::alignment::Horizontal::Center),
                    )
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
                    .padding([2.0, 6.0]),
                )
                .width(Length::FillPortion(2))
                .height(Length::Fixed(48.0))
                .padding(0.0)
                .style(lpm_nav_settings_move_button_style)
                .on_press(Message::DismissProgramUpdateNotice),
            ]
            .width(Length::Fill)
            .spacing(12)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(420.0))
    .height(Length::Shrink)
    .padding([22.0, 24.0])
    .style(lpm_nav_dashboard_update_popup_card_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_dashboard_update_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(20.0)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn startup_disclaimer_dialog(&self) -> Element<'_, Message> {
    let checked = self.startup_disclaimer_checked;
    let confirm = shell_action(self.catalog("lpm.disclaimer.continue"),
        Message::DisclaimerConfirm, checked, true);
    let content = container(column![
        text(self.catalog("lpm.disclaimer.title")).size(22).font(lpm_bold_font()),
        shell_muted(self.catalog("lpm.disclaimer.body"), 14)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        iced::widget::checkbox(checked)
            .label(self.catalog("lpm.disclaimer.accept"))
            .on_toggle(Message::DisclaimerToggled)
            .size(20),
        row![
            Space::new().width(Length::Fill),
            shell_action(self.catalog("lpm.disclaimer.exit"), Message::DisclaimerExit, true, false),
            confirm
        ].spacing(12).align_y(iced::Alignment::Center)
    ].spacing(20).width(Length::Fill))
        .padding(24).width(Length::Fixed(475.0)).style(shell_panel_style);
    let scrim = container(Space::new())
        .width(Length::Fill).height(Length::Fill)
        .style(lpm_nav_rom_country_popup_scrim_style);
    let centered = container(content).width(Length::Fill).height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);
    iced::widget::opaque(iced::widget::Stack::with_children(vec![scrim.into(),centered.into()])
        .width(Length::Fill).height(Length::Fill))
}

fn rom_country_popup_view(&self) -> Element<'_, Message> {
    let selected_code = self.rom_country_draft.as_deref();
    let search = self.rom_country_code_search.trim().to_ascii_lowercase();
    let mut list = column![].spacing(2);
    let mut matched_count = 0usize;

    if search.is_empty() && !self.additional_country_reset_pending {
        let skipped = self.rom_country_skip_draft;
        list = list.push(button(row![
            text(if self.rom_country_skip_draft { "◉" } else { "○" }).size(18),
            text(self.catalog("lpm.country.skip")).size(13).width(Length::Fill)
        ].spacing(12).align_y(iced::Alignment::Center))
            .width(Length::Fill).padding([10, 16])
            .on_press(Message::RomCountrySkip)
            .style(move |theme: &Theme, status| {
                let c = shell_colors(theme);
                button::Style {
                    background: Some(Background::Color(if skipped { c.tint }
                        else if matches!(status, button::Status::Hovered) { c.row }
                        else { c.panel })),
                    text_color: c.text,
                    ..button::Style::default()
                }
            }));
    }
    for (index, entry) in ROM_COUNTRY_CODES.iter().enumerate() {
        let entry_code = entry.code.to_ascii_lowercase();
        let localized_name = localized_country_name(index, self.settings_language);
        let entry_name = localized_name.to_lowercase();

        if !search.is_empty() && !entry_code.contains(&search) && !entry_name.contains(&search) {
            continue;
        }

        matched_count += 1;

        let selected = selected_code == Some(entry.code);
        let code = entry.code.to_string();

        let flag: Element<'_, Message> = if let Some(svg) = country_flags::svg(entry.code) {
            iced::widget::svg(iced::widget::svg::Handle::from_memory(svg))
                .width(Length::Fixed(25.0)).height(Length::Fixed(17.0)).into()
        } else {
            text("🌐").size(16).into()
        };
        let radio = if selected { "◉" } else { "○" };
        list = list.push(
            button(row![
                text(radio).size(18),
                flag,
                text(entry.code).size(12).width(Length::Fixed(30.0)),
                text(localized_name).size(13).width(Length::Fill)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            ].spacing(11).align_y(iced::Alignment::Center))
                .padding([9.0, 14.0])
                .width(Length::Fill)
                .on_press(Message::RomCountryStage(code))
                .style(move |theme: &Theme, status| {
                    let hovered = matches!(status, iced::widget::button::Status::Hovered);
                    let colors = lpm_shell_palette(theme);

                    iced::widget::button::Style {
                        background: if selected {
                            Some(Background::Color(colors.accent))
                        } else if hovered {
                            Some(Background::Color(colors.subtle))
                        } else {
                            None
                        },
                        text_color: if selected {
                            Color::WHITE
                        } else {
                            colors.text
                        },
                        border: iced::Border {
                            radius: 8.0.into(),
                            ..iced::Border::default()
                        },
                        ..iced::widget::button::Style::default()
                    }
                }),
        );
    }

    if matched_count == 0 {
        list = list.push(
            container(
                text("검색 결과가 없습니다.")
                    .size(13)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding([18.0, 14.0]),
        );
    }

    let country_search_placeholder = lpm_translate_owned("국가 코드 또는 국가명 검색".to_string());
    let search_input = text_input(&country_search_placeholder, &self.rom_country_code_search)
        .on_input(Message::RomCountryCodeSearchChanged)
        .size(12)
        .padding([8.0, 10.0])
        .width(Length::Fill);

    let popup_content = container(
        column![
            text(self.catalog("lpm.country.dialog.title"))
                .size(20).font(lpm_bold_font()).width(Length::Fill)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            shell_muted(self.catalog("lpm.country.dialog.subtitle"), 12)
                .width(Length::Fill)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            search_input,
            container(iced::widget::Space::new())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(lpm_nav_divider_style),
            scrollable(list)
                .width(Length::Fill)
                .height(Length::Fixed(285.0)),
            container(iced::widget::Space::new()).width(Length::Fill)
                .height(Length::Fixed(1.0)).style(shell_divider_style),
            row![
                shell_muted(format!("{}: {}", self.catalog("lpm.country.count"), matched_count), 12)
                    .width(Length::Fill),
                self.gbst_modal_action(self.catalog("common.cancel"), Message::RomCloseCountryPopup,
                    true, false),
                self.gbst_modal_action(self.catalog("lpm.country.confirm"), Message::RomCountryConfirm,
                    selected_code.is_some() || (self.rom_country_skip_draft && !self.additional_country_reset_pending), true),
            ].spacing(8).align_y(iced::Alignment::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(440.0))
    .padding(20)
    .style(lpm_nav_rom_country_popup_card_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_rom_country_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn vc_runtime_popup_view(&self) -> Element<'_, Message> {
    let install_buttons = row(self.vc_runtime_missing.iter().map(|&arch| {
        let label = match arch {
            "x86" => lpm_translate_fixed_or("x86(32비트) 설치", "Install x86 (32-bit)"),
            _ => lpm_translate_fixed_or("x64(64비트) 설치", "Install x64 (64-bit)"),
        };
        button(text(label).size(12))
            .padding([8.0, 18.0])
            .on_press(Message::InstallVcRuntime(arch))
            .into()
    }))
    .spacing(10);

    let popup_content = container(
        column![
            text(lpm_translate_fixed_or(
                "Microsoft Visual C++ 런타임 설치가 필요합니다!",
                "Microsoft Visual C++ Runtime is required!",
            ))
                .size(17)
                .font(lpm_bold_font())
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),

            text(lpm_translate_fixed_or(
                "VCRUNTIME140.dll / MSVCP140.dll 오류를 방지하기 위해\n아래에 표시된 런타임을 모두 설치해주세요.",
                "To prevent VCRUNTIME140.dll / MSVCP140.dll errors,\ninstall every runtime shown below.",
            ))
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),

            install_buttons,

            button(text(lpm_translate_fixed_or("닫기", "Close")).size(12))
                .padding([8.0, 18.0])
                .style(lpm_rounded_secondary_button_style)
                .on_press(Message::CloseVcRuntimePopup),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(520.0))
    .height(Length::Shrink)
    .padding([24.0, 28.0])
    .style(lpm_nav_mtk_driver_popup_card_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_mtk_driver_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn rom_should_show_mtk_driver_popup(&self) -> bool {
    self.active_nav == NavPage::Rom
        && self.image_dir.is_some()
        && self.rom_firmware_info.is_some()
        && !self.rom_show_routine_select
        && self.rom_option_target.is_none()
        && !self.busy
        && self.rom_mtk_driver_installed == Some(false)
        && !self.mtk_driver_popup_closed
}

fn rom_mtk_driver_popup_view(&self) -> Element<'_, Message> {
    let popup_content = container(
        column![
            text(lpm_translate_fixed_or("MTK 드라이버 설치가 필요합니다!", "MTK driver is required!"))
                .size(17)
                .font(lpm_bold_font())
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),

            text(lpm_translate_fixed_or(
                "LPMBOX를 사용하기 위해선\n반드시 설치가 필요합니다\n드라이버 설치를 해주세요.",
                "Install the MTK driver before using LPMBox.",
            ))
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::Word),

            button(text(lpm_translate_fixed_or("드라이버 설치", "Install driver")).size(12))
                .padding([8.0, 18.0])
                .on_press(Message::InstallMtkDriver),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(400.0))
    .height(Length::Shrink)
    .padding([24.0, 28.0])
    .style(lpm_nav_mtk_driver_popup_card_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_mtk_driver_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn cn_rom_popup_view(&self) -> Element<'_, Message> {
    let label_col_width = 104.0_f32;

    let mut cards = column![].spacing(14).width(Length::Fill);
    for entry in cn_rom_catalog::CATALOG {
        let card_header = row![
            text(entry.model).size(17).font(lpm_bold_font()),
            text(entry.product_name).size(13),
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center);

        let lookup = self.cn_rom_lookup.get(entry.model);
        let (version_label, version_text) = match lookup {
            Some(CnRomLookupState::Fetched(latest)) => (
                lpm_translate_fixed_or("최신 버전", "Latest version"),
                latest.version.clone(),
            ),
            Some(CnRomLookupState::InProgress) => (
                lpm_translate_fixed_or("최신 버전", "Latest version"),
                lpm_translate_fixed_or("최신 버전 조회 중...", "Fetching latest version..."),
            ),
            _ => (
                lpm_translate_fixed_or("저장된 버전", "Saved version"),
                entry.version.to_string(),
            ),
        };
        let version_row = row![
            text(version_label)
                .size(11)
                .width(Length::Fixed(label_col_width)),
            text(version_text).size(11).font(lpm_font()),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        let download_btn = button(
            text(lpm_translate_fixed_or("다운로드", "Download"))
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
        )
        .padding([10.0, 16.0])
        .width(Length::Fill)
        .style(lpm_rounded_primary_button_style)
        .on_press_maybe(
            (!matches!(lookup, Some(CnRomLookupState::InProgress)))
                .then_some(Message::OpenCnRomDownloadUrl(entry.model)),
        );

        let card = container(
            column![card_header, version_row, download_btn]
                .spacing(10)
                .width(Length::Fill),
        )
        .padding([14.0, 18.0])
        .width(Length::Fill)
        .style(lpm_cn_rom_card_container_style);
        cards = cards.push(card);
    }

    let copy_label = if self.cn_rom_password_copied {
        lpm_translate_fixed_or("복사됨", "Copied")
    } else {
        lpm_translate_fixed_or("복사", "Copy")
    };

    let shared_password_row = row![
        text(lpm_translate_fixed_or("압축 비밀번호", "Unzip password"))
            .size(11)
            .width(Length::Fixed(label_col_width)),
        text(cn_rom_catalog::UNZIP_PASSWORD)
            .size(11)
            .font(lpm_font()),
        button(text(copy_label).size(11))
            .padding([5.0, 14.0])
            .style(lpm_rounded_secondary_button_style)
            .on_press(Message::CopyToClipboard(
                cn_rom_catalog::UNZIP_PASSWORD.to_string(),
            )),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    let popup_content = container(
        column![
            text(lpm_translate_fixed_or(
                "PRC(중국 내수롬) 다운로드",
                "Download CN ROM",
            ))
            .size(18)
            .font(lpm_bold_font())
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
            cards,
            shared_password_row,
            button(text(lpm_translate_fixed_or("닫기", "Close")).size(12))
                .padding([8.0, 22.0])
                .style(lpm_rounded_secondary_button_style)
                .on_press(Message::CloseCnRomPopup),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(440.0))
    .height(Length::Shrink)
    .padding([22.0, 24.0])
    .style(lpm_cn_rom_popup_container_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_mtk_driver_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn donate_popup_view(&self, body_key: &'static str) -> Element<'_, Message> {
    let link_button = |label: String, url: &'static str| {
        button(
            text(label)
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
        )
        .padding([10.0, 16.0])
        .width(Length::Fill)
        .style(lpm_rounded_primary_button_style)
        .on_press(Message::OpenDonateLink(url))
    };

    let mut links = column![].spacing(10).width(Length::Fill);
    for (label, url) in donate_one_time_links() {
        links = links.push(link_button(label.to_string(), url));
    }
    links = links.push(link_button(
        self.catalog("lpm.donate.membership"),
        DONATE_MEMBERSHIP_URL,
    ));

    let popup_content = container(
        column![
            text(self.catalog("ui.dashboard.donate_title"))
                .size(18)
                .font(lpm_bold_font())
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
            text(self.catalog(body_key))
                .size(13)
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            links,
            button(text(self.catalog("common.close")).size(12))
                .padding([8.0, 22.0])
                .style(lpm_rounded_secondary_button_style)
                .on_press(Message::CloseDonatePopup),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fixed(380.0))
    .height(Length::Shrink)
    .padding([22.0, 24.0])
    .style(lpm_cn_rom_popup_container_style);

    let scrim = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(lpm_nav_mtk_driver_popup_scrim_style);

    let centered = container(popup_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    iced::widget::opaque(
        iced::widget::Stack::with_children(vec![scrim.into(), centered.into()])
            .width(Length::Fill)
            .height(Length::Fill),
    )
}

fn rom_toggle_switch(&self, enabled: bool, locked: bool) -> Element<'static, Message> {
    let knob = container(iced::widget::Space::new())
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgb8(255, 255, 255))),
            border: iced::Border {
                radius: 11.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..container::Style::default()
        });

    let left_space = iced::widget::Space::new()
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(1.0));

    let right_space = iced::widget::Space::new()
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(1.0));

    let toggle_inner = if enabled {
        row![left_space, knob]
    } else {
        row![knob, right_space]
    }
    .spacing(0)
    .align_y(iced::Alignment::Center);

    let track = container(toggle_inner)
        .width(Length::Fixed(50.0))
        .height(Length::Fixed(28.0))
        .padding(3)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_theme: &Theme| {
            let background = if enabled {
                Color::from_rgb8(23, 64, 232)
            } else {
                Color::from_rgb8(218, 222, 238)
            };

            container::Style {
                background: Some(Background::Color(background)),
                border: iced::Border {
                    radius: 14.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..container::Style::default()
            }
        });

    if locked {
        track.into()
    } else {
        button(track)
            .padding(0)
            .on_press(Message::RomToggleDataWipe)
            .style(lpm_nav_flat_button_style)
            .into()
    }
}

fn rom_routine_slide_row(
    &self,
    icon_handle: iced::widget::image::Handle,
    slide_icon_handle: iced::widget::image::Handle,
    target: RomSlideTarget,
    title: &'static str,
    description: &'static str,
    slide_title: &'static str,
    slide_line_1: &'static str,
    slide_line_2: &'static str,
    slide_line_3: &'static str,
    message: Message,
    disabled: bool,
) -> Element<'static, Message> {
    let slide_width = match target {
        RomSlideTarget::Install => self.rom_install_slide_width,
        RomSlideTarget::Update => self.rom_update_slide_width,
        RomSlideTarget::Reinstall => self.rom_reinstall_slide_width,
    };
    let card_width = lpm_rom_card_width(self.window_size.0, self.gbst_sidebar_width());
    let card_height = lpm_rom_card_height(active_language_option());

    let any_progress = (slide_width / ROM_ROUTINE_EXPAND_WIDTH).clamp(0.0, 1.0);

    let icon_area = container(
        iced::widget::image(icon_handle.clone())
            .width(Length::Fixed(75.0))
            .height(Length::Fixed(75.0)),
    )
    .width(Length::Fixed(92.0))
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let divider = container(iced::widget::Space::new())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(58.0))
        .style(lpm_nav_divider_style);

    let text_area = column![
        text(title)
            .size(lpm_routine_title_size())
            .font(lpm_bold_font())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        text(description)
            .size(lpm_routine_body_size())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(4)
    .width(Length::Fill);

let base_row = container(
    row![icon_area, divider, text_area]
        .spacing(18)
        .align_y(iced::Alignment::Center),
)
.width(Length::Fill)
.height(Length::Fill)
.padding(iced::Padding {
    top: 0.0,
    right: ROM_ROUTINE_HANDLE_WIDTH + 18.0,
    bottom: 0.0,
    left: 16.0,
})
.style(move |theme: &Theme| {
    if disabled {
        lpm_nav_rom_routine_row_disabled_style(theme)
    } else {
        lpm_nav_rom_routine_row_style(theme)
    }
});

    let dim_overlay = container(iced::widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(
                222.0 / 255.0,
                225.0 / 255.0,
                236.0 / 255.0,
                ROM_DIM_ALPHA * any_progress,
            ))),
            border: iced::Border {
                radius: 14.0.into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        });

let slide_clip: Element<'static, Message> = if slide_width > 0.5 {
    let slide_text_column = column![
        text(slide_title)
            .size(lpm_slide_title_size())
            .font(lpm_bold_font())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        text(slide_line_1)
            .size(lpm_slide_body_size())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        text(slide_line_2)
            .size(lpm_slide_body_size())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        text(slide_line_3)
            .size(lpm_slide_body_size())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(2)
    .width(Length::Fill);

    let slide_warning_icon = container(
        iced::widget::image(slide_icon_handle)
            .width(Length::Fixed(42.0))
            .height(Length::Fixed(42.0)),
    )
    .width(Length::Fixed(54.0))
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center);

    let slide_content_fixed = container(
        row![slide_warning_icon, slide_text_column]
            .spacing(8)
            .align_y(iced::Alignment::Center),
    )
    .width(Length::Fixed(ROM_ROUTINE_EXPAND_WIDTH))
    .height(Length::Fill)
    .padding([10.0, 8.0])
    .style(lpm_nav_rom_routine_slide_style);

    container(slide_content_fixed)
        .width(Length::Fixed(slide_width))
        .height(Length::Fixed(card_height))
        .clip(true)
        .into()
} else {
    iced::widget::Space::new()
        .width(Length::Fixed(0.0))
        .height(Length::Fixed(card_height))
        .into()
};

let slide_handle_area = container(
    text("›").size(38).font(lpm_bold_font())
        .style(|_theme: &Theme| iced::widget::text::Style {
            color: Some(Color::WHITE),
        }),
)
.width(Length::Fixed(ROM_ROUTINE_HANDLE_WIDTH))
.height(Length::Fixed(card_height))
.padding(0)
.align_x(iced::alignment::Horizontal::Center)
.align_y(iced::alignment::Vertical::Center)
.style(lpm_nav_rom_chevron_accent_style);

let slide_overlay_content = row![slide_clip, slide_handle_area]
    .spacing(0)
    .height(Length::Fixed(card_height))
    .align_y(iced::Alignment::Center);

let slide_overlay = container(slide_overlay_content)
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(iced::Padding {
        top: 0.0,
        right: ROM_ROUTINE_HANDLE_RIGHT_PADDING,
        bottom: 0.0,
        left: 0.0,
    })
    .align_x(iced::alignment::Horizontal::Right)
    .align_y(iced::alignment::Vertical::Center);

    let mut stack_children: Vec<Element<'static, Message>> = vec![base_row.into()];

    if any_progress > 0.01 {
        stack_children.push(dim_overlay.into());
    }

    stack_children.push(slide_overlay.into());

    let stacked = iced::widget::Stack::with_children(stack_children)
        .width(Length::Fixed(card_width))
        .height(Length::Fixed(card_height));

let mut card_button = button(stacked)
    .padding(0)
    .width(Length::Fixed(card_width))
    .height(Length::Fixed(card_height))
    .style(lpm_nav_rom_card_button_style);

if !disabled {
    card_button = card_button.on_press(message);
}

let mouse_area = iced::widget::mouse_area(card_button);

if disabled {
    mouse_area.into()
} else {
    mouse_area
        .on_enter(Message::RomCardHoverEnter(target))
        .on_exit(Message::RomCardHoverExit(target))
        .into()
}
}

fn dashboard_model_image_handle(&self) -> iced::widget::image::Handle {
    match self.dashboard_model_image {
        DashboardModelImage::Tb365 => self.model_tb365_handle.clone(),
        DashboardModelImage::Tb335 => self.model_tb335_handle.clone(),
        DashboardModelImage::Tb375 | DashboardModelImage::Unknown => {
            self.model_tb375_handle.clone()
        }
    }
}

fn dashboard_model_image_from_info(
    info: &lpmbox_device::DashboardDeviceInfo,
) -> DashboardModelImage {
    let model = info.model_name.to_uppercase();

    if model.contains("TB375FC") || model.contains("TB373FU") {
        DashboardModelImage::Tb375
    } else if model.contains("TB365FC") || model.contains("TB361FU") {
        DashboardModelImage::Tb365
    } else if model.contains("TB335FC") || model.contains("TB336FU") {
        DashboardModelImage::Tb335
    } else {
        DashboardModelImage::Unknown
    }
}

fn return_to_rom_image_info_after_device_state_changed(
    &mut self,
    was_device_unknown: bool,
    now_device_unknown: bool,
) {
    if self.busy
        || self.active_nav != NavPage::Rom
        || self.image_dir.is_none()
        || self.rom_firmware_info.is_none()
        || (!self.rom_show_routine_select && self.rom_option_target.is_none())
    {
        return;
    }

    if was_device_unknown == now_device_unknown && !self.rom_old_firmware_blocked() {
        return;
    }

    self.rom_show_routine_select = false;
    self.rom_option_target = None;
    self.running_rom_target = None;
    self.rom_country_popup_open = false;
    self.rom_country_code_modal_open = false;
    self.rom_country_code_search.clear();
    self.reset_rom_routine_slide_state();
    self.reset_rom_check_loading_stack();

    if now_device_unknown {
        self.push_log("[ROM] 기기 연결이 끊겼습니다. 선택한 image 폴더 정보 화면으로 돌아갑니다.");
        self.push_log("[ROM] PC 후면 연결(노트북은 상관없음), 올바른 데이터 케이블을 사용해주세요. (QnA 참고)");
    } else {
        self.push_log("[ROM] 기기가 다시 감지되었습니다.");
    }
}

    fn start_country_reset_flow(&mut self, selected_country_code: String) -> Task<Message> {
        if self.busy {
            self.push_log("이미 작업이 진행 중입니다.");
            return Task::none();
        }

        let Some(image_dir) = self.image_dir.clone() else {
            let task = self.update(Message::SelectImageFolder);
            self.pending_country_reset = Some(selected_country_code);
            return task;
        };

        self.active_nav = NavPage::Log;
        self.running_rom_target = None;
        self.reset_flow_progress();
        self.active_log_flow = Some(RuntimeFlowKind::CountryReset);
        self.runtime_last_flow = Some(RuntimeFlowKind::CountryReset);
        self.runtime_started_at = Some(Instant::now());
        self.runtime_finished_elapsed = None;
        self.runtime_log_start_index = self.log_lines.len();
        self.runtime_last_outcome = None;
        self.push_log(format!(
            "[국가 코드 재설정] 국가 코드 재설정 작업을 시작합니다: {selected_country_code}"
        ));

        let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
        self.live_rx = Some(rx);

        thread::spawn(move || {
            run_country_reset_flow(image_dir, selected_country_code, tx);
        });

        Task::none()
    }

    fn cleanup_before_process_exit(&mut self) {
        self.live_rx = None;
        self.busy = false;
        self.active_log_flow = None;
        self.progress_line_indices.clear();
        self.active_spinners.clear();
        cleanup_external_processes_on_exit();
    }

    fn reset_flow_progress(&mut self) {
        self.busy = true;
        self.progress_line_indices.clear();
        self.active_spinners.clear();
        self.spinner_tick = 0;
        self.last_spft_stage = None;
    }

    fn push_log(&mut self, message: impl Into<String>) {
        let message = message.into();
        self.log_lines.push(LogLine {
            timestamp: current_timestamp(),
            message,
        });
        if self.log_lines.len() > 5000
            && self.progress_line_indices.is_empty()
            && self.active_spinners.is_empty()
        {
            let overflow = self.log_lines.len() - 5000;
            self.log_lines.drain(0..overflow);
            self.runtime_log_start_index = self.runtime_log_start_index.saturating_sub(overflow);
        }
        self.refresh_log_content();
    }

        fn export_log_to_file(&mut self) -> std::io::Result<PathBuf> {
            let log_dir = lpmbox_core::app_paths::log_dir();
            std::fs::create_dir_all(&log_dir)?;

            let file_name = format!("LPMBox_log_{}.txt", Local::now().format("%Y-%m-%d_%H-%M"));
            let log_path = log_dir.join(file_name);

            self.push_log(format!(
                "[Log] 텍스트 파일을 {}에 저장합니다.",
                log_path.display()
            ));

            std::fs::write(&log_path, build_log_export_text(&self.log_lines))?;

            Ok(log_path)
        }

        fn save_completed_flow_log_to_file(&mut self, flow: RuntimeFlowKind) -> std::io::Result<PathBuf> {
            let log_dir = lpmbox_core::app_paths::log_dir();
            std::fs::create_dir_all(&log_dir)?;

            let base_name = format!(
                "LPMBox_{}_{}",
                flow.file_stem(),
                Local::now().format("%Y-%m-%d_%H-%M")
            );

            let mut log_path = log_dir.join(format!("{base_name}.txt"));
            let mut duplicate_index = 2usize;

            while log_path.exists() {
                log_path = log_dir.join(format!("{base_name}_{duplicate_index}.txt"));
                duplicate_index += 1;
            }

            self.push_log(format!(
                "[Log] {} 작업 로그를 {}에 저장합니다.",
                flow.label(),
                log_path.display()
            ));

            std::fs::write(&log_path, build_log_export_text(&self.log_lines))?;

            Ok(log_path)
        }

        fn push_common_failure_guidance(&mut self) {
            self.push_log("[Error] 1) 데이터 케이블을 PC 후면에 연결한 뒤 다시 시도해주세요. (노트북은 상관없음)");
            self.push_log("[Error] 2) LPMBOX QnA에서 설명드린 케이블로 시도해주세요.");
            self.push_log("[Error] 3) 케이블 PC 후면 연결, 설명한 케이블로 시도했음에도 실패할 경우 다른 PC 또는 노트북으로 시도해주세요.");
        }

        fn refresh_log_content(&mut self) {
            self.log_cache_dirty = true;

            if !self.log_refresh_suspended {
                self.flush_log_content_if_needed();
            }
        }

        fn flush_log_content_if_needed(&mut self) {
            if !self.log_cache_dirty {
                return;
            }

            self.log_text_cache = build_log_text(&self.log_lines);
            self.log_display_rows_cache = build_log_display_rows(&self.log_lines);
            self.log_cache_dirty = false;
        }

    fn start_mtk_driver_package_prepare_if_needed(&mut self) {
        if self.live_rx.is_some() {
            return;
        }

        self.push_log("[Driver] MTK 드라이버 설치 파일 준비를 시작합니다.");

        self.busy = true;
        let (tx, rx) = mpsc::channel::<ProinfoLiveEvent>();
        self.live_rx = Some(rx);

        thread::spawn(move || {
            run_mtk_driver_prepare_flow(tx);
        });
    }

    fn require_vc_runtime_if_missing(&mut self, error: &str) {
        if lpmbox_spft::spft_error_needs_vc_runtime(error) {
            self.vc_runtime_missing = lpmbox_device::missing_vc_runtimes();
            if !self.vc_runtime_missing.contains(&"x86") {
                self.vc_runtime_missing.insert(0, "x86");
            }
            self.vc_runtime_popup_open = true;
        }
    }

    fn handle_live_event(&mut self, event: ProinfoLiveEvent) -> bool {
    match event {
ProinfoLiveEvent::Log(message) => {
    if let Some((key, message)) = parse_spinner_log(&message) {
        self.push_or_update_spinner_log(&key, message);
        return false;
    }

    if message.contains("[Driver] MTK 드라이버 설치 작업이 완료되었습니다.")
        || message.contains("[Driver] MTK 드라이버 설치 감지 완료")
    {
        self.rom_mtk_driver_installed = Some(true);
        self.rom_mtk_driver_error = None;
    }

    if message.contains("런타임 설치 작업이 완료되었습니다.") {
        self.vc_runtime_missing.retain(|arch| !message.contains(arch));
        self.vc_runtime_popup_open = !self.vc_runtime_missing.is_empty();
    }

    let flow_completed = is_runtime_flow_completion_log(&message);
    if flow_completed {
        self.runtime_last_outcome = Some(true);
        if !self.donate_prompted_after_success && is_rom_routine_completion_log(&message) {
            self.donate_prompted_after_success = true;
            self.donate_popup = Some("lpm.donate.after_success");
        }
    }

    if message.contains("[완료]")
                || message.contains("SPFlashToolV6 작업 완료")
                || message.contains("All command exec done")
            {
                self.finalize_last_spft_stage();
            }

            if let Some(message) = normalize_log_message(&message) {
                self.push_log(message);
            }

            flow_completed
        }

        ProinfoLiveEvent::Progress(progress) => {
            self.push_or_update_progress_log(&progress);
            false
        }

        ProinfoLiveEvent::Finished(result) => {
            self.push_proinfo_backup_finished_logs(&result);
            true
        }

        ProinfoLiveEvent::Error(err) => {
            self.runtime_last_outcome = Some(false);
            self.require_vc_runtime_if_missing(&err);
            let vc_runtime_failed = err.starts_with("Microsoft Visual C++ 런타임 설치 실패");
            let mtk_driver_failed = err.starts_with("MTK 드라이버 설치 실패");
            self.vc_runtime_popup_open &= !vc_runtime_failed;
            self.mtk_driver_popup_closed |= mtk_driver_failed;
            if vc_runtime_failed || mtk_driver_failed {
                self.install_error = Some(err.clone());
            }
            let should_show_failure_guidance = self.active_log_flow.is_some()
                && error_is_usb_transport_related(&err);

            if is_usb_debugging_shell_error(&err) {
                self.push_log("작업 오류: USB 디버깅 활성화 설정 후 다시 시도해주세요.");
            } else if err.contains("Fastboot 기기 감지 실패")
                || err.contains("Fastboot 기기 감지 시간 초과")
            {
                self.push_log("작업 오류: Fastboot 기기 감지 실패");
            } else if err.contains("NO_USB_ADB_DEVICE")
                || err.contains("USB ADB 기기가 감지되지 않았습니다")
                || err.contains("태블릿 확인에 실패했습니다")
            {
                self.push_log(
                    "[경고] 작업 오류: 태블릿 확인에 실패했습니다, 올바른 데이터 케이블을 사용해주세요.",
                );
            } else {
                self.push_log(format!("작업 오류: {err}"));
            }

            if should_show_failure_guidance {
                self.push_common_failure_guidance();
            }

            true
        }
    }
}

    fn push_or_update_spinner_log(&mut self, key: &str, message: String) {
        let key = format!("spinner:{key}");
        let (base_message, active) = split_spinner_message(&message);

        if let Some(index) = self.progress_line_indices.get(&key).copied() {
            if let Some(line) = self.log_lines.get_mut(index) {
                line.timestamp = current_timestamp();
                line.message = message;
            }

            if active {
                self.active_spinners.insert(
                    key,
                    SpinnerState {
                        line_index: index,
                        base_message,
                    },
                );
            } else {
                self.active_spinners.remove(&key);
            }

            self.refresh_log_content();
            return;
        }

        let index = self.log_lines.len();

        self.log_lines.push(LogLine {
            timestamp: current_timestamp(),
            message,
        });

        self.progress_line_indices.insert(key.clone(), index);

        if active {
            self.active_spinners.insert(
                key,
                SpinnerState {
                    line_index: index,
                    base_message,
                },
            );
        }

        self.refresh_log_content();
    }

    fn tick_active_spinners(&mut self) {
        if self.active_spinners.is_empty() {
            return;
        }

        self.spinner_tick = self.spinner_tick.wrapping_add(1);
        let frame = UI_SPINNER_FRAMES[self.spinner_tick % UI_SPINNER_FRAMES.len()];

        let states = self
            .active_spinners
            .values()
            .cloned()
            .collect::<Vec<SpinnerState>>();

        for state in states {
            if let Some(line) = self.log_lines.get_mut(state.line_index) {
                line.timestamp = current_timestamp();
                line.message = format!("{} {}", state.base_message, frame);
            }
        }

        self.refresh_log_content();
    }

            fn push_or_update_progress_log(&mut self, progress: &SpftProgress) {
            if let Some(previous_stage) = self.last_spft_stage.clone()
                && previous_stage != progress.stage {
                    self.finalize_spft_stage(&previous_stage);
                }

            self.last_spft_stage = Some(progress.stage.clone());

            let key = format!("spft:{}", progress.stage);
            let stage_label = spft_stage_label(&progress.stage);

            let message = format!(
                "[SPFT] {} {}",
                stage_label,
                spft_progress_label(progress.percent)
            );

            if let Some(index) = self.progress_line_indices.get(&key).copied()
                && let Some(line) = self.log_lines.get_mut(index) {
                    line.timestamp = current_timestamp();
                    line.message = message;
                    self.refresh_log_content();
                    return;
                }

            let index = self.log_lines.len();
            self.log_lines.push(LogLine {
                timestamp: current_timestamp(),
                message,
            });

            self.progress_line_indices.insert(key, index);

           self.refresh_log_content();
        }

fn finalize_last_spft_stage(&mut self) {
    if let Some(stage) = self.last_spft_stage.clone() {
        self.finalize_spft_stage(&stage);
    }
}

fn finalize_spft_stage(&mut self, stage: &str) {
    let key = format!("spft:{stage}");

    let Some(index) = self.progress_line_indices.get(&key).copied() else {
        return;
    };

    let stage_label = spft_stage_label(stage);
    let message = format!("[SPFT] {} {}", stage_label, spft_progress_label(100));

    if let Some(line) = self.log_lines.get_mut(index) {
        line.timestamp = current_timestamp();
        line.message = message;
    }

    self.refresh_log_content();
}

    fn push_blocked_firmware_check_logs(&mut self, check: &BlockedFirmwareCheck) {
        self.push_log(format!("온라인 차단 펌웨어 규칙 검사: {}", check.message));

        if !check.blocked_versions.is_empty() {
            self.push_log(format!(
                "차단 버전 목록 / {}: {}",
                check.model,
                check.blocked_versions.join(", ")
            ));
        }

        if check.blocked {
            self.push_log(
                "[!] 차단 펌웨어 감지: 설치/업데이트 실행 단계에서 이 펌웨어는 차단됩니다.",
            );
        }
    }

    fn push_firmware_result_logs(&mut self, info: &FirmwareInfo) {
        self.push_log("펌웨어 검사 완료");
        self.push_log(format!("[Image] 모델명: {}", info.model));

        if let Some(version) = &info.version {
            self.push_log(format!("[Image] 버전: {version}"));
        } else {
            self.push_log("[Image] 버전: 감지 실패");
        }

        self.push_log(format!("[Image] ROM 타입: {}", region_label(info.region)));

        if let Some(platform) = &info.platform {
            self.push_log(format!("[Image] 플랫폼: {platform}"));
        } else {
            self.push_log("[Image] 플랫폼: 감지 실패");
        }

        self.push_blocked_firmware_check_logs(&info.blocked_firmware_check);

        let Some(scatter_xml_info) = &info.scatter_xml_info else {
            self.push_log("scatter XML 파싱: 확인 불가");
            self.push_log("partition 목록 읽기: 확인 불가");
            self.push_log("partition 상세 정보 읽기: 확인 불가");
            self.push_log("필수 partition 검사: 확인 불가");
            self.push_log("patch plan 생성: 확인 불가");
            self.push_log("patch plan 적용: 확인 불가");
            self.push_log("patch 결과 재검증: 확인 불가");
            return;
        };

        self.push_log(format!(
            "scatter XML 파싱: 성공 / root: {} / size: {} bytes",
            scatter_xml_info.root_name, scatter_xml_info.xml_size
        ));

        self.push_log(format!(
            "partition 목록 읽기: 성공 / {}개",
            scatter_xml_info.partition_count
        ));

        self.push_log(format!(
            "partition 상세 정보 읽기: 성공 / {}개",
            scatter_xml_info.partitions.len()
        ));

        self.push_log(format!(
            "필수 partition 검사: {}",
            required_check_label(&scatter_xml_info.required_check)
        ));

        self.push_log(format!(
            "필수 partition 상세: {}",
            required_check_detail(&scatter_xml_info.required_check)
        ));

        self.push_log(format!(
            "patch plan 생성: 성공 / {}개",
            scatter_xml_info.patch_plans.len()
        ));

        self.push_log(format!(
            "patch plan 미리보기: {}",
            preview_patch_plans(&scatter_xml_info.patch_plans)
        ));

        self.push_log(format!(
            "patch plan 적용: 성공 / {}개",
            scatter_xml_info.patched_snapshots.len()
        ));

        self.push_log(format!(
            "patch 적용 미리보기: {}",
            preview_patched_snapshots(&scatter_xml_info.patched_snapshots)
        ));

        self.push_log(format!(
            "patch 결과 재검증: {}",
            patch_validation_summary(&scatter_xml_info.patch_validations)
        ));

        self.push_log(format!(
            "patch 결과 재검증 미리보기: {}",
            preview_patch_validations(&scatter_xml_info.patch_validations)
        ));

        for validation in &scatter_xml_info.patch_validations {
            for error in &validation.errors {
                self.push_log(format!("검증 오류 / {}: {error}", validation.title));
            }

            for warning in &validation.warnings {
                self.push_log(format!("검증 경고 / {}: {warning}", validation.title));
            }
        }
    }

    fn push_proinfo_backup_finished_logs(&mut self, result: &ProinfoReadbackResult) {
        let plan = &result.plan;

        self.push_log(format!("Root: {}", plan.root_dir.display()));
        self.push_log(format!("image 폴더: {}", plan.image_dir.display()));
        self.push_log(format!(
            "ROOT 경로에 SPFlashToolV6 준비 완료: {}",
            plan.embedded_tool_dir.display()
        ));
        self.push_log(format!("backup 폴더: {}", plan.backup_dir.display()));
        self.push_log(format!("proinfo 출력 경로: {}", plan.proinfo_out.display()));

        if result.proinfo_exists && result.proinfo_size > 0 {
            self.push_log(format!(
                "proinfo 파티션 추출 성공: {} / {} bytes",
                plan.proinfo_out.display(),
                result.proinfo_size
            ));
        } else {
            self.push_log(
                "proinfo 백업 실패: backup\\proinfo 파일이 생성되지 않았거나 크기가 0입니다.",
            );
        }

        self.push_log("[3단계] 태블릿 재부팅 중...");
    }
}

impl Drop for App {
    fn drop(&mut self) {
        cleanup_external_processes_on_exit();
    }
}

fn cleanup_external_processes_on_exit() {
    lpmbox_device::terminate_adb_fastboot_processes();
    try_kill_spflashtoolv6_for_file_unlock();
}

fn ensure_block_firmware_rules_for_flow(tx: &mpsc::Sender<ProinfoLiveEvent>) -> bool {
    let _ = tx.send(ProinfoLiveEvent::Log(
        "[Image] 펌웨어 버전 설치 금지 목록 조회를 생략합니다. 모델·플랫폼·LK 해시 검증은 계속 적용합니다.".to_string(),
    ));
    true
}

fn run_cable_integrity_check_for_flash(tx: &mpsc::Sender<ProinfoLiveEvent>) -> Result<(), String> {
    let mut last_log_at = std::time::Instant::now();
    lpmbox_device::run_cable_integrity_test(
        |message| {
            let _ = tx.send(ProinfoLiveEvent::Log(message));
        },
        |done, total| {
            if last_log_at.elapsed().as_millis() < 200 && done != total {
                return;
            }
            last_log_at = std::time::Instant::now();
            let percent = done * 100 / total;
            let done_mb = done / (1024 * 1024);
            let total_mb = total / (1024 * 1024);
            let _ = tx.send(ProinfoLiveEvent::Log(internal_spinner_message(
                "cable_test_progress",
                &format!("[케이블] 덤프 전송 중: {done_mb} / {total_mb} MB ({percent}%)"),
            )));
        },
    )
    .map_err(|err| err.to_string())
}

fn run_flash_flow(
    mode: InstallMode,
    image_dir: PathBuf,
    selected_country_code: Option<String>,
    tx: mpsc::Sender<ProinfoLiveEvent>,
) {
    if !ensure_block_firmware_rules_for_flow(&tx) {
        return;
    }

    if !ensure_mtk_driver_installed_for_flow(&tx) {
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[1단계] ADB 기기 감지 및 기기 정보 확인".to_string(),
    ));

    let tx_fb = tx.clone();
    lpmbox_device::reboot_from_fastboot_if_present(move |m| {
        let _ = tx_fb.send(ProinfoLiveEvent::Log(m));
    });

    let device = match lpmbox_device::probe_adb_device_for_android14_supported_rom(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }) {
        Ok(device) => device,
        Err(err) => {
            let message = if matches!(err, LpmError::SellerRomDetected(_)) {
                lpm_localized_lpm_error_message(&err)
            } else {
                format!("ADB 기기 확인 실패: {}", lpm_localized_lpm_error_message(&err))
            };
            let _ = tx.send(ProinfoLiveEvent::Error(message));
            return;
        }
    };

    if matches!(mode, InstallMode::ConvertWipe) {
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[2단계] image 폴더 검사 및 플래싱 준비".to_string(),
        ));
    } else {
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[2단계] image 폴더 기본 검사".to_string(),
        ));
    }

    let firmware = match lpmbox_firmware::inspect_firmware(&image_dir) {
        Ok(firmware) => firmware,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!("image 폴더 검사 실패: {err}")));
            return;
        }
    };

    let validation = match mode {
        InstallMode::RowUpdateKeepData | InstallMode::RowUpdateWipe =>
            validate_device_and_firmware_for_row_update_keep_data(&device, &firmware),
        _ => validate_device_and_firmware_for_convert_wipe(&device, &firmware),
    };
    let route_message = match validation {
        Ok(message) => message,
        Err(message) => {
            let _ = tx.send(ProinfoLiveEvent::Error(message));
            return;
        }
    };

    let _ = tx.send(ProinfoLiveEvent::Log(route_message));

    if device.android_major == Some(14) && matches!(mode, InstallMode::ConvertWipe) {
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[ADB] Android 14 지원 모델 계열의 PRC/ROW 전환을 허용합니다. LK·DTBO·scatter 검증 및 Fastboot 슬롯 A 검사는 계속 적용합니다. AVB/rollback 정상 부팅 여부는 별도 검증이 필요합니다."
                .to_string()
        ));
    }

    if let Err(err)=lpmbox_firmware::flash_plan::preflight_lk_before_device_changes(
        &image_dir,&firmware.model,firmware.region,
        firmware.version.as_deref(),mode,
        &mut |message|{ let _=tx.send(ProinfoLiveEvent::Log(message)); },
    ){
        let _=tx.send(ProinfoLiveEvent::Error(format!(
            "[LK 사전검사] 국가 코드 변경·기기 재부팅·플래싱 전에 설치를 중단했습니다: {err}"
        )));
        return;
    }

    let _cleanup = lpmbox_device::RoutineCleanup::default();
    if let Err(err) = run_cable_integrity_check_for_flash(&tx) {
        let _ = tx.send(ProinfoLiveEvent::Error(err));
        return;
    }

    let country_code = selected_country_code
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if !run_optional_country_proinfo_backup(&image_dir, country_code, &tx) {
        return;
    }

    if country_code.is_some() {
        remove_spft_log_folder_after_proinfo_backup(&tx);
    }

    let active_lk_readback = match rom_lk::backup_running_lk_if_required(
        &image_dir, &firmware, &tx
    ) {
        Ok(path) => path,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "활성 슬롯 LK 백업 실패, 플래싱 중단: {err}"
            )));
            return;
        }
    };

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[3단계] Flash Plan 준비 및 작업용 scatter/xml 생성".to_string(),
    ));

    let output_result = if let Some(lk_dump) = active_lk_readback.as_deref() {
        lpmbox_firmware::prepare_flash_plan_with_active_lk_log(
            &image_dir, mode, country_code, lk_dump,
            |message| { let _ = tx.send(ProinfoLiveEvent::Log(message)); },
        )
    } else {
        lpmbox_firmware::prepare_flash_plan_with_country_code_log(
            &image_dir, mode, country_code,
            |message| { let _ = tx.send(ProinfoLiveEvent::Log(message)); },
        )
    };
    let output = match output_result {
        Ok(output) => output,
        Err(err) => {
            let message=err.to_string();
            if message.contains("MT6835 전용으로 실제 부팅/서명이 검증된 LK 패치")
                || message.contains("모델별 LK 패치 필수") {
                let _=tx.send(ProinfoLiveEvent::Log(
                    "[LK 안전성 차단] image 폴더와 ADB 연결은 확인되었습니다. 연결 기기의 모델과 펌웨어에 대한 부팅·서명 검증 LK 패치가 없어 Flash Plan 생성을 중단했습니다. 다른 칩셋의 LK를 사용하거나 검증을 생략하지 않습니다.".into()
                ));
            }
            let _ = tx.send(ProinfoLiveEvent::Error(
                format!("플래싱 준비 실패: {message}")));
            return;
        }
    };

    for message in flash_prepared_log_messages(&output) {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[4단계] current slot A 설정".to_string(),
    ));

    let mut slot_route = lpmbox_device::SlotAStageRoute::AlreadyA;
    if let Err(err) = lpmbox_device::run_current_slot_a_stage_v2(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }).map(|route| { slot_route = route; }) {
        let err_text = err.to_string();

        if err_text.contains("Fastboot 기기 감지 실패")
            || err_text.contains("Fastboot 기기 감지 시간 초과")
        {
            let _ = tx.send(ProinfoLiveEvent::Error(
                "Fastboot 기기 감지 실패".to_string(),
            ));
        } else {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "current slot A 설정 실패: {err_text}"
            )));
        }

        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[5단계] ROM 설치".to_string(),
    ));

    if slot_route == lpmbox_device::SlotAStageRoute::AlreadyA {
    let preloader_watch = lpmbox_device::PreloaderWatch::start(45);
    if !preloader_watch.is_armed() {
        let _ = tx.send(ProinfoLiveEvent::Error(
            "PreLoader 감시 초기화 실패: USB/COM 감시가 준비되지 않아 안전을 위해 재부팅을 취소합니다.".to_string()
        ));
        return ;
    }
    lpmbox_device::trigger_rom_install_reboot_commands(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[6단계] MediaTek PreLoader 포트 감지".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("preloader_detect", "[Port] PreLoader 포트 감지 중... │"),
    ));

    let detect = preloader_watch.wait();
    if detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] 실기기 PreLoader 감지: {} / {}",
            detect.display_name.as_deref().unwrap_or("COM 포트 확인"),
            detect.method.as_deref().unwrap_or("Windows SetupAPI")
        )));
    }

    if !detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] PreLoader 검사 상세: {}",
            detect.method.as_deref().unwrap_or("활성 PreLoader COM 미발견")
        )));
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[안내] Android 재부팅에서 PreLoader USB가 나타나지 않는 기기는 전원을 완전히 끈 뒤 USB를 다시 연결해야 할 수 있습니다. 플래싱은 시작되지 않았습니다.".to_string()
        ));
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "PreLoader 포트 감지 실패: MediaTek PreLoader USB VCOM 포트를 찾지 못했습니다. 감지 문자열: {}",
            detect.checked_tokens.join(" / ")
        )));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("preloader_detect", "[Port] PreLoader 포트 감지 완료"),
    ));
    } else {
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[PreLoader] 4회 출현 완료, ADB 미연결 확인. 추가 재부팅/사후 슬롯 조회 없이 SPFlashToolV6 실행".to_string(),
        ));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[7단계] SPFlashToolV6 ROM 설치".to_string(),
    ));

    let result = lpmbox_spft::execute_firmware_download_streaming(&output.plan, |event| {
        let _ = tx.send(event);
    });

    match result {
        Ok(()) => {
            let completion = match mode {
                InstallMode::RowUpdateKeepData => ROW_KEEP_DATA_COMPLETE_LOG,
                InstallMode::RowUpdateWipe => ROW_WIPE_COMPLETE_LOG,
                _ => PRC_ROW_INSTALL_COMPLETE_LOG,
            };
            if mode != InstallMode::RowUpdateKeepData {
                let _ = tx.send(ProinfoLiveEvent::Log(FIRST_BOOT_GUIDE_LOG.to_string()));
            }
            let _ = tx.send(ProinfoLiveEvent::Log(completion.to_string()));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Log(FLASH_FAILURE_GUIDE_LOG.to_string()));
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "SPFlashToolV6 download 실패: {err}"
            )));
        }
    }
}

fn run_reinstall_wipe_flow(image_dir: PathBuf, tx: mpsc::Sender<ProinfoLiveEvent>) {
    let _cleanup = lpmbox_device::RoutineCleanup::default();

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[1단계] 사전 파일 준비".to_string(),
    ));

    if !ensure_block_firmware_rules_for_flow(&tx) {
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[2단계] MTK 드라이버 확인".to_string(),
    ));

    if !ensure_mtk_driver_installed_for_flow(&tx) {
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[3단계] image 폴더 기본 검사 및 image 파일 모델/플랫폼 확인".to_string(),
    ));

    let firmware = match lpmbox_firmware::inspect_firmware(&image_dir) {
        Ok(firmware) => firmware,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "image 폴더 검사 실패: {err}"
            )));
            return;
        }
    };

    let _ = tx.send(ProinfoLiveEvent::Log(format!(
        "[Image] 모델명: {}",
        firmware.model
    )));

    if let Some(version) = &firmware.version {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Image] 버전: {version}"
        )));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(format!(
        "[Image] ROM 타입: {}",
        region_label(firmware.region)
    )));

    if let Some(platform) = &firmware.platform {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Image] 플랫폼: {platform}"
        )));
    }

    if firmware.blocked_firmware_check.blocked {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "설치 금지 펌웨어입니다: {}",
            firmware.blocked_firmware_check.message
        )));
        return;
    }

    if let Err(err)=lpmbox_firmware::flash_plan::preflight_lk_before_device_changes(
        &image_dir,&firmware.model,firmware.region,
        firmware.version.as_deref(),InstallMode::ReinstallWipe,
        &mut |message|{ let _=tx.send(ProinfoLiveEvent::Log(message)); },
    ){
        let _=tx.send(ProinfoLiveEvent::Error(format!(
            "[LK 사전검사] 국가 코드 변경·기기 재부팅·플래싱 전에 설치를 중단했습니다: {err}"
        )));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[4단계] 기기 복구 준비".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[Recovery] 옵션 선택 페이지와 국가 코드 변경 없이 진행합니다.".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[Recovery] 데이터 유지/초기화 정책: 데이터 초기화".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[5단계] Flash Plan 준비 및 작업용 scatter/xml 생성".to_string(),
    ));
    let _ = tx.send(ProinfoLiveEvent::Log(
        "[Recovery LK] 일반 ROM 설치와 동일한 모델·지역·버전별 LK 패치 정책을 적용합니다.".to_string(),
    ));

    let output = match lpmbox_firmware::prepare_flash_plan_with_log(
        &image_dir,
        InstallMode::ReinstallWipe,
        |message| {
            let _ = tx.send(ProinfoLiveEvent::Log(message));
        },
    ) {
        Ok(output) => output,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!("기기 복구 준비 실패: {err}")));
            return;
        }
    };

    for message in flash_prepared_log_messages(&output) {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[Recovery] proinfo 파티션은 기기 복구 루틴에서 비활성화합니다.".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[6단계] MediaTek PreLoader 포트 감지 (제한 시간 45초)".to_string(),
    ));

    let preloader_watch = lpmbox_device::PreloaderWatch::start(45);
    if !preloader_watch.is_armed() {
        let _ = tx.send(ProinfoLiveEvent::Error(
            "PreLoader 감시 초기화 실패: USB/COM 감시가 준비되지 않아 안전을 위해 재부팅을 취소합니다.".to_string()
        ));
        return ;
    }
    lpmbox_device::trigger_rom_install_reboot_commands(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("preloader_detect", "[Port] PreLoader 포트 감지 중... (45초) │"),
    ));

    let detect = preloader_watch.wait();
    if detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] 실기기 PreLoader 감지: {} / {}",
            detect.display_name.as_deref().unwrap_or("COM 포트 확인"),
            detect.method.as_deref().unwrap_or("Windows SetupAPI")
        )));
    }

    if !detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] PreLoader 검사 상세: {}",
            detect.method.as_deref().unwrap_or("활성 PreLoader COM 미발견")
        )));
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[안내] Android 재부팅에서 PreLoader USB가 나타나지 않는 기기는 전원을 완전히 끈 뒤 USB를 다시 연결해야 할 수 있습니다. 플래싱은 시작되지 않았습니다.".to_string()
        ));
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "PreLoader 포트 감지 실패: MediaTek PreLoader USB VCOM 포트를 찾지 못했습니다. 감지 문자열: {}",
            detect.checked_tokens.join(" / ")
        )));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("preloader_detect", "[Port] PreLoader 포트 감지 완료"),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[7단계] SPFlashToolV6 ROM 설치".to_string(),
    ));

    let result = lpmbox_spft::execute_firmware_download_streaming(&output.plan, |event| {
        let _ = tx.send(event);
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(
                "[완료] 기기 복구 [데이터 초기화] 작업이 완료되었습니다.".to_string(),
            ));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Log(FLASH_FAILURE_GUIDE_LOG.to_string()));
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "SPFlashToolV6 기기 복구 실패: {err}"
            )));
        }
    }
}

fn run_mtk_driver_prepare_flow(tx: mpsc::Sender<ProinfoLiveEvent>) {
    let result = lpmbox_device::prepare_mtk_driver_package(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(
                "[Driver] MTK 드라이버 설치 파일 준비가 완료되었습니다.".to_string(),
            ));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "MTK 드라이버 설치 파일 준비 실패: {err}"
            )));
        }
    }
}

fn run_mtk_driver_install_flow(tx: mpsc::Sender<ProinfoLiveEvent>) {
    let result = lpmbox_device::install_mtk_driver(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(
                "[Driver] MTK 드라이버 설치 작업이 완료되었습니다.".to_string(),
            ));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "MTK 드라이버 설치 실패: {err}"
            )));
        }
    }
}

fn run_vc_runtime_install_flow(arch: &str, tx: mpsc::Sender<ProinfoLiveEvent>) {
    let result = lpmbox_device::install_vc_runtime(arch, |message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(format!(
                "[Runtime] Microsoft Visual C++ {arch} 런타임 설치 작업이 완료되었습니다."
            )));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "Microsoft Visual C++ 런타임 설치 실패: {err}"
            )));
        }
    }
}

fn run_country_reset_flow(
    image_dir: PathBuf,
    selected_country_code: String,
    tx: mpsc::Sender<ProinfoLiveEvent>,
) {
    if !ensure_block_firmware_rules_for_flow(&tx) {
        return;
    }

    if !ensure_mtk_driver_installed_for_flow(&tx) {
        return;
    }

    let country_code = normalize_selected_country_code(&selected_country_code);

    if country_code.len() != 2 {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "국가 코드 재설정 실패: 올바르지 않은 국가 코드입니다: {selected_country_code}"
        )));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[1단계] ADB 기기 감지 및 기기 정보 확인".to_string(),
    ));

    let tx_fb = tx.clone();
    lpmbox_device::reboot_from_fastboot_if_present(move |m| {
        let _ = tx_fb.send(ProinfoLiveEvent::Log(m));
    });

    if let Err(err) = lpmbox_device::probe_adb_device_for_convert_wipe(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }) {
        let message = if matches!(err, LpmError::SellerRomDetected(_)) {
            lpm_localized_lpm_error_message(&err)
        } else {
            format!("ADB 기기 확인 실패: {}", lpm_localized_lpm_error_message(&err))
        };
        let _ = tx.send(ProinfoLiveEvent::Error(message));
        return;
    }

    let mut cleanup = lpmbox_device::RoutineCleanup::with_usb_data_off(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[2단계] image 폴더 기본 검사".to_string(),
    ));

    if let Err(err) = lpmbox_firmware::inspect_firmware(&image_dir) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!("image 폴더 검사 실패: {err}")));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[3단계] 국가 코드 재설정용 재부팅 및 MediaTek PreLoader 포트 감지".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[4단계] proinfo 백업 및 선택한 국가 코드로 수정".to_string(),
    ));

    if !run_optional_country_proinfo_backup(&image_dir, Some(country_code.as_str()), &tx) {
        return;
    }

    remove_spft_log_folder_after_proinfo_backup(&tx);

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[5단계] proinfo 전용 Flash Plan 준비 및 작업용 scatter/xml 생성".to_string(),
    ));

    let output = match lpmbox_firmware::prepare_flash_plan_with_country_code_log(
        &image_dir,
        InstallMode::CountryReset,
        Some(country_code.as_str()),
        |message| {
            let _ = tx.send(ProinfoLiveEvent::Log(message));
        },
    ) {
        Ok(output) => output,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "국가 코드 재설정 플래싱 준비 실패: {err}"
            )));
            return;
        }
    };

    for message in flash_prepared_log_messages(&output) {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[6단계] 수정한 proinfo 플래싱용 재부팅".to_string(),
    ));

    let preloader_watch = lpmbox_device::PreloaderWatch::start(45);
    if !preloader_watch.is_armed() {
        let _ = tx.send(ProinfoLiveEvent::Error(
            "PreLoader 감시 초기화 실패: USB/COM 감시가 준비되지 않아 안전을 위해 재부팅을 취소합니다.".to_string()
        ));
        return ;
    }
    lpmbox_device::trigger_rom_install_reboot_commands(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[7단계] MediaTek PreLoader 포트 감지 (제한 시간 45초)".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("country_reset_preloader_detect", "[Port] PreLoader 포트 감지 중... (45초) │"),
    ));

    let detect = preloader_watch.wait();
    if detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] 실기기 PreLoader 감지: {} / {}",
            detect.display_name.as_deref().unwrap_or("COM 포트 확인"),
            detect.method.as_deref().unwrap_or("Windows SetupAPI")
        )));
    }

    if !detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] PreLoader 검사 상세: {}",
            detect.method.as_deref().unwrap_or("활성 PreLoader COM 미발견")
        )));
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[안내] Android 재부팅에서 PreLoader USB가 나타나지 않는 기기는 전원을 완전히 끈 뒤 USB를 다시 연결해야 할 수 있습니다. 플래싱은 시작되지 않았습니다.".to_string()
        ));
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "PreLoader 포트 감지 실패: MediaTek PreLoader USB VCOM 포트를 찾지 못했습니다. 감지 문자열: {}",
            detect.checked_tokens.join(" / ")
        )));
        return;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("country_reset_preloader_detect", "[Port] PreLoader 포트 감지 완료"),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[8단계] SPFlashToolV6 proinfo 파티션만 플래싱".to_string(),
    ));

    let result = lpmbox_spft::execute_firmware_download_streaming(&output.plan, |event| {
        let _ = tx.send(event);
    });

    match result {
        Ok(()) => {
            cleanup.restore_usb_mode(|message| {
                let _ = tx.send(ProinfoLiveEvent::Log(message));
            });
            let _ = tx.send(ProinfoLiveEvent::Log(format!(
                "[완료] 국가 코드 재설정 작업이 완료되었습니다: {country_code}"
            )));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "SPFlashToolV6 국가 코드 재설정 실패: {err}"
            )));
        }
    }
}

fn run_ota_disable_flow(tx: mpsc::Sender<ProinfoLiveEvent>) {
    let result = lpmbox_device::disable_ota_updates(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(
                "[완료] OTA(업데이트) 비활성화 작업이 완료되었습니다.".to_string(),
            ));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "OTA(업데이트) 비활성화 실패: {err}"
            )));
        }
    }
}

fn run_ota_enable_flow(tx: mpsc::Sender<ProinfoLiveEvent>) {
    let result = lpmbox_device::enable_ota_updates(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    match result {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(
                "[완료] OTA(업데이트) 활성화 작업이 완료되었습니다.".to_string(),
            ));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "OTA(업데이트) 활성화 실패: {err}"
            )));
        }
    }
}

fn ensure_mtk_driver_installed_for_flow(tx: &mpsc::Sender<ProinfoLiveEvent>) -> bool {
    match lpmbox_device::check_mtk_driver_installed() {
        Ok(true) => true,
        Ok(false) => {
            let _ = tx.send(ProinfoLiveEvent::Error(
                "[Driver] MediaTek 드라이버가 설치되어 있지 않습니다, MTK 드라이버 설치 후 다시 시도해주세요."
                    .to_string(),
            ));
            false
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "[Driver] MTK 드라이버 설치 여부 확인 실패: {err}"
            )));
            false
        }
    }
}

fn remove_spft_log_folder_after_proinfo_backup(tx: &mpsc::Sender<ProinfoLiveEvent>) {
    let spft_log_dir = lpmbox_core::app_paths::runtime_root()
        .join("backup")
        .join("spft_log");

    if !spft_log_dir.exists() {
        return;
    }

    match std::fs::remove_dir_all(&spft_log_dir) {
        Ok(()) => {
            let _ = tx.send(ProinfoLiveEvent::Log(format!(
                "[backup] Flash Plan 준비 전 spft_log 폴더를 제거했습니다: {}",
                spft_log_dir.display()
            )));
        }
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Log(format!(
                "[backup] spft_log 폴더 제거 실패: {} / {err}",
                spft_log_dir.display()
            )));
        }
    }
}

fn run_optional_country_proinfo_backup(
    image_dir: &Path,
    selected_country_code: Option<&str>,
    tx: &mpsc::Sender<ProinfoLiveEvent>,
) -> bool {
    let Some(country_code) = selected_country_code else {
        return true;
    };

    let country_code = normalize_selected_country_code(country_code);

    if country_code.is_empty() {
        return true;
    }

    let backup_dir = lpmbox_core::app_paths::runtime_root().join("backup");
    let root_backup_proinfo = backup_dir.join("proinfo");

    if let Err(err) = std::fs::create_dir_all(&backup_dir) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] backup 폴더 생성 실패: {} / {err}",
            backup_dir.display()
        )));
        return false;
    }

    if let Err(err) = remove_file_if_exists_with_retry(&root_backup_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] 기존 proinfo 백업 파일 제거 실패: {err}"
        )));
        return false;
    }

    let image_proinfo = image_dir.join("proinfo");

    if let Err(err) = remove_file_if_exists_with_retry(&image_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] image 폴더의 기존 proinfo 파일 제거 실패: {err}"
        )));
        return false;
    }

    let download_agent_proinfo = image_dir.join("download_agent").join("proinfo");

    if let Err(err) = remove_file_if_exists_with_retry(&download_agent_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] download_agent 폴더의 기존 proinfo 파일 제거 실패: {err}"
        )));
        return false;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] 국가 코드 변경을 위해 proinfo 파티션을 백업합니다.".to_string(),
    ));

    let prearmed_readback = match lpmbox_spft::PrearmedProinfoReadback::start(image_dir) {
        Ok(task) => task,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "[backup] SP Flash Tool 사전 대기 실패: {err}"
            )));
            return false;
        }
    };
    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] SP Flash Tool V6 proinfo 읽기 준비 완료: USB PreLoader 연결 대기 중".to_string()
    ));
    let preloader_watch = lpmbox_device::PreloaderWatch::start(45);
    if !preloader_watch.is_armed() {
        prearmed_readback.cancel();
        let _ = tx.send(ProinfoLiveEvent::Error(
            "PreLoader 감시 초기화 실패: USB/COM 감시가 준비되지 않아 안전을 위해 재부팅을 취소합니다.".to_string()
        ));
        return false;
    }
    lpmbox_device::trigger_rom_install_reboot_commands(|message| {
        let _ = tx.send(ProinfoLiveEvent::Log(message));
    });

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("backup_preloader_detect", "[backup] PreLoader 포트 감지 중... │"),
    ));

    let detect = preloader_watch.wait();
    if detect.detected {
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] 실기기 PreLoader 감지: {} / {}",
            detect.display_name.as_deref().unwrap_or("COM 포트 확인"),
            detect.method.as_deref().unwrap_or("Windows SetupAPI")
        )));
    }

    if !detect.detected {
        prearmed_readback.cancel();
        let _ = tx.send(ProinfoLiveEvent::Log(format!(
            "[Port] PreLoader 검사 상세: {}",
            detect.method.as_deref().unwrap_or("활성 PreLoader COM 미발견")
        )));
        let _ = tx.send(ProinfoLiveEvent::Log(
            "[안내] Android 재부팅에서 PreLoader USB가 나타나지 않는 기기는 전원을 완전히 끈 뒤 USB를 다시 연결해야 할 수 있습니다. 플래싱은 시작되지 않았습니다.".to_string()
        ));
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] proinfo 백업 실패: MediaTek PreLoader USB VCOM 포트를 찾지 못했습니다. 감지 문자열: {}",
            detect.checked_tokens.join(" / ")
        )));
        return false;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        internal_spinner_message("backup_preloader_detect", "[backup] PreLoader 포트 감지 완료"),
    ));

    let readback_result = prearmed_readback.finish(|event| {
        match event {
            ProinfoLiveEvent::Log(message) => {
                let _ = tx.send(ProinfoLiveEvent::Log(format!("[backup] {message}")));
            }

            ProinfoLiveEvent::Progress(mut progress) => {
                progress.stage = format!("[backup] {}", progress.stage);
                let _ = tx.send(ProinfoLiveEvent::Progress(progress));
            }

            ProinfoLiveEvent::Finished(_result) => {}

            ProinfoLiveEvent::Error(err) => {
                let _ = tx.send(ProinfoLiveEvent::Log(format!("[backup] {err}")));
            }
        }
    });

    try_kill_spflashtoolv6_for_file_unlock();

    let result = match readback_result {
        Ok(result) => result,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "[backup] proinfo 백업 실패: {err}"
            )));
            return false;
        }
    };

    wait_with_backup_spinner(
        tx,
        "backup_file_unlock_wait",
        "[backup] 백업 성공 후 파일 잠금 해제를 위해 5초 대기...",
        5,
    );

    if !result.proinfo_exists || result.proinfo_size == 0 {
        let _ = tx.send(ProinfoLiveEvent::Error(
            "[backup] proinfo 백업 실패: backup\\proinfo 파일이 생성되지 않았거나 크기가 0입니다."
                .to_string(),
        ));
        return false;
    }

    if let Err(err) = ensure_readback_proinfo_at_root_backup(
        &result.plan.proinfo_out,
        &root_backup_proinfo,
    ) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] proinfo 백업 파일 저장 실패: {err}"
        )));
        return false;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] proinfo 파티션 백업을 성공했습니다.".to_string(),
    ));

    let _ = tx.send(ProinfoLiveEvent::Log(format!(
        "[backup] 사용자가 선택한 국가 코드: {country_code}"
    )));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] proinfo의 국가 코드를 변경합니다.".to_string(),
    ));

    let patch_message = match patch_proinfo_country_file(&root_backup_proinfo, &country_code) {
        Ok(message) => message,
        Err(err) => {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "[backup] proinfo 국가 코드 변경 실패: {err}"
            )));
            return false;
        }
    };

    let _ = tx.send(ProinfoLiveEvent::Log(format!(
        "[backup] proinfo 국가 코드 변경 완료: {patch_message}"
    )));

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] 수정한 proinfo 파일을 image 폴더로 이동합니다.".to_string(),
    ));

    if let Err(err) = remove_file_if_exists_with_retry(&image_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] image 폴더의 기존 proinfo 파일 제거 실패: {err}"
        )));
        return false;
    }

    if let Err(err) = copy_file_with_retry(&root_backup_proinfo, &image_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] 수정한 proinfo 파일을 image 폴더로 이동하지 못했습니다: {err}"
        )));
        return false;
    }

    if let Err(err) = remove_file_if_exists_with_retry(&download_agent_proinfo, 20, 250) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] download_agent 폴더의 proinfo 파일 제거 실패: {err}"
        )));
        return false;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(
        "[backup] proinfo 파일에 국가 코드가 설정되었는지 확인합니다.".to_string(),
    ));

    if !verify_proinfo_country_file(&image_proinfo, &country_code)
        && let Err(err) = patch_proinfo_country_file(&image_proinfo, &country_code) {
            let _ = tx.send(ProinfoLiveEvent::Error(format!(
                "[backup] image 폴더 proinfo 국가 코드 재수정 실패: {err}"
            )));
            return false;
        }

    if !verify_proinfo_country_file(&root_backup_proinfo, &country_code) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] LPMBOX backup 폴더의 proinfo 파일에 국가 코드 {country_code}XX가 설정되지 않았습니다."
        )));
        return false;
    }

    if !verify_proinfo_country_file(&image_proinfo, &country_code) {
        let _ = tx.send(ProinfoLiveEvent::Error(format!(
            "[backup] image 폴더의 proinfo 파일에 국가 코드 {country_code}XX가 설정되지 않았습니다."
        )));
        return false;
    }

    let _ = tx.send(ProinfoLiveEvent::Log(format!(
        "[backup] proinfo 국가 코드 확인 완료: {country_code}XX"
    )));

    true
}

fn wait_with_backup_spinner(
    tx: &mpsc::Sender<ProinfoLiveEvent>,
    key: &'static str,
    message: &'static str,
    seconds: u64,
) {
    let total_ticks = seconds.saturating_mul(10).max(1);

    for tick in 0..total_ticks {
        let frame = UI_SPINNER_FRAMES[(tick as usize) % UI_SPINNER_FRAMES.len()];

        let _ = tx.send(ProinfoLiveEvent::Log(internal_spinner_message(
            key,
            &format!("{message} {frame}"),
        )));

        thread::sleep(Duration::from_millis(100));
    }

    let _ = tx.send(ProinfoLiveEvent::Log(internal_spinner_message(key, message)));
}

#[cfg(windows)]
fn try_kill_spflashtoolv6_for_file_unlock() {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let _ = Command::new("taskkill")
        .args(["/f", "/im", "SPFlashToolV6.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(not(windows))]
fn try_kill_spflashtoolv6_for_file_unlock() {}

fn ensure_readback_proinfo_at_root_backup(
    readback_proinfo: &Path,
    root_backup_proinfo: &Path,
) -> std::result::Result<(), String> {
    if same_existing_file_path(readback_proinfo, root_backup_proinfo) {
        return Ok(());
    }

    remove_file_if_exists_with_retry(root_backup_proinfo, 20, 250)?;
    copy_file_with_retry(readback_proinfo, root_backup_proinfo, 20, 250)?;

    Ok(())
}

fn same_existing_file_path(left: &Path, right: &Path) -> bool {
    let Ok(left) = std::fs::canonicalize(left) else {
        return false;
    };

    let Ok(right) = std::fs::canonicalize(right) else {
        return false;
    };

    left == right
}

fn remove_file_if_exists_with_retry(
    path: &Path,
    attempts: usize,
    delay_ms: u64,
) -> std::result::Result<(), String> {
    if !path.exists() {
        return Ok(());
    }

    let mut last_error = String::new();

    for _ in 0..attempts.max(1) {
        match std::fs::remove_file(path) {
            Ok(_) => return Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(err) => {
                last_error = err.to_string();
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }
    }

    Err(format!("{} / {last_error}", path.display()))
}

fn copy_file_with_retry(
    source: &Path,
    target: &Path,
    attempts: usize,
    delay_ms: u64,
) -> std::result::Result<(), String> {
    let mut last_error = String::new();

    for _ in 0..attempts.max(1) {
        match std::fs::copy(source, target) {
            Ok(_) => return Ok(()),
            Err(err) => {
                last_error = err.to_string();
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }
    }

    Err(format!(
        "{} → {} / {last_error}",
        source.display(),
        target.display()
    ))
}

fn write_file_with_retry(
    path: &Path,
    data: &[u8],
    attempts: usize,
    delay_ms: u64,
) -> std::result::Result<(), String> {
    let mut last_error = String::new();

    for _ in 0..attempts.max(1) {
        match std::fs::write(path, data) {
            Ok(_) => return Ok(()),
            Err(err) => {
                last_error = err.to_string();
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }
    }

    Err(format!("{} / {last_error}", path.display()))
}

fn normalize_selected_country_code(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphabetic())
        .take(2)
        .collect::<String>()
        .to_ascii_uppercase()
}

fn patch_proinfo_country_file(
    path: &Path,
    selected_country_code: &str,
) -> std::result::Result<String, String> {
    let country_code = normalize_selected_country_code(selected_country_code);

    if country_code.len() != 2 {
        return Err(format!("올바르지 않은 국가 코드입니다: {selected_country_code}"));
    }

    let mut data = std::fs::read(path)
        .map_err(|err| format!("{} 읽기 실패 / {err}", path.display()))?;

    let new_token = format!("{country_code}XX").into_bytes();

    let (index, old_token) = match find_proinfo_country_token(&data) {
        Some(result) => result,
        None => {
            if data.len() < PROINFO_COUNTRY_CODE_OFFSET + 4 {
                return Err(format!(
                    "proinfo 파일이 너무 작아 국가 코드 영역(0x{:X})에 접근할 수 없습니다.",
                    PROINFO_COUNTRY_CODE_OFFSET
                ));
            }
            let placeholder = data
                [PROINFO_COUNTRY_CODE_OFFSET..PROINFO_COUNTRY_CODE_OFFSET + 4]
                .to_vec();
            (PROINFO_COUNTRY_CODE_OFFSET, placeholder)
        }
    };

    data[index..index + 2].copy_from_slice(country_code.as_bytes());
    data[index + 2] = b'X';
    data[index + 3] = b'X';

    write_file_with_retry(path, &data, 20, 250)?;

    Ok(format!(
        "{} → {} / offset 0x{:X}",
        ascii_token_to_string(&old_token),
        ascii_token_to_string(&new_token),
        index
    ))
}

fn verify_proinfo_country_file(path: &Path, selected_country_code: &str) -> bool {
    let country_code = normalize_selected_country_code(selected_country_code);

    if country_code.len() != 2 {
        return false;
    }

    let Ok(data) = std::fs::read(path) else {
        return false;
    };

    let token = format!("{country_code}XX").into_bytes();

    data.windows(token.len()).any(|window| window == token.as_slice())
}

const PROINFO_COUNTRY_CODE_OFFSET: usize = 0x3C;

#[cfg(test)]
mod proinfo_country_patch_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static ID: AtomicU64 = AtomicU64::new(0);

    fn temp_proinfo(tag: &str, data: Vec<u8>) -> std::path::PathBuf {
        let n = ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "lpmbox_proinfo_{}_{tag}_{n}.bin",
            std::process::id()
        ));
        std::fs::write(&path, data).unwrap();
        path
    }

    fn with_country(bytes: &[u8]) -> Vec<u8> {
        let mut data = vec![0u8; 128];
        data[0x3C..0x40].copy_from_slice(bytes);
        data
    }

    #[test]
    fn normal_krxx_is_rewritten_to_user_selection() {
        let path = temp_proinfo("normal", with_country(b"KRXX"));
        let msg = patch_proinfo_country_file(&path, "US").unwrap();
        let out = std::fs::read(&path).unwrap();
        assert_eq!(&out[0x3C..0x40], b"USXX");
        assert!(msg.contains("0x3C"), "{msg}");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn empty_country_bytes_fall_back_to_0x3c() {
        let path = temp_proinfo("empty", with_country(&[0, 0, 0, 0]));
        patch_proinfo_country_file(&path, "US").unwrap();
        let out = std::fs::read(&path).unwrap();
        assert_eq!(&out[0x3C..0x40], b"USXX");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn lowercase_token_is_normalised_to_uppercase() {
        let path = temp_proinfo("lower", with_country(b"kRXX"));
        patch_proinfo_country_file(&path, "US").unwrap();
        let out = std::fs::read(&path).unwrap();
        assert_eq!(&out[0x3C..0x40], b"USXX");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn all_zero_file_falls_back_to_0x3c() {
        let path = temp_proinfo("zero", vec![0u8; 128]);
        patch_proinfo_country_file(&path, "US").unwrap();
        let out = std::fs::read(&path).unwrap();
        assert_eq!(&out[0x3C..0x40], b"USXX");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn only_country_bytes_change_on_normal_file() {
        let mut data = vec![0xAAu8; 128];
        data[0x3C..0x40].copy_from_slice(b"KRXX");
        let path = temp_proinfo("preserve", data);
        patch_proinfo_country_file(&path, "US").unwrap();
        let out = std::fs::read(&path).unwrap();
        assert_eq!(&out[0x3C..0x40], b"USXX");
        assert!(out[..0x3C].iter().all(|&b| b == 0xAA), "prefix changed");
        assert!(out[0x40..].iter().all(|&b| b == 0xAA), "suffix changed");
        let _ = std::fs::remove_file(path);
    }
}

fn find_proinfo_country_token(data: &[u8]) -> Option<(usize, Vec<u8>)> {
    for code in proinfo_country_code_candidates() {
        let token = format!("{code}XX").into_bytes();

        if let Some(index) = find_bytes(data, &token) {
            return Some((index, token));
        }
    }

    for i in 0..data.len().saturating_sub(3) {
        let bytes = &data[i..i + 4];
        if bytes[0].is_ascii_alphabetic()
            && bytes[1].is_ascii_alphabetic()
            && (bytes[2] == b'X' || bytes[2] == b'x')
            && (bytes[3] == b'X' || bytes[3] == b'x')
        {
            return Some((i, bytes.to_vec()));
        }
    }

    None
}

fn proinfo_country_code_candidates() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = ROM_COUNTRY_CODES
        .iter()
        .map(|entry| entry.code)
        .collect();

    for code in ["CN", "KR", "JP", "US", "ZA"] {
        if !codes.iter().any(|value| value.eq_ignore_ascii_case(code)) {
            codes.push(code);
        }
    }

    codes
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }

    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn ascii_token_to_string(token: &[u8]) -> String {
    String::from_utf8_lossy(token).to_string()
}

fn image_folder_mismatch_message() -> String {
    "[Image] 기기에 맞는 image 폴더가 아닙니다, 올바른 파일을 선택해서 다시 시도해주세요."
        .to_string()
}

fn normalize_lenovo_model_for_compare(model: &str) -> String {
    let upper = model.trim().to_ascii_uppercase();

    for known in [
        "TB375FC", "TB373FU", "TB365FC", "TB361FU", "TB335FC", "TB336FU",
    ] {
        if upper.contains(known) {
            return known.to_string();
        }
    }

    upper
}

fn is_same_or_convertible_lpmbox_model_pair(device_model: &str, image_model: &str) -> bool {
    let device = normalize_lenovo_model_for_compare(device_model);
    let image = normalize_lenovo_model_for_compare(image_model);

    if device.eq_ignore_ascii_case(&image) {
        return true;
    }

    matches!(
        (device.as_str(), image.as_str()),
        ("TB373FU", "TB375FC")
            | ("TB375FC", "TB373FU")
            | ("TB361FU", "TB365FC")
            | ("TB365FC", "TB361FU")
            | ("TB336FU", "TB335FC")
            | ("TB335FC", "TB336FU")
    )
}

fn android14_supported_pair_allowed(
    major: Option<u32>,
    device_model: &str,
    device_platform: &str,
    image_model: &str,
    image_platform: &str,
) -> bool {
    if major != Some(14) || !is_same_or_convertible_lpmbox_model_pair(device_model, image_model) {
        return false;
    }
    let models = [device_model.to_ascii_uppercase(), image_model.to_ascii_uppercase()];
    let mt6897 = models.iter().all(|m| matches!(m.as_str(), "TB375FC" | "TB373FU"))
        && device_platform.eq_ignore_ascii_case("MT6897")
        && image_platform.eq_ignore_ascii_case("MT6897");
    let mt6835 = models.iter().all(|m| matches!(m.as_str(), "TB335FC" | "TB336FU"))
        && device_platform.eq_ignore_ascii_case("MT6835")
        && image_platform.eq_ignore_ascii_case("MT6835");
    mt6897 || mt6835
}

fn validate_device_and_firmware_for_convert_wipe(
    device: &lpmbox_device::AdbDeviceProbe,
    firmware: &FirmwareInfo,
) -> Result<String, String> {
    let platform = firmware
        .platform
        .as_deref()
        .unwrap_or_default();

    if !device.platform.eq_ignore_ascii_case(platform) {
        return Err(image_folder_mismatch_message());
    }

    let device_model = normalize_lenovo_model_for_compare(&device.model);
    let image_model = normalize_lenovo_model_for_compare(&firmware.model);

    if !is_same_or_convertible_lpmbox_model_pair(&device_model, &image_model) {
        return Err(image_folder_mismatch_message());
    }

    if device.android_major == Some(14)
        && !android14_supported_pair_allowed(
            device.android_major, &device_model, &device.platform,
            &image_model, platform,
        )
    {
        return Err(
            "[Image] Android 14는 동일한 MT6897(TB375FC/TB373FU) 또는 MT6835(TB335FC/TB336FU) 모델 계열에서만 진행합니다."
                .to_string()
        );
    }

    match (device.region, firmware.region) {
        (RomRegion::Prc, RomRegion::Row) | (RomRegion::Row, RomRegion::Prc) => {
            Ok(format!(
                "[Image] 기기에 {}을 설치합니다.",
                region_label(firmware.region)
            ))
        }

        (RomRegion::Row, RomRegion::Row) => Err(
            "[Image] 2. ROW(글로벌롬) 펌웨어 업데이트 [데이터 유지]를 시도해주세요."
                .to_string(),
        ),

        (RomRegion::Prc, RomRegion::Prc) => Err(
            "[Image] LPMBOX는 PRC(중국 내수롬) 업데이트를 지원하지 않습니다.".to_string(),
        ),

        _ => Err(image_folder_mismatch_message()),
    }
}

fn validate_device_and_firmware_for_row_update_keep_data(
    device: &lpmbox_device::AdbDeviceProbe,
    firmware: &FirmwareInfo,
) -> Result<String, String> {
    let platform = firmware
        .platform
        .as_deref()
        .unwrap_or_default();

    if !device.platform.eq_ignore_ascii_case(platform) {
        return Err(image_folder_mismatch_message());
    }

    let device_model = normalize_lenovo_model_for_compare(&device.model);
    let image_model = normalize_lenovo_model_for_compare(&firmware.model);

    if !is_same_or_convertible_lpmbox_model_pair(&device_model, &image_model) {
        return Err(image_folder_mismatch_message());
    }
    if device.android_major == Some(14)
        && !android14_supported_pair_allowed(
            device.android_major, &device_model, &device.platform,
            &image_model, platform,
        )
    {
        return Err(
            "[Image] Android 14 ROW 업데이트는 동일한 MT6897/MT6835 지원 모델 계열에서만 진행합니다."
                .to_string()
        );
    }

    match (device.region, firmware.region) {
        (RomRegion::Row, RomRegion::Row) => {
            Ok("[Image] 기기의 ROW(글로벌롬) 버전을 업데이트합니다.".to_string())
        }

        (RomRegion::Prc, RomRegion::Prc) => Err(
            "[Image] LPMBOX는 PRC(중국 내수롬) 업데이트를 지원하지 않습니다.".to_string(),
        ),

        (RomRegion::Prc, RomRegion::Row) | (RomRegion::Row, RomRegion::Prc) => {
            Err("[Image] 1. PRC/ROW 설치 [데이터 초기화]를 시도해주세요.".to_string())
        }

        _ => Err(image_folder_mismatch_message()),
    }
}

fn flash_prepared_log_messages(output: &FlashPreparedOutput) -> Vec<String> {
    let plan = &output.plan;
    let mut messages = Vec::new();

    messages.push(format!("[Image] 모델명: {}", plan.model));

    if let Some(version) = &plan.image_version {
        messages.push(format!("[Image] 버전: {version}"));
    }

    messages.push(format!("[Image] ROM 타입: {}", region_label(plan.image_region)));
    messages.push(format!("[Image] 플랫폼: {}", plan.platform));

    messages.push(format!("[Plan] patch 변경 수: {}개", output.changed_count));

    messages.push(format!(
        "[Plan] 작업 scatter XML 재파싱: 성공 / root: {} / partition {}개",
        output.generated_scatter_info.root_name, output.generated_scatter_info.partition_count
    ));

    messages.push(format!(
        "[Plan] 데이터 유지 여부: {}",
        if plan.keep_user_data { "유지" } else { "초기화" }
    ));

    messages.push(format!(
        "[Plan] current slot stage 필요 여부: {}",
        yes_no(plan.requires_current_slot_stage)
    ));

    messages.push(format!(
        "[Plan] 기기 ADB 단계 필요 여부: {}",
        yes_no(plan.requires_device_stage)
    ));

    messages.push(format!(
        "[Plan] proinfo 패치 필요 여부: {}",
        yes_no(plan.requires_proinfo_patch)
    ));

    if let Some(validation) = &output.selected_patch_validation {
        for warning in &validation.warnings {
            messages.push(format!("검증 경고 / {}: {warning}", validation.title));
        }

        for error in &validation.errors {
            messages.push(format!("검증 오류 / {}: {error}", validation.title));
        }
    }

    messages
}

async fn check_firmware_worker(image_dir: PathBuf) -> Result<RomFirmwareCheckResult, String> {
    tokio::task::spawn_blocking(move || {
        let driver_check = lpmbox_device::check_mtk_driver_installed();

        let firmware = lpmbox_firmware::inspect_firmware(&image_dir)
            .map_err(|err| err.to_string())?;

        let (mtk_driver_installed, mtk_driver_error) = match driver_check {
            Ok(installed) => (Some(installed), None),
            Err(err) => (None, Some(err.to_string())),
        };

        Ok(RomFirmwareCheckResult {
            firmware,
            mtk_driver_installed,
            mtk_driver_error,
            vc_runtime_missing: lpmbox_device::missing_vc_runtimes(),
        })
    })
    .await
    .unwrap_or_else(|err| Err(format!("펌웨어 검사 작업 스레드 오류: {err}")))
}

async fn load_dashboard_snapshot_worker() -> (bool, Result<DashboardSnapshot, String>) {
    tokio::task::spawn_blocking(|| {

        let fastboot_present = lpmbox_device::fastboot_has_device();
        let result = match lpmbox_device::read_dashboard_device_info() {
            Ok(info) => Ok(DashboardSnapshot { info, fastboot_present }),

            Err(_) if fastboot_present => Ok(DashboardSnapshot {
                info: lpmbox_device::DashboardDeviceInfo::default(),
                fastboot_present,
            }),
            Err(err) => Err(err.to_string()),
        };
        (lpmbox_device::adb_server_running(), result)
    })
    .await
    .unwrap_or_else(|err| (false, Err(format!("대시보드 갱신 작업 스레드 오류: {err}"))))
}

fn map_in_threads<T: Send, R: Send, const N: usize>(items: [T; N], job: fn(T) -> R) -> [R; N] {
    std::thread::scope(|scope| {
        items
            .map(|item| scope.spawn(move || job(item)))
            .map(|thread| thread.join().expect("image thread"))
    })
}

fn build_loading_progress_handles(
    frames: &[Option<image_crate::RgbaImage>],
    dark: bool,
) -> Vec<iced::widget::image::Handle> {
    let mut stacked_image = image_crate::RgbaImage::from_pixel(
        LOADING_PROGRESS_SIZE,
        LOADING_PROGRESS_SIZE,
        if dark {
            image_crate::Rgba([0, 0, 0, 0])
        } else {
            image_crate::Rgba([255, 255, 255, 255])
        },
    );

    let mut handles = Vec::with_capacity(frames.len());

    for frame_image in frames.iter().flatten() {
        overlay_loading_progress_active_dot(&mut stacked_image, frame_image, dark);

        if let Some(handle) = loading_progress_handle_from_rgba(&stacked_image) {
            handles.push(handle);
        }
    }

    if handles.is_empty() {
        handles.push(if dark {
            dark_outline_png_handle(
                LOADING_PROGRESS_FRAME_01_BYTES,
                LOADING_PROGRESS_SIZE,
                LOADING_PROGRESS_SIZE,
            )
        } else {
            smooth_png_handle(
                LOADING_PROGRESS_FRAME_01_BYTES,
                LOADING_PROGRESS_SIZE,
                LOADING_PROGRESS_SIZE,
            )
        });
    }

    handles
}

fn load_loading_progress_active_dot_png(bytes: &'static [u8]) -> Option<image_crate::RgbaImage> {
    let image = image_crate::load_from_memory(bytes).ok()?.to_rgba8();

    let resized = image_crate::imageops::resize(
        &image,
        LOADING_PROGRESS_SIZE,
        LOADING_PROGRESS_SIZE,
        image_crate::imageops::FilterType::Lanczos3,
    );

    let mut active_only = image_crate::RgbaImage::from_pixel(
        LOADING_PROGRESS_SIZE,
        LOADING_PROGRESS_SIZE,
        image_crate::Rgba([0, 0, 0, 0]),
    );

    for y in 0..LOADING_PROGRESS_SIZE {
        for x in 0..LOADING_PROGRESS_SIZE {
            let pixel = *resized.get_pixel(x, y);
            let alpha = pixel.0[3];

            if alpha >= LOADING_PROGRESS_ACTIVE_ALPHA_THRESHOLD {
                active_only.put_pixel(x, y, image_crate::Rgba([0, 0, 0, alpha]));
            }
        }
    }

    Some(active_only)
}

fn overlay_loading_progress_active_dot(
    base: &mut image_crate::RgbaImage,
    layer: &image_crate::RgbaImage,
    dark: bool,
) {
    for y in 0..LOADING_PROGRESS_SIZE {
        for x in 0..LOADING_PROGRESS_SIZE {
            let src = *layer.get_pixel(x, y);

            if src.0[3] == 0 {
                continue;
            }

            let channel = if dark { 255 } else { 0 };
            base.put_pixel(
                x,
                y,
                image_crate::Rgba([channel, channel, channel, src.0[3]]),
            );
        }
    }
}

fn dark_outline_png_handle(
    bytes: &'static [u8],
    width: u32,
    height: u32,
) -> iced::widget::image::Handle {
    let Ok(image) = image_crate::load_from_memory(bytes) else {
        return iced::widget::image::Handle::from_bytes(bytes.to_vec());
    };
    let mut resized = image_crate::imageops::resize(
        &image.to_rgba8(),
        width,
        height,
        image_crate::imageops::FilterType::Triangle,
    );
    recolor_monochrome_icon_for_dark(&mut resized);
    iced::widget::image::Handle::from_rgba(width, height, resized.into_raw())
}

fn recolor_monochrome_icon_for_dark(image: &mut image_crate::RgbaImage) {
    for pixel in image.pixels_mut() {
        let [r, g, b, alpha] = pixel.0;
        let brightness = u16::from(r.max(g).max(b));
        let edge_alpha = u16::from(alpha) * (255 - brightness);
        let output_alpha = ((edge_alpha + 127) / 255) as u8;
        *pixel = image_crate::Rgba([255, 255, 255, output_alpha]);
    }
}

fn smooth_png_handle(bytes: &'static [u8], width: u32, height: u32) -> iced::widget::image::Handle {
    let Ok(image) = image_crate::load_from_memory(bytes) else {
        return iced::widget::image::Handle::from_bytes(bytes.to_vec());
    };

    let rgba = image.to_rgba8();

    let resized = image_crate::imageops::resize(
        &rgba,
        width,
        height,
        image_crate::imageops::FilterType::Triangle,
    );

    iced::widget::image::Handle::from_rgba(width, height, resized.into_raw())
}

fn loading_progress_handle_from_rgba(
    image: &image_crate::RgbaImage,
) -> Option<iced::widget::image::Handle> {
    Some(iced::widget::image::Handle::from_rgba(
        LOADING_PROGRESS_SIZE,
        LOADING_PROGRESS_SIZE,
        image.clone().into_raw(),
    ))
}

fn build_battery_progress_handle(level: Option<u8>) -> iced::widget::image::Handle {
    let size: u32 = 96;

    let Some(gray_ring) = load_battery_ring_png(BATTERY_RING_GRAY_BYTES, size) else {
        return iced::widget::image::Handle::from_bytes(Vec::new());
    };

    let Some(green_ring) = load_battery_ring_png(BATTERY_RING_GREEN_BYTES, size) else {
        return iced::widget::image::Handle::from_bytes(Vec::new());
    };

    let mut output = gray_ring;
    let level = level.unwrap_or(0).min(100);

    if level > 0 {
        let filled_angle = 360.0 * (level as f32 / 100.0);
        let center = size as f32 / 2.0;

        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 + 0.5 - center;
                let dy = y as f32 + 0.5 - center;

                let mut angle = dy.atan2(dx).to_degrees() + 90.0;

                if angle < 0.0 {
                    angle += 360.0;
                }

                if angle <= filled_angle {
                    let green_pixel = *green_ring.get_pixel(x, y);

                    if green_pixel.0[3] > 0 {
                        output.put_pixel(x, y, green_pixel);
                    }
                }
            }
        }
    }

    let mut cursor = std::io::Cursor::new(Vec::new());

    if image_crate::DynamicImage::ImageRgba8(output)
        .write_to(&mut cursor, image_crate::ImageFormat::Png)
        .is_err()
    {
        return iced::widget::image::Handle::from_bytes(Vec::new());
    }

    iced::widget::image::Handle::from_bytes(cursor.into_inner())
}

fn load_battery_ring_png(bytes: &'static [u8], size: u32) -> Option<image_crate::RgbaImage> {
    let image = image_crate::load_from_memory(bytes).ok()?.to_rgba8();

    Some(image_crate::imageops::resize(
        &image,
        size,
        size,
        image_crate::imageops::FilterType::Lanczos3,
    ))
}

fn build_log_text(log_lines: &[LogLine]) -> String {
    if log_lines.is_empty() {
        return lpm_translate_owned("로그가 없습니다.".to_string());
    }

    let start = log_lines.len().saturating_sub(LOG_VISIBLE_MAX_LINES);
    let visible_lines = &log_lines[start..];
    let mut text = String::new();

    if start > 0 {
        text.push_str(&lpm_omitted_log_message(start));
    }

    for line in visible_lines {
        if !text.is_empty() {
            text.push('\n');
        }

        let localized_message = lpm_translate_owned(line.message.clone());
        text.push_str(&format_log_message(&localized_message));
    }

    text
}

fn build_log_export_text(log_lines: &[LogLine]) -> String {
    if log_lines.is_empty() {
        return format!("{}\r\n", lpm_translate_owned("로그가 없습니다.".to_string()));
    }

    let mut text = log_lines
        .iter()
        .map(|line| lpm_translate_owned(line.message.clone()))
        .collect::<Vec<_>>()
        .join("\r\n");

    text.push_str("\r\n");
    text
}

fn build_log_display_rows(log_lines: &[LogLine]) -> Vec<String> {
    if log_lines.is_empty() {
        return vec![lpm_translate_owned("로그가 없습니다.".to_string())];
    }

    let start = log_lines.len().saturating_sub(LOG_VISIBLE_MAX_LINES);
    let visible_lines = &log_lines[start..];
    let mut rows = Vec::new();

    if start > 0 {
        rows.extend(split_log_display_message(&format_log_message(&lpm_omitted_log_message(start))));
    }

    for line in visible_lines {
        let localized_message = lpm_translate_owned(line.message.clone());
        rows.extend(split_log_display_message(&format_log_message(&localized_message)));
    }

    rows
}

fn split_log_display_message(message: &str) -> Vec<String> {
    let mut rows = Vec::new();

    for row in message.lines() {
        rows.push(row.to_string());
    }

    if rows.is_empty() {
        rows.push(String::new());
    }

    rows
}

fn format_log_message(message: &str) -> String {
    if message.contains("PC(노트북)와 연결한 태블릿의 잠금 해제")
        || message.contains("메시지 창 왼쪽 중간 체크 박스 체크")
        || message.contains("Allow(허용)")
    {
        return message.to_string();
    }

    visual_wrap(message, LOG_WRAP_CHARS)
}

fn internal_spinner_message(key: &str, message: &str) -> String {
    format!("{INTERNAL_SPINNER_PREFIX}{key}|{message}")
}

fn parse_spinner_log(message: &str) -> Option<(String, String)> {
    let rest = message.strip_prefix(INTERNAL_SPINNER_PREFIX)?;
    let (key, message) = rest.split_once('|')?;
    Some((key.to_string(), message.to_string()))
}

fn split_spinner_message(message: &str) -> (String, bool) {
    let trimmed = message.trim_end();

    for frame in UI_SPINNER_FRAMES {
        if let Some(base) = trimmed.strip_suffix(frame) {
            return (base.trim_end().to_string(), true);
        }
    }

    for frame in ["|", "/", "-", "\\"] {
        if let Some(base) = trimmed.strip_suffix(frame) {
            return (base.trim_end().to_string(), true);
        }
    }

    (message.to_string(), false)
}

fn error_is_usb_transport_related(message: &str) -> bool {
    if message.contains("플래싱 준비 실패")
        || message.contains("펌웨어 폴더")
        || message.contains("DTBO")
        || message.contains("LK 해시")
    {
        return false;
    }
    [
        "PreLoader 포트 감지 실패",
        "Fastboot 기기 감지 실패",
        "Fastboot 기기 감지 시간 초과",
        "USB ADB 기기가 감지되지",
        "NO_USB_ADB_DEVICE",
        "ADB USB 직접 연결 실패",
        "USB 장치",
        "COM 포트 감지 실패",
    ].iter().any(|pattern| message.contains(pattern))
}

fn is_usb_debugging_shell_error(message: &str) -> bool {
    message.contains("ADB shell 실패")
        || message.contains("Open session failed")
        || message.contains("got CLSE in response instead of OKAY")
        || message.contains("getprop ro.build.version.release")
}

const FIRST_BOOT_GUIDE_LOG: &str = "[안내] 첫 부팅은 몇 분 걸릴 수 있습니다. Can't load Android system 화면이 나오면 Factory data reset을 선택하고, 재부팅이 반복되면 기기 복구를 실행해주세요.";
const FLASH_FAILURE_GUIDE_LOG: &str = "[안내] 플래싱이 중간에 멈췄다면 태블릿이 켜지지 않거나 재부팅을 반복할 수 있습니다. 케이블이나 USB 포트를 바꾼 뒤 기기 복구를 실행해주세요.";
const PRC_ROW_INSTALL_COMPLETE_LOG: &str =
    "[완료] 1번 옵션 PRC/ROW ROM 기록 작업을 완료했습니다.";
const ROW_KEEP_DATA_COMPLETE_LOG: &str =
    "[완료] 2번 옵션 ROW(글로벌) 펌웨어 기록 [데이터 유지]를 완료했습니다.";
const ROW_WIPE_COMPLETE_LOG: &str =
    "[완료] 2번 옵션 ROW(글로벌) 펌웨어 기록 [데이터 초기화]를 완료했습니다.";

fn should_report_interrupted_flow(
    disconnected: bool,
    finished_this_tick: bool,
    flow_was_active: bool,
    last_outcome: Option<bool>,
) -> bool {
    disconnected && !finished_this_tick && flow_was_active
        && last_outcome != Some(true)
}

fn is_runtime_flow_completion_log(message: &str) -> bool {
    is_rom_routine_completion_log(message)
        || message.contains("[완료] 국가 코드 재설정 작업이 완료되었습니다")
        || message.contains("[완료] OTA(업데이트) 비활성화 작업이 완료되었습니다.")
        || message.contains("[완료] OTA(업데이트) 활성화 작업이 완료되었습니다.")
}

fn is_rom_routine_completion_log(message: &str) -> bool {
    let terminal = message.trim();
    terminal == PRC_ROW_INSTALL_COMPLETE_LOG
        || terminal == ROW_KEEP_DATA_COMPLETE_LOG
        || terminal == ROW_WIPE_COMPLETE_LOG
        || terminal == "[완료] 1번 옵션 PRC/ROW 펌웨어 설치 작업이 완료되었습니다."
        || terminal == "[완료] 2번 옵션 ROW(글로벌) 펌웨어 업데이트 [데이터 유지] 작업이 완료되었습니다."
        || message.contains("[완료] 기기 복구 [데이터 초기화] 작업이 완료되었습니다.")
}

fn normalize_log_message(message: &str) -> Option<String> {
    let trimmed = message.trim();

    if is_usb_debugging_shell_error(trimmed) {
        return Some("작업 오류: 개발자 옵션에서 'USB 디버깅'을 활성화로 설정한 다음 다시 시도해주세요.".to_string());
    }

    let hide_patterns = [
        "DA 파일:",
        "SPFlashToolV6.exe:",
        "flash.xml:",
        "SPFlashToolV6 download 실행 시작",
        "DA SLA Disabled",
        "Manifest file do not exists",
        "Manifast file do not exists",
        "SPFlashToolV6 작업 완료",
        "ADB USB 직접 연결 실패",
    ];

    if hide_patterns.iter().any(|pattern| trimmed.contains(pattern)) {
        return None;
    }

    Some(trimmed.to_string())
}

fn normalize_rom_label_for_option(value: &str) -> &'static str {
    let upper = value.trim().to_ascii_uppercase();

    if upper.contains("PRC") || upper.contains("중국") || upper.contains("내수") {
        "PRC"
    } else if upper.contains("ROW") || upper.contains("GLOBAL") || upper.contains("글로벌") {
        "ROW"
    } else {
        ""
    }
}

fn is_supported_lpmbox_model(model: &str) -> bool {
    let upper = model.trim().to_ascii_uppercase();

    [
        "TB375FC",
        "TB373FU",
        "TB365FC",
        "TB361FU",
        "TB335FC",
        "TB336FU",
    ]
    .iter()
    .any(|supported| upper.contains(supported))
}

#[derive(Debug, Clone, Copy)]
struct LpmRomFolderValidationState {
    image_model_bad: bool,
    connected_device_unknown: bool,
    connected_device_bad: bool,
    connected_device_image_mismatch: bool,
    battery_low: bool,
    blocked_firmware: bool,
    mtk_driver_missing: bool,
    vc_runtime_missing: bool,
}

impl LpmRomFolderValidationState {

    fn has_blocking_error_for_next_step(&self) -> bool {
        self.image_model_bad
            || self.connected_device_bad
            || self.connected_device_image_mismatch
            || self.battery_low
            || self.blocked_firmware
            || self.mtk_driver_missing
            || self.vc_runtime_missing
    }

    fn can_continue(&self) -> bool {
        !self.has_blocking_error_for_next_step()
    }
}

fn lpm_is_unknown_text(value: &str) -> bool {
    let value = value.trim();

    value.is_empty()
        || value == "알 수 없음"
        || value == "감지 전"
        || value.eq_ignore_ascii_case("unknown")
        || value.eq_ignore_ascii_case("unknown device")
        || value.eq_ignore_ascii_case("unknown model")
}

fn lpm_clean_display_value(value: &str) -> String {
    if lpm_is_unknown_text(value) {
        "알 수 없음".to_string()
    } else {
        value.trim().to_string()
    }
}

fn needs_old_firmware_consent(
    device_version: &str,
    image_version: Option<&str>,
    image_region: RomRegion,
) -> bool {
    if !device_version.contains("ZUX") {
        return false;
    }
    let Some(device) = extract_version_numbers(device_version) else { return false; };
    let Some(mut image) = extract_version_numbers(image_version.unwrap_or_default()) else {
        return false;
    };

    device >= vec![1, 5, 10, 103]
        && if image_region == RomRegion::Prc {
            if image[0] >= 16 {
                image[0] -= 16;
            }
            image < device
        } else {
            image <= vec![17, 5, 10, 57]
        }
}

fn firmware_version_is_lower(image_version: Option<&str>, device_version: &str) -> bool {
    let Some(image_numbers) = extract_version_numbers(image_version.unwrap_or_default()) else {
        return false;
    };

    let Some(device_numbers) = extract_version_numbers(device_version) else {
        return false;
    };

    image_numbers < device_numbers
}

fn extract_version_numbers(value: &str) -> Option<Vec<u32>> {
    let (_, version) = value[value.find("ZU")?..].split_once('_')?;
    let numbers = version
        .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .next()?
        .split('.')
        .filter_map(|number| number.parse().ok())
        .collect::<Vec<_>>();

    (!numbers.is_empty()).then_some(numbers)
}

fn spft_stage_label(stage: &str) -> String {
    stage.to_string()
}

fn spft_progress_label(percent: u8) -> String {
    format!("({}%)", percent.min(100))
}

fn lpm_nav_rom_validation_log_style(theme: &Theme) -> container::Style {
    let c = lpm_shell_palette(theme);
    container::Style {
        background: Some(Background::Color(c.subtle)),
        text_color: Some(c.text),
        ..container::Style::default()
    }
}

fn lpm_nav_disabled_next_button_style(
    _theme: &Theme,
    _status: iced::widget::button::Status,
) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb8(148, 148, 148))),
        text_color: Color::from_rgb8(255, 255, 255),
        border: iced::Border {
            radius: 4.0.into(),
            ..iced::Border::default()
        },
        ..button::Style::default()
    }
}

fn lpm_nav_rom_status_card_style(theme: &Theme, has_error: bool) -> container::Style {
    if has_error {
        let mut card = lpm_nav_rom_error_card_style(theme);
        card.border.radius = 14.0.into();
        card
    } else {
        lpm_shell_card(theme, 14.0)
    }
}

fn lpm_nav_rom_option_card_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 12.0)
}

fn lpm_nav_rom_country_popup_card_style(theme: &Theme) -> container::Style {
    let mut style = lpm_shell_card(theme, 18.0);

    style.shadow = iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.22),
        offset: iced::Vector::new(0.0, 8.0),
        blur_radius: 24.0,
    };
    style
}

fn lpm_nav_rom_country_popup_scrim_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.35))),
        ..container::Style::default()
    }
}

fn lpm_nav_dashboard_update_popup_card_style(theme: &Theme) -> container::Style {
    let mut style = lpm_shell_card(theme, 8.0);

    style.shadow = iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
        offset: iced::Vector::new(0.0, 8.0),
        blur_radius: 24.0,
    };
    style
}

fn lpm_nav_dashboard_update_popup_scrim_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.48))),
        ..container::Style::default()
    }
}

fn lpm_nav_mtk_driver_popup_card_style(theme: &Theme) -> container::Style {
    let mut style = lpm_shell_card(theme, 13.0);

    style.shadow = iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.30),
        offset: iced::Vector::new(0.0, 8.0),
        blur_radius: 26.0,
    };
    style
}

fn lpm_nav_mtk_driver_popup_scrim_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.48))),
        ..container::Style::default()
    }
}

fn lpm_nav_rom_routine_row_disabled_style(theme: &Theme) -> container::Style {
    let c = lpm_shell_palette(theme);
    let dark = c.page.r + c.page.g + c.page.b < 1.55;
    container::Style {
        background: Some(Background::Color(if dark { Color::from_rgb8(82, 42, 45) }
                                             else { Color::from_rgb8(255, 235, 235) })),
        text_color: Some(if dark { Color::from_rgb8(255, 207, 207) }
                         else { Color::from_rgb8(120, 45, 45) }),
        border: iced::Border {
            radius: 14.0.into(), width: 1.0,
            color: if dark { Color::from_rgb8(152, 78, 83) }
                   else { Color::from_rgb8(238, 150, 150) },
        },
        ..container::Style::default()
    }
}

fn lpm_nav_rom_routine_row_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 14.0)
}

fn lpm_nav_rom_chevron_accent_style(theme: &Theme) -> container::Style {
    let accent = lpm_shell_palette(theme).accent;
    container::Style {
        background: Some(Background::Color(accent)),
        border: iced::Border {
            radius: 12.0.into(),
            ..iced::Border::default()
        },
        ..container::Style::default()
    }
}

fn lpm_nav_rom_routine_slide_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 14.0)
}

fn lpm_nav_flat_button_style(
    theme: &Theme,
    _status: iced::widget::button::Status,
) -> button::Style {
    button::Style {
        background: None, text_color: lpm_shell_palette(theme).text,
        border: iced::Border::default(), ..button::Style::default()
    }
}

fn lpm_nav_rom_select_card_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 14.0)
}

fn lpm_nav_rom_step_panel_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 14.0)
}

fn lpm_nav_rom_step_card_style(theme: &Theme) -> container::Style {
    
    lpm_shell_card(theme, 12.0)
}

fn lpm_nav_rom_error_card_style(theme: &Theme) -> container::Style {
    let c = lpm_shell_palette(theme);
    let dark = c.page.r + c.page.g + c.page.b < 1.55;
    container::Style {
        background: Some(Background::Color(if dark { Color::from_rgb8(74, 38, 42) }
                                             else { Color::from_rgb8(255, 246, 246) })),
        text_color: Some(if dark { Color::from_rgb8(255, 204, 204) }
                         else { Color::from_rgb8(122, 32, 32) }),
        border: iced::Border {
            radius: 12.0.into(), width: 1.0,
            color: if dark { Color::from_rgb8(151, 83, 83) }
                   else { Color::from_rgb8(240, 198, 198) },
        },
        ..container::Style::default()
    }
}

fn lpm_nav_language_pick_list_style(
    theme: &Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style {
    let c = lpm_shell_palette(theme);
    let dark = c.page.r + c.page.g + c.page.b < 1.55;
    let active = iced::widget::pick_list::Style {
        text_color: c.text, placeholder_color: c.muted, handle_color: c.text,
        background: Background::Color(if dark { c.subtle } else { Color::from_rgb8(227,227,227) }),
        border: iced::Border { radius: 7.0.into(), width: 1.0, color: c.border },
    };
    match status {
        iced::widget::pick_list::Status::Active => active,
        iced::widget::pick_list::Status::Hovered |
        iced::widget::pick_list::Status::Opened { .. } =>
            iced::widget::pick_list::Style {
                background: Background::Color(if dark { c.panel } else { Color::from_rgb8(227,227,227) }),
                ..active
            },
    }
}

fn lpm_nav_language_pick_list_menu_style(theme: &Theme) -> iced::widget::overlay::menu::Style {
    let c = lpm_shell_palette(theme);
    iced::widget::overlay::menu::Style {
        background: Background::Color(c.panel),
        border: iced::Border { radius: 8.0.into(), width: 1.0, color: c.border },
        text_color: c.text, selected_text_color: c.text,
        selected_background: Background::Color(c.subtle),
        shadow: iced::Shadow::default(),
    }
}

fn lpm_nav_settings_move_button_style(
    _theme: &Theme,
    _status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: Some(Background::Color(Color::from_rgb8(84, 91, 241))),
        text_color: Color::from_rgb8(255, 255, 255),
        border: iced::Border {
            radius: 0.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        shadow: iced::Shadow {
            color: Color::TRANSPARENT,
            offset: iced::Vector::new(0.0, 0.0),
            blur_radius: 0.0,
        },
        ..iced::widget::button::Style::default()
    }
}
fn lpm_nav_rom_card_button_style(
    theme: &Theme,
    _status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: None,
        text_color: lpm_shell_palette(theme).text,
        border: iced::Border::default(),
        ..iced::widget::button::Style::default()
    }
}

#[derive(Clone, Copy)]
struct LpmShellPalette {
    page: Color,
    panel: Color,
    subtle: Color,
    text: Color,
    muted: Color,
    border: Color,
    accent: Color,
}
fn lpm_shell_palette(theme: &Theme) -> LpmShellPalette {
    let p = theme.palette();
    let dark = p.background.r + p.background.g + p.background.b < 1.55;
    LpmShellPalette {
        page: p.background,
        panel: if dark { Color::from_rgb8(32, 31, 38) }
               else { Color::from_rgb8(255, 255, 255) },
        subtle: if dark { Color::from_rgb8(42, 41, 48) }
                else { Color::from_rgb8(239, 239, 246) },
        text: p.text,
        muted: if dark { Color::from_rgb8(199, 197, 208) }
               else { Color::from_rgb8(113, 116, 130) },
        border: if dark { Color::from_rgb8(71, 70, 79) }
                else { Color::from_rgb8(222, 225, 236) },
        accent: p.primary,
    }
}
fn lpm_shell_card(theme: &Theme, radius: f32) -> container::Style {
    let colors = lpm_shell_palette(theme);
    container::Style {
        background: Some(Background::Color(colors.panel)),
        text_color: Some(colors.text),
        border: iced::Border {
            radius: radius.into(),
            width: 1.0,
            color: colors.border,
        },
        ..container::Style::default()
    }
}
fn lpm_nav_divider_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(lpm_shell_palette(theme).border)),
        ..container::Style::default()
    }
}
async fn check_program_update_worker(
    current_version: String,
) -> Result<ProgramUpdateCheckResult, String> {
    tokio::task::spawn_blocking(move || check_program_update_blocking(&current_version))
        .await
        .unwrap_or_else(|err| Err(err.to_string()))
}

fn check_program_update_blocking(current_version: &str) -> Result<ProgramUpdateCheckResult, String> {
    let mut response = ureq::get(LPMBOX_RELEASES_API_URL)
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .header("User-Agent", "LPMBox")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| format!("GitHub 릴리즈 정보를 가져오지 못했습니다: {err}"))?;

    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| format!("GitHub 응답을 읽지 못했습니다: {err}"))?;

    let releases: serde_json::Value = serde_json::from_str(&body)
        .map_err(|err| format!("GitHub 응답 JSON 파싱 실패: {err}"))?;

    let releases = releases
        .as_array()
        .ok_or_else(|| "GitHub 릴리즈 응답 형식이 예상과 다릅니다.".to_string())?;

    let mut latest_tag: Option<String> = None;
    let mut latest_url: Option<String> = None;
    let mut latest_asset_name: Option<String> = None;
    let mut latest_version: Option<semver::Version> = None;

    for release in releases {
        if release
            .get("draft")
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
        {
            continue;
        }

        if release
            .get("prerelease")
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
        {
            continue;
        }

        let Some(tag) = release.get("tag_name").and_then(|value| value.as_str()) else {
            continue;
        };

        let Some(parsed) = parse_lpm_version(tag) else {
            continue;
        };

        if latest_version.as_ref().is_none_or(|version| parsed > *version) {
            latest_version = Some(parsed);
            latest_tag = Some(tag.to_string());
            latest_url = release
                .get("html_url")
                .and_then(|value| value.as_str())
                .map(ToOwned::to_owned);
            latest_asset_name = release
                .get("assets")
                .and_then(|value| value.as_array())
                .and_then(|assets| find_lpm_release_zip_asset_name(assets.as_slice()));
        }
    }

    let latest_version_text = latest_tag
        .clone()
        .ok_or_else(|| "확인 가능한 LPMBox 릴리즈 버전을 찾지 못했습니다.".to_string())?;

    let current_parsed = parse_lpm_version(current_version)
        .ok_or_else(|| format!("현재 버전 값을 해석하지 못했습니다: {current_version}"))?;

    let latest_parsed = latest_version
        .ok_or_else(|| "최신 릴리즈 버전을 해석하지 못했습니다.".to_string())?;

    Ok(ProgramUpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest_version_text,
        update_available: latest_parsed > current_parsed,
        release_url: latest_url.unwrap_or_else(|| LPMBOX_RELEASES_URL.to_string()),
        asset_name: latest_asset_name,
    })
}

fn find_lpm_release_zip_asset_name(assets: &[serde_json::Value]) -> Option<String> {
    let mut candidates: Vec<(i32, String)> = Vec::new();

    for asset in assets {
        let Some(name) = asset.get("name").and_then(|value| value.as_str()) else {
            continue;
        };

        let lower = name.to_ascii_lowercase();

        if !lower.ends_with(".zip") || lower.contains("source") {
            continue;
        }

        let mut score = 0;

        if lower.contains("lpmbox") {
            score += 10;
        }

        for token in ["win", "windows", "x64", "amd64", "x86", "x86-x64", "x86_x64"] {
            if lower.contains(token) {
                score += 2;
            }
        }

        candidates.push((score, name.to_string()));
    }

    candidates.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    candidates.into_iter().map(|(_, name)| name).next()
}

fn parse_lpm_version(value: &str) -> Option<semver::Version> {
    let start = value.find(|ch: char| ch.is_ascii_digit())?;
    let mut candidate = String::new();

    for ch in value[start..].chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '+') {
            candidate.push(ch);
        } else {
            break;
        }
    }

    if candidate.is_empty() {
        return None;
    }

    let (core, suffix) = split_semver_suffix(&candidate);
    let mut parts = core.split('.').collect::<Vec<_>>();

    while parts.len() < 3 {
        parts.push("0");
    }

    if parts.len() > 3 {
        return None;
    }

    let normalized = format!("{}{}", parts.join("."), suffix);
    semver::Version::parse(&normalized).ok()
}

fn split_semver_suffix(value: &str) -> (&str, &str) {
    let dash = value.find('-');
    let plus = value.find('+');

    match (dash, plus) {
        (Some(left), Some(right)) => {
            let index = left.min(right);
            (&value[..index], &value[index..])
        }
        (Some(index), None) | (None, Some(index)) => (&value[..index], &value[index..]),
        (None, None) => (value, ""),
    }
}

fn current_timestamp() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

fn preview_patch_plans(plans: &[PatchPlan]) -> String {
    if plans.is_empty() {
        return "-".to_string();
    }

    plans
        .iter()
        .map(|plan| {
            let status = if plan.available { "사용 가능" } else { "사용 불가" };

            let warning_text = if plan.warnings.is_empty() {
                "".to_string()
            } else {
                format!(", 경고 {}개", plan.warnings.len())
            };

            format!(
                "{}: {} / actions {}개{}",
                plan.title,
                status,
                plan.actions.len(),
                warning_text
            )
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn preview_patched_snapshots(snapshots: &[PatchedPartitionSnapshot]) -> String {
    if snapshots.is_empty() {
        return "-".to_string();
    }

    snapshots
        .iter()
        .map(|snapshot| {
            let status = if snapshot.available { "적용됨" } else { "미적용" };

            format!(
                "{}: {} / 변경 {}개",
                snapshot.title, status, snapshot.changed_count
            )
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn patch_validation_summary(validations: &[PatchValidationResult]) -> String {
    if validations.is_empty() {
        return "확인 불가".to_string();
    }

    let passed_count = validations
        .iter()
        .filter(|validation| validation.passed)
        .count();

    let failed_count = validations.len().saturating_sub(passed_count);

    if failed_count == 0 {
        format!("성공 / {}개 모두 통과", validations.len())
    } else {
        format!("실패 / 통과 {}개 / 실패 {}개", passed_count, failed_count)
    }
}

fn preview_patch_validations(validations: &[PatchValidationResult]) -> String {
    if validations.is_empty() {
        return "-".to_string();
    }

    validations
        .iter()
        .map(|validation| {
            let status = if validation.passed { "통과" } else { "실패" };

            let error_text = if validation.errors.is_empty() {
                "".to_string()
            } else {
                format!(", 오류 {}개", validation.errors.len())
            };

            let warning_text = if validation.warnings.is_empty() {
                "".to_string()
            } else {
                format!(", 경고 {}개", validation.warnings.len())
            };

            format!(
                "{}: {}{}{}",
                validation.title, status, error_text, warning_text
            )
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn required_check_label(check: &RequiredPartitionCheck) -> &'static str {
    if check.all_required_ok { "성공" } else { "누락 있음" }
}

fn required_check_detail(check: &RequiredPartitionCheck) -> String {
    if check.all_required_ok {
        return format!(
            "proinfo={}, userdata={}, super={}, boot_ab={}, vendor_boot_ab={}, init_boot_ab={}, vbmeta_ab={}, vbmeta_system_ab={}, vbmeta_vendor_ab={}, lk_ab={}, dtbo_ab={}",
            yes_no(check.has_proinfo),
            yes_no(check.has_userdata),
            yes_no(check.has_super),
            yes_no(check.has_boot_ab),
            yes_no(check.has_vendor_boot_ab),
            yes_no(check.has_init_boot_ab),
            yes_no(check.has_vbmeta_ab),
            yes_no(check.has_vbmeta_system_ab),
            yes_no(check.has_vbmeta_vendor_ab),
            yes_no(check.has_lk_ab),
            yes_no(check.has_dtbo_ab),
        );
    }

    format!("누락: {}", check.missing_partitions.join(", "))
}

fn visual_wrap(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return text.to_string();
    }

    let mut result = String::new();
    let mut count = 0usize;

    for ch in text.chars() {
        if ch == '\n' {
            result.push(ch);
            count = 0;
            continue;
        }

        if count >= max_chars {
            result.push('\n');
            count = 0;
        }

        result.push(ch);
        count += 1;
    }

    result
}

fn compact_text(text: &str, max_chars: usize) -> String {
    let char_count = text.chars().count();

    if char_count <= max_chars {
        return text.to_string();
    }

    let keep_front = max_chars / 2;
    let keep_back = max_chars.saturating_sub(keep_front + 5);

    let front: String = text.chars().take(keep_front).collect();

    let back: String = text
        .chars()
        .rev()
        .take(keep_back)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    format!("{front} ... {back}")
}

fn yes_no(value: bool) -> &'static str {
    if value { "있음" } else { "없음" }
}

fn region_label(region: RomRegion) -> &'static str {
    match region {
        RomRegion::Prc => "PRC(중국 내수롬)",
        RomRegion::Row => "ROW(글로벌롬)",
        RomRegion::Unknown => "Unknown",
    }
}

#[cfg(test)]
mod lpm_i18n_tests {
    use super::*;

    #[test]
    fn initial_language_prefers_saved_config() {
        let (lang, source) = resolve_initial_language_option(Some("ja"), Some("ko-KR"));
        assert_eq!(lang, LanguageOption::Japanese);
        assert_eq!(source, InitialLanguageSource::SavedConfig);
    }

    #[test]
    fn initial_language_uses_os_locale_when_no_saved_config() {
        let (lang, source) = resolve_initial_language_option(None, Some("ko-KR"));
        assert_eq!(lang, LanguageOption::Korean);
        assert_eq!(source, InitialLanguageSource::WindowsOsLocale);

        let (lang, source) = resolve_initial_language_option(None, Some("ja-JP"));
        assert_eq!(lang, LanguageOption::Japanese);
        assert_eq!(source, InitialLanguageSource::WindowsOsLocale);
    }

    #[test]
    fn initial_language_falls_back_to_english_for_unsupported_locale() {
        let (lang, source) = resolve_initial_language_option(None, Some("fr-FR"));
        assert_eq!(lang, LanguageOption::English);
        assert_eq!(source, InitialLanguageSource::DefaultEnglish);
    }

    #[test]
    fn saved_language_code_aliases_are_supported() {
        assert_eq!(LanguageOption::from_code("ko-KR"), Some(LanguageOption::Korean));
        assert_eq!(LanguageOption::from_code("zh-TW"), Some(LanguageOption::TraditionalChinese));
        assert_eq!(LanguageOption::from_code("jp"), Some(LanguageOption::Japanese));
        assert_eq!(LanguageOption::from_code("es"), Some(LanguageOption::Spanish));
    }

    #[test]
    fn canonical_language_codes_are_written() {
        assert_eq!(LanguageOption::Japanese.code(), "jp");
        assert_eq!(LanguageOption::TraditionalChinese.code(), "zh-TW");
    }

    #[test]
    fn simplified_chinese_locales_fall_back_to_english() {
        assert_eq!(LanguageOption::from_locale("zh-CN"), Some(LanguageOption::English));
        assert_eq!(LanguageOption::from_locale("zh-Hans"), Some(LanguageOption::English));
        assert_eq!(LanguageOption::from_locale("zh-TW"), Some(LanguageOption::TraditionalChinese));
    }

    #[test]
    fn localization_purity_gate_removes_hangul_for_non_korean_languages() {
        for language in LANGUAGE_OPTIONS {
            if language.is_korean() {
                continue;
            }

            let output = lpm_translate_for(language, "ADB 기기 확인 실패: TB375FC".to_string());
            assert!(!contains_hangul(&output));
            assert!(output.contains("TB375FC"));
        }
    }

    #[test]
    fn spinner_control_messages_never_use_public_marker_text() {
        let message = internal_spinner_message("preloader_detect", "PreLoader");
        let public_marker = ["__", "SPINNER", "__"].concat();
        assert!(!message.contains(&public_marker));
        assert_eq!(
            parse_spinner_log(&message),
            Some(("preloader_detect".to_string(), "PreLoader".to_string()))
        );
    }

    #[test]
    fn v312_runtime_messages_are_fully_localized() {
        let messages = [
            "[ADB] adb reboot 1회 실행 중...",
            "[ADB] adb reboot 1회 실행 완료",
            "[ADB] adb reboot 1회 실행 실패, Fastboot 명령을 계속 시도합니다.",
            "[Fastboot] fastboot reboot 1회 실행 중...",
            "[Fastboot] fastboot reboot 1회 실행 완료",
            "[Fastboot] fastboot reboot 1회 실행 실패, PreLoader 감지를 계속합니다.",
            "온라인 차단 펌웨어 규칙 검사: TB375FC 차단 펌웨어 규칙을 온라인에서 확인하지 못했습니다.",
            "온라인 차단 펌웨어 규칙 검사: TB375FC ZUI_17.5.10.060_ST 버전은 설치 금지 목록에 포함되어 있지 않습니다.",
        ];

        for language in LANGUAGE_OPTIONS {
            if language.is_korean() {
                continue;
            }

            for message in messages {
                let translated = lpm_translate_for(language, message.to_string());
                assert!(!contains_hangul(&translated), "{language:?}: {translated}");
            }
        }
    }
    #[test]
    fn japanese_language_code_and_label_use_jp() {
        assert_eq!(LanguageOption::Japanese.code(), "jp");
        assert_eq!(LanguageOption::from_code("jp"), Some(LanguageOption::Japanese));
        assert_eq!(LanguageOption::from_code("ja"), Some(LanguageOption::Japanese));
        assert_eq!(LanguageOption::Japanese.to_string(), "日本語 (jp)");
    }

    #[test]
    fn known_runtime_logs_do_not_leave_hangul_in_non_korean_languages() {
        let messages = [
            "[1단계] ADB 기기 감지 및 기기 정보 확인",
            "[Image] image 폴더에 lk_a, lk_b, dtbo_a, dtbo_b 파일을 복사합니다.",
            "[Image] TB375FC lk, dtbo 파일을 다운로드합니다.",
            "[Plan] 작업 scatter XML 재파싱: 성공 / root: root / partition 86개",
            "[Log] PRC ↔ ROW 설치 작업 로그를 C:\\Temp\\log.txt에 저장합니다.",
            "TB375FC ZUI_17.5.10.060_ST 버전은 설치 금지 목록에 포함되어 있습니다.",
            "필수 partition 상세: proinfo=있음, userdata=없음, lk_ab=있음",
            "patch plan 미리보기: 일반 설치 [데이터 초기화]: 사용 가능 / actions 61개 / 재설치 [데이터 초기화]: 사용 불가 / actions 61개, 경고 1개 / 국가 코드 재설정 [proinfo only]: 사용 가능 / actions 2개",
            "patch 적용 미리보기: 일반 설치 [데이터 초기화]: 적용됨 / 변경 65개 / ROW 업데이트 [데이터 유지]: 미적용 / 변경 0개",
            "patch 결과 재검증 미리보기: 일반 설치 [데이터 초기화]: 통과 / 재설치 [데이터 초기화]: 실패, 오류 2개, 경고 1개",
            "[ADB] region: PRC(중국 내수롬)",
            "[SPFT] [backup] DA 설정 (100%)",
            "SP Flash Tool 오류: scatter에서 유효한 파티션을 찾지 못했습니다. / 재부팅 명령 전송됨 (정상 부팅 미확인)",
        ];

        for language in LANGUAGE_OPTIONS {
            if language.is_korean() {
                continue;
            }

            for message in messages {
                let translated = lpm_translate_for(language, message.to_string());
                assert!(
                    !contains_hangul(&translated),
                    "{language:?}: {translated}"
                );
            }
        }
    }

    #[test]
    fn already_localized_text_keeps_its_spacing() {
        for language in LANGUAGE_OPTIONS {
            let line = "   1) Connect the cable.  See the Q&A.";
            assert_eq!(lpm_translate_for(language, line.to_string()), line, "{language:?}");
        }
    }

    #[test]
    fn korean_folder_names_stay_intact_in_all_languages() {
        let path = "C:\\Users\\홍길동\\내 문서, 롬\\image";
        for language in LANGUAGE_OPTIONS {
            let shown = lpm_translate_for(language, format!("image 폴더 선택됨: {path}"));
            assert!(shown.ends_with(path), "{language:?}: {shown}");
        }
    }

    #[test]
    fn vc_runtime_messages_name_the_architecture_in_all_languages() {
        for language in LANGUAGE_OPTIONS {
            for message in [
                "[Runtime] Microsoft Visual C++ x64 런타임 설치를 시작합니다.",
                "[Runtime] Microsoft Visual C++ x64 설치 파일을 다운로드합니다.",
                "[Runtime] Microsoft Visual C++ x64 설치 파일을 실행합니다: C:\\VC_redist.x64.exe",
                "[Runtime] Microsoft Visual C++ x64 런타임 설치 작업이 완료되었습니다.",
                "[Runtime] 더 새로운 Microsoft Visual C++ x64 런타임이 이미 설치되어 있어 그 버전을 복구합니다.",
                "작업 오류: Microsoft Visual C++ 런타임 설치 실패: Microsoft Visual C++ 런타임 설치 완료를 확인하지 못했습니다: x64. Windows를 재시작한 뒤 다시 시도해주세요. 계속 실패하면 Windows 설정의 앱 목록에서 Microsoft Visual C++ 런타임을 제거한 뒤 다시 설치해주세요.",
            ] {
                let shown = lpm_translate_for(language, message.to_string());
                assert!(shown.contains("x64"), "{language:?}: {shown}");
                assert!(language.is_korean() || !contains_hangul(&shown), "{language:?}: {shown}");
            }
        }
    }

    #[test]
    fn error_prefixes_do_not_change_the_message_behind_them() {
        let cause = "boot_a 덤프 임시 파일이 존재하지 않습니다.";
        for language in LANGUAGE_OPTIONS {
            let shown = lpm_translate_for(language, cause.to_string());
            for prefix in [
                "작업 오류: ", "[오류] ", "[SPFT 오류] ", "[backup] ", "ADB 오류: ", "Fastboot 오류: ",
                "SP Flash Tool 오류: ", "SPFlashToolV6 오류: ", "플래싱 준비 실패: ", "차단된 펌웨어 버전입니다: ",
            ] {
                let whole = lpm_translate_for(language, format!("{prefix}{cause}"));
                assert!(whole.ends_with(&shown), "{language:?}: {whole}");
            }
        }
    }

    #[test]
    fn cable_test_messages_keep_every_word_in_all_languages() {
        let progress = "[케이블] 덤프 전송 중: 479 / 2048 MB (23%)";
        let low_space = "[케이블] 태블릿 저장 공간이 부족해 케이블 전송 테스트를 건너뜁니다 (남은 공간 512 MB)";
        let usb_restore = "[USB] 태블릿이 연결되면 작업 전 USB 모드로 되돌립니다: mtp";
        let failure = "작업 오류: ADB 오류: ADB push 실패 (/sdcard/a.bin): gone\n[케이블 안내] 사용 중인 USB 케이블이 데이터 전송에 적합하지 않습니다. 태블릿 박스에 동봉된 케이블 또는 다이소/쿠팡의 A-to-C 데이터 케이블로 교체 후 재시도해 주세요.";
        for language in LANGUAGE_OPTIONS {
            if language.is_korean() {
                continue;
            }
            for message in [FIRST_BOOT_GUIDE_LOG, FLASH_FAILURE_GUIDE_LOG] {
                assert!(
                    lpmbox_core::language_catalog::translate_fixed(language.code(), message).is_some(),
                    "{language:?}: {message}"
                );
            }
            for message in [progress, failure, low_space, usb_restore] {
                let expected = lpmbox_core::language_catalog::translate_template(
                    language.code(),
                    message,
                    |arg| lpm_translate_for(language, arg.to_string()),
                )
                .expect("template translation");
                let shown = lpm_translate_for(language, message.to_string());
                assert_eq!(shown, expected, "{language:?}");
                assert!(!contains_hangul(&shown), "{language:?}: {shown}");
            }
        }
    }

    #[test]
    fn spinner_frames_match_gbst_and_replace_by_key() {
        assert_eq!(UI_SPINNER_FRAMES, ["│", "╱", "━", "╲"]);
        for frame in UI_SPINNER_FRAMES {
            let (base, active) = split_spinner_message(&format!("[ADB] Detecting... {frame}"));
            assert!(active);
            assert_eq!(base, "[ADB] Detecting...");
        }
    }

}

#[cfg(test)]
mod image_folder_resolution_tests {
    use super::*;
    #[test]
    fn image_folder_picker_resolves_parent_and_leaf_without_guessing_elsewhere() {
        let base = std::env::temp_dir()
            .join(format!("lpmbox_image_picker_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("firmware/image_original")).unwrap();
        let parent = base.join("firmware");
        let leaf = parent.join("image_original");
        std::fs::write(leaf.join(IMAGE_FOLDER_MARKER), b"marker").unwrap();
        assert_eq!(resolve_image_folder_selection(&parent).unwrap(), leaf);
        assert_eq!(resolve_image_folder_selection(&leaf).unwrap(), leaf);
        let nested = leaf.join("download_agent");
        std::fs::create_dir_all(&nested).unwrap();
        assert_eq!(resolve_image_folder_selection(&nested).unwrap(), leaf);
        let deeper = nested.join("vendor");
        std::fs::create_dir_all(&deeper).unwrap();
        assert_eq!(resolve_image_folder_selection(&deeper).unwrap(), leaf);
        assert!(resolve_image_folder_selection(&base).is_err());
        assert!(resolve_image_folder_selection(&base.join("missing")).is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }
}

#[cfg(test)]
mod spft_presentation_tests {
    use super::*;
    #[test]
    fn progress_logs_do_not_print_ascii_block_bars() {
        assert_eq!(spft_progress_label(0), "(0%)");
        assert_eq!(spft_progress_label(53), "(53%)");
        assert_eq!(spft_progress_label(100), "(100%)");
        assert_eq!(spft_progress_label(255), "(100%)");
    }
}

#[cfg(test)]
mod prc_row_install_gate_tests {
    use super::*;

    fn prc_blocks_row_install(device: &str, image: Option<&str>) -> bool {
        needs_old_firmware_consent(device, image, RomRegion::Row)
    }

    #[test]
    fn prc_up_to_060_allows_all_row_versions() {
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.060_ST", Some("ZUI_17.0.04.266_ST")));
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.060_ST", Some("ZUI_17.5.10.057_ST")));
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.001_ST", Some("ZUI_16.0.00.000_ST")));
    }
    #[test]
    fn prc_between_061_and_102_still_allows() {
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.061_ST", Some("ZUI_17.0.04.266_ST")));
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.102_ST", Some("ZUI_17.5.10.057_ST")));
    }
    #[test]
    fn prc_103_and_above_block_old_row_lines() {

        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.0.04.266_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.5.10.057_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.5.10.056_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.5.10.000_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.0.03.100_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_16.9.99.999_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.10.104_ST", Some("ZUI_17.0.04.266_ST")));
        assert!(prc_blocks_row_install("TB375FC_ZUX_1.5.11.000_ST", Some("ZUI_17.0.04.266_ST")));
    }
    #[test]
    fn prc_103_still_allows_newer_row_lines() {
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.5.10.058_ST")));
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_17.5.10.084_ST")));
        assert!(!prc_blocks_row_install("TB375FC_ZUX_1.5.10.103_ST", Some("ZUI_18.0.00.000_ST")));
    }
    #[test]
    fn non_prc_devices_are_never_blocked() {
        assert!(!prc_blocks_row_install("TB373FU_ROW_ZUI_17.5.10.084_ST", Some("ZUI_17.0.04.266_ST")));
    }
    #[test]
    fn user_supplied_examples_route_correctly_on_prc_103() {

        let dev = "TB375FC_ZUX_1.5.10.103_ST";
        for blocked in ["ZUI_17.5.10.057_ST","ZUI_17.0.04.266_ST","ZUI_16.0.30.018_ST","ZUI_17.0.04.021_ST"] {
            assert!(prc_blocks_row_install(dev, Some(blocked)), "{blocked} 는 차단 대상");
        }
        for allowed in ["ZUI_17.5.10.107_ST","ZUI_17.5.10.084_ST"] {
            assert!(!prc_blocks_row_install(dev, Some(allowed)), "{allowed} 는 통과 대상");
        }
    }

    #[test]
    fn prc_images_are_compared_with_the_installed_prc_version() {
        for (device, image, blocked) in [
            ("ZUXOS_1.5.10.321_ST", "ZUXOS_1.5.10.321_ST", false),
            ("ZUXOS_1.5.10.172_ST", "ZUXOS_1.5.10.321_ST", false),
            ("ZUXOS_1.5.10.321_ST", "ZUXOS_1.5.10.172_ST", true),
            ("ZUXOS_1.5.10.103_ST", "ZUI_17.5.10.103_ST", false),
            ("ZUXOS_1.5.10.103_ST", "ZUI_16.0.20.130_ST", true),
            ("ZUXOS_1.5.10.060_ST", "ZUI_16.0.20.130_ST", false),
            ("TB375FC_CN_OPEN_USER_M21.814_A16_ZUXOS_1.5.10.103_260525", "ZUI_17.5.10.103_ST", false),
        ] {
            assert_eq!(needs_old_firmware_consent(device, Some(image), RomRegion::Prc), blocked,
                "{device} / {image}");
        }
    }

    fn device(original: &str, installed: &str, version: &str) -> lpmbox_device::DashboardDeviceInfo {
        lpmbox_device::DashboardDeviceInfo {
            product_device: "TB373FU".into(),
            original_rom: original.into(),
            installed_rom: installed.into(),
            firmware_version: version.into(),
            ..Default::default()
        }
    }

    fn load_device(app: &mut App, info: lpmbox_device::DashboardDeviceInfo) {
        let _ = app.update(Message::DashboardLoaded((false, Ok(DashboardSnapshot {
            info, fastboot_present: false,
        }))));
    }

    fn check_image(app: &mut App, version: &str) {
        app.image_dir = Some("image".into());
        let firmware = serde_json::from_value(serde_json::json!({
            "image_dir": "image", "model": "TB373FU", "version": version, "region": "Row",
            "platform": "MT6897", "flash_xml": null, "scatter_xml": null, "scatter_xml_info": null,
            "blocked_firmware_check": {"checked": true, "blocked": false, "source": "", "model": "TB373FU",
                "version": version, "blocked_versions": [], "matched_version": null, "message": ""},
        })).unwrap();
        let _ = app.update(Message::FirmwareChecked(Ok(RomFirmwareCheckResult {
            firmware, mtk_driver_installed: Some(true), mtk_driver_error: None, vc_runtime_missing: vec![],
        })));
    }

    #[test]
    fn a_folder_picked_during_a_task_does_not_change_the_firmware() {
        let (mut app, _startup) = App::new();
        check_image(&mut app, "ZUI_17.5.10.107_ST");
        app.busy = true;
        let _ = app.update(Message::ImageFolderPicked(Some("other".into())));
        assert_eq!(app.image_dir.as_deref(), Some(Path::new("image")));
        assert!(app.busy && app.rom_firmware_info.is_some());
    }

    #[test]
    fn country_reset_waits_only_for_the_folder_picked_for_it() {
        let (mut app, _startup) = App::new();
        for cancel in [Message::ImageFolderPicked(None), Message::SelectImageFolder] {
            let _ = app.start_country_reset_flow("KR".into());
            assert_eq!(app.pending_country_reset.as_deref(), Some("KR"));
            let _ = app.update(cancel);
            assert!(app.pending_country_reset.is_none() && app.live_rx.is_none());
        }
    }

    #[test]
    fn clearing_or_trimming_the_log_keeps_the_task_start() {
        let (mut app, _startup) = App::new();
        app.log_refresh_suspended = true;
        for _ in 0..5000 {
            app.push_log("old");
        }
        app.runtime_log_start_index = app.log_lines.len();
        app.push_log("first");
        assert_eq!(app.log_lines[app.runtime_log_start_index].message, "first");
        let _ = app.update(Message::ClearLog);
        assert_eq!(app.runtime_log_start_index, 0);
    }

    #[test]
    fn old_firmware_needs_consent_for_each_image_and_device() {
        let (mut app, _startup) = App::new();
        load_device(&mut app, device("PRC", "PRC", "ZUXOS_1.5.10.103_ST"));
        check_image(&mut app, "ZUI_17.5.10.057_ST");
        assert!(app.rom_old_firmware_blocked());
        for start in [Message::StartConvertWipe, Message::StartRowUpdateKeepData, Message::StartReinstallWipe] {
            let _ = app.update(start);
            assert!(app.live_rx.is_none() && app.active_log_flow.is_none());
        }

        let accept = |app: &mut App| {
            let _ = app.update(Message::RomOldFirmwareConfirm);
            assert!(app.rom_old_firmware_blocked());
            let _ = app.update(Message::RomOldFirmwareToggled(true));
            assert!(app.rom_old_firmware_blocked());
            let _ = app.update(Message::RomOldFirmwareConfirm);
            assert!(!app.rom_old_firmware_blocked());
        };
        accept(&mut app);
        load_device(&mut app, device("PRC", "PRC", "ZUXOS_1.5.10.103_ST"));
        assert!(!app.rom_old_firmware_blocked());

        app.active_nav = NavPage::Rom;
        app.rom_show_routine_select = true;
        load_device(&mut app, device("PRC", "PRC", "ZUXOS_1.5.10.123_ST"));
        assert!(app.rom_old_firmware_blocked() && !app.rom_show_routine_select);

        accept(&mut app);
        check_image(&mut app, "ZUI_17.0.04.266_ST");
        assert!(app.rom_old_firmware_blocked());
        check_image(&mut app, "ZUI_17.5.10.125_ST");
        assert!(!app.rom_old_firmware_blocked());
    }

    #[test]
    fn row_update_wipes_data_only_when_the_switch_is_on() {
        for (original, image, wipe, locked) in [
            ("ROW", "ZUI_17.5.10.125_ST", false, false),
            ("ROW", "ZUI_17.5.10.107_ST", false, false),
            ("ROW", "ZUI_17.5.10.084_ST", true, false),
            ("PRC", "ZUI_17.5.10.125_ST", false, false),
            ("PRC", "ZUI_17.5.10.084_ST", true, true),
        ] {
            let (mut app, _startup) = App::new();
            load_device(&mut app, device(original, "ROW", "ZUI_17.5.10.107_ST"));
            check_image(&mut app, image);
            let _ = app.update(Message::RomOpenOptions(RomSlideTarget::Update));
            assert_eq!(app.rom_option_data_wipe, wipe, "{original} {image}");
            let _ = app.update(Message::RomToggleDataWipe);
            assert_eq!(app.rom_option_data_wipe, wipe != !locked, "{original} {image}");
        }
    }
}

#[cfg(test)]
mod dark_firmware_icon_tests {
    use super::*;

    #[test]
    fn white_background_is_transparent_and_black_outline_is_white() {
        let mut image = image_crate::RgbaImage::new(4, 1);
        image.put_pixel(0, 0, image_crate::Rgba([0, 0, 0, 255]));
        image.put_pixel(1, 0, image_crate::Rgba([255, 255, 255, 255]));
        image.put_pixel(2, 0, image_crate::Rgba([128, 128, 128, 255]));
        image.put_pixel(3, 0, image_crate::Rgba([0, 0, 0, 0]));
        recolor_monochrome_icon_for_dark(&mut image);
        assert_eq!(image.get_pixel(0, 0).0, [255, 255, 255, 255]);
        assert_eq!(image.get_pixel(1, 0).0, [255, 255, 255, 0]);
        assert_eq!(image.get_pixel(2, 0).0, [255, 255, 255, 127]);
        assert_eq!(image.get_pixel(3, 0).0, [255, 255, 255, 0]);
    }

    #[test]
    fn dark_spinner_is_white_on_transparent_background() {
        let active = load_loading_progress_active_dot_png(
            LOADING_PROGRESS_FRAME_01_BYTES,
        ).expect("valid spinner PNG");
        let mut dark = image_crate::RgbaImage::from_pixel(
            LOADING_PROGRESS_SIZE,
            LOADING_PROGRESS_SIZE,
            image_crate::Rgba([0, 0, 0, 0]),
        );
        overlay_loading_progress_active_dot(&mut dark, &active, true);
        assert_eq!(dark.get_pixel(0, 0).0[3], 0);
        assert!(dark.pixels().any(|p| p.0 == [255, 255, 255, 255]));
        assert!(dark.pixels().all(|p| p.0[3] == 0 ||
            p.0[0..3] == [255, 255, 255]));
    }

    #[test]
    fn all_firmware_icons_generate_white_strokes_without_opaque_white_fill() {
        for source in [
            FOLDER_SELECT_ICON_BYTES,
            FOLDER_CHECK_ICON_BYTES,
            TABLET_CHECK_ICON_BYTES,
            TABLET_X_ICON_BYTES,
            TABLET_FIX_ICON_BYTES,
            ROM_INSTALL_ICON_BYTES,
            ROM_UPDATE_ICON_BYTES,
        ] {
            let mut image = image_crate::load_from_memory(source)
                .expect("firmware PNG")
                .to_rgba8();
            recolor_monochrome_icon_for_dark(&mut image);
            assert!(image.pixels().any(|p| p.0[3] == 0));
            assert!(image.pixels().any(|p| p.0[3] > 230));
            assert!(image.pixels().all(|p| p.0[0..3] == [255, 255, 255]));
        }
    }

    #[test]
    fn original_light_icon_assets_remain_unchanged() {
        let original = image_crate::load_from_memory(FOLDER_CHECK_ICON_BYTES)
            .unwrap().to_rgba8();
        assert!(original.pixels().any(|p|
            p.0[3] > 200 && p.0[0] > 240));
        assert!(original.pixels().any(|p|
            p.0[3] > 200 && p.0[0] < 30));
    }
}

#[cfg(test)]
mod lpmbox_ui_port_tests {
    use super::*;

    #[test]
    fn disclaimer_requires_explicit_check_to_close() {
        let (mut app, _startup) = App::new();
        assert!(app.startup_disclaimer_open);
        assert!(!app.startup_disclaimer_checked);
        let _ = app.update(Message::DisclaimerConfirm);
        assert!(app.startup_disclaimer_open);
        let _ = app.update(Message::DisclaimerToggled(true));
        let _ = app.update(Message::DisclaimerConfirm);
        assert!(!app.startup_disclaimer_open);
    }

    #[test]
    fn country_selection_is_only_committed_after_confirmation() {
        let (mut app, _startup) = App::new();
        app.rom_country_popup_open = true;
        app.rom_option_country_code = None;
        let _ = app.update(Message::RomCountryStage("KR".to_owned()));
        assert_eq!(app.rom_country_draft.as_deref(), Some("KR"));
        assert_eq!(app.rom_option_country_code, None);
        let _ = app.update(Message::RomCloseCountryPopup);
        assert_eq!(app.rom_country_draft, None);
        assert_eq!(app.rom_option_country_code, None);
    }

    #[test]
    fn visible_gbst_sidebar_hides_root_and_unroot(){
        let src=include_str!("gbst_shell.rs");
        assert!(!src.contains("self.gbst_nav_item(NavPage::Root,"));
        assert!(!src.contains("self.gbst_nav_item(NavPage::Unroot,"));
        assert!(src.contains("self.gbst_nav_item(NavPage::Rom,"));
        assert!(src.contains("self.gbst_nav_item(NavPage::Driver,"));
    }

    #[test]
    fn log_text_wraps_inside_scrollbar_gutter(){
        let src=include_str!("gbst_shell.rs");
        assert!(src.contains("Wrapping::WordOrGlyph"));
        assert!(src.contains("right: 48.0"));
        assert!(src.contains(".width(8.0).scroller_width(6).spacing(16.0)"));
        assert!(src.contains("lpmbox-rom-work-history"));
        assert!(src.contains(".auto_scroll(true).anchor_top().anchor_left()"));
    }

    #[test]
    fn work_history_bottom_scroll_uses_matching_anchor(){
        let shell=include_str!("gbst_shell.rs");
        let wizard=include_str!("partition_wizard.rs");
        assert!(shell.contains(".auto_scroll(true).anchor_top().anchor_left()"));
        assert!(wizard.contains(".anchor_top().height(Length::Fill)"));
        assert!(!shell.contains(".auto_scroll(true).anchor_bottom()"));
        assert!(shell.contains("lpmbox-rom-work-history"));
        assert!(wizard.contains("lpmbox-partition-history"));
    }
    #[test]
    fn cable_transfer_line_drives_progress_bar_until_spft_starts() {
        let (mut app, _startup) = App::new();
        let line = |done, percent| {
            ProinfoLiveEvent::Log(internal_spinner_message(
                "cable_test_progress",
                &format!("[케이블] 덤프 전송 중: {done} / 2048 MB ({percent}%)"),
            ))
        };
        let logs_before = app.log_lines.len();
        app.handle_live_event(line(479, 23));
        assert_eq!(app.latest_spft_progress().map(|(_, percent)| percent), Some(23));
        app.handle_live_event(line(1299, 63));
        assert_eq!(app.latest_spft_progress().map(|(_, percent)| percent), Some(63));
        assert_eq!(app.log_lines.len(), logs_before + 1);
        app.handle_live_event(ProinfoLiveEvent::Progress(SpftProgress {
            stage: "lk_a".to_string(),
            percent: 5,
        }));
        assert_eq!(app.latest_spft_progress(), Some(("lk_a".to_string(), 5)));
    }

    #[test]
    fn vc_runtime_popup_drops_each_button_once_installed() {
        let (mut app, _startup) = App::new();
        app.vc_runtime_missing = vec!["x86", "x64"];
        app.vc_runtime_popup_open = true;
        let installed = |arch| {
            ProinfoLiveEvent::Log(format!(
                "[Runtime] Microsoft Visual C++ {arch} 런타임 설치 작업이 완료되었습니다."
            ))
        };
        app.handle_live_event(installed("x86"));
        assert_eq!(app.vc_runtime_missing, ["x64"]);
        assert!(app.vc_runtime_popup_open);
        app.handle_live_event(installed("x64"));
        assert!(app.vc_runtime_missing.is_empty());
        assert!(!app.vc_runtime_popup_open);
        app.handle_live_event(ProinfoLiveEvent::Error("STATUS_DLL_NOT_FOUND / 0xC0000135".to_string()));
        assert_eq!(app.vc_runtime_missing[0], "x86");
        assert!(app.vc_runtime_popup_open);
    }

    #[test]
    fn failed_install_closes_the_popup_but_keeps_the_requirement() {
        let (mut app, _startup) = App::new();
        app.vc_runtime_missing = vec!["x86"];
        app.vc_runtime_popup_open = true;
        let _ = app.update(Message::CloseVcRuntimePopup);
        assert!(!app.vc_runtime_popup_open);
        assert_eq!(app.vc_runtime_missing, ["x86"]);
        app.vc_runtime_popup_open = true;
        app.rom_mtk_driver_installed = Some(false);
        app.handle_live_event(ProinfoLiveEvent::Error("Microsoft Visual C++ 런타임 설치 실패: 1".to_string()));
        assert!(!app.vc_runtime_popup_open && !app.mtk_driver_popup_closed);
        assert_eq!(app.vc_runtime_missing, ["x86"]);
        app.handle_live_event(ProinfoLiveEvent::Error("MTK 드라이버 설치 실패: 1".to_string()));
        assert!(app.mtk_driver_popup_closed);
        assert_eq!(app.rom_mtk_driver_installed, Some(false));
        assert_eq!(app.install_error.as_deref(), Some("MTK 드라이버 설치 실패: 1"));
    }

    #[test]
    fn unsupported_root_navigation_does_not_run_firmware_workers() {
        let (mut app, _startup) = App::new();
        assert!(!app.busy);
        let initial_page=app.active_nav;
        let _ = app.update(Message::SelectNav(NavPage::Root));
        assert_eq!(app.active_nav, initial_page);
        assert!(!app.busy);
        let _ = app.update(Message::SelectNav(NavPage::Unroot));
        assert_eq!(app.active_nav, initial_page);
        assert!(!app.busy);
    }

    #[test]
    fn narrow_advanced_layout_does_not_change_on_sidebar_hover() {
        assert!(!lpm_advanced_two_columns(820.0));
        assert!(!lpm_advanced_two_columns(1040.0));
        assert!(!lpm_advanced_two_columns(1079.0));
        assert!(lpm_advanced_two_columns(1200.0));
    }

    #[test]
    fn rom_cards_fit_a_docked_sidebar_and_long_locale_explanations() {
        assert!(lpm_rom_card_width(822.0, 81.0) <= ROM_ROUTINE_CARD_WIDTH);
        assert!(lpm_rom_card_width(822.0, 235.0) <= 530.0);
        assert!(lpm_rom_card_width(822.0, 235.0) >= 350.0);
        assert!(lpm_rom_card_height(LanguageOption::Georgian) >= 140.0);
        assert!(lpm_rom_card_height(LanguageOption::Greek) >= 140.0);
        assert!(lpm_rom_card_height(LanguageOption::Arabic) >= 140.0);
        assert!(lpm_rom_card_height(LanguageOption::English) >= 100.0);
    }

    #[test]
    fn firmware_cards_fit_on_one_row_at_default_collapsed_width() {
        assert!(lpm_firmware_summary_two_columns(820.0, SIDEBAR_RAIL_WIDTH));
        assert!(lpm_firmware_summary_two_columns(822.0, SIDEBAR_RAIL_WIDTH));
        assert!(!lpm_firmware_summary_two_columns(820.0, SIDEBAR_EXPANDED_WIDTH));
        assert!(lpm_firmware_summary_two_columns(1120.0, SIDEBAR_EXPANDED_WIDTH));
    }

    #[test]
    fn bundled_font_serves_regular_and_bold_text() {
        use iced::advanced::graphics::text::{cosmic_text::fontdb, font_system};

        load_lpm_font();
        let mut fonts = font_system().write().unwrap();
        let db = fonts.raw().db();
        for weight in [fontdb::Weight::NORMAL, fontdb::Weight::BOLD] {
            assert!(db.faces().any(|face| {
                face.weight == weight
                    && matches!(face.source, fontdb::Source::Binary(_))
                    && face.families.iter().any(|(name, _)| name == LPM_FONT_FAMILY)
            }));
        }
    }

    #[test]
    fn bundled_font_is_not_stretched_or_squeezed() {
        use iced::advanced::graphics::text::{
            cosmic_text::{Attrs, Buffer, CacheKeyFlags, Family, Metrics, Shaping, SwashCache},
            font_system,
        };

        assert_eq!(iced::widget::text::Shaping::default(), iced::widget::text::Shaping::Advanced);
        load_lpm_font();
        let mut fonts = font_system().write().unwrap();
        let fonts = fonts.raw();
        let mut buffer = Buffer::new(fonts, Metrics::new(14.0, 18.0));
        let attrs = Attrs::new().family(Family::Name(LPM_FONT_FAMILY));
        buffer.set_text(fonts, "대시보드", &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(fonts, false);
        let mut cache = SwashCache::new();
        for glyph in buffer.layout_runs().flat_map(|run| run.glyphs) {
            let mut key = glyph.physical((0.0, 0.0), 1.0).cache_key;
            let drawn = cache.get_image_uncached(fonts, key).unwrap().placement.height;
            key.flags |= CacheKeyFlags::DISABLE_HINTING;
            assert_eq!(drawn, cache.get_image_uncached(fonts, key).unwrap().placement.height);
        }
    }

    #[test]
    fn screenshot_reference_window_size_is_used_by_default() {
        assert_eq!((WINDOW_WIDTH, WINDOW_HEIGHT), (1085.0, 745.0));
    }

    #[test]
    fn rom_chevron_rail_uses_each_settings_accent_color() {
        for choice in AccentChoice::ALL {
            for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
                let theme = Appearance { theme: mode, accent: choice }.as_theme(false);
                let style = lpm_nav_rom_chevron_accent_style(&theme);
                match style.background {
                    Some(Background::Color(color)) => assert_eq!(
                        color, choice.color(),
                        "ROM arrow should reflect selected accent: {:?} / {:?}", choice, mode
                    ),
                    other => panic!("ROM chevron has no accent background: {other:?}"),
                }
            }
        }
    }

    #[test]
    fn external_adb_preflight_blocks_before_rom_worker_state_changes() {
        let (mut app, _startup) = App::new();
        assert!(!app.busy);
        assert!(app.record_rom_external_adb_status(true));
        assert!(app.external_adb_server_active);
        assert_eq!(app.running_rom_target, None);
        assert!(!app.busy);
        assert!(!app.record_rom_external_adb_status(false));
        assert!(!app.external_adb_server_active);
        assert_eq!(app.running_rom_target, None);
        assert!(!app.busy);
    }

    #[test]
    fn dashboard_eight_details_fit_the_reference_window() {
        assert!(App::shell_device_details_two_columns(
            1056.0, SIDEBAR_RAIL_WIDTH));
        assert!(App::shell_device_details_two_columns(
            1056.0, SIDEBAR_EXPANDED_WIDTH));
        assert!(!App::shell_device_details_two_columns(
            820.0, SIDEBAR_RAIL_WIDTH));
        assert!(!App::shell_device_details_two_columns(
            820.0, SIDEBAR_EXPANDED_WIDTH));
        assert!(App::shell_device_details_two_columns(1440.0, 235.0));
    }

    #[test]
    fn rom_picker_and_loading_cards_use_bounded_centered_parent() {
        for width in [820.0, 1056.0, 1440.0] {
            assert!(lpm_rom_panel_can_center(false, false, width, 752.0, SIDEBAR_RAIL_WIDTH));
            assert!(lpm_rom_panel_can_center(false, false, width, 752.0, SIDEBAR_EXPANDED_WIDTH));
        }
        assert!(lpm_rom_panel_can_center(true, false, 1056.0, 752.0, SIDEBAR_RAIL_WIDTH));
        assert!(lpm_rom_panel_can_center(true, false, 1056.0, 752.0, SIDEBAR_EXPANDED_WIDTH));
        assert!(!lpm_rom_panel_can_center(true, false, 820.0, 720.0, SIDEBAR_EXPANDED_WIDTH));
        assert!(!lpm_rom_panel_can_center(true, false, 1056.0, 680.0, SIDEBAR_RAIL_WIDTH));
        assert!(!lpm_rom_panel_can_center(true, true, 1056.0, 752.0, SIDEBAR_RAIL_WIDTH));
    }

    #[test]
    fn adb_warning_colors_keep_light_and_dark_contrast_independent_of_accent() {
        for mode in [ThemeChoice::Light, ThemeChoice::Dark] {
            let mut palette = None;
            for accent in AccentChoice::ALL {
                let theme = Appearance { theme: mode, accent }.as_theme(false);
                let colors = shell_warning_palette(&theme);
                assert_eq!(colors.0, match mode {
                    ThemeChoice::Dark => Color::from_rgb8(77, 55, 22),
                    _ => Color::from_rgb8(255, 243, 207),
                });
                assert_ne!(colors.0, colors.1);
                assert_ne!(colors.0, colors.2);
                if let Some(previous) = palette {
                    assert_eq!(colors, previous, "warning must not use an app accent color");
                }
                palette = Some(colors);
            }
        }
    }

    #[test]
    fn lpmbox_navigation_icons_load_as_pngs() {
        for icon in [
            NAV_LPMBOX_ROOT_ICON_BYTES,
            NAV_LPMBOX_UNROOT_ICON_BYTES,
            NAV_LPMBOX_INFO_ICON_BYTES,
        ] {
            let image = image_crate::load_from_memory(icon).expect("valid icon");
            assert_eq!(image.width(), 96);
            assert_eq!(image.height(), 96);
            assert!(image.to_rgba8().pixels().any(|pixel| pixel.0[3] == 0));
        }
    }

    #[test]
    fn flag_assets_are_valid_svg_markup() {
        for code in ["KR", "US", "CN", "JP", "TW", "DE", "FR", "VN"] {
            let flag = country_flags::svg(code).expect("bundled flag");
            assert!(std::str::from_utf8(flag).unwrap().contains("<svg"));
        }
        assert!(country_flags::svg("ZZ").is_none());
    }
}

#[cfg(test)]
mod android14_tb375_trial_tests {
    use super::*;

    #[test]
    fn android14_cross_region_and_row_family_routes_are_eligible() {
        for (device, platform, image, image_platform) in [
            ("TB375FC", "MT6897", "TB373FU", "MT6897"),
            ("TB373FU", "MT6897", "TB375FC", "MT6897"),
            ("TB373FU", "MT6897", "TB373FU", "MT6897"),
            ("TB335FC", "MT6835", "TB336FU", "MT6835"),
            ("TB336FU", "MT6835", "TB336FU", "MT6835"),
        ] {
            assert!(android14_supported_pair_allowed(
                Some(14),device,platform,image,image_platform
            ));
        }
    }

    #[test]
    fn invalid_platforms_or_other_families_cannot_use_android14_exception() {
        for (device,platform,image,image_platform) in [
            ("TB335FC","MT6897","TB373FU","MT6897"),
            ("TB375FC","MT6835","TB373FU","MT6897"),
            ("TB375FC","MT6897","TB373FU","MT6835"),
            ("TB365FC","MT6835","TB361FU","MT6835"),
        ]{
            assert!(!android14_supported_pair_allowed(
                Some(14),device,platform,image,image_platform
            ));
        }
    }

    #[test]
    fn android14_exception_is_not_granted_to_other_android_versions() {
        for major in [None,Some(13),Some(15),Some(16)] {
            assert!(!android14_supported_pair_allowed(
                major,"TB375FC","MT6897","TB373FU","MT6897"
            ));
        }
    }
}

#[cfg(test)]
mod completion_status_regression_tests {
    use super::*;

    #[test]
    fn actual_spft_worker_terminal_messages_are_successful() {
        assert!(is_runtime_flow_completion_log(PRC_ROW_INSTALL_COMPLETE_LOG));
        assert!(is_runtime_flow_completion_log(ROW_KEEP_DATA_COMPLETE_LOG));
        assert!(is_runtime_flow_completion_log(ROW_WIPE_COMPLETE_LOG));
        assert!(is_runtime_flow_completion_log(
            "[완료] 1번 옵션 PRC/ROW ROM 기록 작업을 완료했습니다."
        ));
        assert!(is_runtime_flow_completion_log(
            "[완료] 2번 옵션 ROW(글로벌) 펌웨어 기록 [데이터 유지]를 완료했습니다."
        ));
    }

    #[test]
    fn older_completion_messages_remain_supported() {
        for message in [
            "[완료] 1번 옵션 PRC/ROW 펌웨어 설치 작업이 완료되었습니다.",
            "[완료] 2번 옵션 ROW(글로벌) 펌웨어 업데이트 [데이터 유지] 작업이 완료되었습니다.",
            "[완료] 기기 복구 [데이터 초기화] 작업이 완료되었습니다.",
            "[완료] 국가 코드 재설정 작업이 완료되었습니다: KR",
            "[완료] OTA(업데이트) 비활성화 작업이 완료되었습니다.",
            "[완료] OTA(업데이트) 활성화 작업이 완료되었습니다.",
        ] {
            assert!(is_runtime_flow_completion_log(message), "{message}");
        }
    }

    #[test]
    fn intermediate_spft_progress_and_errors_are_not_success() {
        for line in [
            "[SPFT] lk_a (22/58) (100%)",
            "[SPFT] super (57/58) (100%)",
            "[SPFT] image (100%)",
            "[SPFT] DA 설정 (100%)",
            "[Error] 작업이 비정상적으로 종료되었습니다.",
            "SPFlashToolV6 download 실패",
            "",
        ] {
            assert!(!is_runtime_flow_completion_log(line), "{line}");
        }
    }

    #[test]
    fn firmware_validation_is_not_a_usb_cable_failure() {
        assert!(!error_is_usb_transport_related(
            "플래싱 준비 실패: 선택한 펌웨어의 DTBO 크기/헤더 검증 실패"
        ));
        assert!(!error_is_usb_transport_related("PRC LK 해시 오류"));
        assert!(error_is_usb_transport_related("PreLoader 포트 감지 실패"));
        assert!(error_is_usb_transport_related("Fastboot 기기 감지 실패"));
    }

    #[test]
    fn channel_close_after_success_is_not_a_cable_error() {
        assert!(!should_report_interrupted_flow(true, false, true, Some(true)));
        assert!(!should_report_interrupted_flow(true, true, true, Some(true)));
        assert!(!should_report_interrupted_flow(false, false, true, None));
        assert!(!should_report_interrupted_flow(true, false, false, None));
        assert!(should_report_interrupted_flow(true, false, true, None));
        assert!(should_report_interrupted_flow(true, false, true, Some(false)));
    }
}

#[cfg(test)]
mod rom_sidebar_header_recovery_20261114_tests {
    
    #[test]
    fn rom_workflow_title_only_display_rules_are_applied(){
        let source=include_str!("main.rs");
        for marker in [
            "else if self.active_nav == NavPage::Log {",
            "else if self.active_nav == NavPage::Rom && self.rom_show_routine_select {",
            "else if self.active_nav == NavPage::Rom && self.image_dir.is_some() {",
            "else if self.active_nav == NavPage::Rom {",
        ]{assert!(source.contains(marker));}
    }
    #[test]
    fn recovery_reuses_common_lk_preflight_and_flash_plan(){
        let src=include_str!("main.rs");
        let start=src.find("fn run_reinstall_wipe_flow(").unwrap();
        let end=src[start..].find("fn run_mtk_driver_prepare_flow(").unwrap()+start;
        let recovery=&src[start..end];
        assert!(recovery.contains("InstallMode::ReinstallWipe"));
        assert!(recovery.contains("preflight_lk_before_device_changes"));
        assert!(recovery.contains("prepare_flash_plan_with_log"));
        assert!(recovery.contains("[Recovery LK]"));
    }
}

#[cfg(test)]
mod android14_supported_pair_routing_20261115_tests {
    use super::*;
    #[test]
    fn android14_accepts_only_matching_supported_mtk_families() {
        assert!(android14_supported_pair_allowed(
            Some(14), "TB375FC", "MT6897", "TB373FU", "MT6897"));
        assert!(android14_supported_pair_allowed(
            Some(14), "TB373FU", "MT6897", "TB375FC", "MT6897"));
        assert!(android14_supported_pair_allowed(
            Some(14), "TB373FU", "MT6897", "TB373FU", "MT6897"));
        assert!(android14_supported_pair_allowed(
            Some(14), "TB335FC", "MT6835", "TB336FU", "MT6835"));
        assert!(android14_supported_pair_allowed(
            Some(14), "TB336FU", "MT6835", "TB336FU", "MT6835"));
        assert!(!android14_supported_pair_allowed(
            Some(13), "TB375FC", "MT6897", "TB373FU", "MT6897"));
        assert!(!android14_supported_pair_allowed(
            Some(14), "TB375FC", "MT6897", "TB336FU", "MT6835"));
        assert!(!android14_supported_pair_allowed(
            Some(14), "TB375FC", "MT6835", "TB373FU", "MT6897"));
        assert!(!android14_supported_pair_allowed(
            Some(14), "TB365FC", "MT6835", "TB361FU", "MT6835"));
    }
}

#[cfg(test)]
mod donate_link_tests {
    use super::*;

    #[test]
    fn donate_links_are_full_https_urls() {
        assert!(DONATE_MEMBERSHIP_URL.starts_with("https://"));
        for (label, url) in donate_one_time_links() {
            assert!(url.starts_with("https://"), "{label}: {url}");
        }
    }

    #[test]
    fn rom_routine_success_opens_donate_popup_once_per_session() {
        fn finish_routine(app: &mut App, completion_log: &str) {
            let (tx, rx) = std::sync::mpsc::channel();
            tx.send(ProinfoLiveEvent::Log(completion_log.to_string())).unwrap();
            app.busy = true;
            app.live_rx = Some(rx);
            let _ = app.update(Message::DrainLiveEvents);
        }

        let (mut app, _startup) = App::new();
        for extra_option_log in [
            "[완료] 국가 코드 재설정 작업이 완료되었습니다: KR",
            "[완료] OTA(업데이트) 비활성화 작업이 완료되었습니다.",
            "[완료] OTA(업데이트) 활성화 작업이 완료되었습니다.",
        ] {
            finish_routine(&mut app, extra_option_log);
            assert_eq!(app.donate_popup, None, "{extra_option_log}");
            assert!(!app.busy, "{extra_option_log}");
        }

        finish_routine(&mut app, PRC_ROW_INSTALL_COMPLETE_LOG);
        assert_eq!(app.donate_popup, Some("lpm.donate.after_success"));
        assert!(!app.busy, "busy가 풀려야 팝업이 화면에 그려진다");

        let _ = app.update(Message::CloseDonatePopup);
        finish_routine(&mut app, PRC_ROW_INSTALL_COMPLETE_LOG);
        assert_eq!(app.donate_popup, None);
    }
}
