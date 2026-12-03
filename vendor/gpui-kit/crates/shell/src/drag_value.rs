//! HERDR fork: a mod's own drag. `drag_value(value, {label, panes})` makes an
//! element a drag source carrying any JSON value, with GPUI's preview (the label)
//! following the pointer over the whole window; `on_drag_over` and `on_drop_value`
//! let any mod's element follow it and take it. With `panes`, the app takes a
//! release on a pane's edge (`src/window/pane_drag.rs`). A release where nothing
//! takes it (a terminal, which takes only paths) drops nothing, and GPUI ends the
//! drag there.

use std::cell::RefCell;

use gpui::{App, Context, IntoElement, ParentElement, Pixels, Point, Render, Styled, Window, div, px};
use serde::Deserialize;

thread_local! {
    /// The value drag `on_drag_over` targets last saw, and whether its end is
    /// already being cleared. One at a time: GPUI has one active drag.
    static SEEN: RefCell<Option<(DraggedValue, bool)>> = const { RefCell::new(None) };
}

/// An `on_drag_over` target saw `value` move.
pub(crate) fn seen(value: &DraggedValue) {
    SEEN.with(|seen| *seen.borrow_mut() = Some((value.clone(), false)));
}

/// At a target's prepaint: the drag that ended since the targets last saw it
/// (dropped, or cancelled with Escape), so each target drawn in this frame
/// gets its leave; cleared once the frame is done.
pub(crate) fn ended(active: bool, window: &Window, cx: &mut App) -> Option<DraggedValue> {
    if active {
        return None;
    }
    SEEN.with(|seen| {
        let mut seen = seen.borrow_mut();
        let (value, clearing) = seen.as_mut()?;
        if !*clearing {
            *clearing = true;
            window.defer(cx, |_, _| {
                SEEN.with(|seen| seen.borrow_mut().take());
            });
        }
        Some(value.clone())
    })
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DraggedValue {
    /// The value as the script gave it, JSON-encoded; parsed again for each handler.
    pub json: String,
    /// What the preview shows.
    pub label: String,
    /// Whether a release on a pane's edge may open it there (the app's `herdr.value-drop`).
    #[serde(default)]
    pub panes: bool,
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
