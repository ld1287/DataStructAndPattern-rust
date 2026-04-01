// 场景:web

trait AuthStrategy {
    fn authenticate(&self, credentials: &str) -> bool;
}
// 密码认证
struct PasswordAuth;
impl AuthStrategy for PasswordAuth {
    fn authenticate(&self, credentials: &str) -> bool {
        credentials == "secure_password"
    }
}
// 令牌认证
struct TokenAuth;
impl AuthStrategy for TokenAuth {
    fn authenticate(&self, credentials: &str) -> bool {
        credentials == "valid_token"
    }
}

// 管理认证的上下文结构体
struct AuthManager {
    strategy: Box<dyn AuthStrategy>,
}
impl AuthManager {
    fn new(strategy: Box<dyn AuthStrategy>) -> Self {
        Self { strategy }
    }
    fn set_strategy(&mut self, strategy: Box<dyn AuthStrategy>) {
        self.strategy = strategy
    }
    fn authenticate_user(&self, credentials: &str) -> bool {
        self.strategy.authenticate(credentials)
    }
}
