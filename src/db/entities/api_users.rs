use serde::Deserialize;
use serde::Serialize;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;
use surrealdb::sql::Thing;
use uuid::Uuid;
use validator::Validate;

use crate::db::Error;

#[derive(Serialize, Clone, Debug, Deserialize)]
pub struct ApiUser {
    pub id: Thing,
    pub name: String,
}

#[derive(Deserialize, Validate, Clone)]
pub struct ApiUserChangeset {
    //#[validate(…))]
    pub name: String,
}

pub async fn create(api_user: ApiUserChangeset, db: &Surreal<Client>) -> Result<ApiUser, Error> {
    api_user.validate()?;
    let new_api_user = ApiUser {
        id: ("api_user".to_string(), Uuid::new_v4().to_string()).into(),
        name: api_user.name,
    };
    let created: Option<ApiUser> = db.create("api_user").content(new_api_user).await?;
    match created {
        Some(item) => Ok(item),
        None => {
            println!("error that shouldnt happen. Db didn't returned the new item");
            Err(Error::NoRecordFound)
        }
    }
}

pub async fn load_all(db: &Surreal<Client>) -> Result<Vec<ApiUser>, Error> {
    let api_users = db.select("api_user").await?;
    Ok(api_users)
}

pub async fn load(id: Uuid, db: &Surreal<Client>) -> Result<ApiUser, Error> {
    match db.select(("api_user", id.to_string())).await? {
        Some(api_user) => Ok(api_user),
        None => Err(Error::NoRecordFound),
    }
}

pub async fn update(
    id: Uuid,
    api_user: ApiUserChangeset,
    db: &Surreal<Client>,
) -> Result<ApiUser, Error> {
    api_user.validate()?;
    let api_user_updated = ApiUser {
        id: ("api_user".to_string(), id.to_string()).into(),
        name: api_user.name,
    };

    let updated: Option<ApiUser> = db
        .update(("api_user", id.to_string()))
        .merge(api_user_updated)
        .await?;

    match updated {
        Some(item) => Ok(item),
        None => Err(Error::NoRecordFound),
    }
}

pub async fn delete(id: Uuid, db: &Surreal<Client>) -> Result<ApiUser, Error> {
    let deleted: Option<ApiUser> = db.delete(("api_user", id.to_string())).await?;
    match deleted {
        Some(api_user) => Ok(api_user),
        None => Err(Error::NoRecordFound),
    }
}

pub async fn load_with_token(
    token: &str,
    db: &Surreal<Client>,
) -> Result<Option<ApiUser>, anyhow::Error> {
    println!("token :\n{}", token);
    println!("dbversion :\n{:?}", db.version());
    let fake_user = ApiUser {
        id: ("api_user".to_string(), Uuid::new_v4().to_string()).into(),
        name: "josef".to_string(),
    };
    Ok(Some(fake_user))
}
