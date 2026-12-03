//! HERDR fork: a mod's own drag. `drag_value(value, {label})` makes an element a
//! drag source carrying any JSON value, with GPUI's preview (the label) following
//! the pointer over the whole window; `on_drag_over` and `on_drop_value` let any
//! mod's element follow it and take it. A release where nothing takes it (a
//! terminal, which takes only paths) drops nothing, and GPUI ends the drag there.

use gpui::{Context, IntoElement, ParentElement, Pixels, Point, Render, Styled, Window, div, px};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DraggedValue {
    /// The value as the script gave it, JSON-encoded; parsed again for each handler.
    pub json: String,
    /// What the preview shows.
    pub label: String,
}

pub(crate) struct DraggedValuePreview {
    pub label: String,
    pub cursor_offset: Point<Pixels>,
}

impl Render for DraggedValuePreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = gpui_base::Theme::global(cx).tokens.colors;
        // As `DraggedPathsPreview`: GPUI subtracts the grab offset, which a compact
        // badge beside the pointer undoes.
        div().child(div().relative().left(self.cursor_offset.x + px(12.)).top(self.cursor_offset.y + px(12.))
            .px(px(8.)).py(px(4.)).rounded(px(6.)).border_1().border_color(colors.border)
            .bg(colors.surface).text_color(colors.surface_foreground).child(self.label.clone()))
    }
}
