// --------------------------------テスト--------------------------------

use crate::{FLIGHTS_DATA, ICAO_DATA};

#[test]
fn data_check() {
    std::sync::LazyLock::force(&ICAO_DATA);
    std::sync::LazyLock::force(&FLIGHTS_DATA);
}

#[test]
fn sort_test() {
    // ソートがちゃんとしているか

    // White Listのデータ
    for pair in ICAO_DATA.windows(2) {
        if let [a, b] = pair {
            assert!(a.input < b.input);
        }
    }

    for pair in FLIGHTS_DATA.windows(2) {
        if let [a, b] = pair {
            assert!((a.dep, a.arr) < (b.dep, b.arr));
        }
    }
}
