use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = confetti)]
    fn confetti(options: &JsValue);
}

fn fire_confetti() {
    for angle in (0..360).step_by(45) {
        let opts = js_sys::Object::new();
        let origin = js_sys::Object::new();
        js_sys::Reflect::set(&origin, &"x".into(), &0.5.into()).unwrap();
        js_sys::Reflect::set(&origin, &"y".into(), &0.5.into()).unwrap();
        js_sys::Reflect::set(&opts, &"origin".into(), &origin.into()).unwrap();
        js_sys::Reflect::set(&opts, &"angle".into(), &JsValue::from(angle)).unwrap();
        js_sys::Reflect::set(&opts, &"spread".into(), &60.0.into()).unwrap();
        js_sys::Reflect::set(&opts, &"particleCount".into(), &25.into()).unwrap();
        js_sys::Reflect::set(&opts, &"startVelocity".into(), &30.0.into()).unwrap();
        js_sys::Reflect::set(&opts, &"ticks".into(), &60.into()).unwrap();
        confetti(&opts.into());
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        div {
            class: "flex flex-col items-center justify-center min-h-screen gap-8",
            h1 {
                class: "text-5xl font-bold text-white",
                "Dioxus "
                span { class: "text-purple-400", "x" }
                " Confetti"
            }
            button {
                class: "px-8 py-4 text-2xl font-bold text-white bg-purple-600 rounded-lg hover:bg-purple-700 active:scale-95 transition-all cursor-pointer",
                onclick: move |_| fire_confetti(),
                "Celebrate"
            }
        }
    }
}
