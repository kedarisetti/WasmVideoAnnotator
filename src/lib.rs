use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext, WebGlBuffer, WebGlProgram, WebGlShader};

mod model;
use model::{AnnotationSet, Rect};

#[wasm_bindgen]
pub struct Renderer {
    gl: WebGl2RenderingContext,
    program: WebGlProgram,
    vbo: WebGlBuffer,
    annotations: AnnotationSet,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Result<Renderer, JsValue> {
        let gl = canvas
            .get_context("webgl2")?
            .ok_or_else(|| JsValue::from_str("WebGL2 not available"))?
            .dyn_into::<WebGl2RenderingContext>()?;

        let vert_src = r#"
            attribute vec2 a_position;
            attribute vec4 a_color;
            varying vec4 v_color;
            void main() {
                v_color = a_color;
                gl_Position = vec4(a_position, 0.0, 1.0);
            }
        "#;

        let frag_src = r#"
            precision mediump float;
            varying vec4 v_color;
            void main() {
                gl_FragColor = v_color;
            }
        "#;

        let vert = compile_shader(&gl, WebGl2RenderingContext::VERTEX_SHADER, vert_src)?;
        let frag = compile_shader(&gl, WebGl2RenderingContext::FRAGMENT_SHADER, frag_src)?;
        let program = link_program(&gl, &vert, &frag)?;

        let vbo = gl
            .create_buffer()
            .ok_or_else(|| JsValue::from_str("Unable to create buffer"))?;

        gl.use_program(Some(&program));
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&vbo));

        let stride = (6 * std::mem::size_of::<f32>()) as i32;
        let pos_loc = gl.get_attrib_location(&program, "a_position") as u32;
        let color_loc = gl.get_attrib_location(&program, "a_color") as u32;

        gl.enable_vertex_attrib_array(pos_loc);
        gl.vertex_attrib_pointer_with_i32(pos_loc, 2, WebGl2RenderingContext::FLOAT, false, stride, 0);

        gl.enable_vertex_attrib_array(color_loc);
        gl.vertex_attrib_pointer_with_i32(
            color_loc,
            4,
            WebGl2RenderingContext::FLOAT,
            false,
            stride,
            2 * std::mem::size_of::<f32>() as i32,
        );

        Ok(Renderer {
            gl,
            program,
            vbo,
            annotations: AnnotationSet::default(),
        })
    }

    pub fn set_annotations(&mut self, json: &str) -> Result<(), JsValue> {
        self.annotations = AnnotationSet::from_json(json)?;
        Ok(())
    }

    pub fn render(&mut self, time_sec: f64, canvas_width: i32, canvas_height: i32) {
        let gl = &self.gl;
        gl.viewport(0, 0, canvas_width, canvas_height);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(WebGl2RenderingContext::COLOR_BUFFER_BIT);

        let mut vertices: Vec<f32> = Vec::new();

        for ann in self.annotations.active(time_sec) {
            if let Some(rect) = ann.rect {
                push_rect(&mut vertices, rect, ann.color);
            }
        }

        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&self.vbo));
        unsafe {
            let vert_array = js_sys::Float32Array::view(&vertices);
            gl.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &vert_array,
                WebGl2RenderingContext::DYNAMIC_DRAW,
            );
        }

        gl.use_program(Some(&self.program));
        let count = (vertices.len() / 6) as i32;
        gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, count);
    }

    pub fn active_labels(&self, time_sec: f64) -> Result<JsValue, JsValue> {
        let labels: Vec<String> = self
            .annotations
            .active(time_sec)
            .iter()
            .filter_map(|a| a.label.clone())
            .collect();
        serde_wasm_bindgen::to_value(&labels).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

fn compile_shader(
    gl: &WebGl2RenderingContext,
    shader_type: u32,
    source: &str,
) -> Result<WebGlShader, JsValue> {
    let shader = gl
        .create_shader(shader_type)
        .ok_or_else(|| JsValue::from_str("Unable to create shader"))?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);

    if gl
        .get_shader_parameter(&shader, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        let log = gl.get_shader_info_log(&shader).unwrap_or_default();
        Err(JsValue::from_str(&format!("Shader compile error: {log}")))
    }
}

fn link_program(
    gl: &WebGl2RenderingContext,
    vert: &WebGlShader,
    frag: &WebGlShader,
) -> Result<WebGlProgram, JsValue> {
    let program = gl
        .create_program()
        .ok_or_else(|| JsValue::from_str("Unable to create program"))?;
    gl.attach_shader(&program, vert);
    gl.attach_shader(&program, frag);
    gl.link_program(&program);

    if gl
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(program)
    } else {
        let log = gl.get_program_info_log(&program).unwrap_or_default();
        Err(JsValue::from_str(&format!("Program link error: {log}")))
    }
}

fn push_rect(vertices: &mut Vec<f32>, rect: Rect, color: [f32; 4]) {
    let (x0, y0, x1, y1) = rect.to_clip();

    // Triangle 1
    vertices.extend_from_slice(&[x0, y0, color[0], color[1], color[2], color[3]]);
    vertices.extend_from_slice(&[x1, y0, color[0], color[1], color[2], color[3]]);
    vertices.extend_from_slice(&[x0, y1, color[0], color[1], color[2], color[3]]);

    // Triangle 2
    vertices.extend_from_slice(&[x0, y1, color[0], color[1], color[2], color[3]]);
    vertices.extend_from_slice(&[x1, y0, color[0], color[1], color[2], color[3]]);
    vertices.extend_from_slice(&[x1, y1, color[0], color[1], color[2], color[3]]);
}
