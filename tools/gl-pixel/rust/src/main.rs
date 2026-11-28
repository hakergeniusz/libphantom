// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0308 Rust pixel core. Renders the shared input states through the
//! port's own `PIPELINE_DESCS` (verbatim upstream GLSL, expanded by build.rs)
//! into an offscreen RGBA8 framebuffer and writes raw pixel dumps.
//!
//! Run under `xvfb-run -a` with LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe
//! EGL_PLATFORM=x11. No host-session GUI is ever used.

use glow::HasContext;
use glutin::context::{ContextApi, GlProfile, NotCurrentContext, Version};
use glutin::context::PossiblyCurrentGlContext;
use glutin::display::GlDisplay;
use phantom_render::render::opengl::device::Options as DeviceOptions;
use phantom_render::render::opengl::shaders::{PIPELINE_DESCS, Uniforms};
use std::mem::{offset_of, size_of};

const MAGIC: &[u8; 8] = b"GLPIX1\0\0";
const PIPELINE_ORDER: [&str; 5] = ["bg_color", "cell_bg", "cell_text", "image", "bg_image"];

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).ok_or("reader overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated input")?;
        self.at = end;
        Ok(slice)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn blob(&mut self, item_size: usize) -> Result<Vec<u8>, String> {
        let count = self.u32()? as usize;
        Ok(self.take(count * item_size)?.to_vec())
    }
}

struct State {
    id: u32,
    uniforms: Vec<u8>,
    cells: Vec<u8>,
    texts: Vec<u8>,
    images: Vec<u8>,
    bginfos: Vec<u8>,
}

fn read_input(path: &str) -> Result<(u32, u32, Vec<u8>, Vec<State>, Vec<u8>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {path}: {e}"))?;
    let mut r = Reader { bytes: &bytes, at: 0 };
    if r.take(8)? != MAGIC {
        return Err("bad magic".into());
    }
    let width = r.u32()?;
    let height = r.u32()?;
    let count = r.u32()?;
    let mut textures = Vec::new();
    for _ in 0..3 {
        textures.push(r.blob(1)?);
    }
    let mut states = Vec::new();
    for _ in 0..count {
        states.push(State {
            id: r.u32()?,
            uniforms: r.take(144)?.to_vec(),
            cells: r.blob(4)?,
            texts: r.blob(32)?,
            images: r.blob(48)?,
            bginfos: r.blob(8)?,
        });
    }
    if r.at != bytes.len() {
        return Err(format!("trailing input bytes: {} != {}", r.at, bytes.len()));
    }
    let mut echo = Vec::new();
    for tex in &textures {
        echo.extend_from_slice(tex);
    }
    for s in &states {
        echo.extend_from_slice(&s.uniforms);
        echo.extend_from_slice(&s.cells);
        echo.extend_from_slice(&s.texts);
        echo.extend_from_slice(&s.images);
        echo.extend_from_slice(&s.bginfos);
    }
    Ok((width, height, textures[0].clone(), states, echo))
}

