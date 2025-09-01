#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TodoOutput {
    pub id: i64,
    pub title: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TodoCreateInput {
    pub title: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TodoSearchInput {
    pub is_active: i8,
}