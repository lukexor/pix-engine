//! The `egui` layer drawn over a window.
//!
//! [`PixState::ui`] opens a pass on its first call in a frame, and the frame closes it and paints
//! the result onto the surface after the canvas copy. The layer is never drawn into the canvas, so
//! a canvas that keeps its contents between frames keeps none of the UI.
//!
//! [`PixState::ui`]: crate::prelude::PixState::ui

use crate::renderer::gpu::Gpu;
use egui::epaint::ClippedPrimitive;
use egui_wgpu::wgpu;
use egui_winit::clipboard::Clipboard;
use winit::{
    event::{ElementState, KeyEvent, WindowEvent},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::Window,
};

/// One window's `egui` context, its input and its painter.
pub(crate) struct Overlay {
    /// Context the application builds its UI with.
    ctx: egui::Context,
    /// Translates window events into `egui` input, absent until [`Overlay::attach`].
    input: Option<egui_winit::State>,
    /// Draws `egui` output, built for the surface format it first paints to.
    painter: Option<egui_wgpu::Renderer>,
    /// Texture uploads `egui` asked for that have not reached the painter yet.
    textures: egui::TexturesDelta,
    /// Textures to release once the frame that last drew them has been submitted.
    to_free: Vec<egui::TextureId>,
    /// Whether a pass is open this frame.
    in_pass: bool,
    /// Whether a pass ran last frame, which makes what `egui` wants from input current.
    active: bool,
    /// Whether `egui` controls the pointer, and with it the cursor icon.
    owns_pointer: bool,
    /// Cursor icon `egui` asked for last frame.
    cursor_icon: egui::CursorIcon,
    /// Whether the pointer entered the window since the last frame.
    pointer_entered: bool,
}

/// What a closed pass left to paint.
pub(crate) struct Pass {
    /// Tessellated UI, in draw order.
    primitives: Vec<ClippedPrimitive>,
    /// Scale the UI was laid out at.
    pixels_per_point: f32,
}

