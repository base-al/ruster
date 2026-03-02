use ruster_widgets::*;

// Helper to access Widget trait methods without conflict with builder methods
fn as_widget(w: &dyn Widget) -> &dyn Widget {
    w
}

// --- DSL free functions ---

#[test]
fn dsl_text_creates_text_widget() {
    let w = text("hello");
    assert_eq!(w.text_content(), Some("hello"));
    assert_eq!(w.kind(), WidgetKind::Text);
}

#[test]
fn dsl_button_creates_button_widget() {
    let w = button("Click", "tap");
    assert_eq!(w.text_content(), Some("Click"));
    assert_eq!(as_widget(&w).action(), Some("tap"));
    assert_eq!(w.kind(), WidgetKind::Button);
}

#[test]
fn dsl_column_creates_column_widget() {
    let w = column(widgets![text("a"), text("b")]);
    assert_eq!(w.kind(), WidgetKind::Column);
    assert_eq!(w.children().len(), 2);
}

#[test]
fn dsl_row_creates_row_widget() {
    let w = row(widgets![text("a"), text("b")]);
    assert_eq!(w.kind(), WidgetKind::Row);
    assert_eq!(w.children().len(), 2);
}

#[test]
fn dsl_container_wraps_child() {
    let w = container(text("inner")).padding(10.0);
    assert_eq!(w.kind(), WidgetKind::Container);
    assert_eq!(w.children().len(), 1);
    assert_eq!(w.style().padding.top, 10.0);
}

#[test]
fn dsl_spacer_creates_spacer() {
    let w = spacer();
    assert_eq!(w.kind(), WidgetKind::Spacer);
    assert!(w.children().is_empty());
}

#[test]
fn dsl_sized_box_has_dimensions() {
    let w = sized_box(100.0, 50.0);
    assert_eq!(w.kind(), WidgetKind::SizedBox);
    assert_eq!(w.style().width, Some(100.0));
    assert_eq!(w.style().height, Some(50.0));
}

// --- widgets! macro ---

#[test]
fn widgets_macro_produces_vec() {
    let v: Vec<Box<dyn Widget>> = widgets![
        text("a"),
        button("b", "action"),
        spacer(),
    ];
    assert_eq!(v.len(), 3);
}

#[test]
fn widgets_macro_empty() {
    let v: Vec<Box<dyn Widget>> = widgets![];
    assert!(v.is_empty());
}

#[test]
fn widgets_macro_single() {
    let v: Vec<Box<dyn Widget>> = widgets![text("only")];
    assert_eq!(v.len(), 1);
}

// --- From impls (auto-boxing) ---

#[test]
fn text_into_box_widget() {
    let boxed: Box<dyn Widget> = text("hello").into();
    assert_eq!(boxed.kind(), WidgetKind::Text);
}

#[test]
fn button_into_box_widget() {
    let boxed: Box<dyn Widget> = button("ok", "click").into();
    assert_eq!(boxed.kind(), WidgetKind::Button);
}

#[test]
fn column_into_box_widget() {
    let boxed: Box<dyn Widget> = column(vec![]).into();
    assert_eq!(boxed.kind(), WidgetKind::Column);
}

#[test]
fn row_into_box_widget() {
    let boxed: Box<dyn Widget> = row(vec![]).into();
    assert_eq!(boxed.kind(), WidgetKind::Row);
}

#[test]
fn container_into_box_widget() {
    let boxed: Box<dyn Widget> = container(text("x")).into();
    assert_eq!(boxed.kind(), WidgetKind::Container);
}

#[test]
fn spacer_into_box_widget() {
    let boxed: Box<dyn Widget> = spacer().into();
    assert_eq!(boxed.kind(), WidgetKind::Spacer);
}

#[test]
fn sized_box_into_box_widget() {
    let boxed: Box<dyn Widget> = sized_box(10.0, 20.0).into();
    assert_eq!(boxed.kind(), WidgetKind::SizedBox);
}

// --- New simple widgets ---

#[test]
fn center_widget() {
    let w = center(text("centered"));
    assert_eq!(w.kind(), WidgetKind::Center);
    assert_eq!(w.alignment(), Some(Alignment::Center));
    assert_eq!(w.children().len(), 1);
}

