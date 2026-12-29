//! What the elements for screen readers cost: from the tree egui gives to the last change of an element.

use std::cell::Cell;

use egui::{Context, FullOutput, Plugin};

thread_local! {
    static BEGAN: Cell<f64> = const { Cell::new(0.0) };
    static COSTS: Cell<[f64; 3]> = const { Cell::new([0.0; 3]) };
}

struct Before;
struct After;

/// Call these before and after the plugin that is measured: egui calls plugins in the order they came.
pub fn before(ctx: &Context) {
    ctx.add_plugin(Before);
}

pub fn after(ctx: &Context) {
    ctx.add_plugin(After);
}

/// Milliseconds of the last update, those of the longest so far (the first, which makes all elements), and egui's nodes.
pub fn costs() -> [f64; 3] {
    COSTS.get()
}

pub fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

impl Plugin for Before {
    fn debug_name(&self) -> &'static str {
        "lab_before"
    }

    fn output_hook(&mut self, _ctx: &Context, output: &mut FullOutput) {
        if let Some(update) = &output.platform_output.accesskit_update {
            let [last, longest, _] = COSTS.get();
            COSTS.set([last, longest, update.nodes.len() as f64]);
        }
        BEGAN.set(now());
    }
}

impl Plugin for After {
    fn debug_name(&self) -> &'static str {
        "lab_after"
    }

    fn output_hook(&mut self, _ctx: &Context, _output: &mut FullOutput) {
        let ms = now() - BEGAN.get();
        let [_, longest, nodes] = COSTS.get();
        COSTS.set([ms, longest.max(ms), nodes]);
    }
}
