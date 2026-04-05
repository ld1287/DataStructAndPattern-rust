#[allow(dead_code)]
// 按钮
trait Button {
    fn render(&self);
}
// 复选框
trait Checkbox {
    fn render(&self);
}
// 黑色按钮
struct DarkButton;
impl Button for DarkButton {
    fn render(&self) {
        println!("Rendering dark button");
    }
}
// 黑色复选框
struct DarkCheckbox;
impl Checkbox for DarkCheckbox {
    fn render(&self) {
        println!("Rendering dark checkbox");
    }
}
// 白色按钮
struct LightButton;
impl Button for LightButton {
    fn render(&self) {
        println!("Rendering light button");
    }
}
// 白色复选框
struct LightCheckbox;
impl Checkbox for LightCheckbox {
    fn render(&self) {
        println!("Rendering light checkbox");
    }
}
// 组合工厂
trait WidgetFactory {
    fn create_button(&self) -> Box<dyn Button>;
    fn create_checkbox(&self) -> Box<dyn Checkbox>;
}
// 黑色主题工厂
struct DarkThemeFactory;
impl WidgetFactory for DarkThemeFactory {
    fn create_button(&self) -> Box<dyn Button> {
        Box::new(DarkButton)
    }
    fn create_checkbox(&self) -> Box<dyn Checkbox> {
        Box::new(DarkCheckbox)
    }
}
// 白色主题工厂
struct LightThemeFactory;
impl WidgetFactory for LightThemeFactory {
    fn create_button(&self) -> Box<dyn Button> {
        Box::new(LightButton)
    }
    fn create_checkbox(&self) -> Box<dyn Checkbox> {
        Box::new(LightCheckbox)
    }
}

#[test]
fn test() {
    let dark_theme_factory = DarkThemeFactory;
    let light_theme_factory = LightThemeFactory;

    let dark_button = dark_theme_factory.create_button();
    let dark_checkbox = dark_theme_factory.create_checkbox();

    let light_button = light_theme_factory.create_button();
    let light_checkbox = light_theme_factory.create_checkbox();

    dark_button.render();
    dark_checkbox.render();
    light_button.render();
    light_checkbox.render();
}