#[test]
fn padding_widget() {
    let w = padding(16.0, text("padded"));
    assert_eq!(w.kind(), WidgetKind::Padding);
    assert_eq!(w.style().padding.top, 16.0);
    assert_eq!(w.style().padding.left, 16.0);
}

#[test]
fn expanded_widget() {
    let w = expanded(text("fill"));
    assert_eq!(w.kind(), WidgetKind::Expanded);
    assert_eq!(as_widget(&w).flex_grow(), 1.0);
}

#[test]
fn expanded_custom_flex() {
    let w = expanded(text("fill")).flex(2.0);
    assert_eq!(as_widget(&w).flex_grow(), 2.0);
}

#[test]
fn divider_horizontal() {
    let w = divider();
    assert_eq!(w.kind(), WidgetKind::Divider);
    assert!(w.is_horizontal());
    assert_eq!(w.style().height, Some(1.0));
}

#[test]
fn divider_vertical() {
    let w = Divider::vertical();
    assert!(!w.is_horizontal());
    assert_eq!(w.style().width, Some(1.0));
}

#[test]
fn divider_thickness() {
    let w = divider().thickness(2.0);
    assert_eq!(w.style().height, Some(2.0));
}

#[test]
fn align_widget() {
    let w = align(Alignment::TopRight, text("tr"));
    assert_eq!(w.kind(), WidgetKind::Align);
    assert_eq!(w.alignment(), Some(Alignment::TopRight));
}

// --- Composition widgets ---

#[test]
fn scaffold_widget() {
    let w = scaffold()
        .app_bar(text("Title"))
        .body(text("Body"))
        .bottom_bar(text("Footer"));
    assert_eq!(w.kind(), WidgetKind::Scaffold);
    assert_eq!(w.children().len(), 3);
}

#[test]
fn scaffold_body_only() {
    let w = scaffold().body(text("Body"));
    assert_eq!(w.children().len(), 1);
}

#[test]
fn card_widget() {
    let w = card(text("Card content"));
    assert_eq!(w.kind(), WidgetKind::Card);
    assert_eq!(as_widget(&w).elevation(), 2.0);
    assert!(w.style().shadow_color.is_some());
    assert_eq!(w.style().border_radius, 12.0);
}

#[test]
fn card_custom_elevation() {
    let w = card(text("hi")).elevation(4.0);
    assert_eq!(as_widget(&w).elevation(), 4.0);
    assert_eq!(w.style().shadow_offset.1, 4.0);
}

#[test]
fn icon_widget() {
    let w = icon("★");
    assert_eq!(w.kind(), WidgetKind::Icon);
    assert_eq!(w.icon_content(), Some("★"));
    assert_eq!(w.font_size(), 24.0);
}

#[test]
fn icon_size() {
    let w = icon("✓").size(32.0);
    assert_eq!(w.font_size(), 32.0);
}

// --- Layout widgets ---

#[test]
fn stack_widget() {
    let w = stack(widgets![text("base"), text("overlay")]);
    assert_eq!(w.kind(), WidgetKind::Stack);
    assert_eq!(w.children().len(), 2);
}

#[test]
fn positioned_widget() {
    let w = positioned(text("abs")).top(10.0).left(20.0);
    assert_eq!(w.kind(), WidgetKind::Positioned);
    let offsets = w.position_offsets().unwrap();
    assert_eq!(offsets.top, Some(10.0));
    assert_eq!(offsets.left, Some(20.0));
    assert_eq!(offsets.right, None);
    assert_eq!(offsets.bottom, None);
}

#[test]
fn wrap_widget() {
    let w = wrap(widgets![text("a"), text("b"), text("c")]).gap(8.0);
    assert_eq!(w.kind(), WidgetKind::Wrap);
    assert_eq!(w.children().len(), 3);
    assert_eq!(as_widget(&w).gap(), 8.0);
}

// --- Interactive widgets ---

#[test]
fn list_view_widget() {
    let w = list_view(widgets![text("item1"), text("item2")]);
    assert_eq!(w.kind(), WidgetKind::ListView);
    assert!(as_widget(&w).clips_children());
    assert_eq!(as_widget(&w).scroll_offset(), 0.0);
}

