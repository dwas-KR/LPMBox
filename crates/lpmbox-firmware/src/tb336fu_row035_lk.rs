use lpmbox_core::{LpmError, Result};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::{Path, PathBuf}};

pub const OUTPUT_FILE: &str = "LPMBOX_lk.img";
pub const STOCK_SHA256: &str =
    "02c25367793c7e73e691a79f9f89c3125e116cc6432dba186cf82998e32d8069";
pub const PATCHED_SHA256: &str =
    "549b9efe318f9af894342485b085f8260f4827f81c68dc3791f17eba6319341a";
const STOCK_BYTES: usize = 4_026_432;
const PATCHED_BYTES: usize = 4_026_512;
const EMBEDDED_PATCHED_LK: &[u8] =
    include_bytes!("../assets/TB336FU_ROW_18_5_10_035_LK_SIGBYPASS_VERIFIED.img");

fn invalid(message: impl Into<String>) -> LpmError {
    LpmError::InvalidFirmwareFolder(message.into())
}
fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub struct Tb336Row035Report {
    pub original_sha256: String,
    pub result_sha256: String,
    pub staged_path: PathBuf,
}

fn patched_bytes() -> Result<&'static [u8]> {
    if EMBEDDED_PATCHED_LK.len() != PATCHED_BYTES || hex(EMBEDDED_PATCHED_LK) != PATCHED_SHA256 {
        return Err(invalid("내장 TB336FU ROW 18.5.10.035 패치 LK 해시 검증 실패"));
    }
    Ok(EMBEDDED_PATCHED_LK)
}

pub fn stage_tb336_row035_lk(image_dir: &Path) -> Result<Tb336Row035Report> {
    let dest = image_dir.join(OUTPUT_FILE);
    let stock = fs::read(image_dir.join("lk.img")).ok();
    let original_sha = stock
        .as_deref()
        .map(hex)
        .unwrap_or_else(|| "원본 lk.img 없음".to_string());

    if dest.is_file() {
        if hex(&fs::read(&dest)?) == PATCHED_SHA256 {
            return Ok(Tb336Row035Report {
                original_sha256: original_sha,
                result_sha256: PATCHED_SHA256.to_string(),
                staged_path: dest,
            });
        }
        return Err(invalid(format!(
            "이미 존재하는 {}가 검증된 패치 LK와 다릅니다. 덮어쓰지 않습니다.",
            dest.display()
        )));
    }

    if let Some(bytes) = &stock
        && (bytes.len() != STOCK_BYTES || original_sha != STOCK_SHA256) {
            return Err(invalid(format!(
                "TB336FU ROW 18.5.10.035 순정 lk.img가 아닙니다(SHA-256={original_sha}). 패치를 적용하지 않습니다."
            )));
        }

    let patched = patched_bytes()?;
    let mut output = fs::OpenOptions::new().create_new(true).write(true).open(&dest)?;
    if let Err(e) = output.write_all(patched).and_then(|_| output.sync_all()) {
        drop(output);
        let _ = fs::remove_file(&dest);
        return Err(e.into());
    }
    if hex(&fs::read(&dest)?) != PATCHED_SHA256 {
        return Err(invalid("LPMBOX_lk.img 생성 후 SHA-256 검증 실패"));
    }
    Ok(Tb336Row035Report {
        original_sha256: original_sha,
        result_sha256: PATCHED_SHA256.to_string(),
        staged_path: dest,
    })
}

pub const DTBO_OUTPUT_FILE: &str = "LPMBOX_dtbo.img";
pub const DTBO_STOCK_SHA256: &str =
    "e9f85a512cb43a5a81bd2821f7f5aad847bc0c3ec55d9ccf9f91bda6c07e0839";
pub const DTBO_URL: &str =
    "https://github.com/dwas-KR/LPMBOX-LK/releases/download/1.0.0/TB336FU_ZUI_18.5.10.035-dtbo.img";

pub fn resolve_tb336_row035_dtbo<D>(image_dir: &Path, download: D) -> Result<&'static str>
where
    D: FnOnce(&str, &Path) -> Result<()>,
{
    if image_dir.join("dtbo.img").is_file() {
        return Ok("dtbo.img");
    }
    let dest = image_dir.join(DTBO_OUTPUT_FILE);
    if !(dest.is_file() && hex(&fs::read(&dest)?) == DTBO_STOCK_SHA256) {
        let tmp = dest.with_extension("img.download");
        let _ = fs::remove_file(&tmp);
        download(DTBO_URL, &tmp)?;
        if hex(&fs::read(&tmp)?) != DTBO_STOCK_SHA256 {
            let _ = fs::remove_file(&tmp);
            return Err(invalid("내려받은 TB336FU 035 dtbo SHA-256 검증 실패"));
        }
        let _ = fs::remove_file(&dest);
        fs::rename(&tmp, &dest)?;
    }
    Ok(DTBO_OUTPUT_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_patched_lk_matches_pin() {
        let bytes = patched_bytes().unwrap();
        assert_eq!(bytes.len(), PATCHED_BYTES);
        assert_eq!(hex(bytes), PATCHED_SHA256);
    }
    #[test]
    fn rejects_non_stock_lk() {
        let dir = std::env::temp_dir().join(format!("lpm_tb336_035_{}", std::process::id()));
        let _ = fs::create_dir(&dir);
        fs::write(dir.join("lk.img"), b"not-the-stock-lk").unwrap();
        assert!(stage_tb336_row035_lk(&dir).is_err());
        assert!(!dir.join(OUTPUT_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn falls_back_to_embedded_lk_then_reuses_when_stock_missing() {
        let dir = std::env::temp_dir().join(format!("lpm_tb336_035_reuse_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let report = stage_tb336_row035_lk(&dir).unwrap();
        assert_eq!(report.result_sha256, PATCHED_SHA256);
        assert_eq!(hex(&fs::read(dir.join(OUTPUT_FILE)).unwrap()), PATCHED_SHA256);
        assert_eq!(stage_tb336_row035_lk(&dir).unwrap().result_sha256, PATCHED_SHA256);
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn dtbo_prefers_stock_and_rejects_bad_download() {
        let dir = std::env::temp_dir().join(format!("lpm_tb336_035_dtbo_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("dtbo.img"), b"stock-dtbo").unwrap();
        let name = resolve_tb336_row035_dtbo(&dir, |_, _| panic!("must not download")).unwrap();
        assert_eq!(name, "dtbo.img");
        fs::remove_file(dir.join("dtbo.img")).unwrap();
        let bad = resolve_tb336_row035_dtbo(&dir, |_, p| {
            fs::write(p, b"not-the-dtbo").map_err(Into::into)
        });
        assert!(bad.is_err());
        assert!(!dir.join(DTBO_OUTPUT_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
