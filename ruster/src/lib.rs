pub use ruster_core;
pub use ruster_layout;
pub use ruster_macros;
pub use ruster_reactive;
pub use ruster_renderer;
pub use ruster_widgets;

/// Prelude: import everything you need with `use ruster::prelude::*`
pub mod prelude {
    // Reactive primitives
    pub use ruster_reactive::{Computed, Signal, Watch};

    // Core MVC
    pub use ruster_core::{
        ActionMap, AppState, Controller, Model, Navigator, Router, RusterApp, RusterEvent, View,
    };

    // Widgets
    pub use ruster_widgets::{
        Align, Alignment, Button, Card, Center, Column, Container, Divider, Expanded, Icon,
        ListView, Padding, PaddingWidget, Positioned, PositionOffsets, Row, Scaffold, SizedBox,
        Spacer, Stack, Text, TextField, TextStyle, Widget, WidgetKind, WidgetStyle, Wrap,
    };

    // DSL free functions + widgets! macro
    pub use ruster_widgets::{
        align, button, card, center, column, container, divider, expanded, icon, list_view,
        padding, positioned, row, scaffold, sized_box, spacer, stack, text, text_field, widgets,
        wrap,
    };

    // Layout
    pub use ruster_layout::{LayoutEngine, LayoutRect, SimpleTextMeasurer, TextMeasurer};

    // Renderer
    pub use ruster_renderer::RusterBackend;

    // Macros
    pub use ruster_macros::class;

    // Re-export the Ruster entry point
    pub use crate::Ruster;
}

/// Main entry point for running a Ruster application.
pub struct Ruster;

impl Ruster {
    /// Run the application with the given router and state.
    pub fn run(
        router: ruster_core::Router,
        state: ruster_core::AppState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let app = ruster_core::RusterApp::new(router, state);
        ruster_renderer::RusterBackend::run(app)
    }
}
