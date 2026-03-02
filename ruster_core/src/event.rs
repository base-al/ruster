/// Events that flow through the Ruster MVC system.
#[derive(Debug, Clone)]
pub enum RusterEvent {
    /// A widget was tapped/clicked. Contains the widget's unique id and action string.
    Tap {
        widget_id: u64,
        action: Option<String>,
    },

    /// A key was pressed.
    KeyPress { key: String },

    /// Window resized.
    Resize { width: f64, height: f64 },

    /// Custom event with a string payload.
    Custom { name: String, data: String },

    /// Mouse wheel / trackpad scroll.
    Scroll { delta_x: f64, delta_y: f64 },

    /// A character was typed (for TextField).
    TextInput { character: String },

    /// Text field value changed.
    TextChanged {
        widget_id: u64,
        value: String,
        action: Option<String>,
    },
}
