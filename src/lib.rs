// update: 2026/09/04

use serde::Deserialize;
use std::sync::LazyLock;
use wasm_bindgen::prelude::*;

use crate::module::{c_core, input_check};
mod module;

#[cfg(test)]
mod tests;

#[derive(Deserialize, Debug)]
struct IcaoData {
    input: &'static str,
    icao: &'static str,
}

#[derive(Deserialize, Debug)]
struct FlightsData {
    dep: &'static str,
    arr: &'static str,
    num: Vec<u16>,
}

static ICAO_BYTES: &[u8] = include_bytes!("../postcard/icao.ciel");

#[expect(clippy::expect_used, reason = "埋め込みデータ")]
static ICAO_DATA: LazyLock<Vec<IcaoData>> =
    LazyLock::new(|| postcard::from_bytes(ICAO_BYTES).expect("ICAOデータ取得で問題が発生しました"));

static FLIGHTS_BYTES: &[u8] = include_bytes!("../postcard/number.ciel");

#[expect(clippy::expect_used, reason = "埋め込みデータ")]
static FLIGHTS_DATA: LazyLock<Vec<FlightsData>> = LazyLock::new(|| {
    postcard::from_bytes(FLIGHTS_BYTES).expect("NUMBERデータ取得で問題が発生しました")
});

#[must_use]
#[wasm_bindgen]
pub fn search(departure: &str, arrival: &str) -> String {
    // 入力確認処理
    let (chk_dep, chk_arr) = match input_check(departure.trim(), arrival.trim()) {
        Ok((d, a)) => (d, a),
        Err(e) => return e,
    };

    c_core(&chk_dep.to_ascii_uppercase(), &chk_arr.to_ascii_uppercase())
}
