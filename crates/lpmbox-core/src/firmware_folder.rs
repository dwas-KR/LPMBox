use crate::{LpmError, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub const IMAGE_FOLDER_MARKER: &str = "vendor_boot-debug.img";

pub fn resolve_root_and_image_dir(selected_path: &Path) -> Result<(PathBuf, PathBuf)> {
    if !selected_path.exists() || !selected_path.is_dir() {
        return Err(LpmError::InvalidFirmwareFolder(
            selected_path.display().to_string(),
        ));
    }

    let image_dir = selected_path
        .ancestors()
        .find(|c| c.is_dir() && c.join(IMAGE_FOLDER_MARKER).is_file())
        .map(Path::to_path_buf)
        .or_else(|| {
            fs::read_dir(selected_path).ok().and_then(|entries| {
                entries
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| p.is_dir() && p.join(IMAGE_FOLDER_MARKER).is_file())
            })
        });

    let Some(image_dir) = image_dir else {
        return Err(LpmError::InvalidFirmwareFolder(format!(
            "image 폴더 또는 image 폴더를 포함한 root 폴더를 선택해야 합니다: {}",
            selected_path.display()
        )));
    };

    let root_dir = image_dir.parent().unwrap_or(&image_dir).to_path_buf();
    Ok((root_dir, image_dir))
}
