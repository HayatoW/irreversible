use laravel::{
    model::{Faker, IntoCreate, create, factory, model},
    str::Uuid,
    time::{Timestamp, ToSpan, civil::Date},
};

#[model]
#[serde(rename_all = "camelCase")]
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

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: fake.sentence(),
            summary: fake.sentence(),
            body: fake.paragraphs(3),
            slug: fake.unique().slug(),
            publish_date: fake.past_date(365.days()),
        })
    }
}
