/// 抽象工厂模式 围绕一个超级工厂工作，这个超级工厂创建其他工厂，这种模式被称为工厂的工厂
/// 主要内容：
/// - 介绍在无需指定具体类型的情况下，为创建一系列相关或依赖对象提供接口的作用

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

pub mod email_sms;
pub mod widget;
