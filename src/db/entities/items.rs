use serde::Deserialize;
use serde::Serialize;
//use surrealdb::engine::local::Db;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;
use surrealdb::sql::Thing;

use uuid::Uuid;
use validator::Validate;

use crate::db::Error;

// >>>---<<<

#[derive(Serialize, Debug, Deserialize)]
pub struct Item {
    pub id: Thing,
    pub content: String,
}

#[derive(Deserialize, Validate, Clone, Debug)]
pub struct ItemChangeset {
    //#[validate(…))]
    pub content: String,
}

// >>>---<<<

pub async fn create(item: ItemChangeset, db: &Surreal<Client>) -> Result<Item, Error> {
    item.validate()?;
    let new_item = Item {
        id: ("item".to_string(), Uuid::new_v4().to_string()).into(),
        content: item.content,
    };

    let created: Option<Item> = db.create("item").content(new_item).await?;
    match created {
        Some(item) => Ok(item),
        None => {
            println!("error that shouldnt happen. Db didn't returned the new item");
            Err(Error::NoRecordFound)
        }
    }
}

pub async fn load_all(db: &Surreal<Client>) -> Result<Vec<Item>, Error> {
    let items = db.select("item").await?;
    Ok(items)
}

pub async fn load(id: Uuid, db: &Surreal<Client>) -> Result<Item, Error> {
    let fetched = db.select(("item", id.to_string())).await?;
    match fetched {
        Some(item) => Ok(item),
        None => Err(Error::NoRecordFound),
    }
}

pub async fn update(id: Uuid, item: ItemChangeset, db: &Surreal<Client>) -> Result<Item, Error> {
    item.validate()?;

    let item_updated = Item {
        id: ("item".to_string(), id.to_string()).into(),
        content: item.content,
    };

    let updated: Option<Item> = db
        .update(("item", id.to_string()))
        .merge(item_updated)
        .await?;

    match updated {
        Some(item) => Ok(item),
        None => Err(Error::NoRecordFound),
    }
}

pub async fn delete(id: Uuid, db: &Surreal<Client>) -> Result<Item, Error> {
    let deleted: Option<Item> = db.delete(("item", id.to_string())).await?;
    match deleted {
        Some(item) => Ok(item),
        None => Err(Error::NoRecordFound),
    }
}
