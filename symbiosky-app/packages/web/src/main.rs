#![allow(non_snake_case)]

use dioxus::prelude::*;
use dioxus_logger::tracing::{info, Level};
use partial_idl_parser::{get_idl, idl_custom_path};

pub mod common;

mod views;
use views::*;

mod header;
use header::*;

mod utils;
use utils::*;

mod fetch_parser;
use fetch_parser::*;

mod svg_assets;
pub(crate) use svg_assets::*;

mod dioxus_adapter;
pub(crate) use dioxus_adapter::*;

mod fetch_util;
pub(crate) use fetch_util::*;

mod app;
pub(crate) use app::*;

// pub(crate) const IDL_RAW_DATA: &str = idl_custom_path!(concat!(
//     env!("CARGO_WORKSPACE_DIR"),
//     "../symbiosky-contract/",
//     "target/idl/",
//     "symbiosky_contract.json"
// ));

pub(crate) const IDL_RAW_DATA: &str = idl_custom_path!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "packages/web/",
    "idls/",
    "symbiosky_contract.json"
));

fn main() {
    dioxus_logger::init(Level::INFO).expect("logger failed to init");
    launch(App);
}
