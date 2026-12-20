//! Translates Evani's material expressions to WGSL. No graphics API or DOM access.
//! The caller owns resource bindings, formats, depth convention and coordinates.
use naga::{
    ShaderStage,
    back::wgsl,
    front::glsl,
    valid::{Capabilities, ValidationFlags, Validator},
};
use wasm_bindgen::prelude::*;

pub fn compile(source: &str, stage: ShaderStage) -> Result<String, String> {
    let module = glsl::Frontend::default()
        .parse(&glsl::Options::from(stage), source)
        .map_err(|error| error.emit_to_string(source))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::default())
        .validate(&module)
        .map_err(|error| error.emit_to_string(source))?;
    wgsl::write_string(&module, &info, wgsl::WriterFlags::empty())
        .map_err(|error| error.to_string())
}

#[wasm_bindgen]
pub fn material(source: &str, vertex: bool) -> Result<String, String> {
    compile(
        source,
        if vertex {
            ShaderStage::Vertex
        } else {
            ShaderStage::Fragment
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_both_stages_and_reports_invalid_material() {
        let v = "#version 450\nlayout(location=0) in vec3 p; void main(){gl_Position=vec4(p,1.);}";
        assert!(material(v, true).unwrap().contains("@vertex"));
        let f = "#version 450\nlayout(set=0,binding=1) uniform texture2D t;
            layout(set=0,binding=2) uniform sampler s;
            layout(location=0) out vec4 paint;
            void main(){paint=texture(sampler2D(t,s),vec2(.5));}";
        assert!(material(f, false).unwrap().contains("textureSample("));
        assert!(material("not a shader", false).is_err());
    }
}
