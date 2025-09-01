#[derive(Debug, serde::Serialize)]
pub struct Page<T: serde::Serialize> {
    pub page: u64,
    pub size: u64,
    pub data: Vec<T>,
}