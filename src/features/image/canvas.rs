use iced::Event;
use std::time::{Duration, Instant};
use iced::advanced::text::{self, Text};
use iced::{Background, Border, Color, Font, Pixels};
use iced::advanced::image;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::mouse::click::Kind as ClickKind;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Layout, Shell};
use iced::{Element, Length, Point, Rectangle, Size};

use crate::core::ImageState;
use crate::features::image::camera::Camera;

#[derive(Debug, Clone, Copy, Default)]
enum DragMode {
    #[default]
    None,
    Panning(Point),
}

#[derive(Debug, Clone, Copy, Default)]
struct CanvasState {
    drag_mode: DragMode,
    last_zoom: Option<f32>,
    last_image_id: Option<iced::advanced::image::Id>,
    zoom_visible_until: Option<Instant>,
    previous_click: Option<iced::advanced::mouse::Click>,
}

pub struct ImageCanvas<'a, Message> {
    image: &'a ImageState,
    camera: &'a Camera,
    show_zoom_indicator: bool,
    zoom_indicator_duration_ms: u64,
    width: Length,
    height: Length,
    on_zoom: Option<Box<dyn Fn(f32, Point) -> Message + 'a>>,
    on_pan: Option<Box<dyn Fn(f32, f32) -> Message + 'a>>,
    on_double_click: Option<Box<dyn Fn() -> Message + 'a>>,
}

impl<'a, Message> ImageCanvas<'a, Message> {
    pub fn new(image: &'a ImageState, camera: &'a Camera) -> Self {
        Self {
            image,
            camera,
            show_zoom_indicator: true,
            zoom_indicator_duration_ms: 1500,
            width: Length::Fill,
            height: Length::Fill,
            on_zoom: None,
            on_pan: None,
            on_double_click: None,
        }
    }

    pub fn zoom_indicator(mut self, enabled: bool, duration_ms: u64) -> Self {
        self.show_zoom_indicator = enabled;
        self.zoom_indicator_duration_ms = duration_ms.clamp(500, 3000);
        self
    }

    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    pub fn on_zoom(mut self, on_zoom: impl Fn(f32, Point) -> Message + 'a) -> Self {
        self.on_zoom = Some(Box::new(on_zoom));
        self
    }

    pub fn on_drag(mut self, on_pan: impl Fn(f32, f32) -> Message + 'a) -> Self {
        self.on_pan = Some(Box::new(on_pan));
        self
    }

    pub fn on_double_click(mut self, on_double_click: impl Fn() -> Message + 'a) -> Self {
        self.on_double_click = Some(Box::new(on_double_click));
        self
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for ImageCanvas<'_, Message>
where
    Renderer: renderer::Renderer
        + image::Renderer<Handle = image::Handle>
        + text::Renderer<Font = Font>,
{
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<CanvasState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(CanvasState::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<CanvasState>();
        let bounds = layout.bounds();

        // Track zoom changes without a permanent timer.
        let image_id = self.image.display_handle.as_ref()
            .or(self.image.handle.as_ref())
            .or(self.image.preview_handle.as_ref())
            .map(|handle| handle.id());

        if !self.show_zoom_indicator {
            state.last_image_id = image_id;
            state.last_zoom = Some(self.camera.zoom);
            state.zoom_visible_until = None;
        } else if state.last_image_id != image_id {
            state.last_image_id = image_id;
            state.last_zoom = Some(self.camera.zoom);
            state.zoom_visible_until = None;
        } else {
            if let Some(previous) = state.last_zoom {
                if (previous - self.camera.zoom).abs() > 0.0001 {
                    state.zoom_visible_until =
                        Some(Instant::now() + Duration::from_millis(self.zoom_indicator_duration_ms));
                    shell.request_redraw();
                }
            }
            state.last_zoom = Some(self.camera.zoom);
        }

        if let Some(deadline) = state.zoom_visible_until {
            if Instant::now() < deadline {
                shell.request_redraw_at(
                    iced::window::RedrawRequest::At(deadline)
                );
            } else {
                state.zoom_visible_until = None;
            }
        }

        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let cursor_position = match cursor {
                    mouse::Cursor::Available(p) if bounds.contains(p) => p,
                    _ => return,
                };

                let factor = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => {
                        if *y > 0.0 {
                            1.15
                        } else if *y < 0.0 {
                            1.0 / 1.15
                        } else {
                            1.0
                        }
                    }
                    mouse::ScrollDelta::Pixels { y, .. } => {
                        if y.abs() < 0.001 {
                            1.0
                        } else {
                            1.0 + (y * 0.005).clamp(-0.3, 0.3)
                        }
                    }
                };

                if (factor - 1.0).abs() > 0.0001
                    && let Some(ref on_zoom) = self.on_zoom
                {
                    shell.publish(on_zoom(factor, cursor_position));
                }
            }

            Event::Window(iced::window::Event::Unfocused) => {
                state.drag_mode = DragMode::None;
            }

            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let cursor_position = match cursor {
                    mouse::Cursor::Available(p) if bounds.contains(p) => p,
                    _ => return,
                };

                let click =
                    mouse::Click::new(cursor_position, mouse::Button::Left, state.previous_click);

                state.previous_click = Some(click);

                if click.kind() == ClickKind::Double {
                    if let Some(ref on_double_click) = self.on_double_click {
                        shell.publish(on_double_click());
                    }
                    state.drag_mode = DragMode::None;
                    return;
                }

                state.drag_mode = DragMode::Panning(cursor_position);
            }

            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Mouse(mouse::Event::CursorLeft) => {
                state.drag_mode = DragMode::None;
            }

            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let DragMode::Panning(start) = state.drag_mode {
                    let dx = position.x - start.x;
                    let dy = position.y - start.y;
                    state.drag_mode = DragMode::Panning(*position);
                    if let Some(ref on_pan) = self.on_pan {
                        shell.publish(on_pan(dx, dy));
                    }
                }
            }

            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use crate::features::image::renderer::{CanvasRenderer, ImageRenderer};
        let bounds = layout.bounds();
        CanvasRenderer.draw(renderer, self.camera, self.image, bounds);

        let state = tree.state.downcast_ref::<CanvasState>();

        if self.show_zoom_indicator
            && state.zoom_visible_until.is_some_and(|t| Instant::now() < t)
        {
            self.draw_zoom_indicator(renderer, bounds);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<CanvasState>();
        let bounds = layout.bounds();

        if !matches!(state.drag_mode, DragMode::None) {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::Idle
        }
    }
}

