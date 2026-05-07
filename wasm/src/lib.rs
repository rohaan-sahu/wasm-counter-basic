use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Counter {
	value: i32,
}

#[wasm_bindgen]
impl Counter {
	#[wasm_bindgen(constructor)]
	pub fn new() -> Counter { Counter {value: 0}}
	pub fn increment(&mut self) {self.value +=1; }
	pub fn decrement(&mut self) {self.value -=1; }
	pub fn reset(&mut self) {self.value = 0; }
	pub fn get(&self)->i32 {self.value}
}
