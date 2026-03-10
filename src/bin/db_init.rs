use bysjrs::db::{connect_with_url, database_url_from_env, init_qa_pairs_table};

#[tokio::main]
async fn main() {
    let database_url = match database_url_from_env() {
        Ok(url) => url,
        Err(err) => {
            eprintln!("未读取到 DATABASE_URL，请在 .env 或环境变量中配置: {err}");
            std::process::exit(2);
        }
    };

    let db = match connect_with_url(&database_url).await {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!("数据库连接失败: {err}");
            std::process::exit(1);
        }
    };

    if let Err(err) = init_qa_pairs_table(&db).await {
        eprintln!("初始化 qa_pairs 表失败: {err}");
        std::process::exit(1);
    }

    println!("qa_pairs 表初始化完成");
}

