use ruster_layout::{LayoutEngine, SimpleTextMeasurer};
use ruster_widgets::{Button, Column, Row, Text, Widget};

#[test]
fn layout_engine_computes_root_size() {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;

    let root = Column::new(vec![
        Box::new(Text::new("Hello").size(16.0)),
    ]);

    engine.compute(&root, 800.0, 600.0, &measurer);

    let root_layout = engine.get_layout(root.id()).unwrap();
    assert!(root_layout.width > 0.0);
    assert!(root_layout.height > 0.0);
}

#[test]
fn layout_engine_positions_children() {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;

    let text1 = Text::new("First").size(16.0);
    let text2 = Text::new("Second").size(16.0);
    let text1_id = text1.id();
    let text2_id = text2.id();

    let root = Column::new(vec![
        Box::new(text1),
        Box::new(text2),
    ]).gap(10.0);

    engine.compute(&root, 800.0, 600.0, &measurer);

    let layout1 = engine.get_layout(text1_id).unwrap();
    let layout2 = engine.get_layout(text2_id).unwrap();

    // Second text should be below the first
    assert!(layout2.y > layout1.y);
}

#[test]
fn layout_engine_row_horizontal() {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;

    let btn1 = Button::new("+", "inc");
    let btn2 = Button::new("-", "dec");
    let btn1_id = btn1.id();
    let btn2_id = btn2.id();

    let root = Row::new(vec![
        Box::new(btn1),
        Box::new(btn2),
    ]).gap(16.0);

    engine.compute(&root, 800.0, 600.0, &measurer);

    let layout1 = engine.get_layout(btn1_id).unwrap();
    let layout2 = engine.get_layout(btn2_id).unwrap();

    // Second button should be to the right of the first
    assert!(layout2.x > layout1.x);
    // Both at the same y
    assert!((layout1.y - layout2.y).abs() < 1.0);
}

#[test]
fn layout_engine_padding_affects_size() {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;

    let root = Column::new(vec![
        Box::new(Text::new("Test").size(16.0)),
    ]).padding(20.0);

    engine.compute(&root, 800.0, 600.0, &measurer);

    let root_layout = engine.get_layout(root.id()).unwrap();
    // Root should have padding increasing its minimum height
    assert!(root_layout.height >= 40.0); // at least 20 top + 20 bottom padding
}

#[test]
fn layout_all_widgets_have_rects() {
    let mut engine = LayoutEngine::new();
    let measurer = SimpleTextMeasurer;

    let text = Text::new("Counter").size(28.0).bold();
    let btn = Button::new("+", "inc");
    let text_id = text.id();
    let btn_id = btn.id();

    let root = Column::new(vec![
        Box::new(text),
        Box::new(btn),
    ]).gap(10.0);
    let root_id = root.id();

    engine.compute(&root, 800.0, 600.0, &measurer);

    assert!(engine.get_layout(root_id).is_some());
    assert!(engine.get_layout(text_id).is_some());
    assert!(engine.get_layout(btn_id).is_some());
}

#[test]
fn simple_text_measurer_returns_nonzero() {
    let measurer = SimpleTextMeasurer;
    let (w, h) = ruster_layout::TextMeasurer::measure(&measurer, "Hello", 16.0, false, None);
    assert!(w > 0.0);
    assert!(h > 0.0);
}
