use bysjrs::db::{connect_with_url, database_url_from_env};

#[tokio::main]
async fn main() {
    let database_url = match database_url_from_env() {
        Ok(url) => url,
        Err(err) => {
            eprintln!("未读取到 DATABASE_URL，请在 .env 或环境变量中配置: {err}");
            std::process::exit(2);
        }
    };

    match connect_with_url(&database_url).await {
        Ok(_) => {
            println!("数据库连接成功");
        }
        Err(err) => {
            eprintln!("数据库连接失败: {err}");
            std::process::exit(1);
        }
    }
}
