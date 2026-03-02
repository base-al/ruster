use std::sync::Arc;

use ruster_core::event::RusterEvent;
use ruster_core::RusterApp;
use ruster_layout::LayoutEngine;
use ruster_widgets::{reset_widget_ids, Widget};
use vello::util::{RenderContext, RenderSurface};
use vello::{AaConfig, Renderer, RendererOptions, Scene};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::Window;

use vello::wgpu;

use crate::painter::WidgetPainter;
use crate::text::TextRenderer;

#[derive(Debug)]
enum RenderState {
    Active {
        surface: Box<RenderSurface<'static>>,
        valid_surface: bool,
        window: Arc<Window>,
    },
    Suspended(Option<Arc<Window>>),
}

/// The winit + vello rendering backend for Ruster.
pub struct RusterBackend {
    context: RenderContext,
    renderers: Vec<Option<Renderer>>,
    state: RenderState,
    scene: Scene,
    app: RusterApp,
    layout_engine: LayoutEngine,
    text_renderer: TextRenderer,
    cursor_position: (f64, f64),
    viewport_size: (f64, f64),
    scale_factor: f64,
    current_widget_tree: Option<Box<dyn Widget>>,
    #[allow(dead_code)]
    focused_widget_id: Option<u64>,
}

impl RusterBackend {
    /// Run the application with the given RusterApp.
    pub fn run(app: RusterApp) -> Result<(), Box<dyn std::error::Error>> {
        let mut backend = RusterBackend {
            context: RenderContext::new(),
            renderers: vec![],
            state: RenderState::Suspended(None),
            scene: Scene::new(),
            app,
            layout_engine: LayoutEngine::new(),
            text_renderer: TextRenderer::new(),
            cursor_position: (0.0, 0.0),
            viewport_size: (800.0, 600.0),
            scale_factor: 1.0,
            current_widget_tree: None,
            focused_widget_id: None,
        };

        let event_loop = EventLoop::new()?;
        event_loop.run_app(&mut backend)?;
        Ok(())
    }

    /// Build widget tree, compute layout, paint to scene.
    fn rebuild_and_paint(&mut self) {
        reset_widget_ids();
        if let Some(widget_tree) = self.app.build_view() {
            Self::register_actions_recursive(&mut self.app, &*widget_tree);

            // Compute layout in logical coordinates
            let logical_width = self.viewport_size.0 / self.scale_factor;
            let logical_height = self.viewport_size.1 / self.scale_factor;

            self.layout_engine.compute(
                &*widget_tree,
                logical_width,
                logical_height,
                &self.text_renderer,
            );

            self.scene.reset();

            // Background fill covers full physical viewport
            self.scene.fill(
                vello::peniko::Fill::NonZero,
                vello::kurbo::Affine::IDENTITY,
                peniko::Color::from_rgba8(245, 245, 245, 255),
                None,
                &vello::kurbo::Rect::new(0.0, 0.0, self.viewport_size.0, self.viewport_size.1),
            );

            // Paint widget tree with scale transform so logical coords map to physical pixels
            WidgetPainter::paint(
                &mut self.scene,
                &*widget_tree,
                self.layout_engine.layouts(),
                &mut self.text_renderer,
                self.scale_factor,
            );

            self.current_widget_tree = Some(widget_tree);
        }
    }

    fn register_actions_recursive(app: &mut RusterApp, widget: &dyn Widget) {
        if let Some(action) = widget.action() {
            app.register_action(widget.id(), action.to_string());
        }
        for child in widget.children() {
            Self::register_actions_recursive(app, child.as_ref());
        }
    }

    fn hit_test(&self, x: f64, y: f64) -> Option<u64> {
        let widget = self.current_widget_tree.as_ref()?;
        Self::hit_test_widget(&self.layout_engine, &**widget, x, y)
    }

    fn hit_test_widget(
        layout_engine: &LayoutEngine,
        widget: &dyn Widget,
        x: f64,
        y: f64,
    ) -> Option<u64> {
        if let Some(layout) = layout_engine.get_layout(widget.id()) {
            if x >= layout.x
                && x <= layout.x + layout.width
                && y >= layout.y
                && y <= layout.y + layout.height
            {
                for child in widget.children().iter().rev() {
                    if let Some(id) = Self::hit_test_widget(layout_engine, child.as_ref(), x, y) {
                        return Some(id);
                    }
                }
                if widget.action().is_some() {
                    return Some(widget.id());
                }
            }
        }
        None
    }

}

impl ApplicationHandler for RusterBackend {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let RenderState::Suspended(cached_window) = &mut self.state else {
            return;
        };

        let window = cached_window.take().unwrap_or_else(|| {
            let attr = Window::default_attributes()
                .with_inner_size(LogicalSize::new(800, 600))
                .with_resizable(true)
                .with_title("Ruster App");
            Arc::new(event_loop.create_window(attr).unwrap())
        });

        let size = window.inner_size();
        self.scale_factor = window.scale_factor();
        self.viewport_size = (size.width as f64, size.height as f64);

        let surface_future = self.context.create_surface(
            window.clone(),
            size.width,
            size.height,
            wgpu::PresentMode::AutoVsync,
        );
        let surface = pollster::block_on(surface_future).expect("Error creating surface");

