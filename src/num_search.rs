use crate::{FLIGHTS_DATA, NumResult};

// textContentで記述されるためErr()については<p>等はつけない。

pub(crate) fn num_search_core(chk_num: u16) -> Result<NumResult, String> {
    if let Some(found_data) = FLIGHTS_DATA.iter().find(|data| data.num.contains(&chk_num)) {
        let res = NumResult {
            dep: found_data.dep.to_string(),
            arr: found_data.arr.to_string(),
            num: chk_num,
        };

        Ok(res)
    } else {
        Err("データが見つかりませんでした。".to_string())
    }
}
