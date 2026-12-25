use crate::{FLIGHTS_DATA, ICAO_DATA};
use std::fmt::Write;

// 3or 4文字以内かつアルファベットであるかの確認 (in input_check)
fn format_check(input: &str) -> Result<&str, String> {
    if (input.len() == 3 || input.len() == 4) && input.chars().all(|c| c.is_ascii_alphanumeric()) {
        Ok(input)
    } else {
        Err("<p>ICAOもしくはIATAで入力してください</p>".to_string())
    }
}

// inputが適切かどうか確認 (in lib::search)
pub(crate) fn input_check<'a>(
    departure: &'a str,
    arrival: &'a str,
) -> Result<(&'a str, &'a str), String> {
    // 入力確認処理
    if departure.is_empty() && arrival.is_empty() {
        Err("<p>空港名を入力してください</p>".to_string())
    } else if departure.is_empty() {
        Err("<p>出発空港を入力してください</p>".to_string())
    } else if arrival.is_empty() {
        Err("<p>到着空港を入力してください</p>".to_string())
    } else {
        let f_departure = format_check(departure)?;
        let f_arrival = format_check(arrival)?;

        Ok((f_departure, f_arrival))
    }
}

fn airport(input: &str) -> Result<&'static str, String> {
    match ICAO_DATA.binary_search_by(|data| data.input.cmp(input)) {
        Ok(found) => {
            let icao_data = ICAO_DATA
                .get(found)
                .ok_or_else(|| "<p>icaoデータが取得できませんでした。</p>".to_string())?;

            Ok(icao_data.icao)
        }
        Err(_) => Err("<p>入力エラー</p>".to_string()),
    }
}

// main
pub(crate) fn c_core(departure: &str, arrival: &str) -> String {
    // 入力消滅->DBの文字に変換
    let (icao_dep, icao_arr) = match (airport(departure), airport(arrival)) {
        (Ok(d), Ok(a)) => (d, a),
        (Err(_), Ok(_)) => {
            return "<p>入力された出発空港は就航リストにありませんでした</p>".to_string();
        }
        (Ok(_), Err(_)) => {
            return "<p>入力された到着空港は就航リストにありませんでした</p>".to_string();
        }
        (Err(_), Err(_)) => {
            return "<p>出発空港と到着空港のどちらも就航リストにありませんでした</p>".to_string();
        }
    };

    if let Ok(found) =
        FLIGHTS_DATA.binary_search_by(|data| (data.dep, data.arr).cmp(&(icao_dep, icao_arr)))
    {
        if let Some(flight) = FLIGHTS_DATA.get(found) {
            let flight_len = flight.num.len();
            let mut res = String::with_capacity(128 + flight_len * 256);

            let _ = write!(
                res,
                "<p>ボタンを押してプランを作成（SimBrief）</p><p>フライトが{flight_len}件見つかりました<br></p>"
            );

            for num in &flight.num {
                let _ = write!(
                    res,
                    r#"<div class="result_a_frame"><a href="https://dispatch.simbrief.com/options/custom?airline=CJA&amp;fltnum={0}&amp;orig={1}&amp;dest={2}" target="_blank" rel="noopener noreferrer">CJA{0}便のフライト</a></div>"#,
                    num, flight.dep, flight.arr
                );
            }

            res
        } else {
            "<p>便名データが取得できませんでした。</p>".to_string()
        }
    } else {
        format!(
            r#"<p>フライトが見つかりませんでした<br>臨時便を作成しますか？</p><div class="result_a_frame"><a href="https://dispatch.simbrief.com/options/custom?airline=CJA&amp;orig={icao_dep}&amp;dest={icao_arr}" target="_blank" rel="noopener noreferrer">CJA臨時便のフライト</a></div>"#,
        )
    }
}
