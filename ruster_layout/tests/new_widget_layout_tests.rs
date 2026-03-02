use ruster_layout::{LayoutEngine, SimpleTextMeasurer};
use ruster_widgets::*;

fn layout(root: &dyn Widget) -> LayoutEngine {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;
    engine.compute(root, 800.0, 600.0, &measurer);
    engine
}

#[test]
fn center_fills_parent() {
    let inner = text("centered");
    let inner_id = inner.id();
    let w = center(inner);
    let w_id = w.id();
    let root = Column::new(vec![w.into()]);

    let engine = layout(&root);
    let center_rect = engine.get_layout(w_id).unwrap();
    assert_eq!(center_rect.width, 800.0);
    assert!(engine.get_layout(inner_id).is_some());
}

#[test]
fn expanded_fills_remaining_space() {
    let top = text("top");
    let top_id = top.id();
    let exp = expanded(text("fill"));
    let exp_id = exp.id();
    let root = Column::new(widgets![top, exp]);

    let engine = layout(&root);
    let top_rect = engine.get_layout(top_id).unwrap();
    let exp_rect = engine.get_layout(exp_id).unwrap();
    // Expanded should take remaining space
    assert!(exp_rect.height > top_rect.height);
    assert!((exp_rect.height + top_rect.height - 600.0).abs() < 1.0);
}

#[test]
fn divider_full_width() {
    let d = divider();
    let d_id = d.id();
    let root = Column::new(vec![d.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(d_id).unwrap();
    assert_eq!(rect.width, 800.0);
    assert_eq!(rect.height, 1.0);
}

#[test]
fn scaffold_fills_viewport() {
    let s = scaffold()
        .app_bar(text("Title"))
        .body(text("Body"));
    let s_id = s.id();

    let engine = layout(&s);
    let rect = engine.get_layout(s_id).unwrap();
    assert_eq!(rect.width, 800.0);
    assert_eq!(rect.height, 600.0);
}

#[test]
fn card_has_layout() {
    let c = card(text("Card"));
    let c_id = c.id();
    let root = Column::new(vec![c.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(c_id).unwrap();
    assert!(rect.width > 0.0);
    assert!(rect.height > 0.0);
}

#[test]
fn icon_has_layout() {
    let i = icon("★").size(24.0);
    let i_id = i.id();
    let root = Column::new(vec![i.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(i_id).unwrap();
    assert!(rect.width > 0.0);
    assert!(rect.height > 0.0);
}

#[test]
fn stack_fills_parent() {
    let s = stack(widgets![text("base")]);
    let s_id = s.id();
    let root = Column::new(vec![s.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(s_id).unwrap();
    assert_eq!(rect.width, 800.0);
}

#[test]
fn positioned_absolute() {
    let inner = text("abs");
    let inner_id = inner.id();
    let p = positioned(inner).top(10.0).left(20.0);
    let s = stack(vec![p.into()]);

    let engine = layout(&s);
    let rect = engine.get_layout(inner_id).unwrap();
    // Positioned child should exist in layout
    assert!(rect.width > 0.0);
}

#[test]
fn wrap_has_layout() {
    let w = wrap(widgets![text("a"), text("b"), text("c")]).gap(4.0);
    let w_id = w.id();
    let root = Column::new(vec![w.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(w_id).unwrap();
    assert_eq!(rect.width, 800.0);
}

#[test]
fn list_view_has_layout() {
    let lv = list_view(widgets![text("item1"), text("item2")]);
    let lv_id = lv.id();
    let root = Column::new(vec![lv.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(lv_id).unwrap();
    assert!(rect.width > 0.0);
    assert!(rect.height > 0.0);
}

#[test]
fn text_field_has_layout() {
    let tf = text_field("hello");
    let tf_id = tf.id();
    let root = Column::new(vec![tf.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(tf_id).unwrap();
    assert!(rect.width >= 200.0); // min_width
    assert!(rect.height > 0.0);
}

#[test]
fn padding_widget_layout() {
    let inner = text("padded");
    let inner_id = inner.id();
    let p = padding(20.0, inner);
    let p_id = p.id();
    let root = Column::new(vec![p.into()]);

    let engine = layout(&root);
    let p_rect = engine.get_layout(p_id).unwrap();
    let inner_rect = engine.get_layout(inner_id).unwrap();
    // Inner should be offset by padding
    assert!(inner_rect.x >= p_rect.x + 20.0 - 0.1);
    assert!(inner_rect.y >= p_rect.y + 20.0 - 0.1);
}

#[test]
fn align_top_right() {
    let inner = text("tr");
    let a = align(Alignment::TopRight, inner);
    let a_id = a.id();
    let root = Column::new(vec![a.into()]);

    let engine = layout(&root);
    let rect = engine.get_layout(a_id).unwrap();
    assert_eq!(rect.width, 800.0);
}
