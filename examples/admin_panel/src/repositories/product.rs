use gritshield::GritAdmin;
use sea_orm::DatabaseConnection;

// GritAdmin derives Repository slug "product" from this type's name.
#[derive(Clone, GritAdmin)]
#[repository(
    searchable = ["sku", "name"],
    grid_columns = ["id", "sku", "name", "price_cents", "created_at"],
    read_only = ["created_at"],
)]
pub struct ProductRepository {
    // Generated handlers reconstruct this as ProductRepository { db: (*db).clone() }.
    pub db: DatabaseConnection,
}