impl<Message> ImageCanvas<'_, Message> {
    fn draw_zoom_indicator<Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
    )
    where
        Renderer: renderer::Renderer + text::Renderer<Font = Font>,
    {
        let w = self.image.display_width as f32;
        let h = self.image.display_height as f32;

        if w <= 0.0 || h <= 0.0 {
            return;
        }

        let (visual_w, visual_h) =
            if self.camera.rotation.is_perpendicular() {
                (h, w)
            } else {
                (w, h)
            };

        let fit_scale = (bounds.width / visual_w)
            .min(bounds.height / visual_h);

        let effective_zoom =
            if (self.camera.zoom - 1.0).abs() < f32::EPSILON
                && self.camera.offset_x == 0.0
                && self.camera.offset_y == 0.0
            {
                fit_scale
            } else {
                self.camera.zoom
            };

        // Prefer original image dimensions over cached texture dimensions.
        let original_width = self.image.exif_parsed_lines.iter()
            .find(|(key, _)| key == "Dimensions")
            .and_then(|(_, value)| value.split_once('×'))
            .and_then(|(width, _)| width.trim().parse::<f32>().ok())
            .filter(|width| *width > 0.0)
            .unwrap_or(w);

        let percent = effective_zoom * w / original_width * 100.0;
        let label = format!("{:.0}%", percent);

        let width = (label.len() as f32 * 10.0 + 28.0).max(76.0);
        let height = 34.0;

        if bounds.width < width + 16.0 || bounds.height < height + 24.0 {
            return;
        }

        let pill = Rectangle::new(
            Point::new(
                bounds.x + (bounds.width - width) / 2.0,
                bounds.y + bounds.height - height - 18.0,
            ),
            Size::new(width, height),
        );

        renderer.fill_quad(
            renderer::Quad {
                bounds: pill,
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                    width: 1.0,
                    radius: 12.0.into(),
                },
                shadow: Default::default(),
                snap: false,
            },
            Background::Color(Color::from_rgba(0.08, 0.08, 0.08, 0.86)),
        );

        renderer.fill_text(
            Text {
                content: label,
                bounds: Size::new(width, height),
                size: Pixels(16.0),
                line_height: iced::widget::text::LineHeight::Relative(1.2),
                font: Font::default(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Center,
                shaping: iced::widget::text::Shaping::Advanced,
                wrapping: iced::widget::text::Wrapping::Word,
            },
            Point::new(pill.x + width / 2.0, pill.y + height / 2.0),
            Color::WHITE,
            bounds,
        );
    }
}

impl<'a, Message, Theme, Renderer> From<ImageCanvas<'a, Message>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer
        + image::Renderer<Handle = image::Handle>
        + text::Renderer<Font = Font> + 'a,
{
    fn from(canvas: ImageCanvas<'a, Message>) -> Self {
        Element::new(canvas)
    }
}
