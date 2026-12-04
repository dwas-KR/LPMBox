use thiserror::Error;

pub type Result<T> = std::result::Result<T, LpmError>;

/// Korean source message for `LpmError::SellerRomDetected`. GUI callers may
/// feed this template to `language_catalog::translate_fixed` and then replace
/// the `{model}` placeholder with the detected model name to show a localised
/// version. The thiserror `#[error("...")]` string on the variant is the
/// Korean fallback so `err.to_string()` still works outside the desktop UI.
pub const SELLER_ROM_MESSAGE_TEMPLATE: &str =
    "기기에 설치된 ROM은 유통업자(셀러)가 제품을 임의로 개봉하여 수정한 비공식 운영체제(펌웨어) 입니다. 해당 {model} 에 맞는 PRC(중국 내수롬) 설치 후 ROW(글로벌롬) 작업을 시도해주세요.";

#[derive(Debug, Error)]
pub enum LpmError {
    #[error("파일을 찾을 수 없습니다: {0}")]
    FileNotFound(String),

    #[error("지원하지 않는 모델입니다: {0}")]
    UnsupportedModel(String),

    #[error("펌웨어 폴더가 올바르지 않습니다: {0}")]
    InvalidFirmwareFolder(String),

    #[error("차단된 펌웨어 버전입니다: {0}")]
    BlockedFirmware(String),

    #[error("실험용 LK의 Secure Boot 인증이 확인되지 않았습니다: {0}")]
    ExperimentalLkUnverified(String),

    #[error("scatter 복호화에 실패했습니다: {0}")]
    ScatterDecryptFailed(String),

    #[error("XML 파싱에 실패했습니다: {0}")]
    XmlParseFailed(String),

    #[error("ADB 오류: {0}")]
    Adb(String),

    #[error("기기에 설치된 ROM은 유통업자(셀러)가 제품을 임의로 개봉하여 수정한 비공식 운영체제(펌웨어) 입니다. 해당 {0} 에 맞는 PRC(중국 내수롬) 설치 후 ROW(글로벌롬) 작업을 시도해주세요.")]
    SellerRomDetected(String),

    #[error("Fastboot 오류: {0}")]
    Fastboot(String),

    #[error("SP Flash Tool 오류: {0}")]
    Spft(String),

    #[error("I/O 오류: {0}")]
    Io(#[from] std::io::Error),
}
