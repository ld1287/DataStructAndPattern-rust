#[allow(dead_code)]
// 邮箱
trait EmailNotification {
    fn send_email(&self, recipient: &str, message: &str);
}
// 短信
trait SMSNotification {
    fn send_sms(&self, phone_number: &str, message: &str);
}

// 邮件通知
struct GmailNotification;
impl EmailNotification for GmailNotification {
    fn send_email(&self, recipient: &str, message: &str) {
        println!("Sending email via Gmail to {} :{}", recipient, message);
    }
}
//SM通知
struct TwilioSMSNotification;
impl SMSNotification for TwilioSMSNotification {
    fn send_sms(&self, phone_number: &str, message: &str) {
        println!("Sending SMS via Twilio to {} : {}", phone_number, message);
    }
}

// 组合工厂
trait NotificationFactory {
    fn create_email_notification(&self) -> Box<dyn EmailNotification>;
    fn create_sms_notification(&self) -> Box<dyn SMSNotification>;
}

// 邮件工厂
struct GmailFactory;
impl NotificationFactory for GmailFactory {
    fn create_email_notification(&self) -> Box<dyn EmailNotification> {
        Box::new(GmailNotification)
    }
    fn create_sms_notification(&self) -> Box<dyn SMSNotification> {
        panic!("GmailFactory does not support SMS notifications");
    }
}
// SMS 工厂
struct TwilioFactory;
impl NotificationFactory for TwilioFactory {
    fn create_email_notification(&self) -> Box<dyn EmailNotification> {
        panic!("TwilioFactory does not support email notifications");
    }
    fn create_sms_notification(&self) -> Box<dyn SMSNotification> {
        Box::new(TwilioSMSNotification)
    }
}

#[test]
fn tes() {
    let email_factory: Box<dyn NotificationFactory> = Box::new(GmailFactory);
    let sms_factory: Box<dyn NotificationFactory> = Box::new(TwilioFactory);

    let email_notification = email_factory.create_email_notification();
    email_notification.send_email("user@example.com", "hello from Gmail");

    let sms_notification = sms_factory.create_sms_notification();
    sms_notification.send_sms("+1234567890", "Hello from Twilio");
}
