// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0304 offscreen GL smoke harness.
//!
//! Creates a headless EGL context through the port's `phantom_render::Device`
//! and glutin 0.32, loads GL functions into glow 0.18, prints the GL vendor /
//! renderer, then compiles and links one or more verbatim upstream GLSL
//! pipeline sources through the port's `Pipeline::init` code path.
//!
//! This is a smoke test only: it makes no pixel-parity claim and never
//! touches the host display session. Run it under `xvfb-run -a` with
//! `LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11`.

use glow::HasContext;
use glutin::context::{
    ContextApi, GlProfile, NotCurrentContext, PossiblyCurrentGlContext, Version,
};
use glutin::display::GlDisplay;
use phantom_render::render::opengl::device::Options as DeviceOptions;
use phantom_render::render::opengl::shaders::PIPELINE_DESCS;

fn main() {
    match run() {
        Ok(()) => println!("SMOKE result=PASS"),
        Err(message) => {
            eprintln!("SMOKE result=FAIL reason={message}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), String> {
    for key in [
        "DISPLAY",
        "LIBGL_ALWAYS_SOFTWARE",
        "GALLIUM_DRIVER",
        "EGL_PLATFORM",
    ] {
        println!("ENV {key}={}", std::env::var(key).unwrap_or_else(|_| "<unset>".into()));
    }

    // Port code path: raw EGL display + config selection (upstream
    // src/renderer/opengl/Device.zig). A null native display selects
    // EGL_DEFAULT_DISPLAY, which under Xvfb + EGL_PLATFORM=x11 is Mesa.
    let device = phantom_render::render::Device::init(DeviceOptions::default())
        .map_err(|e| format!("phantom_render::Device::init failed: {e:?}"))?;
    println!("SMOKE device=ok backend=EGL");

    // OpenGL 4.3 core matches port/phantom-render's MIN_VERSION_* and
    // upstream/src/renderer/OpenGL.zig:38-40.
    let attributes = glutin::context::ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(Version::new(4, 3))))
        .with_profile(GlProfile::Core)
        .build(None);
    let not_current = unsafe { device.display.create_context(&device.config, &attributes) }
        .map_err(|e| format!("glutin create_context failed: {e}"))?;
    println!("SMOKE context_created=ok api=OpenGL-4.3-core");

    // No window and no host-session surface: make the EGL context current
    // surfaceless on this thread (fall back to a tiny pbuffer if needed).
    let current = match not_current {
        NotCurrentContext::Egl(context) => context
            .make_current_surfaceless()
            .map_err(|e| format!("make_current_surfaceless failed: {e}"))?,
        #[allow(unreachable_patterns)]
        other => return Err(format!("expected an EGL context, got {other:?}")),
    };

    // SAFETY: the GL context is current on this thread, and the display
    // outlives every GL object created below.
    let gl = unsafe {
        glow::Context::from_loader_function_cstr(|name| device.display.get_proc_address(name))
    };
    println!("SMOKE glow_loader=ok");

    let vendor = unsafe { gl.get_parameter_string(glow::VENDOR) };
    let renderer = unsafe { gl.get_parameter_string(glow::RENDERER) };
    let version = unsafe { gl.get_parameter_string(glow::VERSION) };
    let glsl_version = unsafe { gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION) };
    println!("GL_VENDOR={vendor}");
    println!("GL_RENDERER={renderer}");
    println!("GL_VERSION={version}");
    println!("GL_SHADING_LANGUAGE_VERSION={glsl_version}");

    if !renderer.contains("llvmpipe") {
        return Err(format!("expected llvmpipe software renderer, got {renderer}"));
    }

    // Port code path: build.rs-expanded verbatim upstream GLSL is compiled
    // and linked by pipeline.rs (upstream Pipeline.init). Report every
    // pipeline so a single broken shader cannot hide the rest.
    let mut linked = 0usize;
    for (name, description) in PIPELINE_DESCS {
        match description.init_pipeline(&gl) {
            Ok(pipeline) => {
                let status = unsafe { gl.get_program_link_status(pipeline.program) };
                println!("SHADER {name} compile=ok link={}", if status { "ok" } else { "fail" });
                if status {
                    linked += 1;
                }
                pipeline.deinit(&gl);
            }
            Err(error) => println!("SHADER {name} compile=error error={error:?}"),
        }
    }
    println!("SMOKE shaders_linked={linked}/{}", PIPELINE_DESCS.len());
    if linked == 0 {
        return Err("no upstream GLSL program compiled and linked".into());
    }

    // Mirror upstream's symmetric make-current / release-current discipline.
    current
        .make_not_current()
        .map_err(|e| format!("make_not_current failed: {e}"))?;
    println!("SMOKE context_released=ok");
    Ok(())
}
