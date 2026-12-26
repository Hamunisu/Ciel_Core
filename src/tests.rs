// --------------------------------テスト--------------------------------

use crate::{FLIGHTS_DATA, ICAO_DATA, num_search};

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

#[test]
fn num_test() {
    let rjtt_rjoo = num_search("1600").unwrap();
    assert_eq!(rjtt_rjoo.dep, "RJTT");
    assert_eq!(rjtt_rjoo.arr, "RJOO");
    assert_eq!(rjtt_rjoo.num, 1600);
}
