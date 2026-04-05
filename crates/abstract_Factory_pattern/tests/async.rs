use async_trait::async_trait;
use tokio;

#[async_trait]
trait AsyncWidget {
    async fn render(&self);
}

#[async_trait]
trait AsyncLayout {
    async fn arrange(&self);
}

#[async_trait]
trait AsyncWidgetFactory {
    async fn create_widget(&self) -> Box<dyn AsyncWidget>;
}

#[async_trait]
trait AsyncLayoutFactory {
    async fn create_layout(&self) -> Box<dyn AsyncLayout>;
}

struct AsyncButton;
#[async_trait]
impl AsyncWidget for AsyncButton {
    async fn render(&self) {
        println!("Rendering an async button")
    }
}

struct AsyncGridLayout;
#[async_trait]
impl AsyncLayout for AsyncGridLayout {
    async fn arrange(&self) {
        println!("Arranging items in an async grid");
    }
}

struct AsyncWidgetFactoryImpl;

#[async_trait]
impl AsyncWidgetFactory for AsyncWidgetFactoryImpl {
    async fn create_widget(&self) -> Box<dyn AsyncWidget> {
        Box::new(AsyncButton)
    }
}

struct AsyncLayoutFactoryImpl;
#[async_trait]
impl AsyncLayoutFactory for AsyncLayoutFactoryImpl {
    async fn create_layout(&self) -> Box<dyn AsyncLayout> {
        Box::new(AsyncGridLayout)
    }
}

struct AsyncUIComponentFactory {
    widget_factory: Box<dyn AsyncWidgetFactory>,
    layout_factory: Box<dyn AsyncLayoutFactory>,
}

impl AsyncUIComponentFactory {
    fn new(
        widget_factory: Box<dyn AsyncWidgetFactory>,
        layout_factory: Box<dyn AsyncLayoutFactory>,
    ) -> Self {
        AsyncUIComponentFactory {
            widget_factory,
            layout_factory,
        }
    }

    async fn create_ui_component(&self) {
        let widget = self.widget_factory.create_widget().await;
        let layout = self.layout_factory.create_layout().await;
        widget.render().await;
        layout.arrange().await;
    }
}

#[tokio::test]
async fn test() {
    let widget_factory = Box::new(AsyncWidgetFactoryImpl);
    let layout_factory = Box::new(AsyncLayoutFactoryImpl);

    let ui_component_factory = AsyncUIComponentFactory::new(widget_factory, layout_factory);
    ui_component_factory.create_ui_component().await;
}