#[test]
fn list_view_scroll_offset() {
    let w = list_view(widgets![text("a")]).scroll_offset(100.0);
    assert_eq!(as_widget(&w).scroll_offset(), 100.0);
}

#[test]
fn text_field_widget() {
    let w = text_field("hello");
    assert_eq!(w.kind(), WidgetKind::TextField);
    assert_eq!(w.input_value(), Some("hello"));
    assert!(!w.is_focused());
}

#[test]
fn text_field_placeholder() {
    let w = text_field("").placeholder("Enter text...");
    assert_eq!(as_widget(&w).placeholder(), Some("Enter text..."));
    assert_eq!(w.input_value(), Some(""));
}

#[test]
fn text_field_focused() {
    let w = text_field("val").focused(true);
    assert!(w.is_focused());
}

#[test]
fn text_field_action() {
    let w = text_field("").action("search");
    assert_eq!(as_widget(&w).action(), Some("search"));
}

// --- Builder pattern chains ---

#[test]
fn text_builder_chain() {
    let w = text("styled")
        .size(24.0)
        .bold()
        .color(peniko::Color::from_rgba8(255, 0, 0, 255));
    assert_eq!(w.font_size(), 24.0);
    assert!(w.is_bold());
    assert_eq!(w.text_color(), Some(peniko::Color::from_rgba8(255, 0, 0, 255)));
}

#[test]
fn column_builder_chain() {
    let w = column(widgets![text("a")])
        .gap(12.0)
        .center()
        .padding(8.0);
    assert_eq!(as_widget(&w).gap(), 12.0);
    assert!(as_widget(&w).is_centered());
    assert_eq!(w.style().padding.top, 8.0);
}

#[test]
fn button_builder_chain() {
    let w = button("OK", "ok")
        .size(20.0)
        .padding(16.0)
        .radius(8.0);
    assert_eq!(w.font_size(), 20.0);
    assert_eq!(w.style().border_radius, 8.0);
}

// --- Unique IDs ---

#[test]
fn widgets_have_unique_ids() {
    reset_widget_ids();
    let a = text("a");
    let b = text("b");
    let c = button("c", "x");
    assert_ne!(a.id(), b.id());
    assert_ne!(b.id(), c.id());
    assert_ne!(a.id(), c.id());
}

// --- Container accepts impl Into ---

#[test]
fn container_accepts_concrete_widget() {
    let w = Container::new(Text::new("direct"));
    assert_eq!(w.children().len(), 1);
}

#[test]
fn sized_box_child_accepts_concrete_widget() {
    let w = SizedBox::new(100.0, 50.0).child(Text::new("inner"));
    assert_eq!(w.children().len(), 1);
}

// --- Style shadow fields ---

#[test]
fn widget_style_shadow_defaults() {
    let style = WidgetStyle::default();
    assert!(style.shadow_color.is_none());
    assert_eq!(style.shadow_offset, (0.0, 0.0));
    assert_eq!(style.shadow_blur, 0.0);
}

// --- WidgetKind PartialEq ---

#[test]
fn widget_kind_equality() {
    assert_eq!(WidgetKind::Column, WidgetKind::Column);
    assert_ne!(WidgetKind::Column, WidgetKind::Row);
    assert_eq!(WidgetKind::Center, WidgetKind::Center);
    assert_eq!(WidgetKind::TextField, WidgetKind::TextField);
}

// --- Nested DSL ---

#[test]
fn nested_dsl_compiles() {
    let _w: Box<dyn Widget> = scaffold()
        .app_bar(
            container(text("Title").bold().color(peniko::Color::from_rgba8(255, 255, 255, 255)))
                .padding(16.0)
                .background(peniko::Color::from_rgba8(98, 0, 238, 255)),
        )
        .body(
            column(widgets![
                expanded(
                    center(text("Hello World").size(32.0)),
                ),
                divider(),
                card(
                    row(widgets![
                        icon("★").size(20.0),
                        text("Rating"),
                    ]).gap(8.0).center(),
                ).padding(16.0),
                row(widgets![
                    button("OK", "ok"),
                    button("Cancel", "cancel"),
                ]).gap(12.0).center(),
            ]).gap(16.0),
        )
        .into();
}
