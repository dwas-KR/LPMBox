use std::time::Duration;

const LATEST_ROM_URL: &str =
    "https://ptstpd.lenovo.com.cn/home/ConfigurationQuery/getPadFlashingMachine";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LenovoCnRomPackage {
    pub version: String,
    pub download_url: String,
}

pub fn fetch_latest_cn_rom(model: &str, mtm: &str) -> Result<LenovoCnRomPackage, String> {
    let body = ureq::post(LATEST_ROM_URL)
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .header("content-type", "application/json; charset=utf-8")
        .send(serde_json::json!({ "mtm": mtm }).to_string())
        .and_then(|mut response| response.body_mut().read_to_string())
        .map_err(|err| format!("Lenovo 서버에 연결하지 못했습니다: {err}"))?;
    parse_latest(model, &body)
        .ok_or_else(|| "Lenovo 서버의 응답에 최신 버전 정보가 없습니다.".to_string())
}

fn parse_latest(model: &str, body: &str) -> Option<LenovoCnRomPackage> {
    let body = serde_json::from_str::<serde_json::Value>(body).ok()?;
    let entry = body.get("data")?.get(0)?;
    let version = entry.get("latest_version")?.as_str()?.trim().to_string();
    let download_url = entry
        .get("download_url")?
        .as_str()?
        .trim()
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b":/._-%".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect::<String>();
    let valid = version.starts_with(&format!("{model}_"))
        && download_url.starts_with("http")
        && download_url.ends_with(&format!("/{version}_Tool.7z"));
    valid.then_some(LenovoCnRomPackage { version, download_url })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(version: &str, url: &str) -> String {
        serde_json::json!({
            "code": 200,
            "data": [{ "latest_version": version, "download_url": url }]
        })
        .to_string()
    }

    #[test]
    fn official_response_becomes_an_openable_link() {
        let body = response(
            "TB335FC_ZUXOS_1.5.10.321",
            "http://zsk-cdn.lenovows.com/知识库/Flash_tool_image/TB335FC_ZUXOS_1.5.10.321_Tool.7z",
        );
        assert_eq!(
            parse_latest("TB335FC", &body),
            Some(LenovoCnRomPackage {
                version: "TB335FC_ZUXOS_1.5.10.321".to_string(),
                download_url: "http://zsk-cdn.lenovows.com/%E7%9F%A5%E8%AF%86%E5%BA%93/Flash_tool_image/TB335FC_ZUXOS_1.5.10.321_Tool.7z".to_string(),
            })
        );
    }

    #[test]
    fn wrong_or_broken_responses_are_rejected() {
        let good = "http://zsk-cdn.lenovows.com/a/TB335FC_ZUXOS_1.5.10.321_Tool.7z";
        for body in [
            String::new(),
            "<html></html>".to_string(),
            r#"{"code":201,"message":"获取失败","data":null}"#.to_string(),
            r#"{"code":200,"data":[]}"#.to_string(),
            response("", good),
            response("TB375FC_ZUX_1.5.10.103", good),
            response("TB335FC_ZUXOS_1.5.10.400", good),
            response("TB335FC_ZUXOS_1.5.10.321", "file:///C:/TB335FC_ZUXOS_1.5.10.321_Tool.7z"),
            response("TB335FC_ZUXOS_1.5.10.321", ""),
        ] {
            assert_eq!(parse_latest("TB335FC", &body), None, "{body}");
        }
    }

    #[test]
    fn link_never_contains_shell_characters() {
        let body = response(
            "TB335FC_ZUXOS_1",
            "http://a/\" & calc.exe & \"/TB335FC_ZUXOS_1_Tool.7z",
        );
        let url = parse_latest("TB335FC", &body).unwrap().download_url;
        assert!(url.chars().all(|c| c.is_ascii_alphanumeric() || ":/._-%".contains(c)), "{url}");
    }
}
