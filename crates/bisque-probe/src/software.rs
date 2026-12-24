//! Drawing with DirectX 12 on the processor: WARP, which is part of Windows. GitHub's machines have no graphics card, and
//! the OpenGL of Windows itself is 1.1, too old for egui.

use std::sync::Arc;

use eframe::{egui_wgpu, wgpu, NativeOptions, Renderer};

pub fn draw_with_the_processor(options: &mut NativeOptions) {
    let _ = log::set_logger(&Stderr);
    log::set_max_level(log::LevelFilter::Info);
    let mut setup = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    setup.native_adapter_selector = Some(Arc::new(|adapters, surface| {
        let fits = |a: &&wgpu::Adapter| a.get_info().device_type == wgpu::DeviceType::Cpu && surface.is_none_or(|s| a.is_surface_supported(s));
        adapters.iter().find(fits).cloned().ok_or_else(|| {
            let all: Vec<_> = adapters.iter().map(|a| a.get_info()).map(|i| format!("{:?} ({:?})", i.name, i.device_type)).collect();
            format!("DirectX 12 has no software adapter for this window, only: [{}]", all.join(", "))
        })
    }));
    options.renderer = Renderer::Wgpu;
    options.wgpu_options.wgpu_setup = setup.into();
    // Nobody watches: never wait for a screen.
    options.wgpu_options.surface.present_mode = wgpu::PresentMode::AutoNoVsync;
}

/// What wgpu and eframe have to say when the window doesn't open or stays empty.
struct Stderr;

impl log::Log for Stderr {
    fn enabled(&self, m: &log::Metadata<'_>) -> bool {
        m.level() <= log::Level::Warn || ["eframe", "egui_wgpu"].iter().any(|t| m.target().starts_with(t))
    }

    fn log(&self, r: &log::Record<'_>) {
        if self.enabled(r.metadata()) {
            eprintln!("     [{} {}] {}", r.level(), r.target(), r.args());
        }
    }

    fn flush(&self) {}
}
