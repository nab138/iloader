use rootcause::{option_ext::OptionExt, prelude::*};
use serde::Deserialize;

pub static ALTSTORE_SOURCE_URL: &str = "https://apps.altstore.io";

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AltSource {
    pub name: String,
    pub identifier: String,
    pub apps: Vec<AltSourceApp>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AltSourceApp {
    pub name: String,
    pub bundle_identifier: String,
    pub versions: Vec<AltSourceVersion>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AltSourceVersion {
    pub version: String,

    #[serde(rename = "downloadURL")]
    pub download_url: String,
}

pub async fn get_altstore_url(url: &str) -> Result<String, Report> {
    let source: AltSource = reqwest::get(url)
        .await
        .context("Failed to fetch AltStore AltSource")?
        .json()
        .await
        .context("Failed to parse AltStore AltSource")?;

    // TODO: Get latest version that supports user's iOS version
    let url = source
        .apps
        .first()
        .and_then(|app| app.versions.first())
        .map(|version| version.download_url.clone())
        .ok_or_report()
        .context("Failed to get download URL from AltStore AltSource")?;

    Ok(url)
}
