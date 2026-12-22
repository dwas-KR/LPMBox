

pub struct CnRomEntry {
    pub model: &'static str,
    pub product_name: &'static str,
    pub mtm: &'static str,
    pub version: &'static str,
    pub download_url: &'static str,
}

pub const UNZIP_PASSWORD: &str = "FC(fv:SknR";

pub const CATALOG: &[CnRomEntry] = &[
    CnRomEntry {
        model: "TB375FC",
        product_name: "小新pad pro 12.7 2025",
        mtm: "ZAE70000CN",
        version: "TB375FC_ZUX_1.5.10.103",
        download_url: "http://zsk-cdn.lenovows.com/%E7%9F%A5%E8%AF%86%E5%BA%93/Flash_tool_image/TB375FC_ZUX_1.5.10.103_Tool.7z",
    },
    CnRomEntry {
        model: "TB335FC",
        product_name: "小新平板11-WIFI版",
        mtm: "ZAFT0002CN",
        version: "TB335FC_ZUXOS_1.5.10.321",
        download_url: "http://zsk-cdn.lenovows.com/%E7%9F%A5%E8%AF%86%E5%BA%93/Flash_tool_image/TB335FC_ZUXOS_1.5.10.321_Tool.7z",
    },
];

#[cfg(test)]
mod tests {
    use super::{CATALOG, UNZIP_PASSWORD};

    #[test]
    fn catalogue_has_both_supported_models() {
        let models: Vec<&str> = CATALOG.iter().map(|e| e.model).collect();
        assert!(models.contains(&"TB375FC"), "{models:?}");
        assert!(models.contains(&"TB335FC"), "{models:?}");
    }

    #[test]
    fn every_entry_has_an_https_or_lenovo_cdn_download_url() {
        for entry in CATALOG {
            assert!(
                entry.download_url.starts_with("http://zsk-cdn.lenovows.com/")
                    || entry.download_url.starts_with("https://"),
                "non-Lenovo-CDN URL for {}: {}",
                entry.model,
                entry.download_url,
            );
            assert!(
                entry.download_url.contains(entry.version),
                "download url missing its version string: {}",
                entry.download_url,
            );
        }
    }

    #[test]
    fn versions_match_cn_rom_prefix_of_their_model() {
        for entry in CATALOG {
            assert!(
                entry.version.starts_with(entry.model),
                "version {} does not start with its model {}",
                entry.version,
                entry.model,
            );
        }
    }

    #[test]
    #[ignore = "Lenovo 서버에 실제로 조회"]
    fn lenovo_server_knows_every_model() {
        for entry in CATALOG {
            let latest = lpmbox_device::lenovo_cn_rom::fetch_latest_cn_rom(entry.model, entry.mtm)
                .unwrap_or_else(|err| panic!("{}: {err}", entry.model));
            println!("{} -> {} {}", entry.model, latest.version, latest.download_url);
        }
    }

    #[test]
    fn shared_password_is_non_empty() {
        assert!(!UNZIP_PASSWORD.is_empty());
    }
}
