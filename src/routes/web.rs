use laravel::prelude::*;

use crate::http::handlers::blog;
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/blog", blog::index);

    route.fallback(async || laravel::abort(404));
}
