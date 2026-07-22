#![deny(missing_docs)]

//! Syro localization service entry point.

mod catalog;
mod ipc;
mod locale;
mod service;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let service = service::LocalizationService::from_default_paths();
    service.describe_startup();
    Ok(())
}
