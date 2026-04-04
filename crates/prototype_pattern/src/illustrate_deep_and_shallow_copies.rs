#[derive(Clone)]
struct Rectangle {
    width: u32,
    height: u32,
    metadata: Box<RectangleMetadata>,
}

#[derive(Clone)]
struct RectangleMetadata {
    label: String,
}

impl Rectangle {
    fn new(width: u32, height: u32, label: String) -> Self {
        let metadata = RectangleMetadata { label };
        Rectangle {
            width,
            height,
            metadata: Box::new(metadata),
        }
    }
    // 浅拷贝
    fn shallow_copy(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            metadata: Box::new(RectangleMetadata {
                label: self.metadata.label.clone(),
            }),
        }
    }
    // 深拷贝
    fn deep_copy(&self) -> Self {
        self.clone()
    }
}

#[test]
fn test_copy() {
    let original = Rectangle::new(30, 50, String::from("Original"));
    let shallow_clone = original.shallow_copy();
    let deep_clone = original.deep_copy();

    println!("Original label: {}", original.metadata.label);
    println!("Shallow Clone label: {}", shallow_clone.metadata.label);
    println!("Deep Clone label: {}", deep_clone.metadata.label);
}
