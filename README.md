
# What ?
CRUD web api for a single `Item` model using `Axum` and `SurrealDB` inspired by `gerust` template.

## Prerequisites
* Rust (install via [rustup](https://rustup.rs))

## Project Structure
```
realaxe/src/
    ├── config      > `Config` struct built from TOML file
    ├── controllers >  request handlers / logic
    ├── db          >  database access & entity definition
    ├── middlewares >  authentication
    ├── errors.rs   >  app errors
    ├── lib.rs      >  init & run app
    ├── main.rs     >  entry point
    ├── routes.rs   >  url to request handler mappings
    └── state.rs    >  shared states like db connections etc

    The app uses `./application.conf` file to retrieve configuration settings.

```
