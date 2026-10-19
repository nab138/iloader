use isideload::{
    auth::apple_account::AppleAccount,
    dev::certificates::CertificatesApi,
    sideload::sideloader::Sideloader,
    util::callbacks::{ExtensionsBehaviorCallback, MaxCertsCallback},
};
use rootcause::Report;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::error::AppError;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[wasm_bindgen(getter_with_clone)]
pub struct Account {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

impl Account {
    pub fn from_account(account: &AppleAccount) -> Result<Self, Report> {
        let (first, last) = account.get_name()?;
        Ok(Self {
            email: account.email.clone(),
            first_name: first.into(),
            last_name: last.into(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct CertificateInfo {
    pub name: Option<String>,
    pub certificate_id: Option<String>,
    pub serial_number: Option<String>,
    pub machine_name: Option<String>,
    pub machine_id: Option<String>,
}

pub async fn get_certificates<C: MaxCertsCallback, E: ExtensionsBehaviorCallback>(
    sideloader: &mut Sideloader<C, E>,
) -> Result<Vec<CertificateInfo>, AppError> {
    let team = sideloader.get_team().await?;
    let dev_session = sideloader.get_dev_session();

    let certificates = dev_session.list_all_development_certs(&team, None).await?;

    Ok(certificates
        .into_iter()
        .map(|cert| CertificateInfo {
            name: cert.name,
            certificate_id: cert.certificate_id,
            serial_number: cert.serial_number,
            machine_name: cert.machine_name,
            machine_id: cert.machine_id,
        })
        .collect())
}

pub async fn revoke_certificate<C: MaxCertsCallback, E: ExtensionsBehaviorCallback>(
    serial_number: String,
    sideloader: &mut Sideloader<C, E>,
) -> Result<(), AppError> {
    let team = sideloader.get_team().await?;
    let dev_session = sideloader.get_dev_session();

    dev_session
        .revoke_development_cert(&team, &serial_number, None)
        .await?;

    Ok(())
}
