use laravel::{
    model::model,
    str::Uuid,
    time::{Timestamp, civil::Date},
};

#[model]
pub struct Post {
    pub id: Uuid,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub slug: String,
    pub publish_date: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
