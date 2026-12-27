//! What stands in for a WebGPU device's own functions (`stand_in.js`): it notes what a renderer makes,
//! and has the browser refuse what a test chooses.

use js_sys::Promise;
use js_sys::futures::JsFuture;
use uwui_render::webgpu::Device;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/tests/common/stand_in.js")]
extern "C" {
    pub type StandIn;

    #[wasm_bindgen(constructor)]
    pub fn new(device: &Device) -> StandIn;
    #[wasm_bindgen(method)]
    pub fn refuse(this: &StandIn, through: usize, memory: bool);
    #[wasm_bindgen(method)]
    pub fn calls(this: &StandIn) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn live(this: &StandIn) -> u32;
    #[wasm_bindgen(method, getter)]
    pub fn written(this: &StandIn) -> u32;
    #[wasm_bindgen(method, js_name = uncollected)]
    fn ask_uncollected(this: &StandIn) -> Promise;
}

impl StandIn {
    /// The functions that made what the browser still keeps, though nothing uses it, by name.
    pub async fn uncollected(&self) -> String {
        let answer = JsFuture::from(self.ask_uncollected()).await;
        answer.expect("counted").as_string().expect("a text")
    }
}