fn assert_layouts() -> Result<(), String> {
    let checks = [
        (size_of::<Uniforms>(), 144, "Uniforms size"),
        (offset_of!(Uniforms, projection_matrix), 0, "projection_matrix"),
        (offset_of!(Uniforms, screen_size), 64, "screen_size"),
        (offset_of!(Uniforms, cell_size), 72, "cell_size"),
        (offset_of!(Uniforms, grid_size), 80, "grid_size"),
        (offset_of!(Uniforms, grid_padding), 96, "grid_padding"),
        (offset_of!(Uniforms, padding_extend), 112, "padding_extend"),
        (offset_of!(Uniforms, min_contrast), 116, "min_contrast"),
        (offset_of!(Uniforms, cursor_pos), 120, "cursor_pos"),
        (offset_of!(Uniforms, cursor_color), 124, "cursor_color"),
        (offset_of!(Uniforms, bg_color), 128, "bg_color"),
        (offset_of!(Uniforms, bools), 132, "bools"),
    ];
    for (actual, expected, name) in checks {
        if actual != expected {
            return Err(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    println!("RUST layout Uniforms size=144 offsets=ok pipelines={}", PIPELINE_DESCS.len());
    Ok(())
}

fn make_texture(gl: &glow::Context, target: u32, internal: i32, format: u32, data: &[u8]) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture().map_err(|e| format!("create_texture: {e}"))?;
        gl.bind_texture(target, Some(tex));
        gl.tex_parameter_i32(target, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
        gl.tex_parameter_i32(target, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
        gl.tex_parameter_i32(target, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(target, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        gl.tex_image_2d(target, 0, internal, 16, 16, 0, format, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(data)));
        gl.bind_texture(target, None);
        Ok(tex)
    }
}

fn make_buffer(gl: &glow::Context, target: u32, data: &[u8], binding: Option<u32>) -> Result<glow::Buffer, String> {
    unsafe {
        let buf = gl.create_buffer().map_err(|e| format!("create_buffer: {e}"))?;
        gl.bind_buffer(target, Some(buf));
        gl.buffer_data_u8_slice(target, data, glow::DYNAMIC_DRAW);
        if let Some(index) = binding {
            gl.bind_buffer_base(target, index, Some(buf));
        }
        gl.bind_buffer(target, None);
        Ok(buf)
    }
}

fn run() -> Result<(), String> {
    let input_path = std::env::var("GL_PIXEL_INPUT").unwrap_or_else(|_| "/var/cache/zstd5/libphantom-gl-pixel/states.bin".into());
    let out_dir = std::env::var("GL_PIXEL_OUT").unwrap_or_else(|_| "/var/cache/zstd5/libphantom-gl-pixel/rust".into());
    let (width, height, gray, states, echo) = read_input(&input_path)?;
    if width != 64 || height != 32 {
        return Err(format!("unexpected size {width}x{height}"));
    }
    assert_layouts()?;

    for key in ["DISPLAY", "LIBGL_ALWAYS_SOFTWARE", "GALLIUM_DRIVER", "EGL_PLATFORM"] {
        println!("ENV {key}={}", std::env::var(key).unwrap_or_else(|_| "<unset>".into()));
    }

    let device = phantom_render::render::Device::init(DeviceOptions::default())
        .map_err(|e| format!("Device::init: {e:?}"))?;
    println!("RUST device=ok backend=EGL");
    let attributes = glutin::context::ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(Version::new(4, 3))))
        .with_profile(GlProfile::Core)
        .build(None);
    let not_current = unsafe { device.display.create_context(&device.config, &attributes) }
        .map_err(|e| format!("create_context: {e}"))?;
    let current = match not_current {
        NotCurrentContext::Egl(c) => c.make_current_surfaceless().map_err(|e| format!("make_current: {e}"))?,
        other => return Err(format!("expected EGL context, got {other:?}")),
    };
    println!("RUST context=ok api=OpenGL-4.3-core");
    let gl = unsafe {
        glow::Context::from_loader_function_cstr(|name| device.display.get_proc_address(name))
    };
    let renderer = unsafe { gl.get_parameter_string(glow::RENDERER) };
    let version = unsafe { gl.get_parameter_string(glow::VERSION) };
    println!("GL_RENDERER={renderer}");
    println!("GL_VERSION={version}");
    if !renderer.contains("llvmpipe") {
        return Err(format!("expected llvmpipe, got {renderer}"));
    }

    std::fs::write(format!("{out_dir}/input_echo.bin"), &echo).map_err(|e| format!("write echo: {e}"))?;

    unsafe {
        let gray_tex = make_texture(&gl, glow::TEXTURE_RECTANGLE, glow::R8 as i32, glow::RED, &gray)?;
        // The generator writes three 256-byte textures back-to-back in `states.bin`;
        // re-read them from the input echo prefix for color/image data.
        let raw = std::fs::read(&input_path).map_err(|e| format!("reread: {e}"))?;
        let mut rr = Reader { bytes: &raw, at: 20 };
        let gray_bytes = rr.blob(1)?;
        let color_bytes = rr.blob(1)?;
        let image_bytes = rr.blob(1)?;
        debug_assert_eq!(gray_bytes, gray);
        let color_tex = make_texture(&gl, glow::TEXTURE_RECTANGLE, glow::RGBA8 as i32, glow::RGBA, &color_bytes)?;
        let image_tex = make_texture(&gl, glow::TEXTURE_2D, glow::RGBA8 as i32, glow::RGBA, &image_bytes)?;

        let color_rt = gl.create_texture().map_err(|e| format!("create_texture: {e}"))?;
        gl.bind_texture(glow::TEXTURE_2D, Some(color_rt));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, width as i32, height as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
        gl.bind_texture(glow::TEXTURE_2D, None);

        let ubo = make_buffer(&gl, glow::UNIFORM_BUFFER, &[0u8; 144], Some(1))?;

        let pipelines: Vec<_> = PIPELINE_DESCS.iter().map(|(name, desc)| {
            desc.init_pipeline(&gl)
                .map(|p| (name.to_string(), p))
                .map_err(|e| format!("init {name}: {e:?}"))
        }).collect::<Result<Vec<_>, _>>()?;
        for (name, p) in &pipelines {
            println!("RUST pipeline {name} program={:?} stride={} blend={}", p.program, p.stride, p.blending_enabled);
        }

        let mut frames = 0usize;
        for state in &states {
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(ubo));
            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, &state.uniforms);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            let ssbo = make_buffer(&gl, glow::SHADER_STORAGE_BUFFER, &state.cells, None)?;
            let vb_text = make_buffer(&gl, glow::ARRAY_BUFFER, &state.texts, None)?;
            let vb_image = make_buffer(&gl, glow::ARRAY_BUFFER, &state.images, None)?;
            let vb_bg = make_buffer(&gl, glow::ARRAY_BUFFER, &state.bginfos, None)?;

            for (index, (name, p)) in pipelines.iter().enumerate() {
                if PIPELINE_ORDER[index] != name.as_str() {
                    return Err(format!("pipeline order mismatch at {index}: {name}"));
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(p.fbo));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(color_rt), 0);
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    return Err(format!("incomplete FBO for {name}"));
                }
                gl.viewport(0, 0, width as i32, height as i32);
                gl.clear_color(0.0, 0.0, 0.0, 0.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                gl.use_program(Some(p.program));
                gl.bind_vertex_array(Some(p.vao));
                gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(ubo));
                gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, 1, Some(ssbo));
                if index == 0 || index == 1 {
                    gl.bind_texture(glow::TEXTURE_RECTANGLE, Some(gray_tex));
                } else if index == 2 {
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_RECTANGLE, Some(gray_tex));
                    gl.active_texture(glow::TEXTURE1);
                    gl.bind_texture(glow::TEXTURE_RECTANGLE, Some(color_tex));
                } else {
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(image_tex));
                }
                match index {
                    2 => gl.bind_vertex_buffer(0, Some(vb_text), 0, p.stride as i32),
                    3 => gl.bind_vertex_buffer(0, Some(vb_image), 0, p.stride as i32),
                    4 => gl.bind_vertex_buffer(0, Some(vb_bg), 0, p.stride as i32),
                    _ => {}
                }
                if p.blending_enabled {
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
                } else {
                    gl.disable(glow::BLEND);
                }
                match index {
                    0 | 1 => gl.draw_arrays(glow::TRIANGLES, 0, 3),
                    2 | 3 => gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, if index == 2 { (state.texts.len() / 32) as i32 } else { (state.images.len() / 48) as i32 }),
                    4 => gl.draw_arrays_instanced(glow::TRIANGLES, 0, 3, (state.bginfos.len() / 8) as i32),
                    _ => unreachable!(),
                }
                let mut pixels = vec![0u8; (width * height * 4) as usize];
                gl.read_pixels(0, 0, width as i32, height as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut pixels)));
                let gl_err = gl.get_error();
                if gl_err != glow::NO_ERROR {
                    return Err(format!("GL error 0x{gl_err:x} in state {} pipeline {name}", state.id));
                }
                let mut dump = Vec::with_capacity(8 + pixels.len());
                dump.extend_from_slice(b"GLPIXEL1");
                dump.extend_from_slice(&pixels);
                let path = format!("{out_dir}/s{}_{}.rgba", state.id, name);
                std::fs::write(&path, &dump).map_err(|e| format!("write {path}: {e}"))?;
                frames += 1;
                println!("RUST frame state={} pipeline={name} bytes={}", state.id, pixels.len());
            }
            gl.delete_buffer(ssbo);
            gl.delete_buffer(vb_text);
            gl.delete_buffer(vb_image);
            gl.delete_buffer(vb_bg);
        }
        for (_name, p) in pipelines {
            p.deinit(&gl);
        }
        gl.delete_buffer(ubo);
        gl.delete_texture(gray_tex);
        gl.delete_texture(color_tex);
        gl.delete_texture(image_tex);
        gl.delete_texture(color_rt);
        println!("RUST frames={frames} result=PASS");
    }

    current.make_not_current().map_err(|e| format!("make_not_current: {e}"))?;
    Ok(())
}

fn main() {
    match run() {
        Ok(()) => println!("RUST result=PASS"),
        Err(message) => {
            eprintln!("RUST result=FAIL reason={message}");
            std::process::exit(1);
        }
    }
}
