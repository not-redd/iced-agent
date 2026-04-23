use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as AdvancedRenderer};
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell, mouse, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

pub struct ClippedFixed<'a, Message, Theme, Renderer>
where
    Renderer: AdvancedRenderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    visible_width: f32,
    content_width: f32,
}

impl<'a, Message, Theme, Renderer> ClippedFixed<'a, Message, Theme, Renderer>
where
    Renderer: AdvancedRenderer,
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        visible_width: f32,
        content_width: f32,
    ) -> Self {
        Self {
            content: content.into(),
            visible_width,
            content_width,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for ClippedFixed<'_, Message, Theme, Renderer>
where
    Renderer: AdvancedRenderer,
{
    fn tag(&self) -> widget::tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fixed(self.visible_width),
            height: Length::Fill,
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max_height = limits.max().height;

        let child_limits = layout::Limits::new(
            Size::new(self.content_width, 0.0),
            Size::new(self.content_width, max_height),
        );

        let child = self
            .content
            .as_widget_mut()
            .layout(tree, renderer, &child_limits);

        let height = child.size().height.min(max_height);
        let size = Size::new(self.visible_width, height);

        layout::Node::with_children(size, vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content.as_widget_mut().operate(
            tree,
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let clipped_cursor = match cursor.position() {
            Some(p) if bounds.contains(p) => cursor,
            _ => mouse::Cursor::Unavailable,
        };

        self.content.as_widget_mut().update(
            tree,
            event,
            layout.children().next().unwrap(),
            clipped_cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let clipped_cursor = match cursor.position() {
            Some(p) if bounds.contains(p) => cursor,
            _ => mouse::Cursor::Unavailable,
        };

        self.content.as_widget().mouse_interaction(
            tree,
            layout.children().next().unwrap(),
            clipped_cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };

        if clip.width <= 0.0 || clip.height <= 0.0 {
            return;
        }

        renderer.with_layer(clip, |renderer| {
            self.content.as_widget().draw(
                tree,
                renderer,
                theme,
                style,
                layout.children().next().unwrap(),
                cursor,
                &clip,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            tree,
            layout.children().next().unwrap(),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<ClippedFixed<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: AdvancedRenderer + 'a,
{
    fn from(widget: ClippedFixed<'a, Message, Theme, Renderer>) -> Self {
        Element::new(widget)
    }
}