        self.renderers
            .resize_with(self.context.devices.len(), || None);
        self.renderers[surface.dev_id].get_or_insert_with(|| {
            Renderer::new(
                &self.context.devices[surface.dev_id].device,
                RendererOptions::default(),
            )
            .expect("Couldn't create renderer")
        });

        self.state = RenderState::Active {
            surface: Box::new(surface),
            valid_surface: true,
            window,
        };
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        if let RenderState::Active { window, .. } = &self.state {
            self.state = RenderState::Suspended(Some(window.clone()));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        // Check if we're active and the window matches
        let (window_arc, is_valid) = match &self.state {
            RenderState::Active {
                window,
                valid_surface,
                ..
            } if window.id() == window_id => (window.clone(), *valid_surface),
            _ => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale_factor = scale_factor;
            }

            WindowEvent::Resized(size) => {
                if size.width != 0 && size.height != 0 {
                    if let RenderState::Active {
                        surface,
                        valid_surface,
                        window,
                        ..
                    } = &mut self.state
                    {
                        self.context
                            .resize_surface(surface, size.width, size.height);
                        self.viewport_size = (size.width as f64, size.height as f64);
                        self.scale_factor = window.scale_factor();
                        *valid_surface = true;
                    }
                } else if let RenderState::Active { valid_surface, .. } = &mut self.state {
                    *valid_surface = false;
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_position = (position.x, position.y);
            }

            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                // Convert cursor position from physical to logical coords for hit testing
                let logical_x = self.cursor_position.0 / self.scale_factor;
                let logical_y = self.cursor_position.1 / self.scale_factor;
                if let Some(widget_id) = self.hit_test(logical_x, logical_y) {
                    let action = self
                        .app
                        .action_map
                        .action_for(widget_id)
                        .map(|s| s.to_string());
                    let event = RusterEvent::Tap { widget_id, action };
                    self.app.handle_event(&event);
                    window_arc.request_redraw();
                }
            }

            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64 * 40.0, y as f64 * 40.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x, pos.y),
                };
                let event = RusterEvent::Scroll {
                    delta_x: dx,
                    delta_y: dy,
                };
                self.app.handle_event(&event);
                window_arc.request_redraw();
            }

            WindowEvent::KeyboardInput {
                event: key_event, ..
            } => {
                if key_event.state == ElementState::Pressed {
                    let key_str = match &key_event.logical_key {
                        Key::Named(NamedKey::ArrowUp) => Some("ArrowUp"),
                        Key::Named(NamedKey::ArrowDown) => Some("ArrowDown"),
                        Key::Named(NamedKey::ArrowLeft) => Some("ArrowLeft"),
                        Key::Named(NamedKey::ArrowRight) => Some("ArrowRight"),
                        Key::Named(NamedKey::Enter) => Some("Enter"),
                        Key::Named(NamedKey::Escape) => Some("Escape"),
                        Key::Named(NamedKey::Backspace) => Some("Backspace"),
                        Key::Named(NamedKey::Delete) => Some("Delete"),
                        Key::Named(NamedKey::Tab) => Some("Tab"),
                        _ => None,
                    };

                    // Emit character input for text fields
                    if let Key::Character(ch) = &key_event.logical_key {
                        let event = RusterEvent::TextInput {
                            character: ch.to_string(),
                        };
                        self.app.handle_event(&event);
                        window_arc.request_redraw();
                    }

                    if let Some(key) = key_str {
                        let event = RusterEvent::KeyPress {
                            key: key.to_string(),
                        };
                        self.app.handle_event(&event);
                        window_arc.request_redraw();
                    }
                }
            }

            WindowEvent::RedrawRequested => {
                if !is_valid {
                    return;
                }

                self.rebuild_and_paint();

                if let RenderState::Active { surface, .. } = &mut self.state {
                    let width = surface.config.width;
                    let height = surface.config.height;
                    let device_handle = &self.context.devices[surface.dev_id];

                    self.renderers[surface.dev_id]
                        .as_mut()
                        .unwrap()
                        .render_to_texture(
                            &device_handle.device,
                            &device_handle.queue,
                            &self.scene,
                            &surface.target_view,
                            &vello::RenderParams {
                                base_color: vello::peniko::color::palette::css::WHITE,
                                width,
                                height,
                                antialiasing_method: AaConfig::Msaa16,
                            },
                        )
                        .expect("failed to render to surface");

                    let surface_texture = surface
                        .surface
                        .get_current_texture()
                        .expect("failed to get surface texture");

                    let mut encoder = device_handle.device.create_command_encoder(
                        &wgpu::CommandEncoderDescriptor {
                            label: Some("Surface Blit"),
                        },
                    );
                    surface.blitter.copy(
                        &device_handle.device,
                        &mut encoder,
                        &surface.target_view,
                        &surface_texture
                            .texture
                            .create_view(&wgpu::TextureViewDescriptor::default()),
                    );
                    device_handle.queue.submit([encoder.finish()]);
                    surface_texture.present();
                    device_handle.device.poll(wgpu::PollType::Poll).unwrap();
                }
            }

            _ => {}
        }
    }
}
