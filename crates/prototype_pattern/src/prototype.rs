trait Prototype {
    fn clone_box(&self) -> Box<dyn Prototype>;
}

#[derive(Clone)]
struct Circle {
    radius: u32,
}

impl Prototype for Circle {
    fn clone_box(&self) -> Box<dyn Prototype> {
        Box::new(self.clone())
    }
}

#[derive(Clone)]
struct Square {
    side: u32,
}
impl Prototype for Square {
    fn clone_box(&self) -> Box<dyn Prototype> {
        Box::new(self.clone())
    }
}

#[test]
fn pro() {
    let circle = Circle { radius: 10 };
    let square = Square { side: 20 };
    let _clone_circle = circle.clone_box();
    let _clone_square = square.clone_box();
}
