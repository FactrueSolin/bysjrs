use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement};
use std::{fs, path::PathBuf};

fn load_sql_from_file(file_name: &str) -> Result<String, DbErr> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("sql")
        .join(file_name);

    fs::read_to_string(&path)
        .map_err(|err| DbErr::Custom(format!("读取 SQL 文件失败 [{}]: {err}", path.display())))
}

async fn execute_sql_file(db: &DatabaseConnection, file_name: &str) -> Result<(), DbErr> {
    let backend = db.get_database_backend();
    let sql = load_sql_from_file(file_name)?;

    let statements: Vec<String> = sql
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    eprintln!(
        "[db_init][debug] file={} loaded SQL statements count: {}",
        file_name,
        statements.len()
    );

    for (idx, stmt) in statements.iter().enumerate() {
        let preview: String = stmt.chars().take(80).collect();
        eprintln!(
            "[db_init][debug] file={} stmt[{idx}] preview: {}{}",
            file_name,
            preview,
            if stmt.chars().count() > 80 { "..." } else { "" }
        );

        db.execute(Statement::from_string(backend, stmt.to_string()))
            .await
            .map_err(|err| {
                DbErr::Custom(format!(
                    "执行 SQL 失败 file={} at stmt[{idx}] preview='{}': {err}",
                    file_name, preview
                ))
            })?;

        eprintln!("[db_init][debug] file={} stmt[{idx}] executed", file_name);
    }

    Ok(())
}

pub async fn init_qa_pairs_table(db: &DatabaseConnection) -> Result<(), DbErr> {
    execute_sql_file(db, "init_qa_pairs.sql").await?;
    execute_sql_file(db, "alter_qa_pairs_add_solution_process.sql").await?;

    Ok(())
}
