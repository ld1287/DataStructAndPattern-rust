/// 产品接口,线程安全
trait Logger: Send + Sync {
    fn log(&self, msg: &str);
}
//
trait UserRepository: Send + Sync {
    fn find_by_id(&self, id: u32) -> Option<String>;
}

// 组合工厂
trait AppFactory: Send + Sync {
    fn create_logger(&self) -> Box<dyn Logger>;
    fn create_user_repository(&self) -> Box<dyn UserRepository>;
}

// 具体产品
struct ConsoleLogger;
impl Logger for ConsoleLogger {
    fn log(&self, msg: &str) {
        println!("[LOG] {}", msg);
    }
}

struct DbUserRepository;
impl UserRepository for DbUserRepository {
    fn find_by_id(&self, id: u32) -> Option<String> {
        if id == 1 {
            Some("Alice".to_string())
        } else {
            None
        }
    }
}

// 具体工厂
struct ProdFactory;
impl AppFactory for ProdFactory {
    fn create_logger(&self) -> Box<dyn Logger> {
        Box::new(ConsoleLogger)
    }
    fn create_user_repository(&self) -> Box<dyn UserRepository> {
        Box::new(DbUserRepository)
    }
}

// 需要依赖注入的服务
struct UserService {
    logger: Box<dyn Logger>,
    repository: Box<dyn UserRepository>,
}

impl UserService {
    // 通过工厂创建自己所需的所有依赖
    fn new(factory: &dyn AppFactory) -> Self {
        UserService {
            logger: factory.create_logger(),
            repository: factory.create_user_repository(),
        }
    }

    fn get_user_name(&self, id: u32) -> Option<String> {
        self.logger.log(&format!("Fetching user {}", id));
        self.repository.find_by_id(id)
    }
}

// 测试替身
struct MockLogger;
impl Logger for MockLogger {
    fn log(&self, msg: &str) {
        println!("[MOCK LOG] {}", msg);
    }
}

struct MockUserRepository;
impl UserRepository for MockUserRepository {
    fn find_by_id(&self, id: u32) -> Option<String> {
        match id {
            42 => Some("MockUser".to_string()),
            _ => None,
        }
    }
}

struct TestFactory;
impl AppFactory for TestFactory {
    fn create_logger(&self) -> Box<dyn Logger> {
        Box::new(MockLogger)
    }
    fn create_user_repository(&self) -> Box<dyn UserRepository> {
        Box::new(MockUserRepository)
    }
}

#[test]
fn test_factory() {
    // 生产环境
    let prod_factory = ProdFactory;
    let service = UserService::new(&prod_factory);
    println!("User name: {:?}", service.get_user_name(1));

    // 测试环境
    let test_factory = TestFactory;
    let test_service = UserService::new(&test_factory);
    println!("Mock user: {:?}", test_service.get_user_name(42));
}
