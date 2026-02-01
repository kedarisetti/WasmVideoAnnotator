use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn to_clip(&self) -> (f32, f32, f32, f32) {
        let x0 = self.x * 2.0 - 1.0;
        let y0 = 1.0 - self.y * 2.0;
        let x1 = (self.x + self.w) * 2.0 - 1.0;
        let y1 = 1.0 - (self.y + self.h) * 2.0;
        (x0, y0, x1, y1)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Annotation {
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub rect: Option<Rect>,
    #[serde(default = "default_color")]
    pub color: [f32; 4],
}

fn default_color() -> [f32; 4] {
    [0.0, 0.8, 1.0, 0.35]
}

#[derive(Clone, Debug, Default)]
pub struct AnnotationSet {
    items: Vec<Annotation>,
}

impl AnnotationSet {
    pub fn from_json(json: &str) -> Result<Self, JsValue> {
        let items: Vec<Annotation> = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Invalid annotations JSON: {e}")))?;
        Ok(Self { items })
    }

    pub fn active(&self, time_sec: f64) -> Vec<Annotation> {
        self.items
            .iter()
            .filter(|a| time_sec >= a.start && time_sec <= a.end)
            .cloned()
            .collect()
    }
}
