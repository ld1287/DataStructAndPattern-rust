// 构建多层级用户界面库的场景，包含一系列小部件，布局，主题

// 小部件
trait Widget {
    fn render(&self);
}
//布局
trait Layout {
    fn arrange(&self);
}
// 小部件工厂
trait WidgetFactory {
    fn create_widget(&self) -> Box<dyn Widget>;
}
// 布局工厂
trait LayoutFactory {
    fn create_layout(&self) -> Box<dyn Layout>;
}
// 按钮
struct Button;
impl Widget for Button {
    fn render(&self) {
        println!("Rendering a button");
    }
}
// 网格布局
struct GridLayout;
impl Layout for GridLayout {
    fn arrange(&self) {
        println!("Arranging items in a grid");
    }
}
// 部件 简单工厂
struct SimpleWidgetFactory;
impl WidgetFactory for SimpleWidgetFactory {
    fn create_widget(&self) -> Box<dyn Widget> {
        Box::new(Button)
    }
}
// 布局 简单工厂
struct SimpleLayoutFactory;
impl LayoutFactory for SimpleLayoutFactory {
    fn create_layout(&self) -> Box<dyn Layout> {
        Box::new(GridLayout)
    }
}

// 依赖注入
struct UIComponentFactory {
    widget_factory: Box<dyn WidgetFactory>,
    layout_factory: Box<dyn LayoutFactory>,
}

impl UIComponentFactory {
    fn new(widget_factory: Box<dyn WidgetFactory>, layout_factory: Box<dyn LayoutFactory>) -> Self {
        UIComponentFactory {
            widget_factory,
            layout_factory,
        }
    }
    fn create_ui_component(&self) {
        let widget = self.widget_factory.create_widget();
        let layout = self.layout_factory.create_layout();

        widget.render();
        layout.arrange();
    }
}

#[test]
fn test() {
    let widget_factory = Box::new(SimpleWidgetFactory);
    let layout_factory = Box::new(SimpleLayoutFactory);
    let ui_component_factory = UIComponentFactory::new(widget_factory, layout_factory);
    ui_component_factory.create_ui_component();
}
