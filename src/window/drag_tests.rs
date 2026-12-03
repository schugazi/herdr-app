#[test]
fn value_drags_open_on_exposed_pane_edges_only() {
    in_own_process("value_drag_pane_edges");
}

/// HERDR fork: a mod's drag with `panes` released on a pane's outer quarter sets `herdr.value-drop`; with the tab
/// area hidden (a maximized side panel) its panes keep their last bounds, but aren't drawn, so nothing is dropped.
#[gpui::test]
fn value_drag_pane_edges(cx: &mut gpui::TestAppContext) {
    use gpui::{MouseButton, point, px, size};
    use serde_json::{Value, json};
    if !running_alone("value_drag_pane_edges") { return; }
    let layout = json!({"id": "root", "type": "row", "children": [
        {"id": "src", "type": "block", "size": {"px": 200}, "content": {"mod": "drag-src"}},
        {"id": "main", "type": "block", "content": {"tab": "active"}}
    ]});
    let (view, cx) = open_window(cx, "drag-src", r#"import { View, div } from "gpui-kit";
export default class extends View {
  render() { return div().id("src").size_full().drag_value({out: 1}, {label: "x", panes: true}); }
}"#, layout);
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, cx| view.update(cx, |this, cx| {
        this.model.add_space("s1", "", "", crate::model::Tab::new("a", "", "p1", "t1"));
        this.sync(window, cx);
    }));
    let drag = |to: f32, cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        crate::mods::set_shared("herdr.value-drop".into(), Value::Null);
        cx.simulate_mouse_down(point(px(100.), px(100.)), MouseButton::Left, Default::default());
        cx.simulate_mouse_move(point(px(110.), px(110.)), MouseButton::Left, Default::default());
        cx.update(|_, cx| assert!(cx.has_active_drag()));
        cx.simulate_mouse_move(point(px(to), px(300.)), MouseButton::Left, Default::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_mouse_up(point(px(to), px(300.)), MouseButton::Left, Default::default());
        cx.run_until_parked();
        crate::mods::shared("herdr.value-drop").unwrap_or(Value::Null)
    };
    let dropped = drag(230., cx);
    assert_eq!((&dropped["pane"], &dropped["direction"], &dropped["value"]), (&json!("p1"), &json!("left"), &json!({"out": 1})), "{dropped}");
    assert_eq!(drag(550., cx), Value::Null, "the pane's middle opens nothing");
    view.update(cx, |this, _| this.chrome.find_mut("main").unwrap().hidden = true);
    assert_eq!(drag(230., cx), Value::Null, "a hidden pane takes no drop");
}

#[test]
fn dragging_squeezed_layout_blocks_never_crashes() {
    in_own_process("squeezed_layout_drag");
}

#[gpui::test]
fn squeezed_layout_drag(cx: &mut gpui::TestAppContext) {
    use gpui::{point, px, size};
    use serde_json::json;
    if !running_alone("squeezed_layout_drag") { return; }
    let block = |id: &str, height: f32| json!({
        "id": id, "type": "block", "size": {"px": height}, "content": {"mod": "drag-probe"}
    });
    let layout = json!({"id": "root", "type": "row", "children": [
        {"id": "sidebar", "type": "column", "size": {"px": 268}, "resizable": false, "children": [
            block("brand", 46.0), block("button", 52.0),
            {"id": "lists", "type": "column", "divider": {"width": 1, "color": "border"}, "children": [
                block("heading", 34.0),
                {"id": "stack", "type": "stack", "children": [
                    {"id": "list", "type": "block", "content": {"mod": "drag-probe"}}
                ]},
                block("zero1", 0.0), block("zero2", 0.0), block("zero3", 0.0), block("zero4", 0.0), block("zero5", 0.0)
            ]},
            block("pendientes", 200.0), block("vistas", 46.0)
        ]}
    ]});
    let (view, cx) = open_window(cx, "drag-probe", "export default () => null;", layout.clone());
    for height in [800.0, 380.0, 344.0, 300.0] {
        cx.simulate_resize(size(px(900.0), px(height)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        view.update(cx, |this, _| {
            for (container, count) in [("sidebar", 4), ("lists", 6)] {
                for index in 0..count {
                    for y in [-2000.0, 0.0, 2000.0] {
                        this.chrome = serde_json::from_value(layout.clone()).unwrap();
                        let parent = this.chrome.find(container).unwrap();
                        let a = &parent.children()[index];
                        let b = &parent.children()[index + 1];
                        let bounds = this.bounds.borrow();
                        let total = f32::from(bounds[&a.id].size.height + bounds[&b.id].size.height) / super::settings::zoom();
                        drop(bounds);
                        let before = serde_json::to_value(parent).unwrap();
                        this.drag = Some(super::Drag { container: container.into(), index, axis: super::Axis::Column });
                        this.drag_to(point(px(100.0), px(y)));
                        let after = this.chrome.find(container).unwrap();
                        if container == "sidebar" || total <= 48.0 {
                            assert_eq!(serde_json::to_value(after).unwrap(), before, "{container}[{index}], height {height}");
                        } else {
                            for child in &after.children()[index..=index + 1] {
                                if let Some(super::Span::Px { px }) = child.size {
                                    assert!(px >= 0.0 && px <= total, "{}: {px} out of {total}", child.id);
                                }
                            }
                        }
                    }
                }
            }
            this.drag = None;
        });
    }
}
