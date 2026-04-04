#[derive(Clone)]
struct Rectangle {
    width: u32,
    height: u32,
    label: String,
}

impl Rectangle {
    fn new(width: u32, height: u32, label: String) -> Self {
        Rectangle {
            width,
            height,
            label,
        }
    }
    fn clone_rectangle(&self) -> Self {
        self.clone()
    }
}

#[test]
fn rec() {
    let original = Rectangle::new(30, 50, String::from("Original"));
    let clone = original.clone_rectangle();
    println!(
        "Original: {} x {} - {}",
        original.width, original.height, original.label
    );
    println!(
        "Clone: {} x {} - {}",
        clone.width, clone.height, clone.label
    );
}
