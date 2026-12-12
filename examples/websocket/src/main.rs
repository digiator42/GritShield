mod index;
mod ws;

use gritshield::prelude::*;

#[launch]
async fn main() {
    Shield::build().port("8087").launch();
}
