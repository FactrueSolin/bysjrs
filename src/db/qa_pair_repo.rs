use crate::entity::qa_pair;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Set,
};

pub struct QaPairRepository<'a> {
    db: &'a DatabaseConnection,
}

impl<'a> QaPairRepository<'a> {
    pub fn new(db: &'a DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(
        &self,
        question: impl Into<String>,
        answer: impl Into<String>,
        solution_process: Option<String>,
        batch_id: impl Into<String>,
        source: Option<String>,
        tags: Option<String>,
    ) -> Result<qa_pair::Model, DbErr> {
        let active = qa_pair::ActiveModel {
            question: Set(question.into()),
            answer: Set(answer.into()),
            solution_process: Set(solution_process),
            batch_id: Set(batch_id.into()),
            source: Set(source),
            tags: Set(tags),
            ..Default::default()
        };

        active.insert(self.db).await
    }

    pub async fn list_by_batch(&self, batch_id: &str) -> Result<Vec<qa_pair::Model>, DbErr> {
        qa_pair::Entity::find()
            .filter(qa_pair::Column::BatchId.eq(batch_id))
            .all(self.db)
            .await
    }
}
