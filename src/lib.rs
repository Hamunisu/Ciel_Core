// update: 2026/09/04

use serde::Deserialize;
use std::sync::LazyLock;
use wasm_bindgen::prelude::*;

use crate::{
    num_search::num_search_core,
    search::{c_core, input_check},
};
mod num_search;
mod search;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

// --------------------------------構造体---------------------------------

// icao変換データ
#[derive(Deserialize, Debug)]
struct IcaoData {
    input: &'static str,
    icao: &'static str,
}

// 便名データ
#[derive(Deserialize, Debug)]
struct FlightsData {
    dep: &'static str,
    arr: &'static str,
    num: Vec<u16>,
}

// num_searchの構造体
#[derive(Debug)]
#[wasm_bindgen(getter_with_clone)]
pub struct NumResult {
    pub dep: String,
    pub arr: String,
    pub num: u16,
}

// --------------------------------定数---------------------------------

static ICAO_BYTES: &[u8] = include_bytes!("../postcard/icao.ciel");

#[expect(clippy::expect_used, reason = "埋め込みデータ")]
static ICAO_DATA: LazyLock<Vec<IcaoData>> = LazyLock::new(|| {
    postcard::from_bytes(ICAO_BYTES).expect("ICAOデータ取得で問題が発生しました。")
});

static FLIGHTS_BYTES: &[u8] = include_bytes!("../postcard/number.ciel");

#[expect(clippy::expect_used, reason = "埋め込みデータ")]
static FLIGHTS_DATA: LazyLock<Vec<FlightsData>> = LazyLock::new(|| {
    postcard::from_bytes(FLIGHTS_BYTES).expect("NUMBERデータ取得で問題が発生しました。")
});

// --------------------------------公開関数---------------------------------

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

// 1件のためjsでの組み立てが容易で、かつinnerhtmlを使用しないため安全である理由から構造体で返す。

#[wasm_bindgen]
pub fn num_search(num: &str) -> Result<NumResult, String> {
    // u16に変換しているため悪意あるものについては弾かれる。
    if let Ok(chk_num) = num.trim().parse::<u16>() {
        num_search_core(chk_num)
    } else {
        Err("便名として正しくありません。数値のみで入力してください。".to_string())
    }
}
