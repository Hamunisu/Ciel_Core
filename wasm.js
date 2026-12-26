import init, { num_search, search } from "./pkg/ciel_core2.js";

async function main() {
  await init();
  const dep = document.getElementById("dep");
  const arr = document.getElementById("arr");
  const enter = document.getElementById("enter");
  const result = document.getElementById("result");
  const num = document.getElementById("num");
  const enter_num = document.getElementById("enter_num");
  const number_result = document.getElementById("number_result");
  const res_dep = document.getElementById("res_dep");
  const res_arr = document.getElementById("res_arr");
  const res_num = document.getElementById("res_num");
  const error_num = document.getElementById("error_num");

  if (!dep || !arr || !result || !enter || !num || !enter_num || !number_result || !res_dep || !res_arr || !res_num) {
    console.error("e00001: HTMLのIDが見つかりません");
    return;
  }

  const Wasm = () => {
    const resultText = search(dep.value, arr.value);

    result.innerHTML = resultText;
  };

  const Num_wasm = () => {
    try {
      const result_data = num_search(num.value);
      res_dep.textContent = result_data.dep;
      res_arr.textContent = result_data.arr;
      res_num.textContent = result_data.num;
      error_num.textContent = "";
      number_result.hidden = false;
    } catch (e) {
      number_result.hidden = true;
      error_num.textContent = typeof e === "string" ? e : "エラーが発生しました。"
    }
  }


  if (enter) {
    enter.addEventListener("click", () => {
      Wasm();
    });
  }

  const ClickEnter = (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      enter.click();
    }
  };

  dep.addEventListener("keydown", ClickEnter);
  arr.addEventListener("keydown", ClickEnter);

    enter_num.addEventListener("click", Num_wasm);

    const ClickNumEnter = (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        enter_num.click();
      }
    };

    num.addEventListener("keydown", ClickNumEnter);
}

main();