impl Overlay {
    /// Creates a context with no window attached.
    pub(crate) fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            input: None,
            painter: None,
            textures: egui::TexturesDelta::default(),
            to_free: Vec::new(),
            in_pass: false,
            active: false,
            owns_pointer: false,
            cursor_icon: egui::CursorIcon::Default,
            pointer_entered: false,
        }
    }

    /// Starts translating `window`'s events into `egui` input.
    pub(crate) fn attach(&mut self, window: &Window, max_texture_side: usize) {
        let input = egui_winit::State::new(
            self.ctx.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(max_texture_side),
        );
        self.input = Some(input);
    }

    /// Returns the context, opening this frame's pass if it is not open yet.
    ///
    /// `size` is the canvas size in points, used for the screen when the window does not exist
    /// yet.
    pub(crate) fn begin(&mut self, window: Option<&Window>, size: [u32; 2]) -> egui::Context {
        if !self.in_pass {
            let input = match (&mut self.input, window) {
                (Some(input), Some(window)) => input.take_egui_input(window),
                _ => egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(size[0] as f32, size[1] as f32),
                    )),
                    ..egui::RawInput::default()
                },
            };
            self.ctx.begin_pass(input);
            self.in_pass = true;
        }
        self.ctx.clone()
    }

    /// Feeds a window event to `egui`, and reports whether the engine should skip it.
    ///
    /// The engine skips a press, a wheel turn or a key `egui` claimed. A release always reaches
    /// the engine, so a button pressed on the canvas and released over the UI does not stay down.
    ///
    /// A paste reads `clipboard`.
    pub(crate) fn on_window_event(
        &mut self,
        window: &Window,
        event: &WindowEvent,
        clipboard: Option<&mut Clipboard>,
    ) -> bool {
        let Some(input) = &mut self.input else {
            return false;
        };
        // `egui_winit` opens a second Wayland clipboard of its own, and on Hyprland that one
        // reports an empty selection while the engine's reads it. Pastes go through the engine's.
        match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state.is_pressed()
                && is_paste_command(input.egui_input().modifiers, event) =>
            {
                if let Some(text) = clipboard.and_then(Clipboard::get) {
                    let text = text.replace("\r\n", "\n");
                    if !text.is_empty() {
                        input.egui_input_mut().events.push(egui::Event::Paste(text));
                    }
                }
            }
            _ => {
                let _response = input.on_window_event(window, event);
            }
        }
        if matches!(event, WindowEvent::CursorEntered { .. }) {
            self.pointer_entered = true;
        }
        // What `egui` wants is read from the last pass, which is stale when no pass ran.
        if !self.active {
            return false;
        }
        match event {
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            }
            | WindowEvent::MouseWheel { .. } => self.ctx.egui_wants_pointer_input(),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                self.ctx.egui_wants_keyboard_input()
            }
            WindowEvent::Ime(_) => self.ctx.egui_wants_keyboard_input(),
            _ => false,
        }
    }

    /// Reports whether `egui` controls the cursor icon.
    pub(crate) const fn owns_pointer(&self) -> bool {
        self.owns_pointer
    }

    /// Closes this frame's pass and applies its platform output to the window.
    ///
    /// Returns what to paint, or `None` when the application opened no pass this frame. The flag
    /// is `true` when the engine's cursor has to be applied again because `egui` may have
    /// replaced it. Text `egui` copies goes to `clipboard`.
    pub(crate) fn finish(
        &mut self,
        window: Option<&Window>,
        clipboard: Option<&mut Clipboard>,
    ) -> (Option<Pass>, bool) {
        let entered = std::mem::take(&mut self.pointer_entered);
        let owned = self.owns_pointer;
        self.active = self.in_pass;
        if !self.in_pass {
            // Input left untaken would be replayed into the next pass the application opens.
            if let (Some(input), Some(window)) = (&mut self.input, window) {
                let _stale = input.take_egui_input(window);
            }
            self.owns_pointer = false;
            return (None, owned);
        }
        self.in_pass = false;

        let output = self.ctx.end_pass();
        self.textures.append(output.textures_delta);
        self.owns_pointer = self.ctx.is_pointer_over_egui() || self.ctx.egui_wants_pointer_input();
        let mut platform_output = output.platform_output;
        let icon = platform_output.cursor_icon;
        if let Some(clipboard) = clipboard {
            platform_output.commands.retain(|command| match command {
                egui::OutputCommand::CopyText(text) => {
                    clipboard.set_text(text.clone());
                    false
                }
                _ => true,
            });
        }
        if let (Some(input), Some(window)) = (&mut self.input, window) {
            input.handle_platform_output(window, platform_output);
        }
        // `egui` sets its own icon when the icon changes or the pointer comes back into the
        // window, which replaces the engine's cursor outside the UI.
        let restore = !self.owns_pointer && (owned || entered || icon != self.cursor_icon);
        self.cursor_icon = icon;

        let pass = Pass {
            primitives: self.ctx.tessellate(output.shapes, output.pixels_per_point),
            pixels_per_point: output.pixels_per_point,
        };
        (Some(pass), restore)
    }

    /// Records the UI onto `view`, over what the canvas copy left there.
    ///
    /// Returns command buffers that have to be submitted before `encoder`.
    pub(crate) fn paint(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        size_in_pixels: [u32; 2],
        pass: &Pass,
    ) -> Vec<wgpu::CommandBuffer> {
        let painter = self.painter.get_or_insert_with(|| {
            egui_wgpu::Renderer::new(&gpu.device, format, egui_wgpu::RendererOptions::default())
        });
        for (id, delta) in self.textures.set.drain(..) {
            painter.update_texture(&gpu.device, &gpu.queue, id, &delta);
        }
        self.to_free.append(&mut self.textures.free);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels,
            pixels_per_point: pass.pixels_per_point,
        };
        let buffers =
            painter.update_buffers(&gpu.device, &gpu.queue, encoder, &pass.primitives, &screen);
        let mut render_pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pix-engine ui pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        painter.render(&mut render_pass, &pass.primitives, &screen);
        buffers
    }

    /// Releases the textures the last painted frame retired.
    ///
    /// Called after that frame's submit, because a texture destroyed before it would fail
    /// validation.
    pub(crate) fn free_textures(&mut self) {
        if let Some(painter) = &mut self.painter {
            for id in self.to_free.drain(..) {
                painter.free_texture(&id);
            }
        }
    }
}

/// Reports whether `event` is the paste shortcut `egui_winit` recognizes.
fn is_paste_command(modifiers: egui::Modifiers, event: &KeyEvent) -> bool {
    // A layout without Latin letters falls back to the key in the V position, as `egui_winit`
    // does.
    let is_v = match &event.logical_key {
        Key::Named(NamedKey::Paste) => return true,
        Key::Character(text) if text.is_ascii() => text.eq_ignore_ascii_case("v"),
        Key::Named(_) => false,
        _ => event.physical_key == PhysicalKey::Code(KeyCode::KeyV),
    };
    let is_insert = matches!(event.logical_key, Key::Named(NamedKey::Insert));
    (modifiers.command && is_v) || (cfg!(target_os = "windows") && modifiers.shift && is_insert)
}
